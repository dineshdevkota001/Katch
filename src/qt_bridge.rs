//! cxx-qt QObjects exposed to Kirigami QML as `com.dineshdevkota001.katch`.

use crate::download_store::DownloadStatus;
use crate::ui_logic;
use cxx_qt::CxxQtType;
use cxx_qt_lib::QString;
use gettextrs::gettext;
use std::pin::Pin;

#[cxx_qt::bridge]
mod ffi {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(i32, count)]
        #[qproperty(i32, filter)]
        #[qproperty(QString, search)]
        type QueueModel = super::QueueModelRust;

        #[qinvokable]
        fn filename(self: &QueueModel, row: i32) -> QString;
        #[qinvokable]
        fn detail(self: &QueueModel, row: i32) -> QString;
        #[qinvokable]
        fn status_label(self: &QueueModel, row: i32) -> QString;
        #[qinvokable]
        fn icon_name(self: &QueueModel, row: i32) -> QString;
        #[qinvokable]
        fn progress(self: &QueueModel, row: i32) -> f64;
        #[qinvokable]
        fn item_id(self: &QueueModel, row: i32) -> u64;
        #[qinvokable]
        fn can_pause(self: &QueueModel, row: i32) -> bool;
        #[qinvokable]
        fn can_resume(self: &QueueModel, row: i32) -> bool;
        #[qinvokable]
        fn can_cancel(self: &QueueModel, row: i32) -> bool;
        #[qinvokable]
        fn can_retry(self: &QueueModel, row: i32) -> bool;
        #[qinvokable]
        fn can_open(self: &QueueModel, row: i32) -> bool;
        #[qinvokable]
        fn can_trash(self: &QueueModel, row: i32) -> bool;
        #[qinvokable]
        fn pause(self: Pin<&mut QueueModel>, row: i32);
        #[qinvokable]
        fn resume(self: Pin<&mut QueueModel>, row: i32);
        #[qinvokable]
        fn cancel(self: Pin<&mut QueueModel>, row: i32);
        #[qinvokable]
        fn retry(self: Pin<&mut QueueModel>, row: i32);
        #[qinvokable]
        fn open_folder(self: Pin<&mut QueueModel>, row: i32);
        #[qinvokable]
        fn trash(self: Pin<&mut QueueModel>, row: i32);
        #[qinvokable]
        fn refresh(self: Pin<&mut QueueModel>);

        #[qsignal]
        fn model_reset(self: Pin<&mut QueueModel>);
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(QString, url)]
        #[qproperty(QString, dest_dir)]
        #[qproperty(QString, status)]
        #[qproperty(QString, title)]
        #[qproperty(bool, busy)]
        type AddController = super::AddControllerRust;

        #[qinvokable]
        fn lookup(self: Pin<&mut AddController>);
        #[qinvokable]
        fn enqueue_file(self: Pin<&mut AddController>);
        #[qinvokable]
        fn enqueue_video(self: Pin<&mut AddController>, audio_only: bool);
        #[qinvokable]
        fn enqueue_gallery(self: Pin<&mut AddController>);
        #[qinvokable]
        fn format_count(self: &AddController) -> i32;
        #[qinvokable]
        fn format_label(self: &AddController, index: i32) -> QString;
        #[qinvokable]
        fn select_format(self: Pin<&mut AddController>, index: i32);
        #[qinvokable]
        fn gallery_count(self: &AddController) -> i32;
        #[qinvokable]
        fn clear(self: Pin<&mut AddController>);

        #[qsignal]
        fn lookup_finished(self: Pin<&mut AddController>, kind: QString);
        #[qsignal]
        fn enqueue_finished(self: Pin<&mut AddController>, ok: bool, message: QString);
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[qml_element]
        type SettingsStore = super::SettingsStoreRust;

        #[qinvokable]
        fn string_value(self: &SettingsStore, key: &QString) -> QString;
        #[qinvokable]
        fn set_string_value(self: Pin<&mut SettingsStore>, key: &QString, value: &QString);
        #[qinvokable]
        fn bool_value(self: &SettingsStore, key: &QString) -> bool;
        #[qinvokable]
        fn set_bool_value(self: Pin<&mut SettingsStore>, key: &QString, value: bool);
        #[qinvokable]
        fn int_value(self: &SettingsStore, key: &QString) -> i32;
        #[qinvokable]
        fn set_int_value(self: Pin<&mut SettingsStore>, key: &QString, value: i32);
        #[qinvokable]
        fn combo_labels(self: &SettingsStore, key: &QString) -> QString;
        #[qinvokable]
        fn combo_index(self: &SettingsStore, key: &QString) -> i32;
        #[qinvokable]
        fn set_combo_index(self: Pin<&mut SettingsStore>, key: &QString, index: i32);
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(QString, toast)]
        #[qproperty(QString, confirm_url)]
        #[qproperty(QString, pending_add_url)]
        #[qproperty(QString, version)]
        type AppController = super::AppControllerRust;

        #[qinvokable]
        fn i18n(self: &AppController, text: &QString) -> QString;
        #[qinvokable]
        fn poll_tasks(self: Pin<&mut AppController>);
        #[qinvokable]
        fn confirm_handoff(self: Pin<&mut AppController>);
        #[qinvokable]
        fn decline_handoff(self: Pin<&mut AppController>);
        #[qinvokable]
        fn clear_toast(self: Pin<&mut AppController>);
        #[qinvokable]
        fn quit(self: Pin<&mut AppController>);
        #[qinvokable]
        fn clear_finished(self: Pin<&mut AppController>);
        #[qinvokable]
        fn retry_failed(self: Pin<&mut AppController>);
        #[qinvokable]
        fn cancel_all(self: Pin<&mut AppController>);
        #[qinvokable]
        fn install_tools(self: Pin<&mut AppController>);
        #[qinvokable]
        fn about_text(self: &AppController) -> QString;
    }
}

