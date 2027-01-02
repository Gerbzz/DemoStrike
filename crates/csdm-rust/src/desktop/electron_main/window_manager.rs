// Ported from: rust-candidate/upstream/cs-demo-manager/src/electron-main/window-manager.ts

//! Main desktop window lifecycle, bounds persistence, startup arguments, navigation history,
//! and external URL allowlist enforcement.

use std::fs;
use std::path::Path;

use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::desktop::electron_main::get_argument_value_from_array::get_argument_value_from_array;
use crate::desktop::types::{
    Argument, ArgumentName, DesktopError, IpcChannel, PersistedWindowState, WindowBounds,
    WindowDisplayMode,
};

pub const MAIN_WINDOW_NAME: &str = "main";
pub const DEFAULT_WINDOW_WIDTH: u32 = 1024;
pub const DEFAULT_WINDOW_HEIGHT: u32 = 768;
pub const MIN_WINDOW_WIDTH: u32 = 500;
pub const MIN_WINDOW_HEIGHT: u32 = 400;
pub const DEFAULT_WINDOW_BACKGROUND_COLOR: &str = "#000";
pub const DEFAULT_TITLE_BAR_STYLE: &str = "hiddenInset";

/// Exact external website URL prefixes permitted to open in the user's system browser.
pub const ALLOWED_EXTERNAL_WEBSITES: &[&str] = &[
    "https://cs-demo-manager.com/",
    "https://github.com/",
    "https://steamcommunity.com/",
    "https://ffmpeg.org/",
    "http://www.virtualdub.org/",
    "https://www.faceit.com/",
    "https://support.apple.com/",
    "https://www.advancedfx.org/",
    "https://docs.faceit.com/",
    "https://discord.com/",
    "https://www.5eplay.com/",
    "https://arena.5eplay.com/",
    "https://renown.gg/",
    "https://esplay.com/",
    "https://leetify.com/",
    "https://date-fns.org/",
    "https://wikipedia.org/",
];

/// Window open handler disposition matching Electron's `setWindowOpenHandler`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WindowOpenAction {
    Deny,
}

/// Result of evaluating a renderer `window.open(url)` request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WindowOpenDecision {
    pub action: WindowOpenAction,
    pub opened_externally: Option<String>,
}

/// Browser window creation preferences mirroring `BrowserWindow` options in `window-manager.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MainWindowConfig {
    pub name: String,
    pub window_state_persistence: bool,
    pub width: u32,
    pub height: u32,
    pub min_width: u32,
    pub min_height: u32,
    pub frame: bool,
    pub title_bar_style: String,
    pub show_immediately: bool,
    pub background_color: String,
    pub preload_path: String,
    pub sandbox: bool,
    pub web_security: bool,
    pub is_dev: bool,
    pub dev_server_url: Option<String>,
}

impl MainWindowConfig {
    pub fn for_mode(is_dev: bool, app_path: &str, dev_server_url: Option<String>) -> Self {
        let preload_path = if app_path.is_empty() {
            "preload.js".to_string()
        } else {
            format!("{}/preload.js", app_path.trim_end_matches(['/', '\\']))
        };
        Self {
            name: MAIN_WINDOW_NAME.to_string(),
            window_state_persistence: true,
            width: DEFAULT_WINDOW_WIDTH,
            height: DEFAULT_WINDOW_HEIGHT,
            min_width: MIN_WINDOW_WIDTH,
            min_height: MIN_WINDOW_HEIGHT,
            frame: false,
            title_bar_style: DEFAULT_TITLE_BAR_STYLE.to_string(),
            show_immediately: is_dev,
            background_color: DEFAULT_WINDOW_BACKGROUND_COLOR.to_string(),
            preload_path,
            sandbox: false,
            web_security: !is_dev,
            is_dev,
            dev_server_url,
        }
    }
}

/// Navigation history stack backing `canGoBack` / `canGoForward`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NavigationHistory {
    entries: Vec<String>,
    current_index: Option<usize>,
}

