//! Direct HTTP(S) file downloads via `aria2c`, falling back to `wget`.
//!
//! Video, gallery, and native manifest engines keep using their own backends.
//! This module only replaces the previous reqwest file engine.

use crate::download_net::{DownloadOptions, PROXY_MODE_DIRECT};
use crate::download_rate::{parse_rate, progress_msg};
use crate::engine_msg::EngineMsg;
use gettextrs::gettext;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt as _, BufReader};
use tokio::process::Command;

/// Inputs for one CLI file-download attempt.
pub(crate) struct CliDownloadJob {
    pub(crate) url: String,
    pub(crate) dest: PathBuf,
    pub(crate) opts: DownloadOptions,
    pub(crate) user_agent: String,
    pub(crate) referer: Option<String>,
    pub(crate) resume: bool,
    pub(crate) keep_server_date: bool,
    pub(crate) tx: tokio::sync::mpsc::UnboundedSender<EngineMsg>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CliTool {
    Aria2,
    Wget,
}

/// Run one file download. Detects aria2c, then wget, on every spawn.
pub(crate) async fn run_cli_download(job: CliDownloadJob) {
    let tool = match resolve_cli_tool() {
        Some(tool) => tool,
        None => {
            job.tx
                .send(EngineMsg::Failed(gettext(
                    "Neither aria2c nor wget was found",
                )))
                .ok();
            return;
        }
    };

    let (cookie_path, staged_cookies, handoff_ua) =
        stage_cookies_for_cli(&job.url, &job.opts).await;
    let mut job = job;
    if let Some(user_agent) = handoff_ua {
        job.user_agent = user_agent;
    }
    let argv = match tool {
        CliTool::Aria2 => aria2_argv(&job, cookie_path.as_deref()),
        CliTool::Wget => wget_argv(&job, cookie_path.as_deref()),
    };
    let Some(program) = argv.first().cloned() else {
        job.tx
            .send(EngineMsg::Failed(gettext(
                "Neither aria2c nor wget was found",
            )))
            .ok();
        return;
    };

    let mut cmd = Command::new(&program);
    cmd.args(&argv[1..])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    if let Ok(proxy) = job.opts.proxy_config()
        && let Some(proxy) = proxy
        && tool == CliTool::Wget
    {
        cmd.env("http_proxy", &proxy.cli_url)
            .env("https_proxy", &proxy.cli_url)
            .env("HTTP_PROXY", &proxy.cli_url)
            .env("HTTPS_PROXY", &proxy.cli_url)
            .env("no_proxy", &proxy.no_proxy_env)
            .env("NO_PROXY", &proxy.no_proxy_env);
    }
    #[cfg(unix)]
    {
        cmd.process_group(0);
    }

    let mut child = match cmd.spawn() {
        Ok(child) => child,
        Err(error) => {
            job.tx
                .send(EngineMsg::Failed(
                    gettext("Could not start download: {error}")
                        .replace("{error}", &error.to_string()),
                ))
                .ok();
            return;
        }
    };

    let stdout = child.stdout.take();
    let stderr = child.stderr.take();
    let tx_out = job.tx.clone();
    let tx_err = job.tx.clone();
    let stdout_task = tokio::spawn(async move {
        if let Some(stdout) = stdout {
            drain_progress(BufReader::new(stdout), tool, tx_out).await;
        }
    });
    let stderr_task = tokio::spawn(async move {
        if let Some(stderr) = stderr {
            drain_progress(BufReader::new(stderr), tool, tx_err).await;
        }
    });

    let status = match child.wait().await {
        Ok(status) => status,
        Err(error) => {
            job.tx
                .send(EngineMsg::Failed(
                    gettext("Download interrupted: {error}").replace("{error}", &error.to_string()),
                ))
                .ok();
            return;
        }
    };
    let _ = stdout_task.await;
    let _ = stderr_task.await;
    drop(staged_cookies);

    if !status.success() {
        job.tx
            .send(EngineMsg::Failed(gettext("Download failed")))
            .ok();
        return;
    }
    let size = tokio::fs::metadata(&job.dest)
        .await
        .map(|meta| meta.len())
        .unwrap_or(0);
    if size == 0 && !job.dest.exists() {
        job.tx
            .send(EngineMsg::Failed(gettext("Download failed")))
            .ok();
        return;
    }
    job.tx.send(EngineMsg::Finished { size }).ok();
}

fn resolve_cli_tool() -> Option<CliTool> {
    if find_binary("aria2c").is_some() {
        Some(CliTool::Aria2)
    } else if find_binary("wget").is_some() {
        Some(CliTool::Wget)
    } else {
        None
    }
}

fn find_binary(name: &str) -> Option<PathBuf> {
    let file = Path::new(name);
    if file.is_absolute() && file.is_file() {
        return Some(file.to_path_buf());
    }
    let extra = [PathBuf::from("/app/bin"), PathBuf::from("/usr/bin")];
    let path = std::env::var_os("PATH").unwrap_or_default();
    std::env::split_paths(&path)
        .chain(extra)
        .map(|dir| dir.join(name))
        .find(|candidate| candidate.is_file())
}

fn aria2_argv(job: &CliDownloadJob, cookies: Option<&Path>) -> Vec<String> {
    let connections = job.opts.connections.clamp(1, 16).to_string();
    let dir = job
        .dest
        .parent()
        .map(|path| path.to_string_lossy().into_owned())
        .unwrap_or_else(|| ".".to_string());
    let out = job
        .dest
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| "download".to_string());
    let mut argv = vec![
        find_binary("aria2c")
            .unwrap_or_else(|| PathBuf::from("aria2c"))
            .to_string_lossy()
            .into_owned(),
        "--console-log-level=notice".to_string(),
        "--summary-interval=1".to_string(),
        "--show-console-readout=true".to_string(),
        "--human-readable=true".to_string(),
        "--allow-overwrite=true".to_string(),
        "--auto-file-renaming=false".to_string(),
        "-d".to_string(),
        dir,
        "-o".to_string(),
        out,
        "-x".to_string(),
        connections.clone(),
        "-s".to_string(),
        connections,
        "--user-agent".to_string(),
        job.user_agent.clone(),
        "--".to_string(),
        job.url.clone(),
    ];
    if job.resume {
        argv.insert(1, "-c".to_string());
    }
    if let Some(rate) = parse_rate(job.opts.limit_rate.trim()) {
        argv.insert(1, format!("--max-download-limit={rate}"));
    }
    if let Ok(Some(proxy)) = job.opts.proxy_config()
        && job.opts.proxy_mode != PROXY_MODE_DIRECT
    {
        argv.insert(1, format!("--all-proxy={}", proxy.cli_url));
    }
    if let Some(referer) = &job.referer {
        argv.insert(1, format!("--referer={referer}"));
    }
    if let Some(path) = cookies {
        argv.insert(1, format!("--load-cookies={}", path.display()));
    }
    argv
}

