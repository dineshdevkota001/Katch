//! Typed settings access: JSON under `$XDG_CONFIG_HOME/katch/settings.json`.

use serde::{Deserialize, Serialize};
use std::cell::RefCell;
use std::rc::Rc;

pub mod key {
    pub const DOWNLOAD_DIR: &str = "download-dir";
    pub const RESTRICT_FILENAMES: &str = "restrict-filenames";
    pub const ENABLE_SCHEDULED_DOWNLOADS: &str = "enable-scheduled-downloads";
    pub const AUTO_ADD_DOWNLOADS: &str = "auto-add-downloads";
    pub const MAX_CONCURRENT: &str = "max-concurrent";
    pub const CONNECTIONS: &str = "connections";
    pub const SPEED_LIMIT: &str = "speed-limit";
    pub const PROXY_MODE: &str = "proxy-mode";
    pub const PROXY_TYPE: &str = "proxy-type";
    pub const PROXY_HOST: &str = "proxy-host";
    pub const PROXY_PORT: &str = "proxy-port";
    pub const KEEP_SERVER_DATE: &str = "keep-server-date";
    pub const SHOW_NOTIFICATIONS: &str = "show-notifications";
    pub const NOTIFY_BACKGROUND: &str = "notify-background";
    pub const INHIBIT_SUSPEND: &str = "inhibit-suspend";
    pub const VIDEO_QUALITY: &str = "video-quality";
    pub const VIDEO_CODEC_PRIORITY: &str = "video-codec-priority";
    pub const SUBTITLE_LANGUAGE: &str = "subtitle-language";
    pub const EMBED_SUBS: &str = "embed-subs";
    pub const COOKIES_BROWSER: &str = "cookies-browser";
    pub const YTDLP_EXTRACTOR_ARGS: &str = "yt-dlp-extractor-args";
    pub const IMPERSONATE_BROWSER: &str = "impersonate-browser";
    pub const LAST_AUTO_PASTE: &str = "last-auto-paste";
    pub const SPONSORBLOCK_REMOVE: &str = "sponsorblock-remove";
    pub const SPONSORBLOCK_MARK: &str = "sponsorblock-mark";
    pub const REMUX_VIDEO: &str = "remux-video";
    pub const EMBED_CHAPTERS: &str = "embed-chapters";
    pub const LIVE_FROM_START: &str = "live-from-start";
    pub const WINDOW_WIDTH: &str = "window-width";
    pub const WINDOW_HEIGHT: &str = "window-height";
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
struct SettingsData {
    download_dir: String,
    restrict_filenames: bool,
    enable_scheduled_downloads: bool,
    auto_add_downloads: bool,
    max_concurrent: i32,
    connections: i32,
    speed_limit: String,
    proxy_mode: String,
    proxy_type: String,
    proxy_host: String,
    proxy_port: i32,
    keep_server_date: bool,
    show_notifications: bool,
    notify_background: bool,
    inhibit_suspend: bool,
    video_quality: String,
    video_codec_priority: String,
    subtitle_language: String,
    embed_subs: bool,
    cookies_browser: String,
    yt_dlp_extractor_args: String,
    impersonate_browser: String,
    last_auto_paste: String,
    sponsorblock_remove: bool,
    sponsorblock_mark: bool,
    remux_video: String,
    embed_chapters: bool,
    live_from_start: bool,
    window_width: i32,
    window_height: i32,
}

impl Default for SettingsData {
    fn default() -> Self {
        Self {
            download_dir: String::new(),
            restrict_filenames: false,
            enable_scheduled_downloads: false,
            auto_add_downloads: false,
            max_concurrent: 3,
            connections: 4,
            speed_limit: String::new(),
            proxy_mode: "system".to_string(),
            proxy_type: "socks5".to_string(),
            proxy_host: "127.0.0.1".to_string(),
            proxy_port: 9050,
            keep_server_date: true,
            show_notifications: true,
            notify_background: true,
            inhibit_suspend: true,
            video_quality: "1080p".to_string(),
            video_codec_priority: "newest".to_string(),
            subtitle_language: "off".to_string(),
            embed_subs: false,
            cookies_browser: "none".to_string(),
            yt_dlp_extractor_args: String::new(),
            impersonate_browser: String::new(),
            last_auto_paste: String::new(),
            sponsorblock_remove: false,
            sponsorblock_mark: false,
            remux_video: "off".to_string(),
            embed_chapters: false,
            live_from_start: false,
            window_width: 900,
            window_height: 600,
        }
    }
}

type ChangeListener = Rc<dyn Fn(&str)>;

struct SettingsInner {
    data: SettingsData,
    listeners: Vec<(Option<String>, ChangeListener)>,
}

#[derive(Clone)]
pub struct AppSettings(Rc<RefCell<SettingsInner>>);

#[derive(Clone)]
pub struct WeakAppSettings(std::rc::Weak<RefCell<SettingsInner>>);

impl WeakAppSettings {
    pub fn upgrade(&self) -> Option<AppSettings> {
        self.0.upgrade().map(AppSettings)
    }
}

impl std::fmt::Debug for AppSettings {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AppSettings").finish_non_exhaustive()
    }
}