impl NavigationHistory {
    pub fn push(&mut self, url: impl Into<String>) {
        if let Some(idx) = self.current_index {
            self.entries.truncate(idx + 1);
        }
        self.entries.push(url.into());
        self.current_index = Some(self.entries.len() - 1);
    }

    pub fn can_go_back(&self) -> bool {
        self.current_index.is_some_and(|idx| idx > 0)
    }

    pub fn can_go_forward(&self) -> bool {
        self.current_index
            .is_some_and(|idx| idx + 1 < self.entries.len())
    }

    pub fn go_back(&mut self) -> Option<&str> {
        if let Some(idx) = self.current_index.filter(|&i| i > 0) {
            self.current_index = Some(idx - 1);
            self.entries.get(idx - 1).map(String::as_str)
        } else {
            None
        }
    }

    pub fn go_forward(&mut self) -> Option<&str> {
        if let Some(idx) = self.current_index.filter(|&i| i + 1 < self.entries.len()) {
            self.current_index = Some(idx + 1);
            self.entries.get(idx + 1).map(String::as_str)
        } else {
            None
        }
    }

    pub fn current(&self) -> Option<&str> {
        self.current_index
            .and_then(|idx| self.entries.get(idx))
            .map(String::as_str)
    }
}

/// Emitted IPC message recorded on the main window's webContents outbox.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SentIpcMessage {
    pub channel: IpcChannel,
    pub payload: Value,
}

/// Pure-Rust representation of the main desktop window and its runtime state.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MainWindow {
    pub config: MainWindowConfig,
    pub bounds: WindowBounds,
    pub display_mode: WindowDisplayMode,
    pub visible: bool,
    pub focused: bool,
    pub destroyed: bool,
    pub dev_tools_open: bool,
    pub loaded_target: String,
    pub reload_count: u32,
    pub context_menu_attached: bool,
    pub navigation_history: NavigationHistory,
    pub sent_messages: Vec<SentIpcMessage>,
}

impl MainWindow {
    pub fn new(config: MainWindowConfig, initial_bounds: Option<WindowBounds>) -> Self {
        let bounds = initial_bounds.unwrap_or(WindowBounds {
            x: 0,
            y: 0,
            width: config.width,
            height: config.height,
        });
        let loaded_target = if config.is_dev {
            config
                .dev_server_url
                .clone()
                .unwrap_or_else(|| "http://127.0.0.1:1420".to_string())
        } else {
            "index.html".to_string()
        };
        let mut navigation_history = NavigationHistory::default();
        navigation_history.push(loaded_target.clone());

        Self {
            visible: config.show_immediately,
            focused: config.show_immediately,
            destroyed: false,
            dev_tools_open: config.is_dev,
            loaded_target,
            reload_count: 0,
            context_menu_attached: true,
            display_mode: WindowDisplayMode::Normal,
            bounds,
            config,
            navigation_history,
            sent_messages: Vec::new(),
        }
    }

    pub fn is_destroyed(&self) -> bool {
        self.destroyed
    }

    pub fn is_focused(&self) -> bool {
        !self.destroyed && self.visible && self.focused
    }

    pub fn is_maximized(&self) -> bool {
        !self.destroyed && self.display_mode == WindowDisplayMode::Maximized
    }

    pub fn send_ipc(&mut self, channel: IpcChannel, payload: Value) {
        if !self.destroyed {
            self.sent_messages.push(SentIpcMessage { channel, payload });
        }
    }

    pub fn show(&mut self) {
        if !self.destroyed {
            self.visible = true;
            if self.display_mode == WindowDisplayMode::Minimized {
                self.display_mode = WindowDisplayMode::Normal;
            }
        }
    }

    pub fn focus(&mut self) {
        if !self.destroyed {
            self.visible = true;
            self.focused = true;
        }
    }

    pub fn blur(&mut self) {
        self.focused = false;
    }