fn wget_argv(job: &CliDownloadJob, cookies: Option<&Path>) -> Vec<String> {
    let mut argv = vec![
        find_binary("wget")
            .unwrap_or_else(|| PathBuf::from("wget"))
            .to_string_lossy()
            .into_owned(),
        "--progress=bar:force:noscroll".to_string(),
        "-O".to_string(),
        job.dest.to_string_lossy().into_owned(),
        "--user-agent".to_string(),
        job.user_agent.clone(),
        "--".to_string(),
        job.url.clone(),
    ];
    if job.resume {
        argv.insert(1, "-c".to_string());
    }
    if job.keep_server_date {
        argv.insert(1, "--use-server-timestamps".to_string());
    } else {
        argv.insert(1, "--no-use-server-timestamps".to_string());
    }
    if let Some(rate) = parse_rate(job.opts.limit_rate.trim()) {
        argv.insert(1, format!("--limit-rate={rate}"));
    }
    if let Some(referer) = &job.referer {
        argv.insert(1, format!("--referer={referer}"));
    }
    if let Some(path) = cookies {
        argv.insert(1, format!("--load-cookies={}", path.display()));
    }
    argv
}

async fn stage_cookies_for_cli(
    url: &str,
    opts: &DownloadOptions,
) -> (
    Option<PathBuf>,
    Option<crate::cookies::StagedCookies>,
    Option<String>,
) {
    if let Some((path, user_agent)) = crate::extension_server::live_handoff_identity(url)
        && path.is_file()
    {
        return (Some(path), None, user_agent);
    }
    if opts.cookies_browser.is_empty() || opts.cookies_browser == "none" {
        return (None, None, None);
    }
    let Some(youtube_bin) = crate::video::resolve_libraries()
        .ok()
        .map(|libs| libs.youtube)
    else {
        return (None, None, None);
    };
    if crate::video_tools::ensure_deno(url).await.is_err() {
        return (None, None, None);
    }
    match crate::cookies::export_cookies_to_file(
        &youtube_bin,
        &opts.cookies_browser,
        url,
        Duration::from_secs(120),
    )
    .await
    {
        Some(staged) => {
            let path = staged.path().to_path_buf();
            (Some(path), Some(staged), None)
        }
        None => (None, None, None),
    }
}