use ffi::*;

#[derive(Default)]
pub struct QueueModelRust {
    count: i32,
    filter: i32,
    search: QString,
}

#[derive(Default)]
pub struct AddControllerRust {
    url: QString,
    dest_dir: QString,
    status: QString,
    title: QString,
    busy: bool,
    kind: String,
    format_labels: Vec<String>,
    selected_format: i32,
    audio_only: bool,
    video_format_id: Option<String>,
    gallery_items: usize,
}

#[derive(Default)]
pub struct SettingsStoreRust {}

pub struct AppControllerRust {
    toast: QString,
    confirm_url: QString,
    pending_add_url: QString,
    version: QString,
}

impl Default for AppControllerRust {
    fn default() -> Self {
        let _ = crate::application::start();
        Self {
            toast: QString::default(),
            confirm_url: QString::default(),
            pending_add_url: QString::default(),
            version: QString::from(env!("CARGO_PKG_VERSION")),
        }
    }
}

fn q(text: impl AsRef<str>) -> QString {
    QString::from(text.as_ref())
}

fn visible_ids(filter: i32, search: &QString) -> Vec<u64> {
    crate::application::with_state(|state| {
        let needle = search.to_string().trim().to_lowercase();
        let store = state.manager.store();
        (0..store.n_items())
            .filter_map(|i| store.item(i))
            .filter(|item| !item.is_collection_child())
            .filter(|item| match filter {
                1 => matches!(
                    item.status(),
                    DownloadStatus::Queued
                        | DownloadStatus::Scheduled
                        | DownloadStatus::Downloading
                        | DownloadStatus::Paused
                        | DownloadStatus::Failed
                        | DownloadStatus::Cancelled
                ),
                2 => item.status() == DownloadStatus::Done,
                _ => true,
            })
            .filter(|item| {
                needle.is_empty()
                    || item.filename().to_lowercase().contains(&needle)
                    || item.url().to_lowercase().contains(&needle)
            })
            .map(|item| item.id())
            .collect()
    })
    .unwrap_or_default()
}

impl QueueModel {
    fn item_at(&self, row: i32) -> Option<crate::download_row::DownloadItem> {
        let ids = visible_ids(*self.filter(), self.search());
        let id = *ids.get(row as usize)?;
        crate::application::with_state(|s| s.manager.find(id)).flatten()
    }

