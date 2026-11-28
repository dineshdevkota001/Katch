//! Intake normalization: URL length cap + routing (http/https only).

use gettextrs::gettext;

/// Max accepted URL length (bytes); bounds queue-file and UI memory.
pub const MAX_URL_LEN: usize = 2048;

/// Normalize user input into a URL string, adding `https://` to bare hosts.
///
/// # Errors
/// Returns a display-ready message when the input is not a usable URL.
pub fn normalize_url(input: &str) -> Result<String, String> {
    // Strip pasted BOM (trim leaves U+FEFF) so a leading mark cannot defeat the scheme branch.
    let trimmed = input.trim().trim_start_matches('\u{feff}');
    // `magnet:?…` has no `://`, so the scheme branch below would miss it.
    if trimmed
        .get(..7)
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case("magnet:"))
    {
        return Err(gettext("Unsupported scheme: {s} (use http/https)").replace("{s}", "magnet"));
    }
    if trimmed.len() > MAX_URL_LEN {
        return Err(gettext("URL is too long (max {n} characters)")
            .replace("{n}", &MAX_URL_LEN.to_string()));
    }
    // Explicit scheme is authoritative; bare `host:port` must not take this branch (parses with scheme "localhost").
    if trimmed.contains("://") {
        let u = url::Url::parse(trimmed)
            .map_err(|_| gettext("Invalid URL: {url}").replace("{url}", trimmed))?;
        if !u.username().is_empty() || u.password().is_some() {
            return Err(gettext("URLs with a username/password are not supported"));
        }
        return match u.scheme() {
            "http" | "https" => Ok(u.to_string()),
            "ftp" => Err(gettext("FTP is not supported (use http/https)")),
            s => Err(gettext("Unsupported scheme: {s} (use http/https)").replace("{s}", s)),
        };
    }
    let bare =
        !trimmed.contains(' ') && (trimmed.contains('.') || trimmed.starts_with("localhost"));
    if bare {
        let with_scheme = format!("https://{trimmed}");
        if let Ok(u) = url::Url::parse(&with_scheme)
            && u.username().is_empty()
            && u.password().is_none()
        {
            return Ok(u.to_string());
        }
    }
    Err(gettext("Invalid URL: {url}").replace("{url}", trimmed))
}
