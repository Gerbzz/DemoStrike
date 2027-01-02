// Ported from: rust-candidate/upstream/cs-demo-manager/src/electron-main/create-application-menu.ts

//! Platform-aware native application menu builder and title-bar popup controller.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::desktop::electron_main::web_socket::web_socket_client::WebSocketClient;
use crate::desktop::electron_main::window_manager::WindowManager;
use crate::desktop::types::{
    DesktopError, Game, I18nCatalog, IpcChannel, MainClientMessageName, MenuAction,
    MenuItemDescriptor, MenuItemRole, Platform, WindowBounds,
};

pub const DOCS_URL: &str = "https://cs-demo-manager.com/docs";
pub const GITHUB_URL: &str = "https://github.com/akiver/cs-demo-manager";

/// Outcome of executing an application menu item's [`MenuAction`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum MenuCommandEffect {
    SentWsMessage { uuid: String, name: MainClientMessageName },
    SentWindowIpc { channel: IpcChannel },
    OpenExternalUrl { url: String },
    UpdatedWindowBounds { bounds: WindowBounds },
    ClosedWindow,
    NoOp,
}

/// Build the full platform-specific application menu template matching `create-application-menu.ts`.
pub fn build_application_menu_template(
    platform: Platform,
    app_name: &str,
    catalog: &I18nCatalog,
) -> Vec<MenuItemDescriptor> {
    let is_mac = platform.is_mac();
    let mut template = Vec::new();

    let start_csgo_item = MenuItemDescriptor::item(
        catalog.t("menu.startCounterStrikeGlobalOffensive", "Start CS:GO"),
        Some("menu.startCounterStrikeGlobalOffensive"),
    )
    .with_action(MenuAction::StartCounterStrike { game: Game::Csgo });

    if is_mac {
        template.push(MenuItemDescriptor::submenu(
            app_name,
            None,
            vec![
                MenuItemDescriptor::item(catalog.t("menu.about", "About"), Some("menu.about"))
                    .with_action(MenuAction::SendIpc {
                        channel: IpcChannel::ShowAbout,
                    }),
                MenuItemDescriptor::separator(),
                start_csgo_item,
                MenuItemDescriptor::separator(),
                MenuItemDescriptor::item(
                    catalog.t("menu.preferences", "Preferences"),
                    Some("menu.preferences"),
                )
                .with_accelerator("CmdOrCtrl+,")
                .with_action(MenuAction::SendIpc {
                    channel: IpcChannel::ToggleSettingsVisibility,
                }),
                MenuItemDescriptor::separator(),
                MenuItemDescriptor::item(
                    catalog.t("menu.services", "Services"),
                    Some("menu.services"),
                )
                .with_role(MenuItemRole::Services),
                MenuItemDescriptor::separator(),
                MenuItemDescriptor::item(catalog.t("menu.hide", "Hide CS:DM"), Some("menu.hide"))
                    .with_role(MenuItemRole::Hide),
                MenuItemDescriptor::item(
                    catalog.t("menu.hideOthers", "Hide Others"),
                    Some("menu.hideOthers"),
                )
                .with_role(MenuItemRole::HideOthers)
                .with_accelerator("Command+Alt+H"),
                MenuItemDescriptor::item(
                    catalog.t("menu.showAll", "Show All"),
                    Some("menu.showAll"),
                )
                .with_role(MenuItemRole::Unhide),
                MenuItemDescriptor::separator(),
                MenuItemDescriptor::item(catalog.t("menu.quit", "Quit CS:DM"), Some("menu.quit"))
                    .with_accelerator("CommandOrControl+Q")
                    .with_action(MenuAction::CloseActiveWindow),
            ],
        ));
    } else {
        template.push(
            MenuItemDescriptor::submenu(
                catalog.t("menu.file", "File"),
                Some("menu.file"),
                vec![
                    MenuItemDescriptor::item(
                        catalog.t("menu.startCounterStrike2", "Start CS2"),
                        Some("menu.startCounterStrike2"),
                    )
                    .with_action(MenuAction::StartCounterStrike { game: Game::Cs2 }),
                    start_csgo_item,
                    MenuItemDescriptor::item(
                        catalog.t("menu.preferences", "Preferences"),
                        Some("menu.preferences"),
                    )
                    .with_accelerator("CmdOrCtrl+,")
                    .with_action(MenuAction::SendIpc {
                        channel: IpcChannel::ToggleSettingsVisibility,
                    }),
                    MenuItemDescriptor::item(
                        catalog.t("menu.quit", "Quit CS:DM"),
                        Some("menu.quit"),
                    )
                    .with_role(MenuItemRole::Quit),
                ],
            )
            .with_id("file"),
        );
    }

    // Edit menu
    template.push(
        MenuItemDescriptor::submenu(
            catalog.t("menu.edit", "Edit"),
            Some("menu.edit"),
            vec![
                MenuItemDescriptor::item(catalog.t("menu.undo", "Undo"), Some("menu.undo"))
                    .with_role(MenuItemRole::Undo)
                    .with_accelerator("CmdOrCtrl+Z"),
                MenuItemDescriptor::item(catalog.t("menu.redo", "Redo"), Some("menu.redo"))
                    .with_role(MenuItemRole::Redo)
                    .with_accelerator(if is_mac {
                        "Shift+CommandOrControl+Z"
                    } else {
                        "Control+Y"
                    }),
                MenuItemDescriptor::separator(),
                MenuItemDescriptor::item(catalog.t("menu.cut", "Cut"), Some("menu.cut"))
                    .with_role(MenuItemRole::Cut)
                    .with_accelerator("CommandOrControl+X"),
                MenuItemDescriptor::item(catalog.t("menu.copy", "Copy"), Some("menu.copy"))
                    .with_role(MenuItemRole::Copy)
                    .with_accelerator("CommandOrControl+C"),
                MenuItemDescriptor::item(catalog.t("menu.paste", "Paste"), Some("menu.paste"))
                    .with_role(MenuItemRole::Paste)
                    .with_accelerator("CommandOrControl+V"),
                MenuItemDescriptor::item(
                    catalog.t("menu.pasteAndMatchStyle", "Paste and Match Style"),
                    Some("menu.pasteAndMatchStyle"),
                )
                .with_role(MenuItemRole::PasteAndMatchStyle)
                .with_accelerator(if is_mac {
                    "Cmd+Option+Shift+V"
                } else {
                    "Shift+CommandOrControl+V"
                }),
                MenuItemDescriptor::item(catalog.t("menu.delete", "Delete"), Some("menu.delete"))
                    .with_role(MenuItemRole::Delete),
                MenuItemDescriptor::item(
                    catalog.t("menu.selectAll", "Select All"),
                    Some("menu.selectAll"),
                )
                .with_role(MenuItemRole::SelectAll)
                .with_accelerator("CommandOrControl+A"),
            ],
        )
        .with_id("edit"),
    );

    // View menu
    template.push(MenuItemDescriptor::submenu(
        catalog.t("menu.view", "View"),
        Some("menu.view"),
        vec![
            MenuItemDescriptor::item(catalog.t("menu.reload", "Reload"), Some("menu.reload"))
                .with_role(MenuItemRole::Reload)
                .with_accelerator("CmdOrCtrl+R"),
            MenuItemDescriptor::item(
                catalog.t("menu.forceReload", "Force Reload"),
                Some("menu.forceReload"),
            )
            .with_role(MenuItemRole::ForceReload)
            .with_accelerator("Shift+CmdOrCtrl+R"),
            MenuItemDescriptor::separator(),
            MenuItemDescriptor::item(
                catalog.t("menu.toggleFullScreen", "Toggle Full Screen"),
                Some("menu.toggleFullScreen"),
            )
            .with_role(MenuItemRole::ToggleFullScreen)
            .with_accelerator(if is_mac { "Control+Command+F" } else { "F11" }),
            MenuItemDescriptor::item("Toggle Developer Tools", None)
                .with_role(MenuItemRole::ToggleDevTools)
                .with_accelerator(if is_mac {
                    "Alt+Command+I"
                } else {
                    "Ctrl+Shift+I"
                }),
            MenuItemDescriptor::separator(),
            MenuItemDescriptor::item(
                catalog.t("menu.resetZoom", "Actual size"),
                Some("menu.resetZoom"),
            )
            .with_role(MenuItemRole::ResetZoom)
            .with_accelerator("CommandOrControl+0"),
            MenuItemDescriptor::item(catalog.t("menu.zoomIn", "Zoom In"), Some("menu.zoomIn"))
                .with_role(MenuItemRole::ZoomIn)
                .with_accelerator("CommandOrControl+Plus"),
            MenuItemDescriptor::item(catalog.t("menu.zoomOut", "Zoom Out"), Some("menu.zoomOut"))
                .with_role(MenuItemRole::ZoomOut)
                .with_accelerator("CommandOrControl+-"),
        ],
    ));

    // macOS Window menu
    if is_mac {
        template.push(MenuItemDescriptor::submenu(
            catalog.t("menu.window", "Window"),
            Some("menu.window"),
            vec![
                MenuItemDescriptor::item(catalog.t("menu.close", "Close"), Some("menu.close"))
                    .with_role(MenuItemRole::Close)
                    .with_accelerator("CommandOrControl+W"),
                MenuItemDescriptor::item(
                    catalog.t("menu.minimize", "Minimize"),
                    Some("menu.minimize"),
                )
                .with_role(MenuItemRole::Minimize)
                .with_accelerator("CommandOrControl+M"),
                MenuItemDescriptor::item(catalog.t("menu.zoom", "Zoom"), Some("menu.zoom"))
                    .with_role(MenuItemRole::Zoom),
                MenuItemDescriptor::item(
                    catalog.t(
                        "menu.tileWindowToLeftOfScreen",
                        "Tile Window to Left of Screen",
                    ),
                    Some("menu.tileWindowToLeftOfScreen"),
                )
                .with_action(MenuAction::TileWindowLeft),
                MenuItemDescriptor::item(
                    catalog.t(
                        "menu.tileWindowToRightOfScreen",
                        "Tile Window to Right of Screen",
                    ),
                    Some("menu.tileWindowToRightOfScreen"),
                )
                .with_action(MenuAction::TileWindowRight),
                MenuItemDescriptor::separator(),
                MenuItemDescriptor::item(
                    catalog.t("menu.bringAllToFront", "Bring All to Front"),
                    Some("menu.bringAllToFront"),
                )
                .with_role(MenuItemRole::Front),
            ],
        ));
    }

    // Help menu
    let mut help_submenu = vec![
        MenuItemDescriptor::item(
            catalog.t("menu.documentation", "Documentation"),
            Some("menu.documentation"),
        )
        .with_action(MenuAction::OpenExternalUrl {
            url: DOCS_URL.to_string(),
        }),
        MenuItemDescriptor::item("GitHub", None).with_action(MenuAction::OpenExternalUrl {
            url: GITHUB_URL.to_string(),
        }),
    ];
    if !is_mac {
        help_submenu.push(
            MenuItemDescriptor::item(catalog.t("menu.about", "About"), Some("menu.about"))
                .with_action(MenuAction::SendIpc {
                    channel: IpcChannel::ShowAbout,
                }),
        );
    }

    template.push(
        MenuItemDescriptor::submenu(
            catalog.t("menu.help", "Help"),
            Some("menu.help"),
            help_submenu,
        )
        .with_role(MenuItemRole::Help),
    );

    template
}