    fn filename(self: &Self, row: i32) -> QString {
        self.item_at(row)
            .map(|item| q(item.filename()))
            .unwrap_or_default()
    }
    fn detail(self: &Self, row: i32) -> QString {
        self.item_at(row)
            .map(|item| q(item.detail()))
            .unwrap_or_default()
    }
    fn status_label(self: &Self, row: i32) -> QString {
        self.item_at(row)
            .map(|item| q(item.status().label()))
            .unwrap_or_default()
    }
    fn icon_name(self: &Self, row: i32) -> QString {
        let Some(item) = self.item_at(row) else {
            return QString::default();
        };
        let live =
            crate::application::with_state(|s| s.manager.is_live_video(item.id())).unwrap_or(false);
        let page = crate::application::with_state(|s| s.manager.video_source(item.id()).is_some())
            .unwrap_or(false);
        q(ui_logic::row_media(live, false, page, item.is_gallery(), &item.filename()).icon_name())
    }
    fn progress(self: &Self, row: i32) -> f64 {
        self.item_at(row).map(|item| item.progress()).unwrap_or(0.0)
    }
    fn item_id(self: &Self, row: i32) -> u64 {
        self.item_at(row).map(|item| item.id()).unwrap_or(0)
    }
    fn can_pause(self: &Self, row: i32) -> bool {
        self.item_at(row)
            .is_some_and(|item| item.status() == DownloadStatus::Downloading)
    }
    fn can_resume(self: &Self, row: i32) -> bool {
        self.item_at(row).is_some_and(|item| {
            matches!(
                item.status(),
                DownloadStatus::Paused | DownloadStatus::Queued
            )
        })
    }
    fn can_cancel(self: &Self, row: i32) -> bool {
        self.item_at(row).is_some_and(|item| {
            matches!(
                item.status(),
                DownloadStatus::Queued
                    | DownloadStatus::Downloading
                    | DownloadStatus::Paused
                    | DownloadStatus::Scheduled
            )
        })
    }
    fn can_retry(self: &Self, row: i32) -> bool {
        self.item_at(row).is_some_and(|item| {
            matches!(
                item.status(),
                DownloadStatus::Failed | DownloadStatus::Cancelled
            )
        })
    }
    fn can_open(self: &Self, row: i32) -> bool {
        self.item_at(row)
            .is_some_and(|item| item.status() == DownloadStatus::Done)
    }
    fn can_trash(self: &Self, row: i32) -> bool {
        self.can_open(row)
    }
    fn pause(self: Pin<&mut Self>, row: i32) {
        if let Some(item) = self.item_at(row) {
            crate::application::with_state(|s| s.manager.pause(item.id()));
        }
        let _ = self;
    }
    fn resume(self: Pin<&mut Self>, row: i32) {
        if let Some(item) = self.item_at(row) {
            crate::application::with_state(|s| s.manager.resume(item.id()));
        }
        let _ = self;
    }
    fn cancel(self: Pin<&mut Self>, row: i32) {
        if let Some(item) = self.item_at(row) {
            crate::application::with_state(|s| s.manager.cancel(item.id()));
        }
        let _ = self;
    }
    fn retry(self: Pin<&mut Self>, row: i32) {
        if let Some(item) = self.item_at(row) {
            crate::application::with_state(|s| s.manager.retry(item.id()));
        }
        let _ = self;
    }
    fn open_folder(self: Pin<&mut Self>, row: i32) {
        if let Some(item) = self.item_at(row) {
            ui_logic::launch_path(&item.display_path(), true);
        }
        let _ = self;
    }
    fn trash(self: Pin<&mut Self>, row: i32) {
        if let Some(item) = self.item_at(row) {
            let id = item.id();
            crate::ui_exec::spawn_local(async move {
                let Some(state) = crate::application::with_state_rc(|state| state) else {
                    return;
                };
                let Ok(guard) = state.manager.begin_trash(id) else {
                    return;
                };
                let _ = state.manager.delete_download_with_guard(id, guard).await;
            });
        }
        let _ = self;
    }
    fn refresh(mut self: Pin<&mut Self>) {
        let count = visible_ids(*self.filter(), self.search()).len() as i32;
        self.as_mut().set_count(count);
        self.as_mut().model_reset();
    }
}

