// Ported from: rust-candidate/upstream/cs-demo-manager/src/electron-main/show-new-banned-players-notification.ts

//! Builds and handles clicks for the "new banned players detected" desktop notification.

use chrono::Utc;
use serde_json::Value;

use crate::desktop::electron_main::window_manager::WindowManager;
use crate::desktop::types::{
    ArgumentName, DesktopNotification, I18nCatalog, IpcChannel, NotificationClickAction, StartPath,
};

/// Build the localized desktop notification for `player_count` newly banned players.
pub fn build_new_banned_players_notification(
    player_count: usize,
    catalog: &I18nCatalog,
) -> DesktopNotification {
    let count_str = player_count.to_string();
    DesktopNotification {
        title: catalog.t_with_vars(
            "notification.bannedPlayers.title",
            "{playerCount} new banned players!",
            &[("playerCount", &count_str)],
        ),
        body: catalog.t("notification.bannedPlayers.body", "Click to see players"),
        click_action: Some(NotificationClickAction::NavigateToBans),
        created_at: Utc::now(),
    }
}

/// Port of the notification `click` handler: sets `StartPath::Bans`, ensures the main window is
/// visible, and emits `IPCChannel.NavigateToBans`.
pub fn handle_new_banned_players_notification_click(window_manager: &mut WindowManager) {
    window_manager.set_startup_argument(ArgumentName::StartPath, StartPath::Bans.as_str());
    let main_window = window_manager.get_or_create_main_window();
    main_window.show();
    main_window.send_ipc(IpcChannel::NavigateToBans, Value::Null);
}
