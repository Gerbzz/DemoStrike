//! Pure-Rust port of `src/electron-main` and `src/electron-main/web-socket`.

pub mod auto_updater;
pub mod create_application_menu;
pub mod create_tray;
pub mod create_tray_menu;
pub mod get_argument_value_from_array;
pub mod inject_path_variable_into_process;
pub mod install_dev_tools;
pub mod lingui_config;
pub mod listen_for_context_menu;
pub mod load_i18n;
pub mod main_lifecycle;
pub mod register_main_process_listeners;
pub mod show_new_banned_players_notification;
pub mod system_startup_behavior;
pub mod web_socket;
pub mod window_manager;