impl AddController {
    fn lookup(mut self: Pin<&mut Self>) {
        let raw = self.url().to_string();
        self.as_mut().set_busy(true);
        self.as_mut().set_status(q(gettext("Looking up…")));
        let dest = if self.dest_dir().is_empty() {
            crate::application::with_state(|s| s.manager.effective_download_dir())
                .unwrap_or_default()
        } else {
            self.dest_dir().to_string()
        };
        if self.dest_dir().is_empty() {
            self.as_mut().set_dest_dir(q(&dest));
        }
        match crate::ui_exec::block_on(lookup_url(raw)) {
            Ok(found) => {
                self.as_mut().set_busy(false);
                self.as_mut().set_title(q(&found.title));
                self.as_mut().set_status(q(&found.status));
                self.as_mut().rust_mut().format_labels = found.formats;
                self.as_mut().rust_mut().gallery_items = found.gallery_count;
                self.as_mut().rust_mut().kind = found.kind.clone();
                self.as_mut().lookup_finished(q(&found.kind));
            }
            Err(error) => {
                self.as_mut().set_busy(false);
                self.as_mut().set_status(q(&error));
                self.as_mut().lookup_finished(q("error"));
            }
        }
    }

    fn enqueue_file(mut self: Pin<&mut Self>) {
        let url = self.url().to_string();
        let dest = self.dest_dir().to_string();
        let dest = (!dest.is_empty()).then_some(dest);
        let result = crate::application::with_state_rc(|s| {
            crate::ui_exec::block_on(async move {
                s.manager
                    .enqueue_async_batched(&url, dest.as_deref(), None, None)
                    .await
            })
        });
        match result {
            Some(Ok(_)) => {
                self.as_mut()
                    .enqueue_finished(true, q(gettext("Added to queue")));
                self.as_mut().clear();
            }
            Some(Err(error)) => self.as_mut().enqueue_finished(false, q(error)),
            None => self
                .as_mut()
                .enqueue_finished(false, q(gettext("Not ready"))),
        }
    }

    fn enqueue_video(mut self: Pin<&mut Self>, audio_only: bool) {
        let url = self.url().to_string();
        let dest = self.dest_dir().to_string();
        let dest = (!dest.is_empty()).then_some(dest);
        let quality = crate::application::with_state(|s| s.settings.video_quality())
            .unwrap_or_else(|| "1080p".to_string());
        let title = self.title().to_string();
        let filename = crate::application::with_state(|s| {
            ui_logic::default_name_for(&s.settings, &title, audio_only)
        });
        let choices = crate::media_types::VideoChoices {
            quality,
            audio_only,
            video_format_id: self.rust().video_format_id.clone(),
            is_live: false,
            playlist_item_id: None,
        };
        let result = crate::application::with_state_rc(|s| {
            crate::ui_exec::block_on(async move {
                s.manager
                    .enqueue_video_async_batched(
                        &url,
                        dest.as_deref(),
                        filename.as_deref(),
                        choices,
                        None,
                    )
                    .await
            })
        });
        match result {
            Some(Ok(_)) => {
                self.as_mut()
                    .enqueue_finished(true, q(gettext("Added to queue")));
                self.as_mut().clear();
            }
            Some(Err(error)) => self.as_mut().enqueue_finished(false, q(error)),
            None => self
                .as_mut()
                .enqueue_finished(false, q(gettext("Not ready"))),
        }
    }

