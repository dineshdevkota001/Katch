//! Distro-specific support-tool install hints (no GTK dialog).

use gettextrs::gettext;

/// Distro package command when `/etc/os-release` is recognized.
pub fn distro_install_command() -> Option<String> {
    std::fs::read_to_string("/etc/os-release")
        .ok()
        .and_then(|text| crate::video_tools::distro_packages(&text))
        .map(|pkgs| pkgs.install_all)
}

/// Manual download pages when no distro command is known.
pub fn manual_install_urls() -> &'static [(&'static str, &'static str)] {
    &[
        ("yt-dlp", "https://github.com/yt-dlp/yt-dlp#installation"),
        ("ffmpeg", "https://ffmpeg.org/download.html"),
        (
            "gallery-dl",
            "https://codeberg.org/mikf/gallery-dl/releases",
        ),
    ]
}

/// Short description for the support-tools page.
pub fn install_help_body() -> String {
    if distro_install_command().is_some() {
        gettext("Run the command in a terminal, then press Check Again.")
    } else {
        gettext(
            "Install yt-dlp, ffmpeg, Deno and gallery-dl yourself and make sure they are on your PATH.",
        )
    }
}