/// Compute left-half screen tile bounds matching macOS Window -> Tile Window to Left of Screen.
pub fn compute_left_tile_bounds(display_bounds: WindowBounds) -> WindowBounds {
    WindowBounds {
        x: 0,
        y: display_bounds.height as i32,
        width: display_bounds.width / 2,
        height: display_bounds.height,
    }
}

/// Compute right-half screen tile bounds matching macOS Window -> Tile Window to Right of Screen.
pub fn compute_right_tile_bounds(display_bounds: WindowBounds) -> WindowBounds {
    WindowBounds {
        x: (display_bounds.width / 2) as i32,
        y: display_bounds.height as i32,
        width: display_bounds.width / 2,
        height: display_bounds.height,
    }
}

/// Execute a [`MenuAction`] against the desktop [`WindowManager`] and [`WebSocketClient`].
pub fn execute_application_menu_action(
    action: &MenuAction,
    window_manager: &mut WindowManager,
    ws_client: &mut WebSocketClient,
    primary_display_bounds: WindowBounds,
) -> Result<MenuCommandEffect, DesktopError> {
    match action {
        MenuAction::StartCounterStrike { game } => {
            let uuid = ws_client.send(
                MainClientMessageName::StartCounterStrike,
                Some(Value::String(game.as_str().to_string())),
            );
            Ok(MenuCommandEffect::SentWsMessage {
                uuid,
                name: MainClientMessageName::StartCounterStrike,
            })
        }
        MenuAction::SendIpc { channel } => {
            let main_window = window_manager.get_or_create_main_window();
            main_window.send_ipc(*channel, Value::Null);
            Ok(MenuCommandEffect::SentWindowIpc { channel: *channel })
        }
        MenuAction::OpenExternalUrl { url } => Ok(MenuCommandEffect::OpenExternalUrl {
            url: url.clone(),
        }),
        MenuAction::CloseActiveWindow => {
            if let Some(win) = window_manager.get_main_window_mut() {
                win.close();
                Ok(MenuCommandEffect::ClosedWindow)
            } else {
                Ok(MenuCommandEffect::NoOp)
            }
        }
        MenuAction::TileWindowLeft => {
            let bounds = compute_left_tile_bounds(primary_display_bounds);
            let main_window = window_manager.get_or_create_main_window();
            main_window.set_bounds(bounds)?;
            Ok(MenuCommandEffect::UpdatedWindowBounds { bounds })
        }
        MenuAction::TileWindowRight => {
            let bounds = compute_right_tile_bounds(primary_display_bounds);
            let main_window = window_manager.get_or_create_main_window();
            main_window.set_bounds(bounds)?;
            Ok(MenuCommandEffect::UpdatedWindowBounds { bounds })
        }
        _ => Ok(MenuCommandEffect::NoOp),
    }
}

/// Constructed application menu with title-bar popup tracking (`IPCChannel.ShowTitleBarMenu`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApplicationMenu {
    pub platform: Platform,
    pub app_name: String,
    pub items: Vec<MenuItemDescriptor>,
    pub popup_count: u64,
}

impl ApplicationMenu {
    /// Port of `createApplicationMenu(client)`.
    pub fn create(platform: Platform, app_name: &str, catalog: &I18nCatalog) -> Self {
        Self {
            platform,
            app_name: app_name.to_string(),
            items: build_application_menu_template(platform, app_name, catalog),
            popup_count: 0,
        }
    }

    /// Port of the `IPCChannel.ShowTitleBarMenu` handler calling `menu.popup()`.
    pub fn popup(&mut self) {
        self.popup_count += 1;
    }
}
