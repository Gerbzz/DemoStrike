// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/title-bar/history/history-back-button.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/title-bar/history/history-button.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/title-bar/history/history-forward-button.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/title-bar/history/history-navigation.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/title-bar/menu-button.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/title-bar/title-bar.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/title-bar/update-available-button.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/title-bar/window-controls/close-control.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/title-bar/window-controls/close-icon.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/title-bar/window-controls/control.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/title-bar/window-controls/maximize-control.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/title-bar/window-controls/maximize-icon.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/title-bar/window-controls/minimize-control.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/title-bar/window-controls/minimize-icon.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/title-bar/window-controls/unmaximize-icon.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/title-bar/window-controls/window-controls.tsx

//! Title bar layout, history navigation shortcuts, update button, and window controls.

use serde::{Deserialize, Serialize};

use super::types::DatabaseStatus;

/// Exact SVG path data for `CloseIcon`.
pub const CLOSE_ICON_PATH: &str = "M 0,0 0,0.7 4.3,5 0,9.3 0,10 0.7,10 5,5.7 9.3,10 10,10 10,9.3 5.7,5 10,0.7 10,0 9.3,0 5,4.3 0.7,0 Z";
/// Exact SVG path data for `MaximizeIcon`.
pub const MAXIMIZE_ICON_PATH: &str = "M 0,0 0,10 10,10 10,0 Z M 1,1 9,1 9,9 1,9 Z";
/// Exact SVG path data for `MinimizeIcon`.
pub const MINIMIZE_ICON_PATH: &str = "M 0,5 10,5 10,6 0,6 Z";
/// Exact SVG path data for `UnMaximizeIcon`.
pub const UNMAXIMIZE_ICON_PATH: &str = "M10 7.99805H7.99805V10H0V2.00195H2.00195V0H10V7.99805ZM7.00195 2.99805H1.00098V8.99902H7.00195V2.99805ZM8.99902 1.00098H2.99805V2.00195H7.99805V7.00195H8.99902V1.00098Z";

/// Descriptor for a title-bar icon (`width` x `height` SVG path).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct WindowIconDescriptor {
    pub width: u32,
    pub height: u32,
    pub aria_hidden: bool,
    pub path: &'static str,
}

pub const CLOSE_ICON: WindowIconDescriptor = WindowIconDescriptor {
    width: 10,
    height: 10,
    aria_hidden: true,
    path: CLOSE_ICON_PATH,
};
pub const MAXIMIZE_ICON: WindowIconDescriptor = WindowIconDescriptor {
    width: 10,
    height: 10,
    aria_hidden: true,
    path: MAXIMIZE_ICON_PATH,
};
pub const MINIMIZE_ICON: WindowIconDescriptor = WindowIconDescriptor {
    width: 10,
    height: 10,
    aria_hidden: true,
    path: MINIMIZE_ICON_PATH,
};
pub const UNMAXIMIZE_ICON: WindowIconDescriptor = WindowIconDescriptor {
    width: 10,
    height: 10,
    aria_hidden: false,
    path: UNMAXIMIZE_ICON_PATH,
};

/// Visual variant for `Control` (`control.tsx`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WindowControlVariant {
    #[default]
    Default,
    Danger,
}

/// Command invoked by window control buttons and title-bar chrome.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TitleBarCommand {
    ShowTitleBarMenu,
    InstallUpdate,
    NavigateBack,
    NavigateForward,
    MinimizeWindow,
    MaximizeWindow,
    UnMaximizeWindow,
    CloseWindow,
}

/// Descriptor for a single window control button (`minimize`, `maximize`/`unmaximize`, `close`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WindowControlDescriptor {
    pub id: &'static str,
    pub variant: WindowControlVariant,
    pub icon: WindowIconDescriptor,
    pub command: TitleBarCommand,
}

/// Mirrors `MinimizeControl`.
pub const fn build_minimize_control() -> WindowControlDescriptor {
    WindowControlDescriptor {
        id: "minimize",
        variant: WindowControlVariant::Default,
        icon: MINIMIZE_ICON,
        command: TitleBarCommand::MinimizeWindow,
    }
}

/// Mirrors `CloseControl`.
pub const fn build_close_control() -> WindowControlDescriptor {
    WindowControlDescriptor {
        id: "close",
        variant: WindowControlVariant::Danger,
        icon: CLOSE_ICON,
        command: TitleBarCommand::CloseWindow,
    }
}

/// Mirrors `MaximizeControl`.
pub const fn build_maximize_control(is_maximized: bool) -> WindowControlDescriptor {
    if is_maximized {
        WindowControlDescriptor {
            id: "unmaximize",
            variant: WindowControlVariant::Default,
            icon: UNMAXIMIZE_ICON,
            command: TitleBarCommand::UnMaximizeWindow,
        }
    } else {
        WindowControlDescriptor {
            id: "maximize",
            variant: WindowControlVariant::Default,
            icon: MAXIMIZE_ICON,
            command: TitleBarCommand::MaximizeWindow,
        }
    }
}

/// Mirrors `WindowControls` (`[Minimize, Maximize/Unmaximize, Close]`).
pub fn build_window_controls(is_maximized: bool) -> Vec<WindowControlDescriptor> {
    vec![
        build_minimize_control(),
        build_maximize_control(is_maximized),
        build_close_control(),
    ]
}

/// Hover background CSS token mirroring `Control`.
pub const fn window_control_hover_class(variant: WindowControlVariant) -> &'static str {
    match variant {
        WindowControlVariant::Danger => "hover:bg-[#c42b1c]",
        WindowControlVariant::Default => "hover:bg-gray-300",
    }
}

