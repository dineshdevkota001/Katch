//! GTK-free UI helpers shared by the queue, add-download flow, and tests.

use crate::download_store::DownloadStatus;
use gettextrs::ngettext;

/// ngettext with the `{n}` slot filled so translators can reposition it.
pub(crate) fn ngettext_count(singular: &str, plural: &str, n: usize) -> String {
    ngettext(singular, plural, n as u32).replace("{n}", &n.to_string())
}

/// Item-count label for a probed collection, kind-aware ("3 stories").
pub(crate) fn playlist_count_label(kind: crate::media_types::PlaylistKind, count: usize) -> String {
    let template = match kind {
        crate::media_types::PlaylistKind::Stories => {
            ngettext("{} story", "{} stories", count as u32)
        }
        crate::media_types::PlaylistKind::Highlights => {
            ngettext("{} highlight", "{} highlights", count as u32)
        }
        crate::media_types::PlaylistKind::Playlist => ngettext("{} item", "{} items", count as u32),
    };
    template.replace("{}", &count.to_string())
}

/// Seconds as M:SS / H:MM:SS.
pub(crate) fn fmt_item_duration(secs: i64) -> String {
    let secs = secs.max(0) as u64;
    let (h, m, s) = (secs / 3600, secs % 3600 / 60, secs % 60);
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}

/// Default file name for a probed video under the current preferences.
pub(crate) fn default_name_for(
    settings: &crate::settings::AppSettings,
    title: &str,
    audio_only: bool,
) -> String {
    let remux = crate::video_prefs::remux_video_active(&settings.remux_video());
    crate::video::default_video_filename(title, audio_only, remux.as_deref())
}

/// Apply a scheduled timestamp to a freshly enqueued item.
pub(crate) fn apply_scheduled_at(
    item: &crate::download_row::DownloadItem,
    scheduled_at: Option<i64>,
) {
    if let Some(ts) = scheduled_at {
        let now = crate::ui_exec::unix_now();
        if ts > now {
            item.set_scheduled_at(ts);
            item.set_status(DownloadStatus::Scheduled);
        }
    }
}

/// Hide on ordinary close while downloads transfer, but let an explicit
/// asynchronous shutdown finish closing the window.
pub(crate) fn should_hide_to_background(has_transferring: bool, shutting_down: bool) -> bool {
    has_transferring && !shutting_down
}

/// Whether a row's bar is indeterminate (active with no fraction to fill).
pub(crate) fn should_pulse(status: DownloadStatus, is_live: bool, progress: f64) -> bool {
    status == DownloadStatus::Downloading && (is_live || progress <= 0.0)
}

/// Whether the row's media icon takes the error tint.
pub(crate) fn media_icon_failed(status: DownloadStatus) -> bool {
    status == DownloadStatus::Failed
}

/// What the row's wall-clock pulse tick does with this tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PulseTick {
    Pulse,
    Idle,
    Stop,
}

pub(crate) fn pulse_tick(status: DownloadStatus, is_live: bool, progress: f64) -> PulseTick {
    if status == DownloadStatus::Done {
        return PulseTick::Stop;
    }
    if should_pulse(status, is_live, progress) {
        PulseTick::Pulse
    } else {
        PulseTick::Idle
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum StopCopy {
    Cancel,
    FinishRecording,
}

pub(crate) fn stop_copy(is_live: bool) -> StopCopy {
    if is_live {
        StopCopy::FinishRecording
    } else {
        StopCopy::Cancel
    }
}

pub(crate) fn stop_icon(is_live: bool) -> &'static str {
    if is_live {
        "media-playback-stop-symbolic"
    } else {
        "process-stop-symbolic"
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RowMedia {
    Live,
    Audio,
    Video,
    Gallery,
    Image,
    VideoFile,
    AudioFile,
    Document,
    Archive,
    File,
}

impl RowMedia {
    pub(crate) fn icon_name(self) -> &'static str {
        match self {
            RowMedia::Live => "media-record-symbolic",
            RowMedia::Audio => "audio-headphones-symbolic",
            RowMedia::Video => "video-display-symbolic",
            RowMedia::Gallery => "folder-pictures-symbolic",
            RowMedia::Image => "image-x-generic-symbolic",
            RowMedia::VideoFile => "video-x-generic-symbolic",
            RowMedia::AudioFile => "audio-x-generic-symbolic",
            RowMedia::Document => "application-pdf-symbolic",
            RowMedia::Archive => "package-x-generic-symbolic",
            RowMedia::File => "application-octet-stream-symbolic",
        }
    }
}

fn file_media_for_extension(filename: &str) -> Option<RowMedia> {
    let ext = std::path::Path::new(filename)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    match ext.as_str() {
        "gif" | "png" | "jpg" | "jpeg" | "webp" | "svg" | "bmp" | "ico" | "tiff" | "tif"
        | "avif" | "heic" | "heif" => Some(RowMedia::Image),
        "mp4" | "webm" | "mkv" | "avi" | "mov" | "m4v" | "ogv" | "wmv" | "flv" | "3gp" => {
            Some(RowMedia::VideoFile)
        }
        "mp3" | "ogg" | "oga" | "flac" | "wav" | "m4a" | "opus" | "aac" | "wma" | "aiff" => {
            Some(RowMedia::AudioFile)
        }
        "pdf" | "epub" | "djvu" | "xps" => Some(RowMedia::Document),
        "zip" | "tar" | "gz" | "bz2" | "xz" | "7z" | "rar" | "tgz" | "tbz2" | "txz" => {
            Some(RowMedia::Archive)
        }
        _ => None,
    }
}

pub(crate) fn row_media(
    live: bool,
    audio_only: bool,
    page: bool,
    gallery: bool,
    filename: &str,
) -> RowMedia {
    if gallery {
        RowMedia::Gallery
    } else if live {
        RowMedia::Live
    } else if audio_only {
        RowMedia::Audio
    } else if page {
        RowMedia::Video
    } else {
        file_media_for_extension(filename).unwrap_or(RowMedia::File)
    }
}

/// Select feedback appropriate to whether the app window is in use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FailureFeedback {
    Dialog,
    Toast,
    None,
}

pub(crate) fn failure_feedback(
    first: bool,
    window_active: bool,
    dialog_open: bool,
) -> FailureFeedback {
    if !window_active {
        FailureFeedback::None
    } else if first && !dialog_open {
        FailureFeedback::Dialog
    } else {
        FailureFeedback::Toast
    }
}

/// Reveal a path in the file manager, or open it. Best-effort.
pub(crate) fn launch_path(path: &std::path::Path, reveal: bool) {
    let path = path.to_path_buf();
    std::thread::spawn(move || {
        if reveal
            && std::process::Command::new("xdg-open")
                .arg(path.parent().unwrap_or(path.as_path()))
                .stdin(std::process::Stdio::null())
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .spawn()
                .is_ok()
        {
            return;
        }
        let _ = std::process::Command::new("xdg-open")
            .arg(&path)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn();
    });
}
