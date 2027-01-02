// Ported from: rust-candidate/upstream/cs-demo-manager/src/electron-main/main.ts

//! Main desktop process bootstrap, single-instance lock, Chromium command switches,
//! OS lifecycle events (`open-file`, `second-instance`, `activate`, `window-all-closed`),
//! custom protocol handling (`csdm://` / `demostrike://`), and daemon/tray/menu orchestration.

use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::desktop::electron_main::auto_updater::AutoUpdaterController;
use crate::desktop::electron_main::create_application_menu::ApplicationMenu;
use crate::desktop::electron_main::create_tray::SystemTray;
use crate::desktop::electron_main::create_tray_menu::create_tray_menu;
use crate::desktop::electron_main::install_dev_tools::{DevToolsInstallPlan, install_dev_tools_plan};
use crate::desktop::electron_main::load_i18n::load_i18n;
use crate::desktop::electron_main::register_main_process_listeners::MainProcessIpcRegistry;
use crate::desktop::electron_main::web_socket::create_web_socket_client::create_web_socket_client;
use crate::desktop::electron_main::web_socket::web_socket_client::WebSocketClient;
use crate::desktop::electron_main::window_manager::{MainWindowConfig, WindowManager};
use crate::desktop::protocol::{
    ProtocolRegistrationDescriptor, ProtocolRoute, build_protocol_registrations,
    extract_protocol_url_from_args, parse_protocol_url,
};
use crate::desktop::types::{
    ArgumentName, DesktopError, DesktopRuntimeSettings, I18nCatalog, IpcChannel,
    MainClientMessageName, Platform, StartPath,
};

/// Process identifier set at startup (`process.env.PROCESS_NAME = 'main'`).
pub const MAIN_PROCESS_NAME: &str = "main";

/// Windows AppUserModelId used for native notifications and jump lists.
pub const APP_USER_MODEL_ID: &str = "com.akiver.csdm";

/// DemoStrike bundle identifier.
pub const DEMOSTRIKE_APP_ID: &str = "com.demostrike.app";

/// Chromium command-line switches appended before `app.whenReady()`.
pub const CHROMIUM_COMMAND_LINE_SWITCHES: &[(&str, Option<&str>)] = &[
    ("disable-background-timer-throttling", None),
    ("disable-renderer-backgrounding", None),
    (
        "disable-features",
        Some("UseEcoQoSForBackgroundProcess,IntensiveWakeUpThrottling"),
    ),
];

/// Login launch mode computed from platform login-item state, CLI flags, and settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoginLaunchMode {
    pub is_opened_at_login: bool,
    pub should_start_minimized: bool,
}

/// Find the first `.dem` file argument in `args`.
pub fn get_demo_path_from_arguments(args: &[String]) -> Option<String> {
    args.iter().find(|arg| arg.ends_with(".dem")).cloned()
}

/// Determine whether the app was launched at login and whether it should start minimized.
pub fn compute_login_launch_mode(
    platform: Platform,
    argv: &[String],
    mac_was_opened_at_login: bool,
    start_minimized_at_login_setting: bool,
) -> LoginLaunchMode {
    if platform.is_mac() {
        LoginLaunchMode {
            is_opened_at_login: mac_was_opened_at_login,
            should_start_minimized: mac_was_opened_at_login && start_minimized_at_login_setting,
        }
    } else {
        let is_opened_at_login = argv.iter().any(|a| a == "--login");
        let should_start_minimized = argv.iter().any(|a| a == "--minimized");
        LoginLaunchMode {
            is_opened_at_login,
            should_start_minimized,
        }
    }
}

/// Boot configuration for [`DesktopMainApp`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MainBootstrapOptions {
    pub app_name: String,
    pub app_path: String,
    pub executable_path: String,
    pub platform: Platform,
    pub is_dev: bool,
    pub single_instance_lock_acquired: bool,
    pub argv: Vec<String>,
    pub mac_was_opened_at_login: bool,
    pub web_socket_server_port: u16,
    pub dev_server_url: Option<String>,
    pub settings: DesktopRuntimeSettings,
}