/// Descriptor for `HistoryButton` (`history-button.tsx`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryButtonViewModel {
    pub is_disabled: bool,
    pub tooltip: &'static str,
    pub icon_height_px: u32,
    pub delta: i32,
}

/// Mirrors `HistoryBackButton`.
pub const fn build_history_back_button(can_go_back: bool) -> HistoryButtonViewModel {
    HistoryButtonViewModel {
        is_disabled: !can_go_back,
        tooltip: "Back in history",
        icon_height_px: 20,
        delta: -1,
    }
}

/// Mirrors `HistoryForwardButton`.
pub const fn build_history_forward_button(can_go_forward: bool) -> HistoryButtonViewModel {
    HistoryButtonViewModel {
        is_disabled: !can_go_forward,
        tooltip: "Forward in history",
        icon_height_px: 20,
        delta: 1,
    }
}

/// Keyboard event snapshot consumed by `history-navigation.tsx` shortcut helpers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KeyboardEventSnapshot {
    pub key: String,
    pub shift_key: bool,
    pub ctrl_key: bool,
    pub alt_key: bool,
    pub meta_key: bool,
    pub target_is_non_empty_input: bool,
}

/// Mirrors `isNavigationEvent` in `history-navigation.tsx`.
pub fn is_history_navigation_event(event: &KeyboardEventSnapshot, is_mac: bool) -> bool {
    if event.shift_key || event.ctrl_key || event.target_is_non_empty_input {
        return false;
    }
    if is_mac {
        event.meta_key && !event.alt_key
    } else {
        event.alt_key && !event.meta_key
    }
}

/// Mirrors `isBackwardKey`.
pub fn is_history_backward_key(key: &str, is_mac: bool) -> bool {
    if is_mac {
        key == "["
    } else {
        key == "ArrowLeft"
    }
}

/// Mirrors `isForwardKey`.
pub fn is_history_forward_key(key: &str, is_mac: bool) -> bool {
    if is_mac {
        key == "]"
    } else {
        key == "ArrowRight"
    }
}

/// Mirrors `useNavigateWithKeyboard` key dispatch.
pub fn resolve_history_keyboard_command(
    event: &KeyboardEventSnapshot,
    is_mac: bool,
) -> Option<TitleBarCommand> {
    if !is_history_navigation_event(event, is_mac) {
        return None;
    }
    if is_history_backward_key(&event.key, is_mac) {
        Some(TitleBarCommand::NavigateBack)
    } else if is_history_forward_key(&event.key, is_mac) {
        Some(TitleBarCommand::NavigateForward)
    } else {
        None
    }
}

/// View model for `MenuButton`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MenuButtonViewModel {
    pub icon_width_px: u32,
    pub command: TitleBarCommand,
}

/// Mirrors `MenuButton`.
pub const fn build_menu_button() -> MenuButtonViewModel {
    MenuButtonViewModel {
        icon_width_px: 12,
        command: TitleBarCommand::ShowTitleBarMenu,
    }
}

/// View model for `UpdateAvailableButton`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateAvailableButtonViewModel {
    pub visible: bool,
    pub tooltip: &'static str,
    pub icon_width_px: u32,
    pub command: TitleBarCommand,
}

/// Mirrors `UpdateAvailableButton`.
pub const fn build_update_available_button(
    update_available: bool,
) -> Option<UpdateAvailableButtonViewModel> {
    if !update_available {
        return None;
    }
    Some(UpdateAvailableButtonViewModel {
        visible: true,
        tooltip: "Update ready!",
        icon_width_px: 20,
        command: TitleBarCommand::InstallUpdate,
    })
}

/// View model for `TitleBar` (`title-bar.tsx`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TitleBarViewModel {
    pub title: String,
    pub show_menu_button: bool,
    pub menu_button: Option<MenuButtonViewModel>,
    pub show_history_navigation: bool,
    pub history_back: Option<HistoryButtonViewModel>,
    pub history_forward: Option<HistoryButtonViewModel>,
    pub update_available_button: Option<UpdateAvailableButtonViewModel>,
    pub show_window_controls: bool,
    pub window_controls: Vec<WindowControlDescriptor>,
}

/// Builds `TitleBar` view model matching platform and database status rules.
pub fn build_title_bar(
    app_version: &str,
    is_mac: bool,
    database_status: DatabaseStatus,
    can_go_back: bool,
    can_go_forward: bool,
    is_window_maximized: bool,
    update_available: bool,
) -> TitleBarViewModel {
    let show_history_navigation = database_status == DatabaseStatus::Connected;
    let show_chrome = !is_mac;

    TitleBarViewModel {
        title: format!("CS Demo Manager {app_version}"),
        show_menu_button: show_chrome,
        menu_button: show_chrome.then(build_menu_button),
        show_history_navigation,
        history_back: show_history_navigation.then(|| build_history_back_button(can_go_back)),
        history_forward: show_history_navigation
            .then(|| build_history_forward_button(can_go_forward)),
        update_available_button: build_update_available_button(update_available),
        show_window_controls: show_chrome,
        window_controls: if show_chrome {
            build_window_controls(is_window_maximized)
        } else {
            Vec::new()
        },
    }
}

/// Mirrors `TitleBar.onDoubleClick` (toggles maximize/unmaximize only on macOS).
pub const fn resolve_title_bar_double_click(
    is_mac: bool,
    is_window_maximized: bool,
) -> Option<TitleBarCommand> {
    if !is_mac {
        return None;
    }
    if is_window_maximized {
        Some(TitleBarCommand::UnMaximizeWindow)
    } else {
        Some(TitleBarCommand::MaximizeWindow)
    }
}
