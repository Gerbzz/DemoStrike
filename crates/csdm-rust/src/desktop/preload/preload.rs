// Ported from: rust-candidate/upstream/cs-demo-manager/src/preload/preload.ts

//! Renderer preload API surface (`window.csdm`) bridging IPC invocations, event subscriptions,
//! changelog sentinel detection, filesystem utilities, and error-to-PreloadResult translation.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::desktop::electron_main::auto_updater::AutoUpdaterController;
use crate::desktop::electron_main::register_main_process_listeners::MainProcessIpcRegistry;
use crate::desktop::electron_main::window_manager::WindowManager;
use crate::desktop::preload::preload_result::PreloadResult;
use crate::desktop::types::{
    AppInformation, Argument, DesktopError, IpcChannel, IpcDirection, OpenDialogOptions,
    OpenDialogReturnValue, Platform, SaveDialogOptions, SaveDialogReturnValue, StartupBehavior,
    error_codes,
};

/// Process identifier set by `preload.ts` (`process.env.PROCESS_NAME = 'renderer'`).
pub const RENDERER_PROCESS_NAME: &str = "renderer";

/// Main-world global key exposed via `contextBridge.exposeInMainWorld('csdm', api)`.
pub const PRELOAD_GLOBAL_KEY: &str = "csdm";

/// Complete manifest of every property/method exposed on `window.csdm` by `preload.ts`.
pub const PRELOAD_API_MEMBERS: &[&str] = &[
    "logger",
    "ADDITIONAL_ARGUMENTS",
    "WEB_SOCKET_SERVER_PORT",
    "IMAGES_FOLDER_PATH",
    "embeddedDatabaseFolderPath",
    "embeddedDatabaseLogFilePath",
    "getAppInformation",
    "getStartupArguments",
    "clearStartupArguments",
    "getTheme",
    "getSystemStartupBehavior",
    "updateSystemStartupBehavior",
    "getHlaeExecutablePath",
    "getFfmpegExecutablePath",
    "getVirtualDubExecutablePath",
    "platform",
    "isMac",
    "isWindows",
    "isLinux",
    "unknownImageFilePath",
    "getCameraPreviewBase64",
    "getMapRadarBase64",
    "getMapLowerRadarBase64",
    "getMapThumbnailBase64",
    "getImageInformation",
    "parseSettingsFile",
    "updateSettings",
    "resetSettings",
    "writeTableState",
    "readTableState",
    "getDefaultPlayerAvatar",
    "getRankImageSrc",
    "getPremierRankImageSrc",
    "pathExists",
    "getPathDirectoryName",
    "getPathBasename",
    "elementToImage",
    "readImageFile",
    "writeJsonFile",
    "showMainWindow",
    "localeChanged",
    "isWindowMaximized",
    "maximizeWindow",
    "unMaximizeWindow",
    "closeWindow",
    "minimizeWindow",
    "onWindowClose",
    "onWindowMaximized",
    "onWindowUnMaximized",
    "onOpenDemoFile",
    "showTitleBarMenu",
    "canGoBack",
    "canGoForward",
    "onOpenSettings",
    "onToggleSettingsVisibility",
    "onShowAbout",
    "reloadWindow",
    "restartApp",
    "showSaveDialog",
    "showOpenDialog",
    "browseToFolder",
    "browseToFile",
    "onNavigateToPendingDownloads",
    "onNavigateToBans",
    "onUpdateDownloaded",
    "hasUpdateReadyToInstall",
    "installUpdate",
    "toggleAutoDownloadUpdates",
    "shouldShowChangelog",
    "getWebFilePath",
    "getDemoAudioFilePath",
    "getDemoAudioData",
    "getCounterStrikeLogFilePath",
    "clearClipboard",
    "getClipboardText",
];