fn settings_path() -> std::path::PathBuf {
    if let Some(path) = std::env::var_os("KATCH_SETTINGS_FILE") {
        return std::path::PathBuf::from(path);
    }
    crate::xdg::config_dir().join("katch").join("settings.json")
}

impl AppSettings {
    pub fn new() -> Self {
        let path = settings_path();
        let data = std::fs::read_to_string(&path)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default();
        Self(Rc::new(RefCell::new(SettingsInner {
            data,
            listeners: Vec::new(),
        })))
    }

    pub fn downgrade(&self) -> WeakAppSettings {
        WeakAppSettings(Rc::downgrade(&self.0))
    }

    /// Observe a single key or every change. Replaces `gio::Settings::connect_changed`.
    pub fn connect_changed(&self, key: Option<&str>, f: impl Fn(&Self, &str) + 'static) {
        let settings = self.clone();
        let filter = key.map(str::to_string);
        let listener: ChangeListener = Rc::new(move |changed| f(&settings, changed));
        self.0.borrow_mut().listeners.push((filter, listener));
    }

    fn notify(&self, key: &str) {
        let listeners: Vec<ChangeListener> = self
            .0
            .borrow()
            .listeners
            .iter()
            .filter(|(filter, _)| filter.as_deref().is_none_or(|expected| expected == key))
            .map(|(_, listener)| Rc::clone(listener))
            .collect();
        for listener in listeners {
            listener(key);
        }
    }

    fn save(&self) {
        let path = settings_path();
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(text) = serde_json::to_string_pretty(&self.0.borrow().data) {
            let _ = std::fs::write(path, text);
        }
    }

    /// GSettings-style key lookup used by leftover GTK UI and tests.
    pub fn boolean(&self, key: &str) -> bool {
        match key {
            key::RESTRICT_FILENAMES => self.restrict_filenames(),
            key::ENABLE_SCHEDULED_DOWNLOADS => self.scheduled_downloads_enabled(),
            key::AUTO_ADD_DOWNLOADS => self.auto_add_downloads(),
            key::KEEP_SERVER_DATE => self.keep_server_date(),
            key::SHOW_NOTIFICATIONS => self.show_notifications(),
            key::NOTIFY_BACKGROUND => self.notify_background(),
            key::INHIBIT_SUSPEND => self.inhibit_suspend(),
            key::EMBED_SUBS => self.embed_subs(),
            key::SPONSORBLOCK_REMOVE => self.sponsorblock_remove(),
            key::SPONSORBLOCK_MARK => self.sponsorblock_mark(),
            key::EMBED_CHAPTERS => self.embed_chapters(),
            key::LIVE_FROM_START => self.live_from_start(),
            _ => false,
        }
    }

    /// GSettings-style key lookup used by leftover GTK UI and tests.
    pub fn string(&self, key: &str) -> String {
        match key {
            key::DOWNLOAD_DIR => self.download_dir(),
            key::SPEED_LIMIT => self.speed_limit(),
            key::PROXY_MODE => self.proxy_mode(),
            key::PROXY_TYPE => self.proxy_type(),
            key::PROXY_HOST => self.proxy_host(),
            key::VIDEO_QUALITY => self.video_quality(),
            key::VIDEO_CODEC_PRIORITY => self.video_codec_priority(),
            key::SUBTITLE_LANGUAGE => self.subtitle_language(),
            key::COOKIES_BROWSER => self.cookies_browser(),
            key::YTDLP_EXTRACTOR_ARGS => self.ytdlp_extractor_args(),
            key::IMPERSONATE_BROWSER => self.impersonate_browser(),
            key::LAST_AUTO_PASTE => self.last_auto_paste(),
            key::REMUX_VIDEO => self.remux_video(),
            _ => String::new(),
        }
    }

