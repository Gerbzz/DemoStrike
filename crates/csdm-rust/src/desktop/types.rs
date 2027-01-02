//! Self-contained desktop domain types, IPC channel registry, i18n catalog, and window persistence models.

use std::collections::BTreeMap;
use std::path::PathBuf;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Default WebSocket server port (kept in sync with CS2 / CS:GO plugins).
pub const DEFAULT_WEB_SOCKET_SERVER_PORT: u16 = 4574;

/// Environment variable carrying the resolved WebSocket daemon port.
pub const WEB_SOCKET_SERVER_PORT_ENV_NAME: &str = "CSDM_WS_PORT";

/// Resolve the WebSocket server port from `CSDM_WS_PORT` or fall back to [`DEFAULT_WEB_SOCKET_SERVER_PORT`].
pub fn get_web_socket_server_port() -> u16 {
    std::env::var(WEB_SOCKET_SERVER_PORT_ENV_NAME)
        .ok()
        .and_then(|v| v.trim().parse::<u16>().ok())
        .filter(|&port| port > 0)
        .unwrap_or(DEFAULT_WEB_SOCKET_SERVER_PORT)
}

/// Resolve a WebSocket port from an explicit optional environment string (pure helper for tests).
pub fn parse_web_socket_server_port(env_value: Option<&str>) -> u16 {
    env_value
        .and_then(|v| v.trim().parse::<u16>().ok())
        .filter(|&port| port > 0)
        .unwrap_or(DEFAULT_WEB_SOCKET_SERVER_PORT)
}

/// Target desktop operating system.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Platform {
    Windows,
    MacOs,
    Linux,
}

impl Platform {
    /// Detect the compile-time target OS.
    pub const fn current() -> Self {
        if cfg!(target_os = "macos") {
            Self::MacOs
        } else if cfg!(target_os = "windows") {
            Self::Windows
        } else {
            Self::Linux
        }
    }

    pub const fn is_mac(self) -> bool {
        matches!(self, Self::MacOs)
    }

    pub const fn is_windows(self) -> bool {
        matches!(self, Self::Windows)
    }

    pub const fn is_linux(self) -> bool {
        matches!(self, Self::Linux)
    }

    /// Equivalent of Node.js `process.platform`.
    pub const fn node_platform_str(self) -> &'static str {
        match self {
            Self::Windows => "win32",
            Self::MacOs => "darwin",
            Self::Linux => "linux",
        }
    }
}

/// Unified desktop error type.
#[derive(Debug, Error)]
pub enum DesktopError {
    #[error("invalid IPC channel: {0}")]
    InvalidIpcChannel(String),

    #[error("invalid protocol URL: {0}")]
    InvalidProtocolUrl(String),

    #[error("unsupported protocol scheme: {0}")]
    UnsupportedProtocolScheme(String),

    #[error("external URL is not on the allowlist: {0}")]
    DisallowedExternalUrl(String),

    #[error("main window is not available or has been destroyed")]
    WindowNotAvailable,

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("JSON serialization/deserialization error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("locale translation catalog not found: {0}")]
    LocaleNotFound(String),

    #[error("unsupported audio extension: {0}")]
    UnsupportedAudioExtension(String),

    #[error("audio file not found: {0}")]
    AudioFileNotFound(String),

    #[error("invalid window bounds: {0}")]
    InvalidBounds(String),

    #[error("could not find login shell for PATH injection")]
    ShellNotFound,

    #[error("could not find PATH in login shell environment")]
    PathNotFoundInEnv,

    #[error("invalid base64 image payload: {0}")]
    InvalidBase64(String),

    #[error("WebSocket protocol error: {0}")]
    WebSocket(String),

    #[error("IPC handler error (code {code}): {message}")]
    HandlerError { code: u32, message: String },
}

/// Error codes shared with CSDM main/preload/websocket handlers.
pub mod error_codes {
    pub const UNKNOWN_ERROR: u32 = 1;
    pub const NETWORK_ERROR: u32 = 2;
    pub const FILE_NOT_FOUND: u32 = 410;
    pub const ACCESS_DENIED: u32 = 423;
    pub const STEAM_API_FORBIDDEN: u32 = 1000;
    pub const STEAM_API_ERROR: u32 = 1001;
    pub const STEAM_API_TOO_MANY_REQUESTS: u32 = 1002;
    pub const INVALID_JSON: u32 = 4102;
}

/// Counter-Strike game identifier used by menu actions and preload calls.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Game {
    #[serde(rename = "CSGO")]
    Csgo,
    #[serde(rename = "CS2")]
    Cs2,
    #[serde(rename = "CS2LT")]
    Cs2LimitedTest,
}