/// Complete pure-Rust state machine for the desktop main process (`src/electron-main/main.ts`).
#[derive(Debug, Clone)]
pub struct DesktopMainApp {
    pub platform: Platform,
    pub app_name: String,
    pub app_user_model_id: String,
    pub hardware_acceleration_enabled: bool,
    pub single_instance_acquired: bool,
    pub quit_requested: bool,
    pub web_socket_server_port: u16,
    pub catalog: I18nCatalog,
    pub window_manager: WindowManager,
    pub auto_updater: AutoUpdaterController,
    pub tray: SystemTray,
    pub application_menu: ApplicationMenu,
    pub ws_client: WebSocketClient,
    pub ipc_registry: MainProcessIpcRegistry,
    pub dev_tools_plan: DevToolsInstallPlan,
    pub protocol_registrations: Vec<ProtocolRegistrationDescriptor>,
}

impl DesktopMainApp {
    /// Port of `main.ts` top-level lock acquisition and `start()`.
    pub fn bootstrap(options: MainBootstrapOptions, translations_root: &Path) -> Self {
        let hardware_acceleration_enabled = options.settings.enable_hardware_acceleration;
        let window_config = MainWindowConfig::for_mode(
            options.is_dev,
            &options.app_path,
            options.dev_server_url.clone(),
        );
        let mut window_manager = WindowManager::new(&options.argv, window_config);
        let catalog = load_i18n(translations_root, &options.settings.locale);
        let auto_updater = AutoUpdaterController::initialize(options.settings.auto_download_updates);
        let tray = SystemTray::create(
            &options.settings.static_folder_path,
            options.platform,
            &catalog,
        );
        let mut ws_client = create_web_socket_client(options.web_socket_server_port);
        let application_menu = ApplicationMenu::create(options.platform, &options.app_name, &catalog);
        let ipc_registry =
            MainProcessIpcRegistry::register_default(options.platform, options.is_dev);
        let dev_tools_plan = install_dev_tools_plan(options.is_dev);
        let protocol_registrations =
            build_protocol_registrations(DEMOSTRIKE_APP_ID, &options.executable_path);

        let mut quit_requested = false;
        if !options.single_instance_lock_acquired {
            if let Some(win) = window_manager.get_main_window_mut() {
                if !win.is_destroyed() {
                    win.show();
                }
            }
            quit_requested = true;
        } else {
            if let Some(demo_path) = get_demo_path_from_arguments(&options.argv) {
                window_manager.set_startup_argument(ArgumentName::DemoPath, demo_path);
            }

            let launch_mode = compute_login_launch_mode(
                options.platform,
                &options.argv,
                options.mac_was_opened_at_login,
                options.settings.start_minimized_at_login,
            );
            if launch_mode.is_opened_at_login {
                window_manager.set_startup_argument(ArgumentName::AppOpenedAtLogin, "true");
            }

            if launch_mode.should_start_minimized {
                if options.platform.is_mac() {
                    window_manager.set_dock_visible(false);
                }
                ws_client.send(MainClientMessageName::StartMinimizedMode, None);
            } else {
                let _ = window_manager.get_or_create_main_window();
            }

            if let Some(proto_url) = extract_protocol_url_from_args(&options.argv) {
                let _ = Self::apply_protocol_url_to_window(&mut window_manager, &proto_url);
            }
        }

        Self {
            platform: options.platform,
            app_name: options.app_name,
            app_user_model_id: APP_USER_MODEL_ID.to_string(),
            hardware_acceleration_enabled,
            single_instance_acquired: options.single_instance_lock_acquired,
            quit_requested,
            web_socket_server_port: options.web_socket_server_port,
            catalog,
            window_manager,
            auto_updater,
            tray,
            application_menu,
            ws_client,
            ipc_registry,
            dev_tools_plan,
            protocol_registrations,
        }
    }

    /// Port of `app.on('window-all-closed', ...)` (keeps app alive in tray, hides macOS dock).
    pub fn on_window_all_closed(&mut self) {
        if self.platform.is_mac() {
            self.window_manager.set_dock_visible(false);
        }
    }

    /// Port of `app.on('activate', ...)`.
    pub fn on_activate(&mut self) {
        let _ = self.window_manager.get_or_create_main_window();
    }

    /// Port of macOS `app.on('open-file', ...)`.
    pub fn on_open_file(&mut self, file_path: &str) -> bool {
        if !file_path.ends_with(".dem") {
            return false;
        }
        self.window_manager
            .set_startup_argument(ArgumentName::DemoPath, file_path);
        let main_window = self.window_manager.get_or_create_main_window();
        main_window.send_ipc(IpcChannel::OpenDemFile, Value::String(file_path.to_string()));
        main_window.show();
        true
    }