/// Static environment properties exposed on `window.csdm`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PreloadEnvironment {
    pub additional_arguments: Vec<String>,
    pub web_socket_server_port: u16,
    pub static_folder_path: PathBuf,
    pub images_folder_path: PathBuf,
    pub embedded_database_folder_path: PathBuf,
    pub embedded_database_log_file_path: PathBuf,
    pub unknown_image_file_path: PathBuf,
    pub platform: Platform,
    pub is_mac: bool,
    pub is_windows: bool,
    pub is_linux: bool,
    pub app_information: AppInformation,
}

impl PreloadEnvironment {
    pub fn new(
        platform: Platform,
        web_socket_server_port: u16,
        static_folder_path: PathBuf,
        embedded_db_folder: PathBuf,
        additional_arguments: Vec<String>,
    ) -> Self {
        let images_folder_path = static_folder_path.join("images");
        let unknown_image_file_path = images_folder_path.join("unknown.png");
        let embedded_database_log_file_path = embedded_db_folder.join("postgresql.log");
        Self {
            additional_arguments,
            web_socket_server_port,
            static_folder_path,
            images_folder_path,
            embedded_database_folder_path: embedded_db_folder,
            embedded_database_log_file_path,
            unknown_image_file_path,
            platform,
            is_mac: platform.is_mac(),
            is_windows: platform.is_windows(),
            is_linux: platform.is_linux(),
            app_information: AppInformation {
                platform: platform.node_platform_str().to_string(),
                arch: std::env::consts::ARCH.to_string(),
                os_version: std::env::consts::OS.to_string(),
                electron_version: "45.3.0".to_string(),
                chrome_version: "152".to_string(),
            },
        }
    }
}

/// Pure-Rust implementation of the `window.csdm` preload bridge (`src/preload/preload.ts`).
#[derive(Debug, Clone)]
pub struct PreloadBridge {
    pub env: PreloadEnvironment,
    next_subscription_id: u64,
    subscriptions: BTreeMap<IpcChannel, Vec<u64>>,
}

impl PreloadBridge {
    pub fn new(env: PreloadEnvironment) -> Self {
        Self {
            env,
            next_subscription_id: 1,
            subscriptions: BTreeMap::new(),
        }
    }

    /// Map a [`DesktopError`] into a structured [`PreloadResult::Error`].
    pub fn handle_error<T>(error: &DesktopError) -> PreloadResult<T> {
        let code = match error {
            DesktopError::Io(io_err) if io_err.kind() == std::io::ErrorKind::NotFound => {
                error_codes::FILE_NOT_FOUND
            }
            DesktopError::Io(io_err) if io_err.kind() == std::io::ErrorKind::PermissionDenied => {
                error_codes::ACCESS_DENIED
            }
            DesktopError::Json(_) => error_codes::INVALID_JSON,
            DesktopError::HandlerError { code, .. } => *code,
            _ => error_codes::UNKNOWN_ERROR,
        };
        PreloadResult::err(code)
    }

    /// Port of `getDefaultPlayerAvatar()`.
    pub fn get_default_player_avatar(&self) -> String {
        let avatar_path = self.env.images_folder_path.join("avatar.jpg");
        format!("file://{}", avatar_path.to_string_lossy())
    }

    /// Port of `pathExists(path)`.
    pub fn path_exists(&self, path: &Path) -> bool {
        path.exists()
    }