impl Game {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Csgo => "CSGO",
            Self::Cs2 => "CS2",
            Self::Cs2LimitedTest => "CS2LT",
        }
    }
}

/// Direction of an Electron/Desktop IPC channel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum IpcDirection {
    /// Invoked from the renderer and handled by the main process.
    RendererToMain,
    /// Emitted from the main process to renderer listeners.
    MainToRenderer,
}

/// All 36 IPC channels between the main process and the renderer (`src/common/ipc-channel.ts`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum IpcChannel {
    #[serde(rename = "get-startup-arguments")]
    GetStartupArguments,
    #[serde(rename = "clear-startup-arguments")]
    ClearStartupArguments,
    #[serde(rename = "get-system-startup-behavior")]
    GetSystemStartupBehavior,
    #[serde(rename = "update-system-startup-behavior")]
    UpdateSystemStartupBehavior,
    #[serde(rename = "locale-changed")]
    LocaleChanged,
    #[serde(rename = "open-dem-file")]
    OpenDemFile,
    #[serde(rename = "open-settings")]
    OpenSettings,
    #[serde(rename = "toggle-settings-visibility")]
    ToggleSettingsVisibility,
    #[serde(rename = "toggle-about")]
    ShowAbout,
    #[serde(rename = "show-window")]
    ShowWindow,
    #[serde(rename = "reload-window")]
    ReloadWindow,
    #[serde(rename = "restart-app")]
    RestartApp,
    #[serde(rename = "browse-to-folder")]
    BrowseToFolder,
    #[serde(rename = "browse-to-file")]
    BrowseToFile,
    #[serde(rename = "show-title-bar-menu")]
    ShowTitleBarMenu,
    #[serde(rename = "minimize-window")]
    MinimizeWindow,
    #[serde(rename = "maximize-window")]
    MaximizeWindow,
    #[serde(rename = "un_maximize-window")]
    UnMaximizeWindow,
    #[serde(rename = "close-window")]
    CloseWindow,
    #[serde(rename = "window-close")]
    WindowClose,
    #[serde(rename = "is-window-maximized")]
    IsWindowMaximized,
    #[serde(rename = "window-un-maximized")]
    WindowUnMaximized,
    #[serde(rename = "window-maximized")]
    WindowMaximized,
    #[serde(rename = "show-save-dialog")]
    ShowSaveDialog,
    #[serde(rename = "show-open-dialog")]
    ShowOpenDialog,
    #[serde(rename = "can-go-back")]
    CanGoBack,
    #[serde(rename = "can-go-forward")]
    CanGoForward,
    #[serde(rename = "navigate-to-players")]
    NavigateToPlayers,
    #[serde(rename = "navigate-to-pending-downloads")]
    NavigateToPendingDownloads,
    #[serde(rename = "navigate-to-bans")]
    NavigateToBans,
    #[serde(rename = "has-update-ready-to-install")]
    HasUpdateReadyToInstall,
    #[serde(rename = "update-downloaded")]
    UpdateDownloaded,
    #[serde(rename = "install-update")]
    InstallUpdate,
    #[serde(rename = "toggle-auto-update")]
    ToggleAutoUpdate,
    #[serde(rename = "clear-clipboard")]
    ClearClipboard,
    #[serde(rename = "get-clipboard-text")]
    GetClipboardText,
}

