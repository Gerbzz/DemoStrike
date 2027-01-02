// Ported from: rust-candidate/upstream/cs-demo-manager/src/electron-main/register-main-process-listeners.ts

//! Registers and validates all main-process IPC `invoke` channel handlers.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::desktop::electron_main::auto_updater::AutoUpdaterController;
use crate::desktop::electron_main::window_manager::WindowManager;
use crate::desktop::types::{
    DesktopError, IpcChannel, IpcDirection, MessageBoxOptions, MessageBoxType, OpenDialogOptions,
    OpenDialogReturnValue, Platform, SaveDialogOptions, SaveDialogReturnValue, StartupBehavior,
};

/// Automatic file selection in Windows Explorer requires backslashes (`\`) rather than `/`.
pub fn sanitize_path_for_file_selection(path: &str, platform: Platform) -> String {
    if platform.is_windows() {
        path.replace('/', "\\")
    } else {
        path.to_string()
    }
}

/// Prepare a folder path for `shell.openPath` by appending a trailing separator so that a folder
/// named `csgo` next to `csgo.exe` opens the folder instead of launching the executable.
pub fn prepare_browse_to_folder_path(folder_path: &str, platform: Platform) -> String {
    let with_slash = format!("{folder_path}/");
    sanitize_path_for_file_selection(&with_slash, platform)
}

/// Recorded OS shell/app/dialog side effect triggered by a main-process IPC handler.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum MainProcessHostEffect {
    ShowItemInFolder { path: String },
    OpenFolderPath { path: String },
    ShowMessageBox(MessageBoxOptions),
    RelaunchAndExit,
    ShowSaveDialog(SaveDialogOptions),
    ShowOpenDialog(OpenDialogOptions),
    ShowTitleBarMenu,
    LocaleChanged { locale: String },
}

/// Pure-Rust main-process IPC registry and dispatcher ported from `register-main-process-listeners.ts`.
#[derive(Debug, Clone)]
pub struct MainProcessIpcRegistry {
    pub platform: Platform,
    pub is_dev: bool,
    pub registered_channels: BTreeSet<IpcChannel>,
    pub clipboard_text: String,
    pub startup_behavior: StartupBehavior,
    pub host_effects: Vec<MainProcessHostEffect>,
    pub next_save_dialog_result: SaveDialogReturnValue,
    pub next_open_dialog_result: OpenDialogReturnValue,
}

impl MainProcessIpcRegistry {
    /// Register all main-process IPC handlers matching `register-main-process-listeners.ts`,
    /// `auto-updater.ts`, `create-application-menu.ts`, and `main.ts`.
    pub fn register_default(platform: Platform, is_dev: bool) -> Self {
        let mut registered = BTreeSet::new();
        for &channel in IpcChannel::ALL {
            if channel.direction() == IpcDirection::RendererToMain {
                registered.insert(channel);
            }
        }
        Self {
            platform,
            is_dev,
            registered_channels: registered,
            clipboard_text: String::new(),
            startup_behavior: StartupBehavior::Off,
            host_effects: Vec::new(),
            next_save_dialog_result: SaveDialogReturnValue {
                canceled: true,
                file_path: None,
            },
            next_open_dialog_result: OpenDialogReturnValue {
                canceled: true,
                file_paths: Vec::new(),
            },
        }
    }

    /// Validate that `channel_name` is a known `RendererToMain` channel registered on the main process.
    pub fn validate_invoke_channel(&self, channel_name: &str) -> Result<IpcChannel, DesktopError> {
        let channel = IpcChannel::from_channel_name(channel_name)?;
        if channel.direction() != IpcDirection::RendererToMain {
            return Err(DesktopError::InvalidIpcChannel(format!(
                "channel '{channel_name}' is main-to-renderer event only and cannot be invoked"
            )));
        }
        if !self.registered_channels.contains(&channel) {
            return Err(DesktopError::InvalidIpcChannel(format!(
                "channel '{channel_name}' has no registered main-process handler"
            )));
        }
        Ok(channel)
    }

