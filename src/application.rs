//! Application lifecycle: startup, URI handoff, shutdown.

use crate::download::DownloadManager;
use crate::settings::AppSettings;
use gettextrs::gettext;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// Shared application state for the Kirigami controllers.
pub(crate) struct AppState {
    pub manager: Rc<DownloadManager>,
    pub settings: AppSettings,
    pub shutdown_requested: Cell<bool>,
    pub pending_open: RefCell<Vec<String>>,
    pub pending_add_url: RefCell<Option<PendingAdd>>,
    pub pending_confirm: RefCell<Option<PendingConfirm>>,
    pub toast: RefCell<Option<String>>,
    pub restore_error: Cell<bool>,
}

#[derive(Clone)]
pub(crate) struct PendingAdd {
    pub url: String,
    pub referer: Option<String>,
}

pub(crate) struct PendingConfirm {
    pub url: String,
    pub expires_at: Option<std::time::Instant>,
    pub decision: Option<tokio::sync::oneshot::Sender<crate::extension_server::HandoffOutcome>>,
    pub extras: HandoffExtras,
}

thread_local! {
    static STATE: RefCell<Option<Rc<AppState>>> = const { RefCell::new(None) };
}

pub(crate) fn with_state<R>(f: impl FnOnce(&AppState) -> R) -> Option<R> {
    STATE.with(|slot| slot.borrow().as_ref().map(|state| f(state)))
}

pub(crate) fn with_state_rc<R>(f: impl FnOnce(Rc<AppState>) -> R) -> Option<R> {
    STATE.with(|slot| slot.borrow().as_ref().cloned().map(f))
}

/// Convert Cargo/SemVer prerelease separators to AppStream's release-version syntax.
fn appstream_release_version(version: &str) -> String {
    version
        .replace("-beta.", "~beta.")
        .replace("-alpha.", "~alpha.")
        .replace("-rc.", "~rc.")
}

/// Custom schemes used by the browser-extension handoff. `grab://` is the
/// published Grab extension; `katch://` is the Katch alias. Both are treated
/// the same.
const HANDOFF_SCHEMES: [&str; 2] = ["grab", "katch"];

fn is_handoff_scheme(scheme: &str) -> bool {
    HANDOFF_SCHEMES.contains(&scheme)
}

fn is_handoff_uri(raw: &str) -> bool {
    raw.parse::<url::Url>()
        .ok()
        .is_some_and(|uri| is_handoff_scheme(uri.scheme()))
}

/// Restore the original URL from a browser-extension handoff.
///
/// The extension sends `<handoff>://<scheme>/<url-without-scheme>` (the
/// `http://` or `https://` prefix is carried as the first path segment
/// because the custom scheme replaces it). The desktop entry registers
/// Katch for both `x-scheme-handler/grab` and `x-scheme-handler/katch`.
/// Older extension versions sent `<handoff>://<url-without-scheme>` with
/// no scheme marker — those default to https. Anything that is not a
/// `grab:` or `katch:` URI is returned unchanged.
fn normalize_katch_uri(raw: &str) -> String {
    let Some(u) = raw
        .parse::<url::Url>()
        .ok()
        .filter(|u| is_handoff_scheme(u.scheme()))
    else {
        return raw.to_string();
    };
    let prefix = format!("{}://", u.scheme());
    let Some(rest) = u.as_str().strip_prefix(&prefix) else {
        return raw.to_string();
    };
    let (scheme, rest) = match rest.split_once('/') {
        Some(("http", r)) => ("http", r),
        Some(("https", r)) => ("https", r),
        _ => ("https", rest),
    };
    format!("{scheme}://{rest}")
}

fn handoff_goes_to_card(uri: &url::Url) -> bool {
    crate::video::is_http_url(uri.as_str())
        && (!crate::video::is_direct_file_url(uri.as_str())
            || crate::video::is_stream_manifest_url(uri.as_str()))
}

fn grab_handoff_needs_confirm(uri: &url::Url) -> bool {
    !handoff_goes_to_card(uri)
}