impl IpcChannel {
    /// Complete list of all 36 defined IPC channels.
    pub const ALL: &'static [IpcChannel] = &[
        Self::GetStartupArguments,
        Self::ClearStartupArguments,
        Self::GetSystemStartupBehavior,
        Self::UpdateSystemStartupBehavior,
        Self::LocaleChanged,
        Self::OpenDemFile,
        Self::OpenSettings,
        Self::ToggleSettingsVisibility,
        Self::ShowAbout,
        Self::ShowWindow,
        Self::ReloadWindow,
        Self::RestartApp,
        Self::BrowseToFolder,
        Self::BrowseToFile,
        Self::ShowTitleBarMenu,
        Self::MinimizeWindow,
        Self::MaximizeWindow,
        Self::UnMaximizeWindow,
        Self::CloseWindow,
        Self::WindowClose,
        Self::IsWindowMaximized,
        Self::WindowUnMaximized,
        Self::WindowMaximized,
        Self::ShowSaveDialog,
        Self::ShowOpenDialog,
        Self::CanGoBack,
        Self::CanGoForward,
        Self::NavigateToPlayers,
        Self::NavigateToPendingDownloads,
        Self::NavigateToBans,
        Self::HasUpdateReadyToInstall,
        Self::UpdateDownloaded,
        Self::InstallUpdate,
        Self::ToggleAutoUpdate,
        Self::ClearClipboard,
        Self::GetClipboardText,
    ];

    /// Exact wire string name matching `IPCChannel` in TypeScript.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::GetStartupArguments => "get-startup-arguments",
            Self::ClearStartupArguments => "clear-startup-arguments",
            Self::GetSystemStartupBehavior => "get-system-startup-behavior",
            Self::UpdateSystemStartupBehavior => "update-system-startup-behavior",
            Self::LocaleChanged => "locale-changed",
            Self::OpenDemFile => "open-dem-file",
            Self::OpenSettings => "open-settings",
            Self::ToggleSettingsVisibility => "toggle-settings-visibility",
            Self::ShowAbout => "toggle-about",
            Self::ShowWindow => "show-window",
            Self::ReloadWindow => "reload-window",
            Self::RestartApp => "restart-app",
            Self::BrowseToFolder => "browse-to-folder",
            Self::BrowseToFile => "browse-to-file",
            Self::ShowTitleBarMenu => "show-title-bar-menu",
            Self::MinimizeWindow => "minimize-window",
            Self::MaximizeWindow => "maximize-window",
            Self::UnMaximizeWindow => "un_maximize-window",
            Self::CloseWindow => "close-window",
            Self::WindowClose => "window-close",
            Self::IsWindowMaximized => "is-window-maximized",
            Self::WindowUnMaximized => "window-un-maximized",
            Self::WindowMaximized => "window-maximized",
            Self::ShowSaveDialog => "show-save-dialog",
            Self::ShowOpenDialog => "show-open-dialog",
            Self::CanGoBack => "can-go-back",
            Self::CanGoForward => "can-go-forward",
            Self::NavigateToPlayers => "navigate-to-players",
            Self::NavigateToPendingDownloads => "navigate-to-pending-downloads",
            Self::NavigateToBans => "navigate-to-bans",
            Self::HasUpdateReadyToInstall => "has-update-ready-to-install",
            Self::UpdateDownloaded => "update-downloaded",
            Self::InstallUpdate => "install-update",
            Self::ToggleAutoUpdate => "toggle-auto-update",
            Self::ClearClipboard => "clear-clipboard",
            Self::GetClipboardText => "get-clipboard-text",
        }
    }

    /// Validate and parse an IPC channel name from its wire string.
    pub fn from_channel_name(name: &str) -> Result<Self, DesktopError> {
        Self::ALL
            .iter()
            .copied()
            .find(|c| c.as_str() == name)
            .ok_or_else(|| DesktopError::InvalidIpcChannel(name.to_string()))
    }

    /// Return whether `name` is a recognized IPC channel.
    pub fn is_valid_channel(name: &str) -> bool {
        Self::from_channel_name(name).is_ok()
    }

    /// Direction of traffic on this channel.
    pub const fn direction(self) -> IpcDirection {
        match self {
            Self::OpenDemFile
            | Self::OpenSettings
            | Self::ToggleSettingsVisibility
            | Self::ShowAbout
            | Self::WindowClose
            | Self::WindowUnMaximized
            | Self::WindowMaximized
            | Self::NavigateToPlayers
            | Self::NavigateToPendingDownloads
            | Self::NavigateToBans
            | Self::UpdateDownloaded => IpcDirection::MainToRenderer,
            _ => IpcDirection::RendererToMain,
        }
    }
}