    /// Port of `getPathDirectoryName(filePath)`.
    pub fn get_path_directory_name(file_path: &str) -> String {
        Path::new(file_path)
            .parent()
            .map(|p| p.to_string_lossy().into_owned())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| ".".to_string())
    }

    /// Port of `getPathBasename(filePath)`.
    pub fn get_path_basename(file_path: &str) -> String {
        Path::new(file_path)
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default()
    }

    /// Port of `writeJsonFile(filePath, data)` returning `PreloadResult<bool>`.
    pub fn write_json_file(&self, file_path: &Path, data: &Value) -> PreloadResult<bool> {
        let res: Result<(), DesktopError> = (|| {
            if let Some(parent) = file_path.parent() {
                if !parent.as_os_str().is_empty() {
                    fs::create_dir_all(parent)?;
                }
            }
            let encoded = serde_json::to_string_pretty(data)?;
            fs::write(file_path, encoded)?;
            Ok(())
        })();

        match res {
            Ok(()) => PreloadResult::ok(true),
            Err(err) => Self::handle_error(&err),
        }
    }

    /// Port of `shouldShowChangelog()`: returns `true` if `<static>/changelog` exists,
    /// and removes the sentinel file so the changelog dialog is shown only once per release.
    pub fn should_show_changelog(&self) -> Result<bool, DesktopError> {
        let changelog_path = self.env.static_folder_path.join("changelog");
        let exists = changelog_path.exists();
        if exists {
            fs::remove_file(&changelog_path)?;
        }
        Ok(exists)
    }

    /// Subscribe to a `MainToRenderer` event channel (returns a subscription handle ID).
    pub fn subscribe(&mut self, channel: IpcChannel) -> Result<u64, DesktopError> {
        if channel.direction() != IpcDirection::MainToRenderer {
            return Err(DesktopError::InvalidIpcChannel(format!(
                "cannot subscribe to RendererToMain invoke channel '{}'",
                channel.as_str()
            )));
        }
        let id = self.next_subscription_id;
        self.next_subscription_id += 1;
        self.subscriptions.entry(channel).or_default().push(id);
        Ok(id)
    }

    /// Unsubscribe a listener handle previously returned by [`Self::subscribe`].
    pub fn unsubscribe(&mut self, channel: IpcChannel, subscription_id: u64) -> bool {
        if let Some(ids) = self.subscriptions.get_mut(&channel) {
            let before = ids.len();
            ids.retain(|&id| id != subscription_id);
            ids.len() < before
        } else {
            false
        }
    }

    pub fn listener_count(&self, channel: IpcChannel) -> usize {
        self.subscriptions.get(&channel).map_or(0, Vec::len)
    }

    // --- Typed IPC convenience wrappers matching `preload.ts` ---

    pub fn get_startup_arguments(
        &self,
        ipc: &mut MainProcessIpcRegistry,
        wm: &mut WindowManager,
        updater: &mut AutoUpdaterController,
    ) -> Result<Vec<Argument>, DesktopError> {
        let val = ipc.invoke(IpcChannel::GetStartupArguments.as_str(), Value::Null, wm, updater)?;
        Ok(serde_json::from_value(val)?)
    }

    pub fn clear_startup_arguments(
        &self,
        ipc: &mut MainProcessIpcRegistry,
        wm: &mut WindowManager,
        updater: &mut AutoUpdaterController,
    ) -> Result<(), DesktopError> {
        let _ = ipc.invoke(IpcChannel::ClearStartupArguments.as_str(), Value::Null, wm, updater)?;
        Ok(())
    }

    pub fn get_system_startup_behavior(
        &self,
        ipc: &mut MainProcessIpcRegistry,
        wm: &mut WindowManager,
        updater: &mut AutoUpdaterController,
    ) -> Result<StartupBehavior, DesktopError> {
        let val = ipc.invoke(
            IpcChannel::GetSystemStartupBehavior.as_str(),
            Value::Null,
            wm,
            updater,
        )?;
        Ok(serde_json::from_value(val)?)
    }

    pub fn update_system_startup_behavior(
        &self,
        behavior: StartupBehavior,
        ipc: &mut MainProcessIpcRegistry,
        wm: &mut WindowManager,
        updater: &mut AutoUpdaterController,
    ) -> Result<(), DesktopError> {
        let _ = ipc.invoke(
            IpcChannel::UpdateSystemStartupBehavior.as_str(),
            serde_json::to_value(behavior)?,
            wm,
            updater,
        )?;
        Ok(())
    }

    pub fn is_window_maximized(
        &self,
        ipc: &mut MainProcessIpcRegistry,
        wm: &mut WindowManager,
        updater: &mut AutoUpdaterController,
    ) -> Result<bool, DesktopError> {
        let val = ipc.invoke(IpcChannel::IsWindowMaximized.as_str(), Value::Null, wm, updater)?;
        Ok(val.as_bool().unwrap_or(false))
    }

    pub fn maximize_window(
        &self,
        ipc: &mut MainProcessIpcRegistry,
        wm: &mut WindowManager,
        updater: &mut AutoUpdaterController,
    ) -> Result<(), DesktopError> {
        let _ = ipc.invoke(IpcChannel::MaximizeWindow.as_str(), Value::Null, wm, updater)?;
        Ok(())
    }

    pub fn unmaximize_window(
        &self,
        ipc: &mut MainProcessIpcRegistry,
        wm: &mut WindowManager,
        updater: &mut AutoUpdaterController,
    ) -> Result<(), DesktopError> {
        let _ = ipc.invoke(IpcChannel::UnMaximizeWindow.as_str(), Value::Null, wm, updater)?;
        Ok(())
    }

    pub fn show_save_dialog(
        &self,
        options: &SaveDialogOptions,
        ipc: &mut MainProcessIpcRegistry,
        wm: &mut WindowManager,
        updater: &mut AutoUpdaterController,
    ) -> Result<SaveDialogReturnValue, DesktopError> {
        let val = ipc.invoke(
            IpcChannel::ShowSaveDialog.as_str(),
            serde_json::to_value(options)?,
            wm,
            updater,
        )?;
        Ok(serde_json::from_value(val)?)
    }

    pub fn show_open_dialog(
        &self,
        options: &OpenDialogOptions,
        ipc: &mut MainProcessIpcRegistry,
        wm: &mut WindowManager,
        updater: &mut AutoUpdaterController,
    ) -> Result<OpenDialogReturnValue, DesktopError> {
        let val = ipc.invoke(
            IpcChannel::ShowOpenDialog.as_str(),
            serde_json::to_value(options)?,
            wm,
            updater,
        )?;
        Ok(serde_json::from_value(val)?)
    }

    pub fn toggle_auto_download_updates(
        &self,
        enabled: bool,
        ipc: &mut MainProcessIpcRegistry,
        wm: &mut WindowManager,
        updater: &mut AutoUpdaterController,
    ) -> Result<(), DesktopError> {
        let _ = ipc.invoke(
            IpcChannel::ToggleAutoUpdate.as_str(),
            json!(enabled),
            wm,
            updater,
        )?;
        Ok(())
    }

    pub fn has_update_ready_to_install(
        &self,
        ipc: &mut MainProcessIpcRegistry,
        wm: &mut WindowManager,
        updater: &mut AutoUpdaterController,
    ) -> Result<bool, DesktopError> {
        let val = ipc.invoke(
            IpcChannel::HasUpdateReadyToInstall.as_str(),
            Value::Null,
            wm,
            updater,
        )?;
        Ok(val.as_bool().unwrap_or(false))
    }

    pub fn get_clipboard_text(
        &self,
        ipc: &mut MainProcessIpcRegistry,
        wm: &mut WindowManager,
        updater: &mut AutoUpdaterController,
    ) -> Result<String, DesktopError> {
        let val = ipc.invoke(IpcChannel::GetClipboardText.as_str(), Value::Null, wm, updater)?;
        Ok(val.as_str().unwrap_or_default().to_string())
    }

    pub fn clear_clipboard(
        &self,
        ipc: &mut MainProcessIpcRegistry,
        wm: &mut WindowManager,
        updater: &mut AutoUpdaterController,
    ) -> Result<(), DesktopError> {
        let _ = ipc.invoke(IpcChannel::ClearClipboard.as_str(), Value::Null, wm, updater)?;
        Ok(())
    }
}