fn handoff_should_confirm(
    via_katch: bool,
    extension_authenticated: Option<bool>,
    uri: &url::Url,
    auto_add: bool,
) -> bool {
    if !via_katch {
        return false;
    }
    let private = uri
        .host_str()
        .is_some_and(crate::download_net::is_local_or_private_host);
    let untrusted_extension =
        extension_authenticated == Some(false) && grab_handoff_needs_confirm(uri);
    private || untrusted_extension || (grab_handoff_needs_confirm(uri) && !auto_add)
}

#[derive(Clone, Default)]
pub(crate) struct HandoffExtras {
    referer: Option<String>,
    captions: Vec<crate::extension_server::Caption>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Routed {
    Queued,
    OpenedCard,
    Failed,
}

async fn enqueue_direct_handoff(
    manager: &Rc<DownloadManager>,
    uri: &url::Url,
    referer: Option<&str>,
) -> Result<(), String> {
    manager
        .enqueue_async_batched(uri.as_str(), None, None, referer)
        .await
        .map(|(item, guard)| {
            drop(guard);
            drop(item);
        })
}

fn answer_handoff(
    decision: Option<tokio::sync::oneshot::Sender<crate::extension_server::HandoffOutcome>>,
    outcome: crate::extension_server::HandoffOutcome,
) {
    if let Some(tx) = decision {
        let _ = tx.send(outcome);
    }
}

impl From<Routed> for crate::extension_server::HandoffOutcome {
    fn from(routed: Routed) -> Self {
        match routed {
            Routed::Queued => crate::extension_server::HandoffOutcome::Queued,
            Routed::OpenedCard => crate::extension_server::HandoffOutcome::CardOpened,
            Routed::Failed => crate::extension_server::HandoffOutcome::Failed,
        }
    }
}

fn dispatch_open_files_or_defer(
    state: Option<Rc<AppState>>,
    pending: &RefCell<Vec<String>>,
    files: Vec<String>,
) {
    if let Some(state) = state {
        handle_open_uris(&state, files);
    } else {
        pending.borrow_mut().extend(files);
    }
}

fn take_pending_open_files(pending: &RefCell<Vec<String>>) -> Vec<String> {
    std::mem::take(&mut *pending.borrow_mut())
}

fn handle_open_uris(state: &AppState, uris: Vec<String>) {
    for raw in uris {
        let normalized = normalize_katch_uri(&raw);
        let Ok(uri) = normalized.parse::<url::Url>() else {
            continue;
        };
        dispatch_handoff(
            state,
            uri,
            is_handoff_uri(&raw),
            None,
            None,
            None,
            HandoffExtras::default(),
        );
    }
}

fn handoff_approval_expired(expires_at: Option<std::time::Instant>) -> bool {
    expires_at.is_some_and(|deadline| std::time::Instant::now() >= deadline)
}

fn dispatch_handoff(
    s: &AppState,
    uri: url::Url,
    via_katch: bool,
    extension_authenticated: Option<bool>,
    decision: Option<tokio::sync::oneshot::Sender<crate::extension_server::HandoffOutcome>>,
    expires_at: Option<std::time::Instant>,
    extras: HandoffExtras,
) {
    let requires_confirmation = handoff_should_confirm(
        via_katch,
        extension_authenticated,
        &uri,
        s.settings.auto_add_downloads(),
    );
    if via_katch
        && !requires_confirmation
        && let Some(host) = uri.host_str()
        && !crate::download_net::is_local_or_private_host(host)
    {
        if let Err(e) = crate::subprocess_proxy::validate_proxy_compatibility() {
            s.toast.replace(Some(e));
            answer_handoff(decision, crate::extension_server::HandoffOutcome::Failed);
            return;
        }
        if crate::download_net::acquire_public_resolution(host).is_none() {
            s.toast.replace(Some(gettext(
                "This browser handoff cannot be accepted safely: the safe-host limit was reached.",
            )));
            answer_handoff(decision, crate::extension_server::HandoffOutcome::Failed);
            return;
        }
    }
    if !requires_confirmation {
        let manager = s.manager.clone();
        if handoff_goes_to_card(&uri) {
            s.pending_add_url.replace(Some(PendingAdd {
                url: uri.to_string(),
                referer: extras.referer,
            }));
            answer_handoff(decision, Routed::OpenedCard.into());
            return;
        }
        crate::ui_exec::spawn_local(async move {
            let routed =
                match enqueue_direct_handoff(&manager, &uri, extras.referer.as_deref()).await {
                    Ok(()) => Routed::Queued,
                    Err(e) => {
                        with_state(|s| {
                            s.toast.replace(Some(e));
                        });
                        Routed::Failed
                    }
                };
            answer_handoff(decision, routed.into());
        });
        return;
    }
    let canonical = match crate::download_intake::normalize_url(uri.as_str()) {
        Ok(u) => u,
        Err(e) => {
            s.toast.replace(Some(e));
            answer_handoff(decision, crate::extension_server::HandoffOutcome::Failed);
            return;
        }
    };
    s.pending_confirm.replace(Some(PendingConfirm {
        url: canonical,
        expires_at,
        decision,
        extras,
    }));
}

/// Atomically claim the one permitted orderly-shutdown attempt.
pub(crate) fn begin_shutdown_once(
    manager: &DownloadManager,
    shutdown_requested: &std::cell::Cell<bool>,
) -> bool {
    !shutdown_requested.replace(true) && manager.begin_async_shutdown()
}

pub(crate) fn confirm_pending_handoff() {
    let Some(pending) = with_state(|s| s.pending_confirm.replace(None)).flatten() else {
        return;
    };
    if handoff_approval_expired(pending.expires_at) {
        answer_handoff(
            pending.decision,
            crate::extension_server::HandoffOutcome::Declined,
        );
        return;
    }
    let Ok(uri) = pending.url.parse::<url::Url>() else {
        answer_handoff(
            pending.decision,
            crate::extension_server::HandoffOutcome::Failed,
        );
        return;
    };
    with_state(|s| {
        dispatch_handoff(
            s,
            uri,
            true,
            Some(true),
            pending.decision,
            None,
            pending.extras,
        );
    });
}

pub(crate) fn decline_pending_handoff() {
    let Some(pending) = with_state(|s| s.pending_confirm.replace(None)).flatten() else {
        return;
    };
    answer_handoff(
        pending.decision,
        crate::extension_server::HandoffOutcome::Declined,
    );
}

/// Start the manager, restore the queue, and listen for extension handoffs.
pub(crate) fn start() -> Rc<AppState> {
    if let Some(existing) = STATE.with(|slot| slot.borrow().clone()) {
        return existing;
    }
    let startup_started_at = std::time::SystemTime::now();
    let cookie_sweep = crate::runtime::tokio_rt().spawn_blocking(move || {
        crate::cookies::sweep_cookie_staging_before(startup_started_at);
    });
    let settings = AppSettings::new();
    let manager = DownloadManager::new(settings.clone());
    let publish_sweep_dir = std::path::PathBuf::from(manager.effective_download_dir());
    let publish_sweep = crate::runtime::tokio_rt().spawn_blocking(move || {
        crate::manifest_publish::sweep_stale_publish_temporaries(
            &publish_sweep_dir,
            startup_started_at,
        );
    });
    manager.restore_queue();
    manager.start_scheduler();

    let (ext_tx, mut ext_rx) = tokio::sync::mpsc::channel::<crate::extension_server::Handoff>(
        crate::extension_server::QUEUE_DEPTH,
    );
    crate::runtime::tokio_rt().spawn(async move {
        if let Err(error) = cookie_sweep.await {
            tracing::warn!(%error, "cookie staging startup sweep task failed");
        }
        if let Err(error) = publish_sweep.await {
            tracing::warn!(%error, "manifest publication startup sweep task failed");
        }
        crate::extension_server::serve(ext_tx).await;
    });

    let state = Rc::new(AppState {
        manager: manager.clone(),
        settings,
        shutdown_requested: Cell::new(false),
        pending_open: RefCell::new(Vec::new()),
        pending_add_url: RefCell::new(None),
        pending_confirm: RefCell::new(None),
        toast: RefCell::new(None),
        restore_error: Cell::new(false),
    });
    STATE.with(|slot| slot.replace(Some(Rc::clone(&state))));

    {
        let manager = manager.clone();
        crate::ui_exec::spawn_local(async move {
            manager.wait_for_restore().await;
            if manager.restore_failed() {
                with_state(|s| {
                    s.restore_error.set(true);
                    s.toast.replace(Some(gettext(
                        "Could not restore the saved queue. The original queue file was preserved; restart Katch to try again.",
                    )));
                });
            }
        });
    }

    crate::ui_exec::spawn_local(async move {
        while let Some(handoff) = ext_rx.recv().await {
            let (url_text, decision, authenticated, expires_at, extras) = (
                handoff.url,
                handoff.decision,
                handoff.authenticated,
                handoff.expires_at,
                HandoffExtras {
                    referer: handoff.referer,
                    captions: handoff.captions,
                },
            );
            let Some(s) = with_state_rc(|s| s) else {
                continue;
            };
            s.manager.wait_for_restore().await;
            if s.manager.is_shutting_down() {
                answer_handoff(decision, crate::extension_server::HandoffOutcome::Failed);
                continue;
            }
            if s.manager.restore_failed() {
                s.toast.replace(Some(gettext(
                    "Browser links cannot be queued because the saved queue could not be restored.",
                )));
                answer_handoff(decision, crate::extension_server::HandoffOutcome::Failed);
                continue;
            }
            let Ok(uri) = url_text.parse::<url::Url>() else {
                s.toast.replace(Some(gettext(
                    "Couldn't read the link sent by the browser extension",
                )));
                continue;
            };
            if !matches!(uri.scheme(), "http" | "https") {
                continue;
            }
            dispatch_handoff(
                &s,
                uri,
                true,
                Some(authenticated),
                decision,
                expires_at,
                extras,
            );
        }
    });

    let pending = take_pending_open_files(&state.pending_open);
    if !pending.is_empty() {
        handle_open_uris(&state, pending);
    }
    state
}

pub(crate) fn open_arguments(args: impl IntoIterator<Item = String>) {
    let uris: Vec<String> = args
        .into_iter()
        .filter(|arg| arg.contains("://") || std::path::Path::new(arg).exists())
        .collect();
    if uris.is_empty() {
        return;
    }
    match with_state_rc(|s| s) {
        Some(state) => handle_open_uris(&state, uris),
        None => STATE.with(|slot| {
            if let Some(state) = slot.borrow().as_ref() {
                state.pending_open.borrow_mut().extend(uris);
            }
        }),
    }
}

pub(crate) fn request_quit() {
    with_state(|s| {
        if begin_shutdown_once(&s.manager, &s.shutdown_requested) {
            let manager = s.manager.clone();
            crate::ui_exec::spawn_local(async move {
                manager.finish_async_shutdown().await;
                crate::extension_server::purge_handoff_cookies_async().await;
                std::process::exit(0);
            });
        }
    });
}

#[cfg(test)]
mod tests {
    use super::{
        Routed, appstream_release_version, dispatch_open_files_or_defer, enqueue_direct_handoff,
        grab_handoff_needs_confirm, handoff_should_confirm, is_handoff_uri, normalize_katch_uri,
        take_pending_open_files,
    };
    use crate::download::DownloadManager;

