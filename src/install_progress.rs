//! Media-tool installation progress (no GTK).

use std::cell::Cell;

use gettextrs::gettext;

thread_local! {
    static RUNNING: Cell<bool> = const { Cell::new(false) };
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum SupportTool {
    YtDlp,
    GalleryDl,
    Deno,
}

impl SupportTool {
    pub(crate) fn from_id(id: &str) -> Option<Self> {
        if id.eq_ignore_ascii_case("yt-dlp") {
            Some(Self::YtDlp)
        } else if id.eq_ignore_ascii_case("gallery-dl") {
            Some(Self::GalleryDl)
        } else if id.eq_ignore_ascii_case("deno") {
            Some(Self::Deno)
        } else {
            None
        }
    }
}

pub(crate) fn parse_tool_ids(names: impl IntoIterator<Item = String>) -> Vec<SupportTool> {
    names
        .into_iter()
        .filter_map(|name| match SupportTool::from_id(&name) {
            Some(tool) => Some(tool),
            None => {
                tracing::warn!(tool = %name, "ignoring unknown support-tool selection");
                None
            }
        })
        .collect()
}

fn includes_tool(selected: Option<&[SupportTool]>, tool: SupportTool) -> bool {
    selected.is_none_or(|selected| selected.contains(&tool))
}

struct OperationGuard;

impl OperationGuard {
    fn acquire() -> Option<Self> {
        RUNNING.with(|running| {
            if running.replace(true) {
                None
            } else {
                Some(Self)
            }
        })
    }
}

impl Drop for OperationGuard {
    fn drop(&mut self) {
        RUNNING.with(|running| running.set(false));
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ToolOperation {
    Install,
    Update,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InstalledTool {
    pub name: &'static str,
    pub version: Option<String>,
}

impl InstalledTool {
    pub fn display_label(&self) -> String {
        match self.version.as_deref() {
            Some(version) if !version.trim().is_empty() => {
                format!("{} {}", self.name, version.trim())
            }
            _ => self.name.to_string(),
        }
    }
}

pub fn summarize_changes(completed: &[InstalledTool], updated_names: &[String]) -> String {
    let mut installed = Vec::new();
    let mut updated = Vec::new();

    for tool in completed {
        let label = tool.display_label();
        if updated_names
            .iter()
            .any(|name| name.eq_ignore_ascii_case(tool.name))
        {
            updated.push(label);
        } else {
            installed.push(label);
        }
    }

    let mut parts = Vec::new();
    if !installed.is_empty() {
        parts.push(gettext("Installed: {list}").replace("{list}", &installed.join(", ")));
    }
    if !updated.is_empty() {
        parts.push(gettext("Updated: {list}").replace("{list}", &updated.join(", ")));
    }

    if parts.is_empty() {
        gettext("No support tools were changed")
    } else {
        parts.join(" • ")
    }
}

fn report_failure(
    operation: OperationGuard,
    on_error: &impl Fn(String, Vec<InstalledTool>),
    error: String,
    completed: Vec<InstalledTool>,
) {
    drop(operation);
    on_error(error, completed);
}

pub(crate) fn run(
    _operation: ToolOperation,
    on_stage: impl Fn(String) + 'static,
    on_error: impl Fn(String, Vec<InstalledTool>) + 'static,
    on_success: impl Fn(Vec<InstalledTool>) + 'static,
    tools: Option<Vec<SupportTool>>,
) {
    let Some(operation_guard) = OperationGuard::acquire() else {
        on_error(gettext("Another install is in progress…"), Vec::new());
        return;
    };

    let do_yt = includes_tool(tools.as_deref(), SupportTool::YtDlp);
    let do_gdl = includes_tool(tools.as_deref(), SupportTool::GalleryDl);
    let do_deno = includes_tool(tools.as_deref(), SupportTool::Deno);

    crate::ui_exec::spawn_local(async move {
        let mut completed = Vec::with_capacity(3);

        if do_yt {
            on_stage(gettext("Installing yt-dlp…"));
            let path = match crate::video::install_ytdlp().await {
                Ok(path) => path,
                Err(error) => {
                    report_failure(operation_guard, &on_error, error.to_string(), completed);
                    return;
                }
            };
            let version = crate::video_tools::tool_display_version(path, "--version").await;
            completed.push(InstalledTool {
                name: "yt-dlp",
                version,
            });
        }

        if do_gdl {
            on_stage(gettext("Installing gallery-dl…"));
            let path = match crate::runtime::tokio_rt()
                .spawn(async move { crate::gallery_tools::install_gallerydl().await })
                .await
                .ok()
                .unwrap_or_else(|| Err(crate::gallery_tools::GalleryError::install("spawn failed")))
            {
                Ok(path) => path,
                Err(error) => {
                    report_failure(operation_guard, &on_error, error.to_string(), completed);
                    return;
                }
            };

            let version = crate::runtime::tokio_rt()
                .spawn(async move {
                    crate::gallery_tools::gallerydl_display_version(&path)
                        .await
                        .ok()
                })
                .await
                .ok()
                .flatten();
            completed.push(InstalledTool {
                name: "gallery-dl",
                version,
            });
        }

        if do_deno {
            on_stage(gettext("Installing Deno…"));
            let path = match crate::video::install_deno().await {
                Ok(path) => path,
                Err(error) => {
                    report_failure(operation_guard, &on_error, error.to_string(), completed);
                    return;
                }
            };
            let version = crate::video_tools::tool_display_version(path, "--version").await;
            completed.push(InstalledTool {
                name: "Deno",
                version,
            });
        }

        drop(operation_guard);
        on_success(completed);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn installed_tool_summary_includes_the_detected_version() {
        let tool = InstalledTool {
            name: "yt-dlp",
            version: Some("2026.11.23".to_string()),
        };
        assert_eq!(tool.display_label(), "yt-dlp 2026.11.23");
    }

    #[test]
    fn installed_tool_summary_keeps_the_tool_when_version_probe_fails() {
        let tool = InstalledTool {
            name: "gallery-dl",
            version: None,
        };
        assert_eq!(tool.display_label(), "gallery-dl");
    }

    #[test]
    fn support_tool_ids_are_parsed_into_known_variants() {
        assert_eq!(SupportTool::from_id("yt-dlp"), Some(SupportTool::YtDlp));
        assert_eq!(
            SupportTool::from_id("GALLERY-DL"),
            Some(SupportTool::GalleryDl)
        );
        assert_eq!(SupportTool::from_id("Deno"), Some(SupportTool::Deno));
        assert_eq!(SupportTool::from_id("unknown"), None);
    }

    #[test]
    fn typed_selection_discards_unknown_ids_at_the_preferences_boundary() {
        assert_eq!(
            parse_tool_ids(vec![
                "yt-dlp".to_string(),
                "unknown".to_string(),
                "deno".to_string(),
            ]),
            vec![SupportTool::YtDlp, SupportTool::Deno]
        );
    }

    #[test]
    fn support_tool_filter_includes_all_by_default_and_only_selected_tools() {
        assert!(includes_tool(None, SupportTool::YtDlp));
        assert!(includes_tool(None, SupportTool::GalleryDl));
        let selected = [SupportTool::Deno];
        assert!(!includes_tool(Some(&selected), SupportTool::YtDlp));
        assert!(!includes_tool(Some(&selected), SupportTool::GalleryDl));
        assert!(includes_tool(Some(&selected), SupportTool::Deno));
        assert!(!includes_tool(Some(&[]), SupportTool::Deno));
    }

    #[test]
    fn change_summary_distinguishes_new_installs_from_updates() {
        let completed = [
            InstalledTool {
                name: "yt-dlp",
                version: Some("2026.11.23".to_string()),
            },
            InstalledTool {
                name: "Deno",
                version: Some("2.6.0".to_string()),
            },
        ];
        let summary = summarize_changes(&completed, &["deno".to_string()]);
        assert!(summary.contains("Installed: yt-dlp 2026.11.23"));
        assert!(summary.contains("Updated: Deno 2.6.0"));
    }
}
