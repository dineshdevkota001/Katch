//! Window policy helpers kept at this module path for existing tests.

pub const BACKGROUND_NOTIF_ID: &str = "katch-background";

/// Hide on ordinary close while downloads transfer, but let an explicit
/// asynchronous shutdown finish closing the window.
pub(crate) fn should_hide_to_background(has_transferring: bool, shutting_down: bool) -> bool {
    crate::ui_logic::should_hide_to_background(has_transferring, shutting_down)
}