    fn enqueue_gallery(mut self: Pin<&mut Self>) {
        let url = self.url().to_string();
        let dest = self.dest_dir().to_string();
        let title = if self.title().is_empty() {
            url.clone()
        } else {
            self.title().to_string()
        };
        let cookies = crate::application::with_state(|s| s.settings.cookies_browser())
            .unwrap_or_else(|| "none".to_string());
        let dest_dir = if dest.is_empty() {
            crate::application::with_state(|s| s.manager.effective_download_dir())
                .unwrap_or_default()
        } else {
            dest
        };
        let job = crate::gallery_argv::GalleryJob {
            item_id: 0,
            page_url: url,
            referer: None,
            title,
            file_count: (self.rust().gallery_items > 0).then_some(self.rust().gallery_items as u32),
            dest_dir: std::path::PathBuf::from(dest_dir),
            filter: crate::gallery_argv::GalleryFilter::All,
            cookies_browser: cookies,
            speed_limit: None,
            range: None,
            file_rows: Vec::new(),
        };
        let result = crate::application::with_state_rc(|s| {
            crate::ui_exec::block_on(
                async move { s.manager.enqueue_gallery_async_batched(&job).await },
            )
        });
        match result {
            Some(Ok(_)) => {
                self.as_mut()
                    .enqueue_finished(true, q(gettext("Added to queue")));
                self.as_mut().clear();
            }
            Some(Err(error)) => self.as_mut().enqueue_finished(false, q(error)),
            None => self
                .as_mut()
                .enqueue_finished(false, q(gettext("Not ready"))),
        }
    }

    fn format_count(self: &Self) -> i32 {
        self.rust().format_labels.len() as i32
    }
    fn format_label(self: &Self, index: i32) -> QString {
        self.rust()
            .format_labels
            .get(index as usize)
            .map(q)
            .unwrap_or_default()
    }
    fn select_format(mut self: Pin<&mut Self>, index: i32) {
        self.as_mut().rust_mut().selected_format = index;
    }
    fn gallery_count(self: &Self) -> i32 {
        self.rust().gallery_items as i32
    }
    fn clear(mut self: Pin<&mut Self>) {
        self.as_mut().set_url(QString::default());
        self.as_mut().set_title(QString::default());
        self.as_mut().set_status(QString::default());
        self.as_mut().set_busy(false);
        self.as_mut().rust_mut().format_labels.clear();
        self.as_mut().rust_mut().gallery_items = 0;
        self.as_mut().rust_mut().kind.clear();
    }
}

struct LookupResult {
    kind: String,
    title: String,
    status: String,
    formats: Vec<String>,
    gallery_count: usize,
}

async fn lookup_url(raw: String) -> Result<LookupResult, String> {
    let url = crate::download_intake::normalize_url(&raw)?;
    if crate::video::is_direct_file_url(&url) && !crate::video::is_stream_manifest_url(&url) {
        return Ok(LookupResult {
            kind: "file".to_string(),
            title: crate::file_names::filename_from_url(&url),
            status: gettext("File"),
            formats: Vec::new(),
            gallery_count: 0,
        });
    }
    let settings = crate::application::with_state(|s| s.settings.clone())
        .ok_or_else(|| gettext("Not ready"))?;
    let youtube = crate::video_tools::resolve_ytdlp().map_err(|e| e.to_string())?;
    let gallery_bin = crate::gallery_tools::resolve_gallerydl().ok();
    let proxy = crate::download_net::DownloadOptions::from_settings(&settings)
        .proxy_config()
        .ok()
        .flatten();
    let Some(tool) = gallery_bin else {
        let (probe, _) = crate::video::fetch_video_infos(
            youtube,
            url.clone(),
            settings.cookies_browser(),
            settings.video_codec_newest(),
            proxy,
            None,
            None,
        )
        .await
        .map_err(|e| e.to_string())?;
        return Ok(video_lookup(probe));
    };
    let outcome = crate::inline_gallery::dual_probe(crate::inline_gallery::DualProbeCtx {
        url: &url,
        referer: None,
        browser: settings.cookies_browser(),
        newest_first: settings.video_codec_newest(),
        proxy,
        youtube_bin: youtube,
        tool,
    })
    .await;
    let crate::inline_gallery::DualProbeOutcome::Complete { gallery, ytdlp } = outcome;
    let ytdlp_video = crate::inline_gallery::ytdlp_found_video(&ytdlp);
    if let Some(items) = gallery.ok().flatten()
        && !items.is_empty()
        && !ytdlp_video
    {
        return Ok(LookupResult {
            kind: "gallery".to_string(),
            title: url.clone(),
            status: gettext("Gallery"),
            formats: Vec::new(),
            gallery_count: items.len(),
        });
    }
    match ytdlp {
        Ok((probe, _)) => Ok(video_lookup(probe)),
        Err(error) => Err(error.to_string()),
    }
}