    /// GSettings-style key lookup used by leftover GTK UI and tests.
    pub fn int(&self, key: &str) -> i32 {
        match key {
            key::MAX_CONCURRENT => self.max_concurrent(),
            key::CONNECTIONS => self.connections(),
            key::PROXY_PORT => self.proxy_port(),
            key::WINDOW_WIDTH => self.window_width(),
            key::WINDOW_HEIGHT => self.window_height(),
            _ => 0,
        }
    }

    /// No-op stand-in for `gio::Settings::bind`. GTK UI files still call this
    /// until they are deleted; engines never depend on it.
    pub fn bind<T>(&self, _key: &str, _object: &T, _property: &str) -> SettingsBind {
        SettingsBind
    }

    pub fn set_boolean(&self, key: &str, value: bool) -> Result<(), ()> {
        match key {
            key::RESTRICT_FILENAMES => self.set_restrict_filenames(value),
            key::ENABLE_SCHEDULED_DOWNLOADS => self.set_scheduled_downloads_enabled(value),
            key::AUTO_ADD_DOWNLOADS => self.set_auto_add_downloads(value),
            key::KEEP_SERVER_DATE => self.set_keep_server_date(value),
            key::SHOW_NOTIFICATIONS => self.set_show_notifications(value),
            key::NOTIFY_BACKGROUND => self.set_notify_background(value),
            key::INHIBIT_SUSPEND => self.set_inhibit_suspend(value),
            key::EMBED_SUBS => self.set_embed_subs(value),
            key::SPONSORBLOCK_REMOVE => self.set_sponsorblock_remove(value),
            key::SPONSORBLOCK_MARK => self.set_sponsorblock_mark(value),
            key::EMBED_CHAPTERS => self.set_embed_chapters(value),
            key::LIVE_FROM_START => self.set_live_from_start(value),
            _ => return Err(()),
        }
        Ok(())
    }

    pub fn set_string(&self, key: &str, value: impl AsRef<str>) -> Result<(), ()> {
        let value = value.as_ref().to_string();
        match key {
            key::DOWNLOAD_DIR => self.set_download_dir(value),
            key::SPEED_LIMIT => self.set_speed_limit(value),
            key::PROXY_MODE => self.set_proxy_mode(value),
            key::PROXY_TYPE => self.set_proxy_type(value),
            key::PROXY_HOST => self.set_proxy_host(value),
            key::VIDEO_QUALITY => self.set_video_quality(value),
            key::VIDEO_CODEC_PRIORITY => self.set_video_codec_priority(value),
            key::SUBTITLE_LANGUAGE => self.set_subtitle_language(value),
            key::COOKIES_BROWSER => self.set_cookies_browser(value),
            key::YTDLP_EXTRACTOR_ARGS => self.set_ytdlp_extractor_args(value),
            key::IMPERSONATE_BROWSER => self.set_impersonate_browser(value),
            key::LAST_AUTO_PASTE => self.set_last_auto_paste(&value),
            key::REMUX_VIDEO => self.set_remux_video(value),
            _ => return Err(()),
        }
        Ok(())
    }

    pub fn set_int(&self, key: &str, value: i32) -> Result<(), ()> {
        match key {
            key::MAX_CONCURRENT => self.set_max_concurrent(value),
            key::CONNECTIONS => self.set_connections(value),
            key::PROXY_PORT => self.set_proxy_port(value),
            key::WINDOW_WIDTH => self.set_window_width(value),
            key::WINDOW_HEIGHT => self.set_window_height(value),
            _ => return Err(()),
        }
        Ok(())
    }

