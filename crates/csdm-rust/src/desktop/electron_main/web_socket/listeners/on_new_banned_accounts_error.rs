// Ported from: rust-candidate/upstream/cs-demo-manager/src/electron-main/web-socket/listeners/on-new-banned-accounts-error.ts

//! WebSocket listener for `new-banned-accounts-error`, emitting localized Steam API error notifications.

use chrono::Utc;

use crate::desktop::electron_main::window_manager::WindowManager;
use crate::desktop::types::{DesktopNotification, I18nCatalog, error_codes};

/// Build a Steam API error notification unless the main window is currently live and focused.
pub fn on_check_for_new_banned_accounts_error(
    error_code: u32,
    window_manager: &WindowManager,
    catalog: &I18nCatalog,
) -> Option<DesktopNotification> {
    if let Some(main_window) = window_manager.get_main_window() {
        if !main_window.is_destroyed() && main_window.is_focused() {
            return None;
        }
    }

    let message = match error_code {
        error_codes::STEAM_API_FORBIDDEN => catalog.t(
            "notification.steamApi.forbiddenError",
            "The Steam API returned a forbidden error",
        ),
        error_codes::STEAM_API_TOO_MANY_REQUESTS => catalog.t(
            "notification.steamApi.tooManyRequestsError",
            "Steam API returned a 429 status code",
        ),
        other => {
            let code_str = other.to_string();
            catalog.t_with_vars(
                "notification.steamApi.unknownError",
                "An error occurred while checking for new banned Steam accounts (code {errorCode})",
                &[("errorCode", &code_str)],
            )
        }
    };

    Some(DesktopNotification {
        title: catalog.t("notification.steamApi.title", "Steam API error"),
        body: message,
        click_action: None,
        created_at: Utc::now(),
    })
}