    /// Port of `app.on('second-instance', ...)` handling `.dem` paths and `csdm://`/`demostrike://` URLs.
    pub fn on_second_instance(&mut self, args: &[String]) {
        let demo_path = get_demo_path_from_arguments(args);
        if let Some(ref path) = demo_path {
            self.window_manager
                .set_startup_argument(ArgumentName::DemoPath, path);
        }

        let main_window = self.window_manager.get_or_create_main_window();
        main_window.show();

        if let Some(path) = demo_path {
            main_window.send_ipc(IpcChannel::OpenDemFile, Value::String(path));
        }

        if let Some(proto_url) = extract_protocol_url_from_args(args) {
            let _ = Self::apply_protocol_url_to_window(&mut self.window_manager, &proto_url);
        }
    }

    /// Handle an incoming custom protocol URL (`csdm://...` or `demostrike://...`).
    pub fn on_open_protocol_url(&mut self, raw_url: &str) -> Result<ProtocolRoute, DesktopError> {
        Self::apply_protocol_url_to_window(&mut self.window_manager, raw_url)
    }

    fn apply_protocol_url_to_window(
        window_manager: &mut WindowManager,
        raw_url: &str,
    ) -> Result<ProtocolRoute, DesktopError> {
        let parsed = parse_protocol_url(raw_url)?;
        match &parsed.route {
            ProtocolRoute::OpenDemo { path, .. } | ProtocolRoute::ImportDemo { path } => {
                window_manager.set_startup_argument(ArgumentName::DemoPath, path);
                let win = window_manager.get_or_create_main_window();
                win.send_ipc(IpcChannel::OpenDemFile, Value::String(path.clone()));
                win.show();
            }
            ProtocolRoute::OpenSettings { .. } => {
                window_manager
                    .set_startup_argument(ArgumentName::StartPath, StartPath::Settings.as_str());
                let win = window_manager.get_or_create_main_window();
                win.send_ipc(IpcChannel::OpenSettings, Value::Null);
                win.show();
            }
            ProtocolRoute::OpenDownloads => {
                window_manager
                    .set_startup_argument(ArgumentName::StartPath, StartPath::Downloads.as_str());
                let win = window_manager.get_or_create_main_window();
                win.send_ipc(IpcChannel::NavigateToPendingDownloads, Value::Null);
                win.show();
            }
            ProtocolRoute::OpenBans => {
                window_manager
                    .set_startup_argument(ArgumentName::StartPath, StartPath::Bans.as_str());
                let win = window_manager.get_or_create_main_window();
                win.send_ipc(IpcChannel::NavigateToBans, Value::Null);
                win.show();
            }
            ProtocolRoute::OpenPlayer { .. } => {
                window_manager
                    .set_startup_argument(ArgumentName::StartPath, StartPath::Players.as_str());
                let win = window_manager.get_or_create_main_window();
                win.send_ipc(IpcChannel::NavigateToPlayers, Value::Null);
                win.show();
            }
            ProtocolRoute::OpenStartPath { path } => {
                window_manager.set_startup_argument(ArgumentName::StartPath, path.as_str());
                let win = window_manager.get_or_create_main_window();
                win.show();
            }
            ProtocolRoute::OpenMatch { .. }
            | ProtocolRoute::OpenTeam { .. }
            | ProtocolRoute::OpenUtility { .. }
            | ProtocolRoute::Unknown { .. } => {
                let win = window_manager.get_or_create_main_window();
                win.show();
            }
        }
        Ok(parsed.route)
    }

    /// Port of `IPCChannel.LocaleChanged`: reloads translations, rebuilds tray & application menus,
    /// and re-attaches the context menu listener.
    pub fn on_locale_changed(&mut self, locale: &str, translations_root: &Path) {
        self.catalog = load_i18n(translations_root, locale);
        self.tray.set_context_menu(create_tray_menu(&self.catalog));
        self.application_menu =
            ApplicationMenu::create(self.platform, &self.app_name, &self.catalog);
        let main_window = self.window_manager.get_or_create_main_window();
        main_window.context_menu_attached = true;
    }
}