    pub fn download_dir(&self) -> String {
        self.0.borrow().data.download_dir.clone()
    }
    pub fn set_download_dir(&self, value: String) {
        self.0.borrow_mut().data.download_dir = value;
        self.save();
        self.notify(key::DOWNLOAD_DIR);
    }
    pub fn restrict_filenames(&self) -> bool {
        self.0.borrow().data.restrict_filenames
    }
    pub fn set_restrict_filenames(&self, value: bool) {
        self.0.borrow_mut().data.restrict_filenames = value;
        self.save();
        self.notify(key::RESTRICT_FILENAMES);
    }
    pub fn scheduled_downloads_enabled(&self) -> bool {
        self.0.borrow().data.enable_scheduled_downloads
    }
    pub fn set_scheduled_downloads_enabled(&self, value: bool) {
        self.0.borrow_mut().data.enable_scheduled_downloads = value;
        self.save();
        self.notify(key::ENABLE_SCHEDULED_DOWNLOADS);
    }
    pub fn auto_add_downloads(&self) -> bool {
        self.0.borrow().data.auto_add_downloads
    }
    pub fn set_auto_add_downloads(&self, value: bool) {
        self.0.borrow_mut().data.auto_add_downloads = value;
        self.save();
        self.notify(key::AUTO_ADD_DOWNLOADS);
    }
    pub fn max_concurrent(&self) -> i32 {
        self.0.borrow().data.max_concurrent.max(1).min(10)
    }
    pub fn set_max_concurrent(&self, value: i32) {
        self.0.borrow_mut().data.max_concurrent = value.clamp(1, 10);
        self.save();
        self.notify(key::MAX_CONCURRENT);
    }
    pub fn connections(&self) -> i32 {
        self.0.borrow().data.connections.max(1).min(16)
    }
    pub fn set_connections(&self, value: i32) {
        self.0.borrow_mut().data.connections = value.clamp(1, 16);
        self.save();
        self.notify(key::CONNECTIONS);
    }
    pub fn speed_limit(&self) -> String {
        self.0.borrow().data.speed_limit.clone()
    }
    pub fn set_speed_limit(&self, value: String) {
        self.0.borrow_mut().data.speed_limit = value;
        self.save();
        self.notify(key::SPEED_LIMIT);
    }
    pub fn proxy_mode(&self) -> String {
        self.0.borrow().data.proxy_mode.clone()
    }
    pub fn set_proxy_mode(&self, value: String) {
        self.0.borrow_mut().data.proxy_mode = value;
        self.save();
        self.notify(key::PROXY_MODE);
    }
    pub fn proxy_type(&self) -> String {
        self.0.borrow().data.proxy_type.clone()
    }
    pub fn set_proxy_type(&self, value: String) {
        self.0.borrow_mut().data.proxy_type = value;
        self.save();
        self.notify(key::PROXY_TYPE);
    }
    pub fn proxy_host(&self) -> String {
        self.0.borrow().data.proxy_host.clone()
    }
    pub fn set_proxy_host(&self, value: String) {
        self.0.borrow_mut().data.proxy_host = value;
        self.save();
        self.notify(key::PROXY_HOST);
    }
    pub fn proxy_port(&self) -> i32 {
        self.0.borrow().data.proxy_port
    }
    pub fn set_proxy_port(&self, value: i32) {
        self.0.borrow_mut().data.proxy_port = value;
        self.save();
        self.notify(key::PROXY_PORT);
    }
    pub fn keep_server_date(&self) -> bool {
        self.0.borrow().data.keep_server_date
    }
    pub fn set_keep_server_date(&self, value: bool) {
        self.0.borrow_mut().data.keep_server_date = value;
        self.save();
        self.notify(key::KEEP_SERVER_DATE);
    }
    pub fn show_notifications(&self) -> bool {
        self.0.borrow().data.show_notifications
    }
    pub fn set_show_notifications(&self, value: bool) {
        self.0.borrow_mut().data.show_notifications = value;
        self.save();
        self.notify(key::SHOW_NOTIFICATIONS);
    }
    pub fn notify_background(&self) -> bool {
        self.0.borrow().data.notify_background
    }
    pub fn set_notify_background(&self, value: bool) {
        self.0.borrow_mut().data.notify_background = value;
        self.save();
        self.notify(key::NOTIFY_BACKGROUND);
    }
    pub fn inhibit_suspend(&self) -> bool {
        self.0.borrow().data.inhibit_suspend
    }
    pub fn set_inhibit_suspend(&self, value: bool) {
        self.0.borrow_mut().data.inhibit_suspend = value;
        self.save();
        self.notify(key::INHIBIT_SUSPEND);
    }
    pub fn video_quality(&self) -> String {
        self.0.borrow().data.video_quality.clone()
    }
    pub fn set_video_quality(&self, value: String) {
        self.0.borrow_mut().data.video_quality = value;
        self.save();
        self.notify(key::VIDEO_QUALITY);
    }
    pub fn video_codec_priority(&self) -> String {
        self.0.borrow().data.video_codec_priority.clone()
    }
    pub fn video_codec_newest(&self) -> bool {
        self.video_codec_priority() == crate::video::CODEC_PRIORITY_NEWEST
    }
    pub fn set_video_codec_priority(&self, value: String) {
        self.0.borrow_mut().data.video_codec_priority = value;
        self.save();
        self.notify(key::VIDEO_CODEC_PRIORITY);
    }
    pub fn subtitle_language(&self) -> String {
        self.0.borrow().data.subtitle_language.clone()
    }
    pub fn set_subtitle_language(&self, value: String) {
        self.0.borrow_mut().data.subtitle_language = value;
        self.save();
        self.notify(key::SUBTITLE_LANGUAGE);
    }
    pub fn embed_subs(&self) -> bool {
        self.0.borrow().data.embed_subs
    }
    pub fn set_embed_subs(&self, value: bool) {
        self.0.borrow_mut().data.embed_subs = value;
        self.save();
        self.notify(key::EMBED_SUBS);
    }
    pub fn cookies_browser(&self) -> String {
        self.0.borrow().data.cookies_browser.clone()
    }
    pub fn set_cookies_browser(&self, value: String) {
        self.0.borrow_mut().data.cookies_browser = value;
        self.save();
        self.notify(key::COOKIES_BROWSER);
    }
    pub fn ytdlp_extractor_args(&self) -> String {
        self.0.borrow().data.yt_dlp_extractor_args.clone()
    }
    pub fn set_ytdlp_extractor_args(&self, value: String) {
        self.0.borrow_mut().data.yt_dlp_extractor_args = value;
        self.save();
        self.notify(key::YTDLP_EXTRACTOR_ARGS);
    }
    pub fn impersonate_browser(&self) -> String {
        self.0.borrow().data.impersonate_browser.clone()
    }
    pub fn set_impersonate_browser(&self, value: String) {
        self.0.borrow_mut().data.impersonate_browser = value;
        self.save();
        self.notify(key::IMPERSONATE_BROWSER);
    }
    pub fn last_auto_paste(&self) -> String {
        self.0.borrow().data.last_auto_paste.clone()
    }
    pub fn set_last_auto_paste(&self, url: &str) {
        self.0.borrow_mut().data.last_auto_paste = url.to_string();
        self.save();
        self.notify(key::LAST_AUTO_PASTE);
    }
    pub fn sponsorblock_remove(&self) -> bool {
        self.0.borrow().data.sponsorblock_remove
    }
    pub fn set_sponsorblock_remove(&self, value: bool) {
        self.0.borrow_mut().data.sponsorblock_remove = value;
        self.save();
        self.notify(key::SPONSORBLOCK_REMOVE);
    }
    pub fn sponsorblock_mark(&self) -> bool {
        self.0.borrow().data.sponsorblock_mark
    }
    pub fn set_sponsorblock_mark(&self, value: bool) {
        self.0.borrow_mut().data.sponsorblock_mark = value;
        self.save();
        self.notify(key::SPONSORBLOCK_MARK);
    }
    pub fn remux_video(&self) -> String {
        self.0.borrow().data.remux_video.clone()
    }
    pub fn set_remux_video(&self, value: String) {
        self.0.borrow_mut().data.remux_video = value;
        self.save();
        self.notify(key::REMUX_VIDEO);
    }
    pub fn embed_chapters(&self) -> bool {
        self.0.borrow().data.embed_chapters
    }
    pub fn set_embed_chapters(&self, value: bool) {
        self.0.borrow_mut().data.embed_chapters = value;
        self.save();
        self.notify(key::EMBED_CHAPTERS);
    }
    pub fn live_from_start(&self) -> bool {
        self.0.borrow().data.live_from_start
    }
    pub fn set_live_from_start(&self, value: bool) {
        self.0.borrow_mut().data.live_from_start = value;
        self.save();
        self.notify(key::LIVE_FROM_START);
    }
    pub fn window_width(&self) -> i32 {
        self.0.borrow().data.window_width
    }
    pub fn set_window_width(&self, value: i32) {
        self.0.borrow_mut().data.window_width = value;
        self.save();
        self.notify(key::WINDOW_WIDTH);
    }
    pub fn window_height(&self) -> i32 {
        self.0.borrow().data.window_height
    }
    pub fn set_window_height(&self, value: i32) {
        self.0.borrow_mut().data.window_height = value;
        self.save();
        self.notify(key::WINDOW_HEIGHT);
    }
}

impl Default for AppSettings {
    fn default() -> Self {
        Self::new()
    }
}

/// Builder returned by [`AppSettings::bind`] so leftover `.flags(...).build()`
/// call chains still type-check.
pub struct SettingsBind;

impl SettingsBind {
    pub fn flags(self, _flags: impl core::any::Any) -> Self {
        self
    }

    pub fn build(self) {}
}
