// Ported from: rust-candidate/upstream/cs-demo-manager/src/electron-main/web-socket/listeners/on-download-renown-demos-started.ts

//! WebSocket listener for `download-renown-demos-started`.

use crate::desktop::electron_main::web_socket::listeners::on_download_third_party_service_demos_started::{
    DownloadNotificationParams, on_download_third_party_service_demos_started,
};
use crate::desktop::electron_main::window_manager::WindowManager;
use crate::desktop::types::{DesktopNotification, I18nCatalog};

pub fn on_download_renown_demos_started(
    window_manager: &WindowManager,
    catalog: &I18nCatalog,
) -> Option<DesktopNotification> {
    let params = DownloadNotificationParams {
        title: catalog.t(
            "notification.downloadingRenownDemo.title",
            "Downloading Renown demos",
        ),
        message: catalog.t(
            "notification.downloadingRenownDemo.message",
            "New Renown demos are being downloaded, click here to show them",
        ),
    };
    on_download_third_party_service_demos_started(&params, window_manager)
}