/// Startup argument keys parsed from CLI argv and forwarded to the renderer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ArgumentName {
    #[serde(rename = "start-path")]
    StartPath,
    #[serde(rename = "demo-path")]
    DemoPath,
    #[serde(rename = "app-opened-at-login")]
    AppOpenedAtLogin,
}

impl ArgumentName {
    pub const ALL: &'static [ArgumentName] = &[
        Self::StartPath,
        Self::DemoPath,
        Self::AppOpenedAtLogin,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::StartPath => "start-path",
            Self::DemoPath => "demo-path",
            Self::AppOpenedAtLogin => "app-opened-at-login",
        }
    }
}

/// Key/value startup argument passed to the renderer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Argument {
    pub name: ArgumentName,
    pub value: String,
}

/// Valid initial renderer navigation paths (`src/common/argument/start-path.ts`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StartPath {
    Bans,
    Demos,
    Downloads,
    Matches,
    Players,
    Search,
    Settings,
    Teams,
}

impl StartPath {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Bans => "bans",
            Self::Demos => "demos",
            Self::Downloads => "downloads",
            Self::Matches => "matches",
            Self::Players => "players",
            Self::Search => "search",
            Self::Settings => "settings",
            Self::Teams => "teams",
        }
    }

    pub fn from_str_slug(value: &str) -> Option<Self> {
        match value.to_ascii_lowercase().as_str() {
            "bans" => Some(Self::Bans),
            "demos" => Some(Self::Demos),
            "downloads" => Some(Self::Downloads),
            "matches" => Some(Self::Matches),
            "players" => Some(Self::Players),
            "search" => Some(Self::Search),
            "settings" => Some(Self::Settings),
            "teams" => Some(Self::Teams),
            _ => None,
        }
    }
}

/// OS login autostart behavior (`src/common/types/startup-behavior.ts`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StartupBehavior {
    Minimized,
    On,
    Off,
}

impl StartupBehavior {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Minimized => "minimized",
            Self::On => "on",
            Self::Off => "off",
        }
    }
}

/// Screen or window dimensions (`src/common/types/size.ts`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Size {
    pub width: u32,
    pub height: u32,
}

/// Desktop window rectangle in logical screen pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct WindowBounds {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

impl WindowBounds {
    pub fn validate(&self, min_width: u32, min_height: u32) -> Result<(), DesktopError> {
        if self.width < min_width || self.height < min_height {
            return Err(DesktopError::InvalidBounds(format!(
                "window size {}x{} is smaller than minimum {}x{}",
                self.width, self.height, min_width, min_height
            )));
        }
        Ok(())
    }

