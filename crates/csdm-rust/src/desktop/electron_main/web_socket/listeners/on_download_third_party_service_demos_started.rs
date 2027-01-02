// Ported from: rust-candidate/upstream/cs-demo-manager/src/electron-main/web-socket/listeners/on-download-third-party-service-demos-started.ts

//! Shared notification helper when background demo downloads start for a third-party/Valve service.

use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::desktop::electron_main::window_manager::WindowManager;
use crate::desktop::types::{
    ArgumentName, DesktopNotification, IpcChannel, NotificationClickAction, StartPath,
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadNotificationParams {
    pub title: String,
    pub message: String,
}

/// Port of `onDownloadThirdPartyServiceDemosStarted(params)`.
///
/// Suppresses OS notification when the main window exists, is not destroyed, and is focused.
pub fn on_download_third_party_service_demos_started(
    params: &DownloadNotificationParams,
    window_manager: &WindowManager,
) -> Option<DesktopNotification> {
    if let Some(main_window) = window_manager.get_main_window() {
        if !main_window.is_destroyed() && main_window.is_focused() {
            return None;
        }
    }

    Some(DesktopNotification {
        title: params.title.clone(),
        body: params.message.clone(),
        click_action: Some(NotificationClickAction::NavigateToPendingDownloads),
        created_at: Utc::now(),
    })
}

/// Port of clicking the download-started notification: navigates to pending downloads and focuses the window.
pub fn handle_download_notification_click(window_manager: &mut WindowManager) {
    let _ = window_manager.get_or_create_main_window();
    window_manager.set_startup_argument(ArgumentName::StartPath, StartPath::Downloads.as_str());
    let main_window = window_manager.get_or_create_main_window();
    main_window.send_ipc(IpcChannel::NavigateToPendingDownloads, Value::Null);
    main_window.show();
    main_window.focus();
}