fn video_lookup(probe: crate::video::ProbeResult) -> LookupResult {
    match probe {
        crate::video::ProbeResult::Single(info) => LookupResult {
            kind: "video".to_string(),
            title: info.title.to_string(),
            status: gettext("Video"),
            formats: info
                .formats
                .iter()
                .map(|fmt| fmt.label.to_string())
                .take(24)
                .collect(),
            gallery_count: 0,
        },
        crate::video::ProbeResult::Playlist(info) => LookupResult {
            kind: "playlist".to_string(),
            title: info.title.to_string(),
            status: ui_logic::playlist_count_label(info.kind, info.items.len()),
            formats: Vec::new(),
            gallery_count: info.items.len(),
        },
    }
}

impl SettingsStore {
    fn string_value(self: &Self, key: &QString) -> QString {
        let key = key.to_string();
        crate::application::with_state(|s| match key.as_str() {
            "download-dir" => q(s.settings.download_dir()),
            "speed-limit" => q(s.settings.speed_limit()),
            "proxy-mode" => q(s.settings.proxy_mode()),
            "proxy-type" => q(s.settings.proxy_type()),
            "proxy-host" => q(s.settings.proxy_host()),
            "video-quality" => q(s.settings.video_quality()),
            "video-codec-priority" => q(s.settings.video_codec_priority()),
            "subtitle-language" => q(s.settings.subtitle_language()),
            "cookies-browser" => q(s.settings.cookies_browser()),
            "yt-dlp-extractor-args" => q(s.settings.ytdlp_extractor_args()),
            "impersonate-browser" => q(s.settings.impersonate_browser()),
            "remux-video" => q(s.settings.remux_video()),
            _ => QString::default(),
        })
        .unwrap_or_default()
    }
    fn set_string_value(self: Pin<&mut Self>, key: &QString, value: &QString) {
        let key = key.to_string();
        let value = value.to_string();
        crate::application::with_state(|s| match key.as_str() {
            "download-dir" => s.settings.set_download_dir(value),
            "speed-limit" => s.settings.set_speed_limit(value),
            "proxy-mode" => s.settings.set_proxy_mode(value),
            "proxy-type" => s.settings.set_proxy_type(value),
            "proxy-host" => s.settings.set_proxy_host(value),
            "video-quality" => s.settings.set_video_quality(value),
            "video-codec-priority" => s.settings.set_video_codec_priority(value),
            "subtitle-language" => s.settings.set_subtitle_language(value),
            "cookies-browser" => s.settings.set_cookies_browser(value),
            "yt-dlp-extractor-args" => s.settings.set_ytdlp_extractor_args(value),
            "impersonate-browser" => s.settings.set_impersonate_browser(value),
            "remux-video" => s.settings.set_remux_video(value),
            _ => {}
        });
        let _ = self;
    }
    fn bool_value(self: &Self, key: &QString) -> bool {
        let key = key.to_string();
        crate::application::with_state(|s| match key.as_str() {
            "restrict-filenames" => s.settings.restrict_filenames(),
            "enable-scheduled-downloads" => s.settings.scheduled_downloads_enabled(),
            "auto-add-downloads" => s.settings.auto_add_downloads(),
            "keep-server-date" => s.settings.keep_server_date(),
            "show-notifications" => s.settings.show_notifications(),
            "notify-background" => s.settings.notify_background(),
            "inhibit-suspend" => s.settings.inhibit_suspend(),
            "embed-subs" => s.settings.embed_subs(),
            "sponsorblock-remove" => s.settings.sponsorblock_remove(),
            "sponsorblock-mark" => s.settings.sponsorblock_mark(),
            "embed-chapters" => s.settings.embed_chapters(),
            "live-from-start" => s.settings.live_from_start(),
            _ => false,
        })
        .unwrap_or(false)
    }
    fn set_bool_value(self: Pin<&mut Self>, key: &QString, value: bool) {
        let key = key.to_string();
        crate::application::with_state(|s| match key.as_str() {
            "restrict-filenames" => s.settings.set_restrict_filenames(value),
            "enable-scheduled-downloads" => {
                s.settings.set_scheduled_downloads_enabled(value);
                s.manager.sync_scheduler();
            }
            "auto-add-downloads" => s.settings.set_auto_add_downloads(value),
            "keep-server-date" => s.settings.set_keep_server_date(value),
            "show-notifications" => s.settings.set_show_notifications(value),
            "notify-background" => s.settings.set_notify_background(value),
            "inhibit-suspend" => s.settings.set_inhibit_suspend(value),
            "embed-subs" => s.settings.set_embed_subs(value),
            "sponsorblock-remove" => s.settings.set_sponsorblock_remove(value),
            "sponsorblock-mark" => s.settings.set_sponsorblock_mark(value),
            "embed-chapters" => s.settings.set_embed_chapters(value),
            "live-from-start" => s.settings.set_live_from_start(value),
            _ => {}
        });
        let _ = self;
    }
    fn int_value(self: &Self, key: &QString) -> i32 {
        let key = key.to_string();
        crate::application::with_state(|s| match key.as_str() {
            "max-concurrent" => s.settings.max_concurrent(),
            "connections" => s.settings.connections(),
            "proxy-port" => s.settings.proxy_port(),
            _ => 0,
        })
        .unwrap_or(0)
    }
    fn set_int_value(self: Pin<&mut Self>, key: &QString, value: i32) {
        let key = key.to_string();
        crate::application::with_state(|s| match key.as_str() {
            "max-concurrent" => s.settings.set_max_concurrent(value),
            "connections" => s.settings.set_connections(value),
            "proxy-port" => s.settings.set_proxy_port(value),
            _ => {}
        });
        let _ = self;
    }
    fn combo_labels(self: &Self, key: &QString) -> QString {
        let key = key.to_string();
        let labels = match key.as_str() {
            "proxy-mode" => crate::download_net::proxy_mode_labels(),
            "proxy-type" => crate::download_net::proxy_type_labels(),
            "video-quality" => crate::video_quality::quality_labels(),
            "video-codec-priority" => crate::video_prefs::codec_priority_labels(),
            "subtitle-language" => crate::video_prefs::subtitle_language_labels(),
            "cookies-browser" => crate::video_prefs::cookies_browser_labels(),
            "impersonate-browser" => crate::video_prefs::impersonate_labels(),
            "remux-video" => crate::video_prefs::remux_video_labels(),
            _ => Vec::new(),
        };
        q(labels.join("\n"))
    }
    fn combo_index(self: &Self, key: &QString) -> i32 {
        let key = key.to_string();
        crate::application::with_state(|s| match key.as_str() {
            "proxy-mode" => crate::download_net::proxy_mode_index(&s.settings.proxy_mode()) as i32,
            "proxy-type" => crate::download_net::proxy_type_index(&s.settings.proxy_type()) as i32,
            "video-quality" => {
                crate::media_types::quality_index(&s.settings.video_quality()) as i32
            }
            "video-codec-priority" => {
                crate::video_prefs::codec_priority_index(&s.settings.video_codec_priority()) as i32
            }
            "subtitle-language" => {
                crate::video_prefs::subtitle_language_index(&s.settings.subtitle_language()) as i32
            }
            "cookies-browser" => {
                crate::video_prefs::cookies_browser_index(&s.settings.cookies_browser()) as i32
            }
            "impersonate-browser" => {
                crate::video_prefs::impersonate_index(&s.settings.impersonate_browser()) as i32
            }
            "remux-video" => {
                crate::video_prefs::remux_video_index(&s.settings.remux_video()) as i32
            }
            _ => 0,
        })
        .unwrap_or(0)
    }
    fn set_combo_index(self: Pin<&mut Self>, key: &QString, index: i32) {
        let key = key.to_string();
        let index = index.max(0) as usize;
        crate::application::with_state(|s| match key.as_str() {
            "proxy-mode" => s
                .settings
                .set_proxy_mode(crate::download_net::proxy_mode_value(index).to_string()),
            "proxy-type" => s
                .settings
                .set_proxy_type(crate::download_net::proxy_type_value(index).to_string()),
            "video-quality" => s
                .settings
                .set_video_quality(crate::media_types::quality_value(index).to_string()),
            "video-codec-priority" => s.settings.set_video_codec_priority(
                crate::video_prefs::codec_priority_value(index).to_string(),
            ),
            "subtitle-language" => s.settings.set_subtitle_language(
                crate::video_prefs::subtitle_language_value(index).to_string(),
            ),
            "cookies-browser" => s
                .settings
                .set_cookies_browser(crate::video_prefs::cookies_browser_value(index).to_string()),
            "impersonate-browser" => s
                .settings
                .set_impersonate_browser(crate::video_prefs::impersonate_value(index).to_string()),
            "remux-video" => s
                .settings
                .set_remux_video(crate::video_prefs::remux_video_value(index).to_string()),
            _ => {}
        });
        let _ = self;
    }
}