    fn auto_add_test_settings(
        enabled: bool,
        tag: &str,
    ) -> (crate::settings::AppSettings, std::path::PathBuf) {
        let queue_file =
            std::env::temp_dir().join(format!("katch-auto-add-{}-{tag}.json", std::process::id()));
        let settings_file = std::env::temp_dir().join(format!(
            "katch-auto-add-settings-{}-{tag}.json",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&queue_file);
        let _ = std::fs::remove_file(&settings_file);
        unsafe {
            std::env::set_var("KATCH_QUEUE_FILE", &queue_file);
            std::env::set_var("KATCH_SETTINGS_FILE", &settings_file);
        }
        let settings = crate::settings::AppSettings::new();
        settings.set_auto_add_downloads(enabled);
        (settings, queue_file)
    }

    #[test]
    fn auto_add_public_direct_handoff_reaches_queue_and_reports_queued() {
        let (settings, queue_file) = auto_add_test_settings(true, "enabled");
        let manager = DownloadManager::new(settings.clone());
        let uri = "https://example.com/file.zip".parse::<url::Url>().unwrap();

        {
            let batch = manager.batch_guard();
            assert!(
                !handoff_should_confirm(true, Some(true), &uri, settings.auto_add_downloads()),
                "a public direct-file handoff skips confirmation when auto-add is enabled"
            );
            crate::ui_exec::block_on(enqueue_direct_handoff(&manager, &uri, None))
                .expect("direct handoff should enqueue");
            assert_eq!(manager.store().n_items(), 1);
            let item = manager
                .store()
                .item(0)
                .expect("the handoff created a download row");
            assert_eq!(item.url(), uri.as_str());
            assert_eq!(item.status(), crate::download::DownloadStatus::Queued);
            assert!(manager.begin_async_shutdown());
            drop(batch);
        }

        let queued_outcome = crate::extension_server::HandoffOutcome::from(Routed::Queued);
        assert_eq!(
            crate::extension_server::handoff_outcome_response(&queued_outcome),
            (axum::http::StatusCode::OK, false),
            "the browser extension should be told the URL was accepted"
        );
        drop(manager);
        let _ = std::fs::remove_file(queue_file);
    }

    #[test]
    fn auto_add_disabled_keeps_direct_handoff_behind_confirmation() {
        let (settings, queue_file) = auto_add_test_settings(false, "disabled");
        let manager = DownloadManager::new(settings.clone());
        let uri = "https://example.com/file.zip".parse::<url::Url>().unwrap();

        {
            let batch = manager.batch_guard();
            assert!(
                handoff_should_confirm(true, Some(true), &uri, settings.auto_add_downloads()),
                "without auto-add, the direct-file handoff must take the confirmation path"
            );
            assert_eq!(
                manager.store().n_items(),
                0,
                "a direct URL must not be queued before the user confirms"
            );

            crate::ui_exec::block_on(enqueue_direct_handoff(&manager, &uri, None))
                .expect("a confirmed direct handoff should enqueue");
            assert_eq!(manager.store().n_items(), 1);
            assert!(
                manager.begin_async_shutdown(),
                "gate starts before closing the test batch"
            );
            drop(batch);
        }
        drop(manager);
        let _ = std::fs::remove_file(queue_file);
    }

    #[test]
    fn auto_add_still_requires_confirmation_for_private_direct_handoffs() {
        let (settings, queue_file) = auto_add_test_settings(true, "private");
        let manager = DownloadManager::new(settings.clone());
        let uri = "http://192.168.1.1/file.zip".parse::<url::Url>().unwrap();

        assert!(settings.auto_add_downloads());
        assert!(
            handoff_should_confirm(true, Some(true), &uri, settings.auto_add_downloads()),
            "auto-add must not bypass confirmation for a private-network target"
        );
        assert_eq!(
            manager.store().n_items(),
            0,
            "the private URL must not be queued by the automatic route"
        );
        drop(manager);
        let _ = std::fs::remove_file(queue_file);
    }

    #[test]
    fn open_requests_before_state_installation_are_retained_and_drained() {
        let pending = std::cell::RefCell::new(Vec::new());
        dispatch_open_files_or_defer(
            None,
            &pending,
            vec!["katch://example.com/first.zip".to_string()],
        );
        dispatch_open_files_or_defer(
            None,
            &pending,
            vec!["https://example.com/second.zip".to_string()],
        );

        assert_eq!(pending.borrow().len(), 2);
        let drained = take_pending_open_files(&pending);
        assert_eq!(
            drained,
            vec![
                "katch://example.com/first.zip".to_string(),
                "https://example.com/second.zip".to_string(),
            ]
        );
        assert!(pending.borrow().is_empty());
    }

    #[test]
    fn grab_uri_restores_https_scheme() {
        for prefix in ["grab", "katch"] {
            assert_eq!(
                normalize_katch_uri(&format!("{prefix}://example.com/file.zip")),
                "https://example.com/file.zip",
                "prefix: {prefix}"
            );
        }
    }

    #[test]
    fn grab_uri_keeps_query_and_fragment() {
        for prefix in ["grab", "katch"] {
            assert_eq!(
                normalize_katch_uri(&format!("{prefix}://example.com/watch?v=abc&t=42#frag")),
                "https://example.com/watch?v=abc&t=42#frag",
                "prefix: {prefix}"
            );
        }
    }

    #[test]
    fn grab_uri_keeps_port_and_path() {
        for prefix in ["grab", "katch"] {
            assert_eq!(
                normalize_katch_uri(&format!("{prefix}://example.com:8080/a/b?x=1")),
                "https://example.com:8080/a/b?x=1",
                "prefix: {prefix}"
            );
        }
    }

    #[test]
    fn non_grab_uris_pass_through_unchanged() {
        for raw in [
            "https://example.com/file.zip",
            "http://example.com/file.zip",
            "magnet:?xt=urn:btih:abc",
            "file:///home/user/x.bin",
            "not a uri at all",
        ] {
            assert_eq!(normalize_katch_uri(raw), raw, "input: {raw}");
        }
    }

    #[test]
    fn bare_grab_scheme_never_panics() {
        for prefix in ["grab", "katch"] {
            let out = normalize_katch_uri(&format!("{prefix}://"));
            assert!(
                out.parse::<url::Url>().is_err(),
                "prefix: {prefix}, out: {out}"
            );
        }
    }

    #[test]
    fn grab_uri_preserves_http_scheme() {
        for prefix in ["grab", "katch"] {
            assert_eq!(
                normalize_katch_uri(&format!("{prefix}://http/example.com/file.zip")),
                "http://example.com/file.zip",
                "prefix: {prefix}"
            );
        }
    }

    #[test]
    fn grab_uri_preserves_https_scheme() {
        for prefix in ["grab", "katch"] {
            assert_eq!(
                normalize_katch_uri(&format!("{prefix}://https/example.com/file.zip")),
                "https://example.com/file.zip",
                "prefix: {prefix}"
            );
        }
    }

    #[test]
    fn grab_uri_unicode_prefix_never_panics() {
        for prefix in ["grab", "katch"] {
            let out = normalize_katch_uri(&format!("{prefix}://xxxxxx\u{e9}yyy"));
            assert_eq!(out, "https://xxxxxx%C3%A9yyy", "prefix: {prefix}");
        }
    }

    #[test]
    fn grab_and_katch_schemes_are_both_handoff_uris() {
        assert!(is_handoff_uri("grab://example.com/file.zip"));
        assert!(is_handoff_uri("katch://example.com/file.zip"));
        assert!(is_handoff_uri("GRAB://example.com/file.zip"));
        assert!(!is_handoff_uri("https://example.com/file.zip"));
    }

    #[test]
    fn grab_handoff_confirm_matrix() {
        for raw in [
            "https://example.com/file.zip",
            "http://example.com/file.zip",
            "https://example.com/x.bin",
        ] {
            let uri = raw.parse::<url::Url>().unwrap();
            assert!(grab_handoff_needs_confirm(&uri), "input: {raw}");
        }
        for raw in [
            "https://www.youtube.com/watch?v=x",
            "https://example.com/stream.m3u8",
            "https://example.com/room/some_stream",
            "https://example.com/get?id=123",
        ] {
            let uri = raw.parse::<url::Url>().unwrap();
            assert!(!grab_handoff_needs_confirm(&uri), "input: {raw}");
        }
    }

    fn metainfo_release_versions(xml: &str) -> Vec<String> {
        let marker = "<release version=\"";
        let mut out = Vec::new();
        let mut rest = xml;
        while let Some(start) = rest.find(marker) {
            rest = &rest[start + marker.len()..];
            let end = rest.find('"').expect("release version closes");
            out.push(rest[..end].to_string());
            rest = &rest[end..];
        }
        assert!(!out.is_empty(), "metainfo has releases");
        out
    }

    #[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
    enum PreId {
        Num(u64),
        Str(String),
    }

    fn version_key(v: &str) -> (u32, u32, u32, bool, Vec<PreId>) {
        let (core, suffix) = match v.split_once(['-', '+', '~']) {
            Some((c, s)) => (c, s),
            None => (v, ""),
        };
        let mut parts = core.split('.').map(|p| p.parse().unwrap_or(0));
        let stable = suffix.is_empty();
        let pre = suffix
            .split('.')
            .map(|id| {
                if !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()) {
                    PreId::Num(id.parse().unwrap_or(u64::MAX))
                } else {
                    PreId::Str(id.to_owned())
                }
            })
            .collect();
        (
            parts.next().unwrap_or(0),
            parts.next().unwrap_or(0),
            parts.next().unwrap_or(0),
            stable,
            pre,
        )
    }

