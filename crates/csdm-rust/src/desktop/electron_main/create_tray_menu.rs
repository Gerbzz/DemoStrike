// Ported from: rust-candidate/upstream/cs-demo-manager/src/electron-main/create-tray-menu.ts

//! System tray context menu builder and click handlers.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::desktop::electron_main::window_manager::WindowManager;
use crate::desktop::types::{
    ArgumentName, I18nCatalog, IpcChannel, MenuAction, MenuItemDescriptor, StartPath,
};

/// Result of activating a tray menu item.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum TrayMenuEffect {
    ShowedMainWindow,
    OpenedSettingsOnExistingWindow,
    CreatedMainWindowForSettings,
    RequestedAppQuit,
}

/// Build the 3-item system tray menu template matching `create-tray-menu.ts`.
pub fn create_tray_menu(catalog: &I18nCatalog) -> Vec<MenuItemDescriptor> {
    vec![
        MenuItemDescriptor::item(
            catalog.t("trayMenu.openApp", "Open CS:DM"),
            Some("trayMenu.openApp"),
        )
        .with_action(MenuAction::ShowMainWindow),
        MenuItemDescriptor::item(
            catalog.t("trayMenu.settings", "Settings"),
            Some("trayMenu.settings"),
        )
        .with_action(MenuAction::OpenSettings),
        MenuItemDescriptor::item(catalog.t("trayMenu.quit", "Quit"), Some("trayMenu.quit"))
            .with_action(MenuAction::QuitApp),
    ]
}

/// Execute a tray menu click action against [`WindowManager`].
pub fn handle_tray_menu_action(
    action: &MenuAction,
    window_manager: &mut WindowManager,
) -> Option<TrayMenuEffect> {
    match action {
        MenuAction::ShowMainWindow => {
            let main_window = window_manager.get_or_create_main_window();
            main_window.show();
            Some(TrayMenuEffect::ShowedMainWindow)
        }
        MenuAction::OpenSettings => {
            let has_live_window = window_manager
                .get_main_window()
                .is_some_and(|w| !w.is_destroyed());
            if !has_live_window {
                window_manager
                    .set_startup_argument(ArgumentName::StartPath, StartPath::Settings.as_str());
                let main_window = window_manager.get_or_create_main_window();
                main_window.show();
                Some(TrayMenuEffect::CreatedMainWindowForSettings)
            } else {
                let main_window = window_manager.get_or_create_main_window();
                main_window.send_ipc(IpcChannel::OpenSettings, Value::Null);
                main_window.show();
                Some(TrayMenuEffect::OpenedSettingsOnExistingWindow)
            }
        }
        MenuAction::QuitApp => Some(TrayMenuEffect::RequestedAppQuit),
        _ => None,
    }
}