async fn drain_progress<R: tokio::io::AsyncRead + Unpin>(
    reader: BufReader<R>,
    tool: CliTool,
    tx: tokio::sync::mpsc::UnboundedSender<EngineMsg>,
) {
    let mut lines = reader.lines();
    while let Ok(Some(line)) = lines.next_line().await {
        if let Some((downloaded, total)) = match tool {
            CliTool::Aria2 => parse_aria2_progress(&line),
            CliTool::Wget => parse_wget_progress(&line),
        } {
            tx.send(progress_msg(downloaded, total)).ok();
        }
    }
}

/// Parse one aria2c console readout line into downloaded/total bytes.
pub(crate) fn parse_aria2_progress(line: &str) -> Option<(u64, Option<u64>)> {
    let start = line.find('[')?;
    let body = line
        .get(start + 1..)?
        .strip_suffix(']')
        .unwrap_or(&line[start + 1..]);
    let mut downloaded = None;
    let mut total = None;
    for token in body.split_whitespace() {
        if let Some((left, right)) = token.split_once('/') {
            downloaded = parse_size_token(left);
            total = parse_size_token(right.split('(').next().unwrap_or(right));
            break;
        }
    }
    Some((downloaded?, total))
}

/// Parse wget `--progress=bar:force` lines.
pub(crate) fn parse_wget_progress(line: &str) -> Option<(u64, Option<u64>)> {
    let line = line.trim();
    if let Some(percent) = line
        .split_whitespace()
        .find_map(|token| token.strip_suffix('%').and_then(|n| n.parse::<f64>().ok()))
    {
        if let Some(size) = line
            .split_whitespace()
            .find_map(|token| parse_size_token(&token.replace(',', "")))
        {
            let total = if percent > 0.0 {
                Some(((size as f64) / (percent / 100.0)) as u64)
            } else {
                None
            };
            return Some((size, total));
        }
        return None;
    }
    None
}

fn parse_size_token(token: &str) -> Option<u64> {
    let token = token.trim().trim_end_matches(',');
    if token.is_empty() {
        return None;
    }
    let (num, mult) = if let Some(rest) = token
        .strip_suffix("GiB")
        .or_else(|| token.strip_suffix("G"))
    {
        (rest, 1024u64 * 1024 * 1024)
    } else if let Some(rest) = token
        .strip_suffix("MiB")
        .or_else(|| token.strip_suffix("MB"))
        .or_else(|| token.strip_suffix('M'))
    {
        (rest, 1024 * 1024)
    } else if let Some(rest) = token
        .strip_suffix("KiB")
        .or_else(|| token.strip_suffix("KB"))
        .or_else(|| token.strip_suffix('K'))
    {
        (rest, 1024)
    } else if let Some(rest) = token.strip_suffix('B') {
        (rest, 1)
    } else if token.bytes().all(|b| b.is_ascii_digit()) {
        (token, 1)
    } else {
        return None;
    };
    let value: f64 = num.trim().parse().ok()?;
    if !value.is_finite() || value < 0.0 {
        return None;
    }
    Some((value * mult as f64) as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aria2_console_line_parses_sizes() {
        let line = "[#2089b0 2048KiB/109MiB(1%) CN:3 DL:670KiB ETA:2m43s]";
        let (downloaded, total) = parse_aria2_progress(line).expect("parse");
        assert_eq!(downloaded, 2048 * 1024);
        assert_eq!(total, Some(109 * 1024 * 1024));
    }

    #[test]
    fn wget_bar_line_parses_percent() {
        let line = "  12% [===>       ] 4,194,304  1.23M/s  eta 10s";
        let (downloaded, total) = parse_wget_progress(line).expect("parse");
        assert_eq!(downloaded, 4_194_304);
        assert!(total.is_some());
    }

    #[test]
    fn size_tokens_cover_common_units() {
        assert_eq!(parse_size_token("32MiB"), Some(32 * 1024 * 1024));
        assert_eq!(parse_size_token("500K"), Some(500 * 1024));
        assert_eq!(parse_size_token("12"), Some(12));
    }
}