    #[test]
    fn appstream_release_version_uses_tilde_for_prereleases_only() {
        assert_eq!(appstream_release_version("6.3.0-beta.1"), "6.3.0~beta.1");
        assert_eq!(appstream_release_version("6.3.0-alpha.2"), "6.3.0~alpha.2");
        assert_eq!(appstream_release_version("6.3.0-rc.3"), "6.3.0~rc.3");
        assert_eq!(appstream_release_version("6.2.2"), "6.2.2");
    }

    #[test]
    fn metainfo_newest_release_matches_package_version() {
        let xml = include_str!("../data/com.dineshdevkota001.katch.metainfo.xml.in");
        let newest = metainfo_release_versions(xml)
            .iter()
            .max_by_key(|v| version_key(v))
            .expect("at least one release")
            .clone();
        assert_eq!(newest, appstream_release_version(env!("CARGO_PKG_VERSION")));
    }

    #[test]
    fn metainfo_lists_newest_release_first() {
        let xml = include_str!("../data/com.dineshdevkota001.katch.metainfo.xml.in");
        let versions = metainfo_release_versions(xml);
        assert_eq!(
            versions.first().map(|s| s.replace('~', "-")).as_deref(),
            Some(env!("CARGO_PKG_VERSION"))
        );
    }

    #[test]
    fn version_key_orders_prerelease_identifiers_numerically() {
        assert!(version_key("4.4.4-beta.10") > version_key("4.4.4-beta.2"));
        assert!(version_key("4.4.4-beta.2") > version_key("4.4.4-beta.1"));
        assert!(version_key("0.2.1-alpha.13") > version_key("0.2.1-alpha.5"));
        assert!(version_key("4.4.4") > version_key("4.4.4-beta.99"));
        assert!(version_key("4.4.4-beta.1") > version_key("4.4.3"));
        assert!(version_key("4.4.4-beta.1") < version_key("4.4.4-beta.1.1"));
    }