impl AppController {
    fn i18n(self: &Self, text: &QString) -> QString {
        q(gettext(text.to_string()))
    }
    fn poll_tasks(mut self: Pin<&mut Self>) {
        crate::ui_exec::poll_tasks();
        crate::application::with_state(|s| s.manager.poll_scheduler());
        let toast = crate::application::with_state(|s| s.toast.replace(None)).flatten();
        if let Some(toast) = toast {
            self.as_mut().set_toast(q(toast));
        }
        let confirm = crate::application::with_state(|s| {
            s.pending_confirm
                .borrow()
                .as_ref()
                .map(|pending| pending.url.clone())
        })
        .flatten();
        self.as_mut()
            .set_confirm_url(confirm.map(q).unwrap_or_default());
        let add = crate::application::with_state(|s| s.pending_add_url.replace(None))
            .flatten()
            .map(|pending| pending.url);
        if let Some(url) = add {
            self.as_mut().set_pending_add_url(q(url));
        }
    }
    fn confirm_handoff(self: Pin<&mut Self>) {
        crate::application::confirm_pending_handoff();
        let _ = self;
    }
    fn decline_handoff(self: Pin<&mut Self>) {
        crate::application::decline_pending_handoff();
        let _ = self;
    }
    fn clear_toast(mut self: Pin<&mut Self>) {
        self.as_mut().set_toast(QString::default());
    }
    fn quit(self: Pin<&mut Self>) {
        crate::application::request_quit();
        let _ = self;
    }
    fn clear_finished(self: Pin<&mut Self>) {
        crate::application::with_state(|s| {
            s.manager.clear_finished();
        });
        let _ = self;
    }
    fn retry_failed(self: Pin<&mut Self>) {
        crate::application::with_state(|s| {
            s.manager.retry_failed();
        });
        let _ = self;
    }
    fn cancel_all(self: Pin<&mut Self>) {
        crate::application::with_state(|s| {
            s.manager.cancel_all();
        });
        let _ = self;
    }
    fn install_tools(self: Pin<&mut Self>) {
        crate::install_progress::run(
            crate::install_progress::ToolOperation::Install,
            |_| {},
            |error, _| {
                crate::application::with_state(|s| {
                    s.toast.replace(Some(error));
                });
            },
            |completed| {
                let summary = crate::install_progress::summarize_changes(&completed, &[]);
                crate::application::with_state(|s| {
                    s.toast.replace(Some(summary));
                });
            },
            None,
        );
        let _ = self;
    }
    fn about_text(self: &Self) -> QString {
        q(format!(
            "{}\n{}",
            gettext("A KDE download manager"),
            env!("CARGO_PKG_VERSION")
        ))
    }
}
