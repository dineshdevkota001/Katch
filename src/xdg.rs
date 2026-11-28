//! XDG base directories for Katch state (queue, settings, caches).

use std::path::PathBuf;

fn home_dir() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/tmp"))
}

pub fn data_dir() -> PathBuf {
    std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home_dir().join(".local/share"))
}

pub fn config_dir() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home_dir().join(".config"))
}

pub fn cache_dir() -> PathBuf {
    std::env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home_dir().join(".cache"))
}

pub fn downloads_dir() -> PathBuf {
    std::env::var_os("XDG_DOWNLOAD_DIR")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join("Downloads")))
        .unwrap_or_else(|| PathBuf::from("/tmp"))
}

pub fn runtime_dir() -> Option<PathBuf> {
    std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from)
}

/// Move `path` to the user's Trash (XDG). Missing files succeed.
pub fn trash_path(path: &std::path::Path) -> Result<(), String> {
    if !path.exists() {
        return Ok(());
    }
    let trash = data_dir().join("Trash");
    let files = trash.join("files");
    let info = trash.join("info");
    std::fs::create_dir_all(&files)
        .and_then(|_| std::fs::create_dir_all(&info))
        .map_err(|error| error.to_string())?;
    let name = path
        .file_name()
        .unwrap_or_else(|| std::ffi::OsStr::new("download"));
    let mut dest = files.join(name);
    let mut n = 1u32;
    while dest.exists() {
        dest = files.join(format!("{}-{n}", name.to_string_lossy()));
        n += 1;
    }
    std::fs::rename(path, &dest)
        .or_else(|_| std::fs::copy(path, &dest).and_then(|_| std::fs::remove_file(path)))
        .map_err(|error| error.to_string())?;
    Ok(())
}

/// Best-effort desktop notification via `notify-send`.
pub fn notify(title: &str, body: &str) {
    let _ = std::process::Command::new("notify-send")
        .arg("--app-name=Katch")
        .arg(title)
        .arg(body)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn();
}
