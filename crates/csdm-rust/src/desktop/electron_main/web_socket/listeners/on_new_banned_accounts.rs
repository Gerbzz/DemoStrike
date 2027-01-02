// Ported from: rust-candidate/upstream/cs-demo-manager/src/electron-main/web-socket/listeners/on-new-banned-accounts.ts

//! WebSocket listener for `new-banned-accounts`, showing an OS notification when the window is unfocused.

use crate::desktop::electron_main::show_new_banned_players_notification::build_new_banned_players_notification;
use crate::desktop::electron_main::window_manager::WindowManager;
use crate::desktop::types::{DesktopNotification, I18nCatalog};

/// Emit a banned-players desktop notification only when the main window does not exist,
/// is destroyed, or is not focused (otherwise the renderer displays an animated sidebar badge).
pub fn on_new_banned_accounts(
    steam_ids: &[String],
    window_manager: &WindowManager,
    catalog: &I18nCatalog,
) -> Option<DesktopNotification> {
    let should_notify = match window_manager.get_main_window() {
        None => true,
        Some(win) => win.is_destroyed() || !win.is_focused(),
    };

    if should_notify {
        Some(build_new_banned_players_notification(
            steam_ids.len(),
            catalog,
        ))
    } else {
        None
    }
}
