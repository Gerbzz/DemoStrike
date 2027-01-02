// Ported from: rust-candidate/upstream/cs-demo-manager/src/electron-main/create-tray.ts

//! System tray icon path resolution, tooltip, double-click behavior, and context menu wrapper.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::desktop::electron_main::create_tray_menu::create_tray_menu;
use crate::desktop::electron_main::window_manager::WindowManager;
use crate::desktop::types::{I18nCatalog, MenuItemDescriptor, Platform};

pub const TRAY_TOOLTIP: &str = "CS Demo Manager";

/// Platform-specific tray icon filename (`trayTemplate.png` / `tray.ico` / `tray.png`).
pub const fn tray_icon_filename(platform: Platform) -> &'static str {
    match platform {
        Platform::MacOs => "trayTemplate.png",
        Platform::Windows => "tray.ico",
        Platform::Linux => "tray.png",
    }
}

/// Resolve `<static_folder>/images/tray/<icon_name>`.
pub fn resolve_tray_icon_path(static_folder: &Path, platform: Platform) -> PathBuf {
    static_folder
        .join("images")
        .join("tray")
        .join(tray_icon_filename(platform))
}

/// Stateful system tray descriptor ported from `create-tray.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemTray {
    pub platform: Platform,
    pub icon_path: PathBuf,
    pub tooltip: String,
    pub context_menu: Vec<MenuItemDescriptor>,
    /// Note from upstream: `'double-click'` does not fire on macOS when `setContextMenu()` is set.
    pub supports_double_click_with_context_menu: bool,
}

impl SystemTray {
    /// Port of `createTray()`.
    pub fn create(static_folder: &Path, platform: Platform, catalog: &I18nCatalog) -> Self {
        Self {
            platform,
            icon_path: resolve_tray_icon_path(static_folder, platform),
            tooltip: TRAY_TOOLTIP.to_string(),
            context_menu: create_tray_menu(catalog),
            supports_double_click_with_context_menu: !platform.is_mac(),
        }
    }

    pub fn set_context_menu(&mut self, menu: Vec<MenuItemDescriptor>) {
        self.context_menu = menu;
    }

    /// Port of `tray.on('double-click', ...)` showing or creating the main window.
    pub fn on_double_click(&self, window_manager: &mut WindowManager) {
        let main_window = window_manager.get_or_create_main_window();
        main_window.show();
    }
}