    pub fn minimize(&mut self) {
        if !self.destroyed {
            self.display_mode = WindowDisplayMode::Minimized;
            self.focused = false;
        }
    }

    pub fn maximize(&mut self) {
        if !self.destroyed {
            self.display_mode = WindowDisplayMode::Maximized;
            self.send_ipc(IpcChannel::WindowMaximized, Value::Null);
        }
    }

    pub fn unmaximize(&mut self) {
        if !self.destroyed {
            self.display_mode = WindowDisplayMode::Normal;
            self.send_ipc(IpcChannel::WindowUnMaximized, Value::Null);
        }
    }

    pub fn reload(&mut self) {
        if !self.destroyed {
            self.reload_count += 1;
        }
    }

    pub fn close(&mut self) {
        if !self.destroyed {
            self.send_ipc(IpcChannel::WindowClose, Value::Null);
            self.visible = false;
            self.focused = false;
            self.destroyed = true;
        }
    }

    pub fn set_bounds(&mut self, bounds: WindowBounds) -> Result<(), DesktopError> {
        bounds.validate(self.config.min_width, self.config.min_height)?;
        self.bounds = bounds;
        Ok(())
    }

    pub fn to_persisted_state(&self, display_bounds: Option<WindowBounds>) -> PersistedWindowState {
        PersistedWindowState {
            name: self.config.name.clone(),
            bounds: self.bounds,
            display_mode: self.display_mode,
            display_bounds,
            updated_at: Utc::now(),
        }
    }
}

/// JSON file persistence helper for `windowStatePersistence: true`.
pub struct WindowStateStore;

impl WindowStateStore {
    /// Save window bounds and display mode to `path` as pretty-printed JSON.
    pub fn save(path: &Path, state: &PersistedWindowState) -> Result<(), DesktopError> {
        state.bounds.validate(MIN_WINDOW_WIDTH, MIN_WINDOW_HEIGHT)?;
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)?;
            }
        }
        let encoded = serde_json::to_string_pretty(state)?;
        fs::write(path, encoded)?;
        Ok(())
    }

    /// Load persisted window state from `path` and clamp its bounds into `current_display` when provided.
    pub fn load(
        path: &Path,
        current_display: Option<WindowBounds>,
    ) -> Result<Option<PersistedWindowState>, DesktopError> {
        if !path.exists() {
            return Ok(None);
        }
        let raw = fs::read_to_string(path)?;
        let mut state: PersistedWindowState = serde_json::from_str(&raw)?;
        if let Some(display) = current_display {
            state.bounds =
                state
                    .bounds
                    .clamp_to_display(display, MIN_WINDOW_WIDTH, MIN_WINDOW_HEIGHT);
            state.display_bounds = Some(display);
        } else {
            state.bounds.width = state.bounds.width.max(MIN_WINDOW_WIDTH);
            state.bounds.height = state.bounds.height.max(MIN_WINDOW_HEIGHT);
        }
        Ok(Some(state))
    }
}

/// Pure-Rust port of `WindowManager` (`src/electron-main/window-manager.ts`).
#[derive(Debug, Clone)]
pub struct WindowManager {
    main_window: Option<MainWindow>,
    startup_arguments: Vec<Argument>,
    window_config: MainWindowConfig,
    persisted_state: Option<PersistedWindowState>,
    external_urls_opened: Vec<String>,
    dock_visible: bool,
}

impl Default for WindowManager {
    fn default() -> Self {
        Self::new(&[], MainWindowConfig::for_mode(false, "", None))
    }
}

impl WindowManager {
    /// Initialize `WindowManager`, extracting known [`ArgumentName`] flags from `argv`.
    pub fn new(argv: &[String], window_config: MainWindowConfig) -> Self {
        let mut startup_arguments = Vec::new();
        for &argument_name in ArgumentName::ALL {
            if let Some(value) = get_argument_value_from_array(argv, argument_name.as_str()) {
                startup_arguments.push(Argument {
                    name: argument_name,
                    value,
                });
            }
        }

        Self {
            main_window: None,
            startup_arguments,
            window_config,
            persisted_state: None,
            external_urls_opened: Vec::new(),
            dock_visible: true,
        }
    }