    /// Invoke a validated main-process IPC channel with JSON `payload`.
    pub fn invoke(
        &mut self,
        channel_name: &str,
        payload: Value,
        window_manager: &mut WindowManager,
        auto_updater: &mut AutoUpdaterController,
    ) -> Result<Value, DesktopError> {
        let channel = self.validate_invoke_channel(channel_name)?;
        match channel {
            IpcChannel::BrowseToFile => {
                let raw_path = payload.as_str().ok_or_else(|| {
                    DesktopError::HandlerError {
                        code: 1,
                        message: "browse-to-file requires a string path".to_string(),
                    }
                })?;
                let sanitized = sanitize_path_for_file_selection(raw_path, self.platform);
                self.host_effects
                    .push(MainProcessHostEffect::ShowItemInFolder { path: sanitized });
                Ok(Value::Null)
            }
            IpcChannel::BrowseToFolder => {
                let raw_path = payload.as_str().ok_or_else(|| {
                    DesktopError::HandlerError {
                        code: 1,
                        message: "browse-to-folder requires a string folderPath".to_string(),
                    }
                })?;
                let prepared = prepare_browse_to_folder_path(raw_path, self.platform);
                self.host_effects
                    .push(MainProcessHostEffect::OpenFolderPath { path: prepared });
                Ok(Value::Null)
            }
            IpcChannel::ReloadWindow => {
                if let Some(win) = window_manager.get_main_window_mut() {
                    if !win.is_destroyed() {
                        win.reload();
                    }
                }
                Ok(Value::Null)
            }
            IpcChannel::RestartApp => {
                if self.is_dev {
                    if window_manager
                        .get_main_window()
                        .is_some_and(|w| !w.is_destroyed())
                    {
                        self.host_effects.push(MainProcessHostEffect::ShowMessageBox(
                            MessageBoxOptions {
                                kind: MessageBoxType::Warning,
                                title: "Warning".to_string(),
                                message: "You are running in development mode. You need to manually restart the app.".to_string(),
                            },
                        ));
                    }
                } else {
                    self.host_effects.push(MainProcessHostEffect::RelaunchAndExit);
                }
                Ok(Value::Null)
            }
            IpcChannel::GetStartupArguments => {
                Ok(serde_json::to_value(window_manager.get_startup_arguments())?)
            }
            IpcChannel::ClearStartupArguments => {
                window_manager.clear_startup_arguments();
                Ok(Value::Null)
            }
            IpcChannel::ShowWindow => {
                if let Some(win) = window_manager.get_main_window_mut() {
                    if !win.is_destroyed() {
                        win.show();
                    }
                }
                Ok(Value::Null)
            }
            IpcChannel::MinimizeWindow => {
                if let Some(win) = window_manager.get_main_window_mut() {
                    if !win.is_destroyed() {
                        win.minimize();
                    }
                }
                Ok(Value::Null)
            }
            IpcChannel::MaximizeWindow => {
                if let Some(win) = window_manager.get_main_window_mut() {
                    if !win.is_destroyed() {
                        win.maximize();
                    }
                }
                Ok(Value::Null)
            }
            IpcChannel::UnMaximizeWindow => {
                if let Some(win) = window_manager.get_main_window_mut() {
                    if !win.is_destroyed() {
                        win.unmaximize();
                    }
                }
                Ok(Value::Null)
            }
            IpcChannel::CloseWindow => {
                if let Some(win) = window_manager.get_main_window_mut() {
                    if !win.is_destroyed() {
                        win.close();
                    }
                }
                Ok(Value::Null)
            }
            IpcChannel::IsWindowMaximized => {
                let maximized = window_manager
                    .get_main_window()
                    .is_some_and(|w| !w.is_destroyed() && w.is_maximized());
                Ok(json!(maximized))
            }
            IpcChannel::ShowSaveDialog => {
                let options: SaveDialogOptions = if payload.is_null() {
                    SaveDialogOptions::default()
                } else {
                    serde_json::from_value(payload)?
                };
                let _ = window_manager.get_or_create_main_window();
                self.host_effects
                    .push(MainProcessHostEffect::ShowSaveDialog(options));
                Ok(serde_json::to_value(&self.next_save_dialog_result)?)
            }
            IpcChannel::ShowOpenDialog => {
                let options: OpenDialogOptions = if payload.is_null() {
                    OpenDialogOptions::default()
                } else {
                    serde_json::from_value(payload)?
                };
                let _ = window_manager.get_or_create_main_window();
                self.host_effects
                    .push(MainProcessHostEffect::ShowOpenDialog(options));
                Ok(serde_json::to_value(&self.next_open_dialog_result)?)
            }
            IpcChannel::CanGoBack => {
                let can_back = window_manager
                    .get_main_window()
                    .is_some_and(|w| !w.is_destroyed() && w.navigation_history.can_go_back());
                Ok(json!(can_back))
            }
            IpcChannel::CanGoForward => {
                let can_fwd = window_manager
                    .get_main_window()
                    .is_some_and(|w| !w.is_destroyed() && w.navigation_history.can_go_forward());
                Ok(json!(can_fwd))
            }
            IpcChannel::GetSystemStartupBehavior => {
                let effective = if self.is_dev {
                    StartupBehavior::Off
                } else {
                    self.startup_behavior
                };
                Ok(serde_json::to_value(effective)?)
            }
            IpcChannel::UpdateSystemStartupBehavior => {
                let behavior: StartupBehavior = serde_json::from_value(payload)?;
                if !self.is_dev {
                    self.startup_behavior = behavior;
                }
                Ok(Value::Null)
            }
            IpcChannel::ClearClipboard => {
                self.clipboard_text.clear();
                Ok(Value::Null)
            }
            IpcChannel::GetClipboardText => Ok(json!(self.clipboard_text)),
            IpcChannel::InstallUpdate => {
                auto_updater.quit_and_install();
                Ok(Value::Null)
            }
            IpcChannel::HasUpdateReadyToInstall => {
                Ok(json!(auto_updater.has_update_ready_to_install()))
            }
            IpcChannel::ToggleAutoUpdate => {
                let is_enabled = payload.as_bool().ok_or_else(|| DesktopError::HandlerError {
                    code: 1,
                    message: "toggle-auto-update requires a boolean".to_string(),
                })?;
                auto_updater.toggle_auto_update(is_enabled);
                Ok(Value::Null)
            }
            IpcChannel::ShowTitleBarMenu => {
                self.host_effects
                    .push(MainProcessHostEffect::ShowTitleBarMenu);
                Ok(Value::Null)
            }
            IpcChannel::LocaleChanged => {
                let locale = payload.as_str().ok_or_else(|| DesktopError::HandlerError {
                    code: 1,
                    message: "locale-changed requires a locale string".to_string(),
                })?;
                self.host_effects.push(MainProcessHostEffect::LocaleChanged {
                    locale: locale.to_string(),
                });
                Ok(Value::Null)
            }
            _ => Err(DesktopError::InvalidIpcChannel(channel.as_str().to_string())),
        }
    }
}
