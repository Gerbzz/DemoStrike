// Ported from: rust-candidate/upstream/cs-demo-manager/src/electron-main/web-socket/listeners/on-download-5eplay-demos-started.ts

//! WebSocket listener for `download-5eplay-demo-started`.

use crate::desktop::electron_main::web_socket::listeners::on_download_third_party_service_demos_started::{
    DownloadNotificationParams, on_download_third_party_service_demos_started,
};
use crate::desktop::electron_main::window_manager::WindowManager;
use crate::desktop::types::{DesktopNotification, I18nCatalog};

pub fn on_download_5eplay_demo_started(
    window_manager: &WindowManager,
    catalog: &I18nCatalog,
) -> Option<DesktopNotification> {
    let params = DownloadNotificationParams {
        title: catalog.t(
            "notification.downloading5EplayDemo.title",
            "Downloading 5Eplay demos",
        ),
        message: catalog.t(
            "notification.downloading5EplayDemo.message",
            "New 5Eplay demos are being downloaded, click here to show them",
        ),
    };
    on_download_third_party_service_demos_started(&params, window_manager)
}