    pub fn get_startup_arguments(&self) -> &[Argument] {
        &self.startup_arguments
    }

    pub fn clear_startup_arguments(&mut self) {
        self.startup_arguments.clear();
    }

    pub fn set_startup_argument(&mut self, name: ArgumentName, value: impl Into<String>) {
        let value = value.into();
        if let Some(existing) = self.startup_arguments.iter_mut().find(|arg| arg.name == name) {
            existing.value = value;
        } else {
            self.startup_arguments.push(Argument { name, value });
        }
    }

    pub fn get_main_window(&self) -> Option<&MainWindow> {
        self.main_window.as_ref()
    }

    pub fn get_main_window_mut(&mut self) -> Option<&mut MainWindow> {
        self.main_window.as_mut()
    }

    pub fn get_or_create_main_window(&mut self) -> &mut MainWindow {
        let needs_create = match &self.main_window {
            Some(win) => win.is_destroyed(),
            None => true,
        };
        if needs_create {
            let initial_bounds = self.persisted_state.as_ref().map(|s| s.bounds);
            let mut window = MainWindow::new(self.window_config.clone(), initial_bounds);
            if let Some(ref persisted) = self.persisted_state {
                window.display_mode = persisted.display_mode;
            }
            // In production mode, ready-to-show transitions the window to visible.
            window.show();
            self.dock_visible = true;
            self.main_window = Some(window);
        }
        self.main_window.as_mut().expect("main window just created")
    }

    /// Check if `url` starts with one of the 17 allowlisted external websites.
    pub fn is_allowed_url(url: &str) -> bool {
        ALLOWED_EXTERNAL_WEBSITES
            .iter()
            .any(|website| url.starts_with(website))
    }

    /// Handle a renderer `window.open(url)` request (always denies in-app popup; opens externally if allowed).
    pub fn handle_window_open(&mut self, url: &str) -> WindowOpenDecision {
        let opened_externally = if Self::is_allowed_url(url) {
            self.external_urls_opened.push(url.to_string());
            Some(url.to_string())
        } else {
            None
        };
        WindowOpenDecision {
            action: WindowOpenAction::Deny,
            opened_externally,
        }
    }

    pub fn external_urls_opened(&self) -> &[String] {
        &self.external_urls_opened
    }

    pub fn set_dock_visible(&mut self, visible: bool) {
        self.dock_visible = visible;
    }

    pub fn is_dock_visible(&self) -> bool {
        self.dock_visible
    }

    /// Persist the active window's bounds & display mode to `state_path`.
    pub fn save_window_state(
        &mut self,
        state_path: &Path,
        display_bounds: Option<WindowBounds>,
    ) -> Result<PersistedWindowState, DesktopError> {
        let window = self
            .main_window
            .as_ref()
            .filter(|w| !w.is_destroyed())
            .ok_or(DesktopError::WindowNotAvailable)?;
        let persisted = window.to_persisted_state(display_bounds);
        WindowStateStore::save(state_path, &persisted)?;
        self.persisted_state = Some(persisted.clone());
        Ok(persisted)
    }

    /// Load previously persisted bounds & display mode from `state_path`.
    pub fn load_window_state(
        &mut self,
        state_path: &Path,
        current_display: Option<WindowBounds>,
    ) -> Result<Option<PersistedWindowState>, DesktopError> {
        let loaded = WindowStateStore::load(state_path, current_display)?;
        self.persisted_state = loaded.clone();
        if let (Some(state), Some(win)) = (&loaded, self.main_window.as_mut()) {
            if !win.is_destroyed() {
                win.bounds = state.bounds;
                win.display_mode = state.display_mode;
            }
        }
        Ok(loaded)
    }
}
