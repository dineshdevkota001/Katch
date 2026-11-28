//! Resolved proxy shared by HTTP and yt-dlp spawns.

/// Proxy for one attempt: reqwest interceptors plus CLI form for yt-dlp spawns.
#[derive(Clone, Debug)]
pub(crate) struct ResolvedProxy {
    pub(crate) proxies: Vec<reqwest::Proxy>,
    /// Single URL for `--proxy` (SOCKS always remote-resolving).
    pub cli_url: String,
    /// Comma list for NO_PROXY env on yt-dlp spawns.
    pub no_proxy_env: String,
}