    #[test]
    fn handoff_should_confirm_respects_auto_add() {
        let direct = "https://example.com/file.zip".parse::<url::Url>().unwrap();
        assert!(handoff_should_confirm(true, None, &direct, false));
        assert!(!handoff_should_confirm(true, None, &direct, true));
        assert!(!handoff_should_confirm(false, None, &direct, false));
        let video = "https://example.com/watch?v=1".parse::<url::Url>().unwrap();
        assert!(!handoff_should_confirm(true, None, &video, false));
    }

    #[test]
    fn handoff_approval_expires_at_the_deadline() {
        let now = std::time::Instant::now();
        assert!(!super::handoff_approval_expired(None));
        assert!(!super::handoff_approval_expired(Some(
            now + std::time::Duration::from_secs(1)
        )));
        assert!(super::handoff_approval_expired(Some(now)));
        assert!(super::handoff_approval_expired(Some(
            now - std::time::Duration::from_secs(1)
        )));
    }

    #[test]
    fn unpaired_extension_direct_handoff_always_confirms() {
        let direct = "https://example.com/file.zip".parse::<url::Url>().unwrap();
        assert!(handoff_should_confirm(true, Some(false), &direct, true));
        assert!(handoff_should_confirm(true, Some(false), &direct, false));
        assert!(!handoff_should_confirm(true, Some(true), &direct, true));
        let video = "https://example.com/watch?v=1".parse::<url::Url>().unwrap();
        assert!(!handoff_should_confirm(true, Some(false), &video, true));
    }

    #[test]
    fn handoff_private_host_always_confirms() {
        for raw in [
            "http://192.168.1.1/file.zip",
            "http://10.0.0.9:8080/file.zip",
            "http://localhost/file.zip",
            "http://printer.local/file.zip",
            "http://[::1]/file.zip",
        ] {
            let uri = raw.parse::<url::Url>().unwrap();
            assert!(
                handoff_should_confirm(true, None, &uri, true),
                "input: {raw}"
            );
        }
        let public = "https://example.com/file.zip".parse::<url::Url>().unwrap();
        assert!(!handoff_should_confirm(true, None, &public, true));
    }
}
