//! Pure-Rust ported desktop module covering all 33 TypeScript files across
//! `electron-main`, `electron-main/web-socket`, `preload`, and `config`.

pub mod config;
pub mod electron_main;
pub mod preload;
pub mod protocol;
pub mod types;

/// Exact manifest of all 33 TypeScript source files faithfully ported by this module.
pub const PORTED_SOURCE_FILES: &[&str] = &[
    // electron-main (15)
    "rust-candidate/upstream/cs-demo-manager/src/electron-main/auto-updater.ts",
    "rust-candidate/upstream/cs-demo-manager/src/electron-main/create-application-menu.ts",
    "rust-candidate/upstream/cs-demo-manager/src/electron-main/create-tray-menu.ts",
    "rust-candidate/upstream/cs-demo-manager/src/electron-main/create-tray.ts",
    "rust-candidate/upstream/cs-demo-manager/src/electron-main/get-argument-value-from-array.ts",
    "rust-candidate/upstream/cs-demo-manager/src/electron-main/inject-path-variable-into-process.ts",
    "rust-candidate/upstream/cs-demo-manager/src/electron-main/install-dev-tools.ts",
    "rust-candidate/upstream/cs-demo-manager/src/electron-main/lingui.config.ts",
    "rust-candidate/upstream/cs-demo-manager/src/electron-main/listen-for-context-menu.ts",
    "rust-candidate/upstream/cs-demo-manager/src/electron-main/load-i18n.ts",
    "rust-candidate/upstream/cs-demo-manager/src/electron-main/main.ts",
    "rust-candidate/upstream/cs-demo-manager/src/electron-main/register-main-process-listeners.ts",
    "rust-candidate/upstream/cs-demo-manager/src/electron-main/show-new-banned-players-notification.ts",
    "rust-candidate/upstream/cs-demo-manager/src/electron-main/system-startup-behavior.ts",
    "rust-candidate/upstream/cs-demo-manager/src/electron-main/window-manager.ts",
    // electron-main/web-socket (10)
    "rust-candidate/upstream/cs-demo-manager/src/electron-main/web-socket/create-web-socket-client.ts",
    "rust-candidate/upstream/cs-demo-manager/src/electron-main/web-socket/listeners/on-download-5eplay-demos-started.ts",
    "rust-candidate/upstream/cs-demo-manager/src/electron-main/web-socket/listeners/on-download-faceit-demos-started.ts",
    "rust-candidate/upstream/cs-demo-manager/src/electron-main/web-socket/listeners/on-download-renown-demos-started.ts",
    "rust-candidate/upstream/cs-demo-manager/src/electron-main/web-socket/listeners/on-download-third-party-service-demos-started.ts",
    "rust-candidate/upstream/cs-demo-manager/src/electron-main/web-socket/listeners/on-download-valve-demos-started.ts",
    "rust-candidate/upstream/cs-demo-manager/src/electron-main/web-socket/listeners/on-get-screen-size.ts",
    "rust-candidate/upstream/cs-demo-manager/src/electron-main/web-socket/listeners/on-new-banned-accounts-error.ts",
    "rust-candidate/upstream/cs-demo-manager/src/electron-main/web-socket/listeners/on-new-banned-accounts.ts",
    "rust-candidate/upstream/cs-demo-manager/src/electron-main/web-socket/web-socket-client.ts",
    // preload (4)
    "rust-candidate/upstream/cs-demo-manager/src/preload/element-to-image.ts",
    "rust-candidate/upstream/cs-demo-manager/src/preload/get-demo-audio-data.ts",
    "rust-candidate/upstream/cs-demo-manager/src/preload/preload-result.ts",
    "rust-candidate/upstream/cs-demo-manager/src/preload/preload.ts",
    // config (4)
    "rust-candidate/src-tauri/src/ipc-contract.ts",
    "rust-candidate/upstream/cs-demo-manager/lingui.config.ts",
    "rust-candidate/upstream/cs-demo-manager/vite.config.ts",
    "rust-candidate/vite.config.ts",
];

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    use chrono::{Duration, Utc};
    use serde_json::json;

    use super::PORTED_SOURCE_FILES;
    use super::config::demostrike_vite_config::{DEMOSTRIKE_DEV_PORT, demostrike_vite_config};
    use super::config::ipc_contract::{BridgeCommandName, DemoStrikeIpcCommand};
    use super::config::lingui_config::{UI_LOCALES, ui_lingui_config};
    use super::config::upstream_vite_config::{
        UPSTREAM_APP_VERSION, UPSTREAM_CHROME_TARGET, UpstreamViteConfig, write_changelog_sentinel,
    };
    use super::electron_main::auto_updater::{
        AutoUpdaterAction, AutoUpdaterController, UpdateMetadata,
    };
    use super::electron_main::create_application_menu::{
        DOCS_URL, GITHUB_URL, build_application_menu_template, compute_left_tile_bounds,
        compute_right_tile_bounds, execute_application_menu_action,
    };
    use super::electron_main::create_tray::{SystemTray, tray_icon_filename};
    use super::electron_main::create_tray_menu::{
        TrayMenuEffect, create_tray_menu, handle_tray_menu_action,
    };
    use super::electron_main::get_argument_value_from_array::get_argument_value_from_array;
    use super::electron_main::inject_path_variable_into_process::{
        parse_path_from_env_output, should_inject_path,
    };
    use super::electron_main::install_dev_tools::{DevToolsExtension, install_dev_tools_plan};
    use super::electron_main::lingui_config::electron_main_lingui_config;
    use super::electron_main::listen_for_context_menu::{
        ContextMenuParams, EditFlags, build_context_menu_items, is_app_page_link,
    };
    use super::electron_main::load_i18n::load_i18n;
    use super::electron_main::main_lifecycle::{
        APP_USER_MODEL_ID, DesktopMainApp, MainBootstrapOptions, compute_login_launch_mode,
        get_demo_path_from_arguments,
    };
    use super::electron_main::register_main_process_listeners::{
        MainProcessHostEffect, MainProcessIpcRegistry, prepare_browse_to_folder_path,
        sanitize_path_for_file_selection,
    };
    use super::electron_main::show_new_banned_players_notification::{
        build_new_banned_players_notification, handle_new_banned_players_notification_click,
    };
    use super::electron_main::system_startup_behavior::{
        SystemStartupUpdatePlan, build_windows_quoted_run_value, parse_linux_desktop_file,
        parse_windows_run_entry, plan_system_startup_update, render_linux_desktop_entry,
    };
    use super::electron_main::web_socket::create_web_socket_client::create_web_socket_client;
    use super::electron_main::web_socket::web_socket_client::{
        IdentifiableWebSocketMessage, PendingReplyState, WebSocketDispatchContext,
    };
    use super::electron_main::window_manager::{
        DEFAULT_WINDOW_HEIGHT, DEFAULT_WINDOW_WIDTH, MIN_WINDOW_HEIGHT, MIN_WINDOW_WIDTH,
        MainWindowConfig, WindowManager, WindowOpenAction, WindowStateStore,
    };
    use super::preload::element_to_image::{
        ElementToImageOptions, build_element_save_dialog_options, compute_element_capture_layout,
        decode_base64, write_base64_png_file,
    };
    use super::preload::get_demo_audio_data::{get_demo_audio_data, is_supported_audio_extension};
    use super::preload::preload::{PRELOAD_API_MEMBERS, PreloadBridge, PreloadEnvironment};
    use super::preload::preload_result::{PreloadResult, is_success_result};
    use super::protocol::{
        ProtocolRoute, ProtocolScheme, build_protocol_registrations, parse_protocol_url,
    };
    use super::types::{
        ArgumentName, DEFAULT_WEB_SOCKET_SERVER_PORT, DesktopError, DesktopRuntimeSettings, Game,
        I18nCatalog, IpcChannel, IpcDirection, MainClientMessageName, MainServerMessageName,
        MenuAction, MenuItemRole, NotificationClickAction, PersistedWindowState, Platform, Size,
        StartPath, StartupBehavior, WindowBounds, WindowDisplayMode, error_codes,
        get_locale_folder_name, parse_web_socket_server_port,
    };

    fn unique_temp_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!(
            "csdm_desktop_test_{label}_{}_{nanos}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    #[test]
    fn ported_source_files_lists_all_33_unique_entries() {
        assert_eq!(PORTED_SOURCE_FILES.len(), 33);
        let unique: BTreeSet<&str> = PORTED_SOURCE_FILES.iter().copied().collect();
        assert_eq!(unique.len(), 33);
        assert!(unique.contains("rust-candidate/src-tauri/src/ipc-contract.ts"));
        assert!(unique.contains("rust-candidate/vite.config.ts"));
        assert!(unique.contains("rust-candidate/upstream/cs-demo-manager/src/electron-main/main.ts"));
        assert!(unique.contains("rust-candidate/upstream/cs-demo-manager/src/preload/preload.ts"));
    }

    #[test]
    fn application_menu_descriptors_differ_faithfully_by_platform() {
        let catalog = I18nCatalog::english_defaults();

        let win_menu = build_application_menu_template(Platform::Windows, "DemoStrike", &catalog);
        let win_top_labels: Vec<&str> = win_menu
            .iter()
            .filter_map(|m| m.label.as_deref())
            .collect();
        assert_eq!(win_top_labels, vec!["File", "Edit", "View", "Help"]);

        // Windows File menu includes Start CS2, Start CS:GO, Preferences, Quit CS:DM
        let file_labels: Vec<&str> = win_menu[0]
            .submenu
            .iter()
            .filter_map(|m| m.label.as_deref())
            .collect();
        assert_eq!(
            file_labels,
            vec!["Start CS2", "Start CS:GO", "Preferences", "Quit CS:DM"]
        );

        // Windows Help menu includes About
        let win_help_labels: Vec<&str> = win_menu[3]
            .submenu
            .iter()
            .filter_map(|m| m.label.as_deref())
            .collect();
        assert_eq!(win_help_labels, vec!["Documentation", "GitHub", "About"]);

        // Windows accelerators
        let redo_win = win_menu[1]
            .submenu
            .iter()
            .find(|m| m.role == Some(MenuItemRole::Redo))
            .expect("Redo item");
        assert_eq!(redo_win.accelerator.as_deref(), Some("Control+Y"));

        let fullscreen_win = win_menu[2]
            .submenu
            .iter()
            .find(|m| m.role == Some(MenuItemRole::ToggleFullScreen))
            .expect("FullScreen item");
        assert_eq!(fullscreen_win.accelerator.as_deref(), Some("F11"));

        // macOS menu has App menu + Window menu and omits Start CS2 and Help->About
        let mac_menu = build_application_menu_template(Platform::MacOs, "DemoStrike", &catalog);
        let mac_top_labels: Vec<&str> = mac_menu
            .iter()
            .filter_map(|m| m.label.as_deref())
            .collect();
        assert_eq!(
            mac_top_labels,
            vec!["DemoStrike", "Edit", "View", "Window", "Help"]
        );
        let mac_help_labels: Vec<&str> = mac_menu[4]
            .submenu
            .iter()
            .filter_map(|m| m.label.as_deref())
            .collect();
        assert_eq!(mac_help_labels, vec!["Documentation", "GitHub"]);
        assert_eq!(
            mac_menu[4].submenu[0].action,
            Some(MenuAction::OpenExternalUrl {
                url: DOCS_URL.to_string()
            })
        );
        assert_eq!(
            mac_menu[4].submenu[1].action,
            Some(MenuAction::OpenExternalUrl {
                url: GITHUB_URL.to_string()
            })
        );

        let redo_mac = mac_menu[1]
            .submenu
            .iter()
            .find(|m| m.role == Some(MenuItemRole::Redo))
            .expect("Redo item");
        assert_eq!(
            redo_mac.accelerator.as_deref(),
            Some("Shift+CommandOrControl+Z")
        );

        // Executing Start CS2 menu action queues StartCounterStrike on WebSocket client
        let mut wm = WindowManager::default();
        let mut ws = create_web_socket_client(DEFAULT_WEB_SOCKET_SERVER_PORT);
        let display = WindowBounds {
            x: 0,
            y: 0,
            width: 1920,
            height: 1080,
        };
        let effect = execute_application_menu_action(
            &MenuAction::StartCounterStrike { game: Game::Cs2 },
            &mut wm,
            &mut ws,
            display,
        )
        .expect("execute menu action");
        assert!(matches!(
            effect,
            super::electron_main::create_application_menu::MenuCommandEffect::SentWsMessage {
                name: MainClientMessageName::StartCounterStrike,
                ..
            }
        ));
        assert_eq!(ws.queued_messages().len(), 1);
        assert_eq!(ws.queued_messages()[0].payload, json!("CS2"));

        // Tile helpers
        assert_eq!(
            compute_left_tile_bounds(display),
            WindowBounds {
                x: 0,
                y: 1080,
                width: 960,
                height: 1080
            }
        );
        assert_eq!(
            compute_right_tile_bounds(display),
            WindowBounds {
                x: 960,
                y: 1080,
                width: 960,
                height: 1080
            }
        );
    }

    #[test]
    fn tray_and_context_menu_descriptors_behave_faithfully() {
        let catalog = I18nCatalog::english_defaults();
        let tray_items = create_tray_menu(&catalog);
        assert_eq!(tray_items.len(), 3);
        assert_eq!(tray_items[0].label.as_deref(), Some("Open CS:DM"));
        assert_eq!(tray_items[1].label.as_deref(), Some("Settings"));
        assert_eq!(tray_items[2].label.as_deref(), Some("Quit"));

        // Clicking Settings when window does not exist sets StartPath=settings
        let mut wm = WindowManager::default();
        let eff1 = handle_tray_menu_action(&MenuAction::OpenSettings, &mut wm);
        assert_eq!(eff1, Some(TrayMenuEffect::CreatedMainWindowForSettings));
        assert!(
            wm.get_startup_arguments()
                .iter()
                .any(|a| a.name == ArgumentName::StartPath && a.value == "settings")
        );

        // Clicking Settings again sends IPCChannel.OpenSettings
        let eff2 = handle_tray_menu_action(&MenuAction::OpenSettings, &mut wm);
        assert_eq!(eff2, Some(TrayMenuEffect::OpenedSettingsOnExistingWindow));
        let win = wm.get_main_window().expect("main window");
        assert!(
            win.sent_messages
                .iter()
                .any(|m| m.channel == IpcChannel::OpenSettings)
        );

        // Platform tray icon filenames
        assert_eq!(tray_icon_filename(Platform::MacOs), "trayTemplate.png");
        assert_eq!(tray_icon_filename(Platform::Windows), "tray.ico");
        assert_eq!(tray_icon_filename(Platform::Linux), "tray.png");
        let tray = SystemTray::create(PathBuf::from("static").as_path(), Platform::Windows, &catalog);
        assert!(tray.supports_double_click_with_context_menu);

        // Context menu hides Copy link for file:// and localhost links, includes it for external URLs
        assert!(is_app_page_link("file:///C:/app/index.html"));
        assert!(is_app_page_link("http://localhost:1420/matches"));
        assert!(!is_app_page_link("https://cs-demo-manager.com/docs"));

        let ctx_internal = build_context_menu_items(
            &ContextMenuParams {
                edit_flags: EditFlags {
                    can_cut: false,
                    can_copy: true,
                    can_paste: true,
                    can_delete: false,
                },
                is_editable: false,
                link_text: "Local".to_string(),
                link_url: "http://localhost:1420/matches".to_string(),
            },
            &catalog,
        );
        assert_eq!(ctx_internal.len(), 1);
        assert_eq!(ctx_internal[0].role, Some(MenuItemRole::Copy));

        let ctx_external = build_context_menu_items(
            &ContextMenuParams {
                edit_flags: EditFlags {
                    can_cut: true,
                    can_copy: true,
                    can_paste: true,
                    can_delete: true,
                },
                is_editable: true,
                link_text: "Docs".to_string(),
                link_url: "https://cs-demo-manager.com/docs".to_string(),
            },
            &catalog,
        );
        assert_eq!(ctx_external[0].id.as_deref(), Some("copyLink"));
        assert_eq!(ctx_external.len(), 6); // copyLink, cut, copy, paste, separator, delete
    }

    #[test]
    fn protocol_url_parsing_and_registration_covers_csdm_and_demostrike() {
        let demo_url = parse_protocol_url(
            "csdm://open-demo?path=C%3A%2FDemos%2Fmirage%20match.dem&tick=14200&round=9",
        )
        .expect("parse csdm demo url");
        assert_eq!(demo_url.scheme, ProtocolScheme::Csdm);
        assert_eq!(
            demo_url.route,
            ProtocolRoute::OpenDemo {
                path: "C:/Demos/mirage match.dem".to_string(),
                start_tick: Some(14200),
                round: Some(9),
            }
        );

        let util_url =
            parse_protocol_url("DEMOSTRIKE://utility/42?matchId=7#preview").expect("parse utility");
        assert_eq!(util_url.scheme, ProtocolScheme::DemoStrike);
        assert_eq!(
            util_url.route,
            ProtocolRoute::OpenUtility {
                event_id: 42,
                match_id: Some(7),
            }
        );

        let match_url = parse_protocol_url("csdm://matches/abc123def/rounds?round=12")
            .expect("parse match");
        assert_eq!(
            match_url.route,
            ProtocolRoute::OpenMatch {
                checksum: "abc123def".to_string(),
                round: Some(12),
                tab: Some("rounds".to_string()),
            }
        );

        let settings_url = parse_protocol_url("demostrike://settings/video").expect("settings");
        assert_eq!(
            settings_url.route,
            ProtocolRoute::OpenSettings {
                section: Some("video".to_string())
            }
        );

        let bans_url = parse_protocol_url("csdm://bans").expect("bans");
        assert_eq!(bans_url.route, ProtocolRoute::OpenBans);

        // Invalid schemes & malformed URLs are rejected
        assert!(matches!(
            parse_protocol_url("https://example.com/demo"),
            Err(DesktopError::UnsupportedProtocolScheme(_))
        ));
        assert!(matches!(
            parse_protocol_url("csdm://open-demo?tick=notanumber&path=a.dem"),
            Err(DesktopError::InvalidProtocolUrl(_))
        ));
        assert!(matches!(
            parse_protocol_url("csdm://"),
            Err(DesktopError::InvalidProtocolUrl(_))
        ));

        // Registration descriptors for both schemes
        let regs = build_protocol_registrations("com.demostrike.app", r"C:\Apps\DemoStrike.exe");
        assert_eq!(regs.len(), 2);
        assert_eq!(regs[0].scheme, ProtocolScheme::Csdm);
        assert_eq!(regs[1].scheme, ProtocolScheme::DemoStrike);
        assert!(
            regs[1]
                .platform_registration_target(Platform::Windows)
                .contains(r"Software\Classes\demostrike\shell\open\command")
        );
        assert!(
            regs[0]
                .platform_registration_target(Platform::Linux)
                .contains("x-scheme-handler/csdm")
        );
    }

    #[test]
    fn ipc_channel_validation_and_main_process_dispatch() {
        // All 36 upstream Electron IPC channels round-trip cleanly
        assert_eq!(IpcChannel::ALL.len(), 36);
        for &ch in IpcChannel::ALL {
            assert!(IpcChannel::is_valid_channel(ch.as_str()));
            assert_eq!(IpcChannel::from_channel_name(ch.as_str()).unwrap(), ch);
        }
        assert_eq!(
            IpcChannel::from_channel_name("un_maximize-window").unwrap(),
            IpcChannel::UnMaximizeWindow
        );
        assert_eq!(
            IpcChannel::from_channel_name("toggle-about").unwrap(),
            IpcChannel::ShowAbout
        );
        assert!(!IpcChannel::is_valid_channel("non-existent-channel"));

        // All 68 Tauri DemoStrikeIpc commands + 13 Bridge commands validate cleanly
        assert_eq!(DemoStrikeIpcCommand::ALL.len(), 68);
        for &cmd in DemoStrikeIpcCommand::ALL {
            assert!(DemoStrikeIpcCommand::is_valid_command(cmd.as_str()));
            assert_eq!(
                DemoStrikeIpcCommand::from_command_name(cmd.as_str()).unwrap(),
                cmd
            );
        }
        assert!(!DemoStrikeIpcCommand::is_valid_command("drop_all_tables"));
        assert_eq!(BridgeCommandName::ALL.len(), 13);
        assert_eq!(
            BridgeCommandName::from_bridge_name("fetch-2d-viewer-data").unwrap(),
            BridgeCommandName::Fetch2dViewerData
        );

        // MainProcessIpcRegistry rejects main-to-renderer event channels for invoke()
        let mut registry = MainProcessIpcRegistry::register_default(Platform::Windows, false);
        let mut wm = WindowManager::default();
        let mut updater = AutoUpdaterController::initialize(false);

        assert!(registry
            .validate_invoke_channel(IpcChannel::OpenDemFile.as_str())
            .is_err());
        assert_eq!(IpcChannel::OpenDemFile.direction(), IpcDirection::MainToRenderer);

        // Invoke maximize/is-maximized/unmaximize roundtrip
        let _ = wm.get_or_create_main_window();
        registry
            .invoke(IpcChannel::MaximizeWindow.as_str(), json!(null), &mut wm, &mut updater)
            .unwrap();
        let is_max = registry
            .invoke(IpcChannel::IsWindowMaximized.as_str(), json!(null), &mut wm, &mut updater)
            .unwrap();
        assert_eq!(is_max, json!(true));
        registry
            .invoke(IpcChannel::UnMaximizeWindow.as_str(), json!(null), &mut wm, &mut updater)
            .unwrap();
        let is_max_after = registry
            .invoke(IpcChannel::IsWindowMaximized.as_str(), json!(null), &mut wm, &mut updater)
            .unwrap();
        assert_eq!(is_max_after, json!(false));

        // Windows folder browsing appends trailing backslash to avoid opening csgo.exe
        registry
            .invoke(
                IpcChannel::BrowseToFolder.as_str(),
                json!("C:/Steam/csgo"),
                &mut wm,
                &mut updater,
            )
            .unwrap();
        assert_eq!(
            registry.host_effects.last(),
            Some(&MainProcessHostEffect::OpenFolderPath {
                path: r"C:\Steam\csgo\".to_string()
            })
        );
        assert_eq!(
            sanitize_path_for_file_selection("C:/a/b.dem", Platform::Windows),
            r"C:\a\b.dem"
        );
        assert_eq!(
            prepare_browse_to_folder_path("/home/user/csgo", Platform::Linux),
            "/home/user/csgo/"
        );

        // Clipboard IPC handlers
        registry.clipboard_text = "CSGO-12345".to_string();
        assert_eq!(
            registry
                .invoke(IpcChannel::GetClipboardText.as_str(), json!(null), &mut wm, &mut updater)
                .unwrap(),
            json!("CSGO-12345")
        );
        registry
            .invoke(IpcChannel::ClearClipboard.as_str(), json!(null), &mut wm, &mut updater)
            .unwrap();
        assert_eq!(
            registry
                .invoke(IpcChannel::GetClipboardText.as_str(), json!(null), &mut wm, &mut updater)
                .unwrap(),
            json!("")
        );
    }

    #[test]
    fn window_bounds_persistence_saves_restores_and_clamps_to_display() {
        let dir = unique_temp_dir("window_bounds");
        let state_file = dir.join("window-state.json");

        let mut wm = WindowManager::new(
            &[
                "app".to_string(),
                "--start-path=matches".to_string(),
                "--demo-path=C:/demos/test=1.dem".to_string(),
            ],
            MainWindowConfig::for_mode(false, "/app", None),
        );

        assert_eq!(
            get_argument_value_from_array(
                &["--demo-path=C:/demos/test=1.dem".to_string()],
                "demo-path"
            ),
            Some("C:/demos/test=1.dem".to_string())
        );

        // Default bounds match 1024x768, min 500x400
        let win = wm.get_or_create_main_window();
        assert_eq!(win.bounds.width, DEFAULT_WINDOW_WIDTH);
        assert_eq!(win.bounds.height, DEFAULT_WINDOW_HEIGHT);
        assert!(win
            .set_bounds(WindowBounds {
                x: 0,
                y: 0,
                width: MIN_WINDOW_WIDTH - 1,
                height: MIN_WINDOW_HEIGHT,
            })
            .is_err());

        win.set_bounds(WindowBounds {
            x: 1600,
            y: 900,
            width: 1280,
            height: 720,
        })
        .unwrap();
        win.maximize();

        let saved = wm
            .save_window_state(
                &state_file,
                Some(WindowBounds {
                    x: 0,
                    y: 0,
                    width: 2560,
                    height: 1440,
                }),
            )
            .expect("save window state");
        assert_eq!(saved.display_mode, WindowDisplayMode::Maximized);
        assert!(state_file.exists());

        // Restore onto a smaller 1920x1080 monitor -> coordinates clamp cleanly within visible area
        let smaller_display = WindowBounds {
            x: 0,
            y: 0,
            width: 1920,
            height: 1080,
        };
        let mut restored_wm = WindowManager::default();
        let loaded = restored_wm
            .load_window_state(&state_file, Some(smaller_display))
            .expect("load window state")
            .expect("state exists");
        assert_eq!(loaded.bounds.width, 1280);
        assert_eq!(loaded.bounds.height, 720);
        assert_eq!(loaded.bounds.x, 640); // 1920 - 1280
        assert_eq!(loaded.bounds.y, 360); // 1080 - 720
        assert_eq!(loaded.display_mode, WindowDisplayMode::Maximized);

        let restored_win = restored_wm.get_or_create_main_window();
        assert_eq!(restored_win.bounds, loaded.bounds);
        assert!(restored_win.is_maximized());

        // Reject invalid bounds when saving directly
        let invalid = PersistedWindowState {
            name: "main".to_string(),
            bounds: WindowBounds {
                x: 0,
                y: 0,
                width: 200,
                height: 200,
            },
            display_mode: WindowDisplayMode::Normal,
            display_bounds: None,
            updated_at: Utc::now(),
        };
        assert!(WindowStateStore::save(&state_file, &invalid).is_err());

        // External URL allowlist enforcement
        let allowed = restored_wm.handle_window_open("https://github.com/akiver/cs-demo-manager");
        assert_eq!(allowed.action, WindowOpenAction::Deny);
        assert_eq!(
            allowed.opened_externally.as_deref(),
            Some("https://github.com/akiver/cs-demo-manager")
        );
        let blocked = restored_wm.handle_window_open("https://evil.example.com/phish");
        assert_eq!(blocked.action, WindowOpenAction::Deny);
        assert_eq!(blocked.opened_externally, None);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn auto_updater_websocket_startup_preload_and_configs_work_end_to_end() {
        let dir = unique_temp_dir("desktop_e2e");
        let catalog = I18nCatalog::english_defaults();

        // 1. Auto-updater lifecycle
        let mut wm = WindowManager::default();
        let _ = wm.get_or_create_main_window();
        let mut updater = AutoUpdaterController::initialize(false);
        let rel = UpdateMetadata {
            version: "3.22.0".to_string(),
            release_name: Some("v3.22.0".to_string()),
            release_notes: None,
            release_date: None,
            sha512: None,
        };
        let action = updater.on_update_available(rel.clone(), &catalog);
        assert!(matches!(action, AutoUpdaterAction::ShowNotification(_)));
        assert!(!updater.has_update_ready_to_install());
        assert!(updater.trigger_manual_download().is_some());
        assert!(!updater.should_check_for_updates(Utc::now() + Duration::hours(24)));
        updater.on_update_downloaded(rel.clone(), &mut wm);
        assert!(updater.has_update_ready_to_install());
        assert!(matches!(
            updater.on_update_available(rel, &catalog),
            AutoUpdaterAction::SkippedAlreadyDownloaded { .. }
        ));
        assert!(updater.should_check_for_updates(Utc::now() + Duration::hours(13)));

        // 2. WebSocket client queueing + listener dispatch
        let mut ws = create_web_socket_client(parse_web_socket_server_port(Some("5123")));
        assert_eq!(ws.connection_url(), "ws://localhost:5123?process=main");
        let req_uuid = ws.send(MainClientMessageName::StartMinimizedMode, None);
        assert_eq!(ws.queued_messages().len(), 1);
        let flushed = ws.on_connect();
        assert_eq!(flushed.len(), 1);

        let reply_msg = serde_json::to_string(&IdentifiableWebSocketMessage {
            name: "reply".to_string(),
            payload: json!({ "ok": true }),
            uuid: req_uuid.clone(),
        })
        .unwrap();
        let mut ctx = WebSocketDispatchContext::new(
            &wm,
            &catalog,
            Size {
                width: 2560,
                height: 1440,
            },
        );
        ws.handle_incoming_message(&reply_msg, &mut ctx).unwrap();
        assert_eq!(
            ws.reply_state(&req_uuid),
            Some(&PendingReplyState::Resolved {
                payload: json!({ "ok": true })
            })
        );

        // Server asks for screen size -> client replies with Size
        let screen_req = serde_json::to_string(&IdentifiableWebSocketMessage {
            name: MainServerMessageName::GetScreenSize.as_str().to_string(),
            payload: json!(null),
            uuid: "req-screen-1".to_string(),
        })
        .unwrap();
        let replies = ws.handle_incoming_message(&screen_req, &mut ctx).unwrap();
        assert_eq!(replies.len(), 1);
        let parsed_reply: IdentifiableWebSocketMessage = serde_json::from_str(&replies[0]).unwrap();
        assert_eq!(parsed_reply.name, "reply");
        assert_eq!(parsed_reply.payload, json!({ "width": 2560, "height": 1440 }));

        // Unfocused window receives banned accounts & Steam API 429 notifications
        wm.get_main_window_mut().unwrap().blur();
        let mut unfocused_ctx = WebSocketDispatchContext::new(
            &wm,
            &catalog,
            Size {
                width: 1920,
                height: 1080,
            },
        );
        let banned_msg = serde_json::to_string(&IdentifiableWebSocketMessage {
            name: MainServerMessageName::NewBannedAccounts.as_str().to_string(),
            payload: json!(["76561198000000001", "76561198000000002"]),
            uuid: "ban-1".to_string(),
        })
        .unwrap();
        ws.handle_incoming_message(&banned_msg, &mut unfocused_ctx)
            .unwrap();
        assert_eq!(unfocused_ctx.notifications.len(), 1);
        assert_eq!(unfocused_ctx.notifications[0].title, "2 new banned players!");
        assert_eq!(
            unfocused_ctx.notifications[0].click_action,
            Some(NotificationClickAction::NavigateToBans)
        );

        let err_msg = serde_json::to_string(&IdentifiableWebSocketMessage {
            name: MainServerMessageName::NewBannedAccountsError
                .as_str()
                .to_string(),
            payload: json!(error_codes::STEAM_API_TOO_MANY_REQUESTS),
            uuid: "ban-err-1".to_string(),
        })
        .unwrap();
        ws.handle_incoming_message(&err_msg, &mut unfocused_ctx)
            .unwrap();
        assert_eq!(unfocused_ctx.notifications.len(), 2);
        assert_eq!(
            unfocused_ctx.notifications[1].body,
            "Steam API returned a 429 status code"
        );

        // Banned notification click navigates to bans
        let n = build_new_banned_players_notification(3, &catalog);
        assert_eq!(n.title, "3 new banned players!");
        handle_new_banned_players_notification_click(&mut wm);
        assert!(
            wm.get_main_window()
                .unwrap()
                .sent_messages
                .iter()
                .any(|m| m.channel == IpcChannel::NavigateToBans)
        );

        // 3. System startup behavior & PATH injection
        assert_eq!(
            parse_windows_run_entry(Some(r#""C:\My User\csdm.exe" --login --minimized"#)),
            StartupBehavior::Minimized
        );
        assert_eq!(
            build_windows_quoted_run_value(r"C:\My User\csdm.exe", StartupBehavior::Minimized),
            Some(r#""C:\My User\csdm.exe" --login --minimized"#.to_string())
        );
        let linux_desktop = render_linux_desktop_entry("/usr/bin/csdm", StartupBehavior::Minimized);
        assert_eq!(parse_linux_desktop_file(&linux_desktop), StartupBehavior::Minimized);
        assert_eq!(
            plan_system_startup_update(
                Platform::Windows,
                true,
                "C:\\app.exe",
                &dir,
                StartupBehavior::On
            ),
            SystemStartupUpdatePlan::NoOpDevMode
        );
        assert!(!should_inject_path(Platform::Windows));
        assert!(should_inject_path(Platform::MacOs));
        assert_eq!(
            parse_path_from_env_output("HOME=/Users/dev\nPATH=/opt/homebrew/bin:/usr/bin\n").unwrap(),
            "/opt/homebrew/bin:/usr/bin"
        );

        // 4. Preload result, element-to-image, demo audio, changelog sentinel
        let ok_res = PreloadResult::ok("ok");
        assert!(is_success_result(&ok_res));
        let err_res: PreloadResult<String> = PreloadResult::err(error_codes::FILE_NOT_FOUND);
        assert!(!is_success_result(&err_res));

        let img_opts = ElementToImageOptions {
            element_width: 800,
            element_height: 600,
            file_name: "heatmap".to_string(),
            title: "Export heatmap".to_string(),
        };
        let save_opts = build_element_save_dialog_options(&img_opts);
        assert_eq!(save_opts.default_path.as_deref(), Some("heatmap.png"));
        let layout = compute_element_capture_layout(&img_opts);
        assert_eq!((layout.width, layout.height), (820, 620));
        assert_eq!(decode_base64("SGVsbG8=").unwrap(), b"Hello");
        let png_out = dir.join("out.png");
        assert_eq!(
            write_base64_png_file(&png_out, "data:image/png;base64,SGVsbG8=").unwrap(),
            5
        );

        let audio_file = dir.join("match.wav");
        std::fs::write(&audio_file, b"RIFFDATA").unwrap();
        assert!(is_supported_audio_extension(&audio_file));
        assert!(!is_supported_audio_extension(PathBuf::from("a.txt").as_path()));
        let loaded_audio = get_demo_audio_data("chk1", &audio_file, |_| 2.5)
            .unwrap()
            .expect("audio data");
        assert_eq!(loaded_audio.audio_bytes, b"RIFFDATA");
        assert_eq!(loaded_audio.offset_seconds, 2.5);

        let static_dir = dir.join("static");
        let sentinel = write_changelog_sentinel(&static_dir).unwrap();
        assert!(sentinel.exists());
        let env = PreloadEnvironment::new(
            Platform::Windows,
            DEFAULT_WEB_SOCKET_SERVER_PORT,
            static_dir.clone(),
            dir.join("pg"),
            vec![],
        );
        let mut bridge = PreloadBridge::new(env);
        assert!(PRELOAD_API_MEMBERS.contains(&"shouldShowChangelog"));
        assert!(bridge.should_show_changelog().unwrap());
        assert!(!bridge.should_show_changelog().unwrap());
        let sub_id = bridge.subscribe(IpcChannel::OpenDemFile).unwrap();
        assert_eq!(bridge.listener_count(IpcChannel::OpenDemFile), 1);
        assert!(bridge.unsubscribe(IpcChannel::OpenDemFile, sub_id));
        assert!(bridge.subscribe(IpcChannel::MaximizeWindow).is_err());

        // 5. DesktopMainApp bootstrap & lifecycle + configs
        let mut app = DesktopMainApp::bootstrap(
            MainBootstrapOptions {
                app_name: "DemoStrike".to_string(),
                app_path: dir.to_string_lossy().into_owned(),
                executable_path: r"C:\Apps\DemoStrike.exe".to_string(),
                platform: Platform::Windows,
                is_dev: true,
                single_instance_lock_acquired: true,
                argv: vec!["demostrike".to_string(), "C:/demos/pro.dem".to_string()],
                mac_was_opened_at_login: false,
                web_socket_server_port: DEFAULT_WEB_SOCKET_SERVER_PORT,
                dev_server_url: Some(demostrike_vite_config().dev_server_url()),
                settings: DesktopRuntimeSettings {
                    static_folder_path: static_dir,
                    ..DesktopRuntimeSettings::default()
                },
            },
            &dir.join("translations"),
        );
        assert_eq!(app.app_user_model_id, APP_USER_MODEL_ID);
        assert_eq!(
            get_demo_path_from_arguments(&["app".to_string(), "x.dem".to_string()]),
            Some("x.dem".to_string())
        );
        assert_eq!(
            compute_login_launch_mode(
                Platform::Windows,
                &["--login".to_string(), "--minimized".to_string()],
                false,
                false
            )
            .should_start_minimized,
            true
        );
        assert_eq!(app.dev_tools_plan.extensions.len(), 2);
        assert_eq!(
            install_dev_tools_plan(true).extensions[0],
            DevToolsExtension::ReactDeveloperTools
        );
        assert!(app.on_open_file("C:/demos/second.dem"));
        assert!(!app.on_open_file("C:/demos/readme.txt"));
        assert_eq!(
            app.on_open_protocol_url("demostrike://downloads").unwrap(),
            ProtocolRoute::OpenDownloads
        );

        // 6. Lingui + Vite configs + locale folder fallback
        assert_eq!(get_locale_folder_name("pt-BR"), "pt-BR");
        assert_eq!(get_locale_folder_name("fr-FR"), "fr");
        assert_eq!(load_i18n(&dir.join("no-such-dir"), "fr").locale, "en");
        assert_eq!(electron_main_lingui_config().locales.len(), 9);
        assert_eq!(ui_lingui_config().locales.len(), UI_LOCALES.len());
        let ds_vite = demostrike_vite_config();
        assert_eq!(ds_vite.server.port, DEMOSTRIKE_DEV_PORT);
        assert_eq!(ds_vite.dev_server_url(), "http://127.0.0.1:1420");
        let up_vite = UpstreamViteConfig::for_project(&dir, false);
        assert_eq!(up_vite.build.target, UPSTREAM_CHROME_TARGET);
        assert_eq!(
            up_vite.define.get("APP_VERSION").map(String::as_str),
            Some(format!("\"{UPSTREAM_APP_VERSION}\"").as_str())
        );

        let _ = std::fs::remove_dir_all(&dir);
    }
}