    /// Clamp bounds to respect minimum dimensions and fit within a display rectangle.
    pub fn clamp_to_display(
        self,
        display: WindowBounds,
        min_width: u32,
        min_height: u32,
    ) -> WindowBounds {
        let max_w = display.width.max(min_width);
        let max_h = display.height.max(min_height);
        let width = self.width.clamp(min_width, max_w);
        let height = self.height.clamp(min_height, max_h);

        let max_x = display.x + (display.width as i32 - width as i32).max(0);
        let max_y = display.y + (display.height as i32 - height as i32).max(0);
        let x = self.x.clamp(display.x, max_x);
        let y = self.y.clamp(display.y, max_y);

        WindowBounds {
            x,
            y,
            width,
            height,
        }
    }
}

/// Window presentation state persisted across restarts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WindowDisplayMode {
    Normal,
    Maximized,
    Minimized,
    Fullscreen,
}

/// Serializable window state persisted for `windowStatePersistence: true`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PersistedWindowState {
    pub name: String,
    pub bounds: WindowBounds,
    pub display_mode: WindowDisplayMode,
    pub display_bounds: Option<WindowBounds>,
    pub updated_at: DateTime<Utc>,
}

/// Native menu item type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MenuItemType {
    Normal,
    Separator,
    Submenu,
}

/// Built-in Electron/native OS menu roles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MenuItemRole {
    Services,
    Hide,
    HideOthers,
    Unhide,
    Quit,
    Undo,
    Redo,
    Cut,
    Copy,
    Paste,
    PasteAndMatchStyle,
    Delete,
    SelectAll,
    Reload,
    ForceReload,
    #[serde(rename = "togglefullscreen")]
    ToggleFullScreen,
    ToggleDevTools,
    ResetZoom,
    ZoomIn,
    ZoomOut,
    Close,
    Minimize,
    Zoom,
    Front,
    Help,
}

/// Structured command executed when a menu item is clicked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum MenuAction {
    StartCounterStrike { game: Game },
    SendIpc { channel: IpcChannel },
    OpenExternalUrl { url: String },
    CloseActiveWindow,
    TileWindowLeft,
    TileWindowRight,
    ShowMainWindow,
    OpenSettings,
    QuitApp,
    CopyLink { url: String, title: String },
}

/// Serializable descriptor for application, tray, and context menu items.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MenuItemDescriptor {
    pub id: Option<String>,
    pub label: Option<String>,
    pub i18n_id: Option<String>,
    pub item_type: MenuItemType,
    pub role: Option<MenuItemRole>,
    pub accelerator: Option<String>,
    pub action: Option<MenuAction>,
    pub submenu: Vec<MenuItemDescriptor>,
}

impl MenuItemDescriptor {
    pub fn separator() -> Self {
        Self {
            id: None,
            label: None,
            i18n_id: None,
            item_type: MenuItemType::Separator,
            role: None,
            accelerator: None,
            action: None,
            submenu: Vec::new(),
        }
    }

    pub fn item(label: impl Into<String>, i18n_id: Option<&str>) -> Self {
        Self {
            id: None,
            label: Some(label.into()),
            i18n_id: i18n_id.map(str::to_string),
            item_type: MenuItemType::Normal,
            role: None,
            accelerator: None,
            action: None,
            submenu: Vec::new(),
        }
    }

    pub fn submenu(label: impl Into<String>, i18n_id: Option<&str>, items: Vec<Self>) -> Self {
        Self {
            id: None,
            label: Some(label.into()),
            i18n_id: i18n_id.map(str::to_string),
            item_type: MenuItemType::Submenu,
            role: None,
            accelerator: None,
            action: None,
            submenu: items,
        }
    }

    pub fn with_id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub fn with_role(mut self, role: MenuItemRole) -> Self {
        self.role = Some(role);
        self
    }

    pub fn with_accelerator(mut self, accelerator: impl Into<String>) -> Self {
        self.accelerator = Some(accelerator.into());
        self
    }

    pub fn with_action(mut self, action: MenuAction) -> Self {
        self.action = Some(action);
        self
    }
}

