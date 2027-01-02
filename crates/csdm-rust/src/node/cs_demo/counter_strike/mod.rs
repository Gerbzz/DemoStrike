//! Pure-Rust port of the `node/counter-strike` bucket (63 TypeScript files).

pub mod errors;
pub mod json_actions;
pub mod launcher;
pub mod paths;
pub mod plugins;
pub mod video_config;

pub use errors::CounterStrikeError;
pub use json_actions::{
    build_player_highlights_json, build_player_lowlights_json, build_player_rounds_json,
    delete_playback_files, generate_player_highlights_json_file,
    generate_player_lowlights_json_file, generate_player_rounds_json_file, get_cameras_file_path,
    get_timeline_file_path, write_cameras_file, write_playback_files, write_timeline_file,
    JsonAction, JsonActionSequence, JsonActionsFileGenerator, MatchTimelineFile,
    PlaybackFilesDataSource, PlayerFocusId, PlayerHighlightsParams, PlayerPlaybackRound,
    PlayerRoundsParams, MIN_ACTION_TICK,
};
pub use launcher::{
    assert_demo_exists, assert_demo_path_is_valid, assert_players_slots_are_defined,
    assert_steam_is_running_with, begin_game_launch, build_counter_strike_command,
    build_counter_strike_launch_args, build_spectate_server_cfg, capture_player_view,
    classify_counter_strike_exit, detect_demo_game, detect_demo_game_from_bytes,
    generate_player_voices_values, is_current_game_launch, plan_counter_strike_hlae_launch,
    plan_counter_strike_launch, prepare_watch_demo, prepare_watch_player_as_suspect,
    prepare_watch_player_highlights, prepare_watch_player_lowlights, prepare_watch_player_rounds,
    register_ffmpeg_location, try_starting_demo_through_web_socket, CapturePlayerViewPayload,
    CounterStrikeLaunchPlan, GameWebSocketBridge, GameWebSocketMessage, HlaeLaunchOptions,
    HlaeLaunchPlan, LaunchMode, PlayerVoicesBitmask, StartCounterStrikeOptions, TickCommand,
    WatchDemoOptions, USER_CFG_FILE_NAME, WEB_SOCKET_SERVER_PORT_ENV_NAME,
};
pub use paths::{
    assert_counter_strike_is_running, assert_counter_strike_is_running_with,
    build_folder_path_from_custom_executable_path, expected_counter_strike_executable_path,
    find_steam_app_folder_path, find_steam_app_folder_path_from_vdf,
    get_counter_strike_executable_path, get_counter_strike_log_file_path,
    get_counter_strike_log_folder_path_from_executable, get_counter_strike_process_names,
    get_counter_strike_process_names_for_platform, get_csgo_folder_path_from_steam,
    get_csgo_folder_path_or_throw, get_custom_counter_strike_executable_path,
    get_default_cs2_folders, get_default_csgo_folders, get_game_steam_app,
    get_recording_folder_path, get_recording_folder_path_from_root, get_steam_folder_path,
    get_steam_linux_runtime_sniper_folder_path, get_steam_process_names_for_platform,
    is_counter_strike_running, is_counter_strike_running_with, is_steam_running,
    is_steam_running_with, kill_counter_strike_processes, kill_counter_strike_processes_with,
    parse_reg_query_steam_path, resolve_steam_folder_path, sanitize_path_from_registry,
    OsProcessManager, ProcessManager, SteamAppSpec, STEAM_LINUX_RUNTIME_SNIPER_APP,
};
pub use plugins::{
    build_cfg_folder_env, build_cs2_vulkan_layer_env, build_cs2_vulkan_layer_manifest,
    get_cfg_folder_location, get_cs2_bundled_binary_name, get_cs2_bundled_vulkan_layer_name,
    get_cs2_game_info_file_path, get_cs2_log_folder, get_cs2_server_plugin_folder,
    get_cs2_vulkan_layer_folder, get_csgo_plugin_binary_name, install_counter_strike_server_plugin,
    install_cs2_server_plugin, install_csgo_server_plugin, patch_cs2_gameinfo_content,
    uninstall_counter_strike_server_plugin, uninstall_cs2_server_plugin,
    uninstall_csgo_server_plugin, VulkanImplicitLayerManifest, VulkanLayerDescriptor,
    VULKAN_LAYER_DISABLE_ENV_NAME, VULKAN_LAYER_ENABLE_ENV_NAME, VULKAN_LAYER_LIBRARY_NAME,
    VULKAN_LAYER_MANIFEST_NAME, VULKAN_LAYER_NAME,
};
pub use video_config::{
    enable_fullscreen_windowed, enable_fullscreen_windowed_for_cs2,
    enable_fullscreen_windowed_for_csgo, patch_cs2_video_vdf, patch_csgo_video_vdf,
    EnableFullscreenWindowedOptions,
};