/// Click action associated with an OS desktop notification.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum NotificationClickAction {
    DownloadUpdate,
    NavigateToBans,
    NavigateToPendingDownloads,
}

/// OS desktop notification descriptor.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopNotification {
    pub title: String,
    pub body: String,
    pub click_action: Option<NotificationClickAction>,
    pub created_at: DateTime<Utc>,
}

/// Native file dialog filter entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileFilter {
    pub name: String,
    pub extensions: Vec<String>,
}

/// Save file dialog options matching Electron `SaveDialogOptions`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveDialogOptions {
    pub title: Option<String>,
    pub default_path: Option<String>,
    pub button_label: Option<String>,
    pub filters: Vec<FileFilter>,
}

/// Save file dialog return value matching Electron `SaveDialogReturnValue`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveDialogReturnValue {
    pub canceled: bool,
    pub file_path: Option<String>,
}

/// Open file dialog options matching Electron `OpenDialogOptions`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenDialogOptions {
    pub title: Option<String>,
    pub default_path: Option<String>,
    pub button_label: Option<String>,
    pub filters: Vec<FileFilter>,
    pub properties: Vec<String>,
}

/// Open file dialog return value matching Electron `OpenDialogReturnValue`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenDialogReturnValue {
    pub canceled: bool,
    pub file_paths: Vec<String>,
}

/// Message box severity matching Electron `MessageBoxOptions.type`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MessageBoxType {
    None,
    Info,
    Error,
    Question,
    Warning,
}

/// Native message box dialog descriptor.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MessageBoxOptions {
    pub kind: MessageBoxType,
    pub title: String,
    pub message: String,
}

/// Runtime platform metadata returned by `getAppInformation()`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInformation {
    pub platform: String,
    pub arch: String,
    pub os_version: String,
    pub electron_version: String,
    pub chrome_version: String,
}

/// Message names sent from the main process to the WebSocket daemon (`main-client-message-name.ts`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MainClientMessageName {
    #[serde(rename = "start-minimized-mode")]
    StartMinimizedMode,
    #[serde(rename = "start-counter-strike")]
    StartCounterStrike,
}

impl MainClientMessageName {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::StartMinimizedMode => "start-minimized-mode",
            Self::StartCounterStrike => "start-counter-strike",
        }
    }
}

/// Shared WebSocket server message names (`shared-server-message-name.ts`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SharedServerMessageName {
    #[serde(rename = "reply")]
    Reply,
    #[serde(rename = "reply-error")]
    ReplyError,
    #[serde(rename = "new-banned-accounts")]
    NewBannedAccounts,
    #[serde(rename = "new-banned-accounts-error")]
    NewBannedAccountsError,
}

impl SharedServerMessageName {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Reply => "reply",
            Self::ReplyError => "reply-error",
            Self::NewBannedAccounts => "new-banned-accounts",
            Self::NewBannedAccountsError => "new-banned-accounts-error",
        }
    }
}

/// Message names sent from the WebSocket server to the main desktop process (`main-server-message-name.ts`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum MainServerMessageName {
    #[serde(rename = "reply")]
    Reply,
    #[serde(rename = "reply-error")]
    ReplyError,
    #[serde(rename = "new-banned-accounts")]
    NewBannedAccounts,
    #[serde(rename = "new-banned-accounts-error")]
    NewBannedAccountsError,
    #[serde(rename = "download-valve-demo-started")]
    DownloadValveDemoStarted,
    #[serde(rename = "download-faceit-demo-started")]
    DownloadFaceitDemoStarted,
    #[serde(rename = "download-5eplay-demo-started")]
    Download5EPlayDemoStarted,
    #[serde(rename = "download-renown-demos-started")]
    DownloadRenownDemosStarted,
    #[serde(rename = "get-screen-size")]
    GetScreenSize,
}

impl MainServerMessageName {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Reply => "reply",
            Self::ReplyError => "reply-error",
            Self::NewBannedAccounts => "new-banned-accounts",
            Self::NewBannedAccountsError => "new-banned-accounts-error",
            Self::DownloadValveDemoStarted => "download-valve-demo-started",
            Self::DownloadFaceitDemoStarted => "download-faceit-demo-started",
            Self::Download5EPlayDemoStarted => "download-5eplay-demo-started",
            Self::DownloadRenownDemosStarted => "download-renown-demos-started",
            Self::GetScreenSize => "get-screen-size",
        }
    }

    pub fn from_message_name(name: &str) -> Option<Self> {
        match name {
            "reply" => Some(Self::Reply),
            "reply-error" => Some(Self::ReplyError),
            "new-banned-accounts" => Some(Self::NewBannedAccounts),
            "new-banned-accounts-error" => Some(Self::NewBannedAccountsError),
            "download-valve-demo-started" => Some(Self::DownloadValveDemoStarted),
            "download-faceit-demo-started" => Some(Self::DownloadFaceitDemoStarted),
            "download-5eplay-demo-started" => Some(Self::Download5EPlayDemoStarted),
            "download-renown-demos-started" => Some(Self::DownloadRenownDemosStarted),
            "get-screen-size" => Some(Self::GetScreenSize),
            _ => None,
        }
    }
}

/// Resolve the locale folder name (`src/common/get-locale-folder-name.ts`).
///
/// Regional variants `zh-CN`, `zh-TW`, and `pt-BR` are preserved in full; all other
/// locales collapse to their primary language subtag (e.g. `fr-FR` -> `fr`, `en-US` -> `en`).
pub fn get_locale_folder_name(locale: &str) -> String {
    const LOCALES_TO_PRESERVE: &[&str] = &["zh-CN", "zh-TW", "pt-BR"];
    if LOCALES_TO_PRESERVE.contains(&locale) {
        return locale.to_string();
    }
    locale
        .split(['-', '_'])
        .next()
        .filter(|s| !s.is_empty())
        .unwrap_or("en")
        .to_ascii_lowercase()
}

/// Pure-Rust Lingui-compatible translation catalog for the desktop main process.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct I18nCatalog {
    pub locale: String,
    pub messages: BTreeMap<String, String>,
}

impl Default for I18nCatalog {
    fn default() -> Self {
        Self::english_defaults()
    }
}

impl I18nCatalog {
    /// Create a catalog populated with the canonical English main-process strings.
    pub fn english_defaults() -> Self {
        let mut messages = BTreeMap::new();
        let pairs = [
            ("notification.downloadAvailable.title", "A new update is available!"),
            ("notification.downloadAvailable.body", "Click here to download it."),
            ("menu.startCounterStrikeGlobalOffensive", "Start CS:GO"),
            ("menu.about", "About"),
            ("menu.preferences", "Preferences"),
            ("menu.services", "Services"),
            ("menu.hide", "Hide CS:DM"),
            ("menu.hideOthers", "Hide Others"),
            ("menu.showAll", "Show All"),
            ("menu.quit", "Quit CS:DM"),
            ("menu.file", "File"),
            ("menu.startCounterStrike2", "Start CS2"),
            ("menu.edit", "Edit"),
            ("menu.undo", "Undo"),
            ("menu.redo", "Redo"),
            ("menu.cut", "Cut"),
            ("menu.copy", "Copy"),
            ("menu.paste", "Paste"),
            ("menu.pasteAndMatchStyle", "Paste and Match Style"),
            ("menu.delete", "Delete"),
            ("menu.selectAll", "Select All"),
            ("menu.view", "View"),
            ("menu.reload", "Reload"),
            ("menu.forceReload", "Force Reload"),
            ("menu.toggleFullScreen", "Toggle Full Screen"),
            ("menu.resetZoom", "Actual size"),
            ("menu.zoomIn", "Zoom In"),
            ("menu.zoomOut", "Zoom Out"),
            ("menu.window", "Window"),
            ("menu.close", "Close"),
            ("menu.minimize", "Minimize"),
            ("menu.zoom", "Zoom"),
            ("menu.tileWindowToLeftOfScreen", "Tile Window to Left of Screen"),
            ("menu.tileWindowToRightOfScreen", "Tile Window to Right of Screen"),
            ("menu.bringAllToFront", "Bring All to Front"),
            ("menu.documentation", "Documentation"),
            ("menu.help", "Help"),
            ("trayMenu.openApp", "Open CS:DM"),
            ("trayMenu.settings", "Settings"),
            ("trayMenu.quit", "Quit"),
            ("contextMenu.copyLink", "Copy link"),
            ("contextMenu.cut", "Cut"),
            ("contextMenu.copy", "Copy"),
            ("contextMenu.paste", "Paste"),
            ("contextMenu.delete", "Delete"),
            ("notification.bannedPlayers.title", "{playerCount} new banned players!"),
            ("notification.bannedPlayers.body", "Click to see players"),
            ("notification.downloading5EplayDemo.title", "Downloading 5Eplay demos"),
            ("notification.downloading5EplayDemo.message", "New 5Eplay demos are being downloaded, click here to show them"),
            ("notification.downloadingFaceitDemo.title", "Downloading FACEIT demos"),
            ("notification.downloadingFaceitDemo.message", "New FACEIT demos are being downloaded, click here to show them"),
            ("notification.downloadingRenownDemo.title", "Downloading Renown demos"),
            ("notification.downloadingRenownDemo.message", "New Renown demos are being downloaded, click here to show them"),
            ("notification.downloadingValveDemo.title", "Downloading Valve demos"),
            ("notification.downloadingValveDemo.message", "New Valve demos are being downloaded, click here to show them"),
            ("notification.steamApi.forbiddenError", "The Steam API returned a forbidden error"),
            ("notification.steamApi.tooManyRequestsError", "Steam API returned a 429 status code"),
            ("notification.steamApi.unknownError", "An error occurred while checking for new banned Steam accounts (code {errorCode})"),
            ("notification.steamApi.title", "Steam API error"),
        ];
        for (k, v) in pairs {
            messages.insert(k.to_string(), v.to_string());
        }
        Self {
            locale: "en".to_string(),
            messages,
        }
    }

    pub fn from_map(locale: impl Into<String>, messages: BTreeMap<String, String>) -> Self {
        Self {
            locale: locale.into(),
            messages,
        }
    }

    /// Translate message by `id`, falling back to `default_message`.
    pub fn t(&self, id: &str, default_message: &str) -> String {
        self.messages
            .get(id)
            .cloned()
            .unwrap_or_else(|| default_message.to_string())
    }

    /// Translate message by `id` and interpolate `{key}` placeholders.
    pub fn t_with_vars(&self, id: &str, default_message: &str, vars: &[(&str, &str)]) -> String {
        let mut rendered = self.t(id, default_message);
        for (key, value) in vars {
            rendered = rendered.replace(&format!("{{{key}}}"), value);
        }
        rendered
    }
}

/// Minimal desktop settings slice consumed by the main desktop process.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopRuntimeSettings {
    pub locale: String,
    pub theme: String,
    pub enable_hardware_acceleration: bool,
    pub auto_download_updates: bool,
    pub start_minimized_at_login: bool,
    pub settings_file_path: PathBuf,
    pub static_folder_path: PathBuf,
}

impl Default for DesktopRuntimeSettings {
    fn default() -> Self {
        Self {
            locale: "en".to_string(),
            theme: "dark".to_string(),
            enable_hardware_acceleration: true,
            auto_download_updates: true,
            start_minimized_at_login: false,
            settings_file_path: PathBuf::from("settings.json"),
            static_folder_path: PathBuf::from("static"),
        }
    }
}
