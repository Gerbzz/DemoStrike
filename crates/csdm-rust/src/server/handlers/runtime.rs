//! Pure-Rust handler runtime trait and deterministic in-memory implementation.
//!
//! Each handler delegates side effects (DB, filesystem, queues, Counter-Strike, push bus)
//! through `HandlerRuntime`, keeping every handler's orchestration, validation, error
//! mapping, and push-message semantics 100% pure Rust and unit-testable.

use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap, HashSet};

use super::error::{ErrorCode, RuntimeError};
use super::renderer_cameras_and_maps::{CameraPayload, MapPayload, UpdateCameraPayload};
use super::renderer_counter_strike::{
    StartCounterStrikePayload, WatchDemoPayload, WatchPlayerAsSuspectPayload,
    WatchPlayerHighlightsPayload, WatchPlayerLowlightsPayload, WatchPlayerRoundsPayload,
};
use super::renderer_matches_and_rounds::{
    ExportChatMessagesPayload, ExportMatchesChatMessagesPayload, ExportMatchesToJsonPayload,
    Fetch2dViewerDataSuccessPayload, MatchSheetsVisibility,
};
use super::renderer_players_teams_search_tags::{
    FetchPlayerPayload, PlayerSheetsVisibility, SearchPayload,
};
use super::types::{
    AddVideoPayload, Analysis, BanStats, Camera, CapturePlayerViewPayload,
    DatabaseConnectionSettings, DatabaseMode, DatabaseSettings, Demo, DemoSource, DemoType,
    DemosTableFilter, Download, ExportVoiceMode, FaceitAccount, FiveEPlayAccount, Game,
    GrenadeBounceRecord, GrenadeProjectileDestroyRecord, IgnoredSteamAccount, ImageFormat,
    ImportV2BackupOptions, ImportV2BackupResult, InsertTagPayload, LoadDemosProgress,
    Map, MapBombDamage, MapNamesFilter, MatchFilters, MatchHeatmapFilter, Migration,
    PartialFfmpegSettings, PartialHlaeSettings, PlayerHeatmapFilter, PlayerResult, PlayersFilter,
    PlayersTableFilter, Point, RenownAccount, SearchFilter, ServerPushMessage,
    ServerPushMessageName, ShotRecord, Tag, TeamFilters, TeamHeatmapFilter, TeamNamesPerChecksum,
    TeamsTableFilter, Video, VideoStatus, WatchVideoSequencesPayload,
};

/// Options passed when queueing demos for analysis.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AddDemosToAnalysesOptions {
    pub analyze_positions: Option<bool>,
    pub client_id: Option<String>,
}

/// Abstract service bus invoked by all 135 ported server handlers.
pub trait HandlerRuntime {
    // --- Server / daemon / push bus ---
    fn daemon_version(&self) -> String;
    fn is_dev(&self) -> bool;
    fn has_work_in_progress(&self) -> bool;
    fn client_count(&self) -> usize;
    fn is_cli_client_connected(&self, client_id: &str) -> bool;
    fn is_game_connected(&self) -> bool;
    fn is_windows(&self) -> bool;
    fn send_push_message(&mut self, message: ServerPushMessage);
    fn delete_daemon_info_file(&mut self) -> Result<(), RuntimeError>;
    fn schedule_exit_daemon(&mut self, delay_ms: u64);
    fn abort_renderer_controller(&mut self);
    fn create_renderer_abort_controller(&mut self);
    fn start_background_tasks(&mut self);
    fn stop_background_tasks(&mut self);

    // --- Settings ---
    fn initialize_settings(&mut self) -> Result<Value, RuntimeError>;
    fn get_settings(&self) -> Result<Value, RuntimeError>;
    fn get_database_settings_from_config(&self) -> Result<DatabaseSettings, RuntimeError>;
    fn playback_use_hlae(&self) -> Result<bool, RuntimeError>;
    fn update_ffmpeg_settings_and_notify(
        &mut self,
        settings: PartialFfmpegSettings,
    ) -> Result<(), RuntimeError>;
    fn update_hlae_settings_and_notify(
        &mut self,
        settings: PartialHlaeSettings,
    ) -> Result<(), RuntimeError>;
    fn remove_tag_id_from_settings(&mut self, tag_id: &str) -> Result<(), RuntimeError>;
    fn reset_tables_state(&mut self) -> Result<(), RuntimeError>;

    // --- Database lifecycle & queries ---
    fn ensure_database_connection(&mut self) -> Result<(), RuntimeError>;
    fn start_database_connection(
        &mut self,
        settings: &DatabaseSettings,
    ) -> Result<(), RuntimeError>;
    fn destroy_database_connection(&mut self) -> Result<(), RuntimeError>;
    fn stop_embedded_postgresql_if_unused(&mut self) -> Result<(), RuntimeError>;
    fn delete_embedded_database_data(&mut self) -> Result<(), RuntimeError>;
    fn get_database_connection_settings(&self) -> Result<DatabaseConnectionSettings, RuntimeError>;
    fn get_postgresql_version(&self) -> Result<String, RuntimeError>;
    fn get_database_size(&self) -> Result<String, RuntimeError>;
    fn reset_database(&mut self) -> Result<(), RuntimeError>;
    fn delete_all_demos_from_db(&mut self) -> Result<(), RuntimeError>;
    fn delete_orphan_demo_paths(&mut self) -> Result<(), RuntimeError>;
    fn delete_positions(&mut self) -> Result<(), RuntimeError>;
    fn vacuum_full(&mut self) -> Result<(), RuntimeError>;
    fn import_data_from_v2_backup(
        &mut self,
        options: &ImportV2BackupOptions,
    ) -> Result<ImportV2BackupResult, RuntimeError>;
    fn fetch_migrations(&self, limit: usize) -> Result<Vec<Migration>, RuntimeError>;

    // --- Demos & Analyses ---
    fn get_demo_from_file_path(&self, demo_path: &str) -> Result<Demo, RuntimeError>;
    fn load_demo_by_path(&self, demo_path: &str) -> Result<Demo, RuntimeError>;
    fn get_demo_checksum_from_demo_path(&self, demo_path: &str) -> Result<String, RuntimeError>;
    fn is_demo_by_path_in_database(&self, demo_path: &str) -> Result<bool, RuntimeError>;
    fn fetch_match_checksums(&self) -> Result<Vec<String>, RuntimeError>;
    fn get_analyses(&self) -> Vec<Analysis>;
    fn add_demos_to_analyses(
        &mut self,
        demos: Vec<Demo>,
        options: AddDemosToAnalysesOptions,
    ) -> Result<(), RuntimeError>;
    fn remove_demos_from_analyses(&mut self, checksums: &[String]);
    fn clear_analyses(&mut self);
    fn fetch_demos_table(
        &mut self,
        filter: &DemosTableFilter,
        on_progress: &mut dyn FnMut(LoadDemosProgress),
    ) -> Result<Vec<Demo>, RuntimeError>;
    fn delete_demos(&mut self, demos: Vec<Demo>) -> Result<(Vec<Demo>, Vec<Demo>), RuntimeError>;
    fn rename_demo(&mut self, checksum: &str, name: &str) -> Result<(), RuntimeError>;
    fn update_demos_source(
        &mut self,
        checksums: &[String],
        source: DemoSource,
    ) -> Result<(), RuntimeError>;
    fn update_demos_type(
        &mut self,
        checksums: &[String],
        demo_type: DemoType,
    ) -> Result<(), RuntimeError>;
    fn start_csgo_voice_extractor(
        &mut self,
        demo_path: &str,
        output_folder_path: &str,
        mode: ExportVoiceMode,
        steam_ids: &[String],
    ) -> Result<(), RuntimeError>;

    // --- Matches, Rounds & Exports ---
    fn fetch_matches_table(&self, filters: &MatchFilters) -> Result<Vec<Value>, RuntimeError>;
    fn fetch_matches_by_checksums(&self, checksums: &[String]) -> Result<Vec<Value>, RuntimeError>;
    fn delete_matches_by_checksums(&mut self, checksums: &[String]) -> Result<(), RuntimeError>;
    fn fetch_match_duels_matrix_rows(&self, checksum: &str) -> Result<Vec<Value>, RuntimeError>;
    fn fetch_match_flashbang_matrix_rows(&self, checksum: &str) -> Result<Vec<Value>, RuntimeError>;
    fn fetch_grenade_shots(&self, checksum: &str) -> Result<Vec<ShotRecord>, RuntimeError>;
    fn fetch_grenade_bounces(
        &self,
        checksum: &str,
    ) -> Result<Vec<GrenadeBounceRecord>, RuntimeError>;
    fn fetch_grenade_projectiles_destroy(
        &self,
        checksum: &str,
    ) -> Result<Vec<GrenadeProjectileDestroyRecord>, RuntimeError>;
    fn fetch_2d_viewer_data(
        &self,
        checksum: &str,
        round_number: i32,
        demo_file_path: &str,
        tickrate: f64,
    ) -> Result<Fetch2dViewerDataSuccessPayload, RuntimeError>;
    fn read_map_bomb_damage(
        &self,
        map_name: &str,
        game: Game,
    ) -> Result<Option<MapBombDamage>, RuntimeError>;
    fn generate_match_positions(
        &mut self,
        demo_path: &str,
        checksum: &str,
        source: DemoSource,
        on_insertion_start: &mut dyn FnMut(),
    ) -> Result<(), RuntimeError>;
    fn insert_or_update_comment(&mut self, checksum: &str, comment: &str)
        -> Result<(), RuntimeError>;
    fn insert_or_update_round_comment(
        &mut self,
        checksum: &str,
        round_number: i32,
        comment: &str,
    ) -> Result<(), RuntimeError>;
    fn update_match_demo_location(
        &mut self,
        checksum: &str,
        demo_file_path: &str,
    ) -> Result<(), RuntimeError>;
    fn update_matches_team_names(
        &mut self,
        checksums: &[String],
        team_name_a: &str,
        team_name_b: &str,
        on_progress: &mut dyn FnMut(usize),
    ) -> Result<TeamNamesPerChecksum, RuntimeError>;
    fn export_match_chat_messages(
        &mut self,
        payload: &ExportChatMessagesPayload,
    ) -> Result<bool, RuntimeError>;
    fn export_matches_chat_messages(
        &mut self,
        payload: &ExportMatchesChatMessagesPayload,
    ) -> Result<bool, RuntimeError>;
    fn export_matches_to_json(
        &mut self,
        payload: &ExportMatchesToJsonPayload,
    ) -> Result<(), RuntimeError>;
    fn export_single_match_to_xlsx(
        &mut self,
        checksum: &str,
        output_file_path: &str,
        sheets: &MatchSheetsVisibility,
    ) -> Result<(), RuntimeError>;
    fn export_matches_to_single_xlsx(
        &mut self,
        checksums: &[String],
        output_file_path: &str,
        sheets: &MatchSheetsVisibility,
        on_sheet_start: &mut dyn FnMut(&str),
    ) -> Result<(), RuntimeError>;

    // --- Heatmaps ---
    fn fetch_match_kills_points(&self, filter: &MatchHeatmapFilter)
        -> Result<Vec<Point>, RuntimeError>;
    fn fetch_match_shots_points(&self, filter: &MatchHeatmapFilter)
        -> Result<Vec<Point>, RuntimeError>;
    fn fetch_match_positions_points(
        &self,
        filter: &MatchHeatmapFilter,
    ) -> Result<Vec<Point>, RuntimeError>;
    fn fetch_match_grenade_points(
        &self,
        filter: &MatchHeatmapFilter,
    ) -> Result<Vec<Point>, RuntimeError>;
    fn fetch_player_kills_points(
        &self,
        filter: &PlayerHeatmapFilter,
    ) -> Result<Vec<Point>, RuntimeError>;
    fn fetch_player_shots_points(
        &self,
        filter: &PlayerHeatmapFilter,
    ) -> Result<Vec<Point>, RuntimeError>;
    fn fetch_player_positions_points(
        &self,
        filter: &PlayerHeatmapFilter,
    ) -> Result<Vec<Point>, RuntimeError>;
    fn fetch_player_grenade_points(
        &self,
        filter: &PlayerHeatmapFilter,
    ) -> Result<Vec<Point>, RuntimeError>;
    fn fetch_team_kills_points(&self, filter: &TeamHeatmapFilter) -> Result<Vec<Point>, RuntimeError>;
    fn fetch_team_shots_points(&self, filter: &TeamHeatmapFilter) -> Result<Vec<Point>, RuntimeError>;
    fn fetch_team_positions_points(
        &self,
        filter: &TeamHeatmapFilter,
    ) -> Result<Vec<Point>, RuntimeError>;
    fn fetch_team_grenade_points(
        &self,
        filter: &TeamHeatmapFilter,
    ) -> Result<Vec<Point>, RuntimeError>;

    // --- Players, Teams, Search, Tags ---
    fn fetch_players_table(&self, filter: &PlayersTableFilter) -> Result<Vec<Value>, RuntimeError>;
    fn fetch_player_profile(&self, payload: &FetchPlayerPayload) -> Result<Value, RuntimeError>;
    fn fetch_player_sprays(&self, payload: &FetchPlayerPayload) -> Result<Vec<Value>, RuntimeError>;
    fn insert_or_update_player_comment(
        &mut self,
        steam_id: &str,
        comment: &str,
    ) -> Result<(), RuntimeError>;
    fn export_single_player_to_xlsx(
        &mut self,
        steam_id: &str,
        filters: Option<&MatchFilters>,
        output_file_path: &str,
        sheets: &PlayerSheetsVisibility,
    ) -> Result<(), RuntimeError>;
    fn export_players_to_single_xlsx(
        &mut self,
        steam_ids: &[String],
        output_file_path: &str,
        sheets: &PlayerSheetsVisibility,
        on_sheet_start: &mut dyn FnMut(&str),
    ) -> Result<(), RuntimeError>;
    fn fetch_teams_table(&self, filter: &TeamsTableFilter) -> Result<Vec<Value>, RuntimeError>;
    fn fetch_team(&self, filters: &TeamFilters) -> Result<Value, RuntimeError>;
    fn search_multi_kills(
        &self,
        filter: &SearchFilter,
        kill_count: u8,
    ) -> Result<Vec<Value>, RuntimeError>;
    fn search_clutches(
        &self,
        filter: &SearchFilter,
        opponent_count: u8,
    ) -> Result<Vec<Value>, RuntimeError>;
    fn search_ninja_defuse(&self, filter: &SearchFilter) -> Result<Vec<Value>, RuntimeError>;
    fn search_rounds(&self, filter: &SearchFilter) -> Result<Vec<Value>, RuntimeError>;
    fn search_kills(&self, payload: &SearchPayload) -> Result<Vec<Value>, RuntimeError>;
    fn search_map_names(&self, filter: &MapNamesFilter) -> Result<Vec<String>, RuntimeError>;
    fn search_players(&self, filter: &PlayersFilter) -> Result<Vec<PlayerResult>, RuntimeError>;
    fn fetch_tags(&self) -> Result<Vec<Tag>, RuntimeError>;
    fn insert_tag(&mut self, tag: &InsertTagPayload) -> Result<Tag, RuntimeError>;
    fn update_tag(&mut self, tag: &Tag) -> Result<(), RuntimeError>;
    fn delete_tag(&mut self, tag_id: &str) -> Result<(), RuntimeError>;
    fn update_checksums_tags(
        &mut self,
        checksums: &[String],
        tag_ids: &[String],
    ) -> Result<(), RuntimeError>;
    fn update_players_tags(
        &mut self,
        steam_ids: &[String],
        tag_ids: &[String],
    ) -> Result<(), RuntimeError>;
    fn update_round_tags(
        &mut self,
        checksum: &str,
        round_number: i32,
        tag_ids: &[String],
    ) -> Result<(), RuntimeError>;

    // --- Maps & Cameras & Filesystem ---
    fn ensure_map_images_folders_exist(&mut self) -> Result<(), RuntimeError>;
    fn fetch_maps(&self) -> Result<Vec<Map>, RuntimeError>;
    fn insert_map(&mut self, payload: &MapPayload) -> Result<Map, RuntimeError>;
    fn update_map(&mut self, payload: &MapPayload) -> Result<Map, RuntimeError>;
    fn delete_map(&mut self, map: &Map) -> Result<(), RuntimeError>;
    fn reset_default_maps(&mut self, game: Game) -> Result<(), RuntimeError>;
    fn get_map_thumbnail_base64(&self, name: &str, game: Game) -> Result<Option<String>, RuntimeError>;
    fn get_map_radar_base64(&self, name: &str, game: Game) -> Result<Option<String>, RuntimeError>;
    fn get_map_lower_radar_base64(
        &self,
        name: &str,
        game: Game,
    ) -> Result<Option<String>, RuntimeError>;
    fn write_map_thumbnail_base64(
        &mut self,
        name: &str,
        game: Game,
        base64: &str,
    ) -> Result<(), RuntimeError>;
    fn write_map_radar_base64(
        &mut self,
        name: &str,
        game: Game,
        base64: &str,
    ) -> Result<(), RuntimeError>;
    fn write_map_lower_radar_base64(
        &mut self,
        name: &str,
        game: Game,
        base64: &str,
    ) -> Result<(), RuntimeError>;

    fn ensure_cameras_previews_folder_exist(&mut self) -> Result<(), RuntimeError>;
    fn fetch_cameras(&self) -> Result<Vec<Camera>, RuntimeError>;
    fn insert_camera(&mut self, payload: &CameraPayload) -> Result<Camera, RuntimeError>;
    fn update_camera(&mut self, payload: &UpdateCameraPayload) -> Result<Camera, RuntimeError>;
    fn delete_camera(&mut self, camera_id: &str) -> Result<(), RuntimeError>;
    fn get_camera_preview_base64(&self, camera_id: &str) -> Result<Option<String>, RuntimeError>;
    fn write_camera_preview_image(
        &mut self,
        camera_id: &str,
        base64: &str,
        format: ImageFormat,
    ) -> Result<(), RuntimeError>;
    fn write_base64_file(&mut self, file_path: &str, data: &str) -> Result<(), RuntimeError>;

    // --- Counter-Strike ---
    fn is_counter_strike_running(&self) -> Result<bool, RuntimeError>;
    fn start_counter_strike(
        &mut self,
        payload: &StartCounterStrikePayload,
        on_game_start: &mut dyn FnMut(),
    ) -> Result<(), RuntimeError>;
    fn start_counter_strike_with_hlae(
        &mut self,
        game: Game,
        on_game_start: &mut dyn FnMut(),
    ) -> Result<(), RuntimeError>;
    fn watch_demo(
        &mut self,
        payload: &WatchDemoPayload,
        on_game_start: &mut dyn FnMut(),
    ) -> Result<(), RuntimeError>;
    fn watch_player_as_suspect(
        &mut self,
        payload: &WatchPlayerAsSuspectPayload,
        on_game_start: &mut dyn FnMut(),
    ) -> Result<(), RuntimeError>;
    fn watch_player_highlights(
        &mut self,
        payload: &WatchPlayerHighlightsPayload,
        on_game_start: &mut dyn FnMut(),
    ) -> Result<(), RuntimeError>;
    fn watch_player_lowlights(
        &mut self,
        payload: &WatchPlayerLowlightsPayload,
        on_game_start: &mut dyn FnMut(),
    ) -> Result<(), RuntimeError>;
    fn watch_player_rounds(
        &mut self,
        payload: &WatchPlayerRoundsPayload,
        on_game_start: &mut dyn FnMut(),
    ) -> Result<(), RuntimeError>;
    fn capture_player_view(&mut self, game: Game) -> Result<CapturePlayerViewPayload, RuntimeError>;

    // --- Downloads & Third-Party Platforms & Steam/Bans ---
    fn get_downloads(&self) -> Vec<Download>;
    fn add_download(&mut self, download: Download) -> Result<(), RuntimeError>;
    fn add_downloads(&mut self, downloads: Vec<Download>) -> Result<(), RuntimeError>;
    fn build_download_from_share_code(&self, share_code: &str) -> Result<Download, RuntimeError>;
    fn abort_download(&mut self, match_id: &str) -> Result<(), RuntimeError>;
    fn abort_downloads(&mut self) -> Result<(), RuntimeError>;
    fn fetch_last_valve_matches(
        &mut self,
        on_steam_id_detected: &mut dyn FnMut(&str),
    ) -> Result<Vec<Value>, RuntimeError>;
    fn fetch_ban_stats(&self) -> Result<BanStats, RuntimeError>;
    fn fetch_ignored_steam_accounts(&self) -> Result<Vec<IgnoredSteamAccount>, RuntimeError>;
    fn add_ignored_steam_account(
        &mut self,
        steam_identifier: &str,
    ) -> Result<IgnoredSteamAccount, RuntimeError>;
    fn delete_ignored_steam_account(&mut self, steam_id: &str) -> Result<(), RuntimeError>;
    fn update_steam_account_name(
        &mut self,
        steam_id: &str,
        name: &str,
    ) -> Result<String, RuntimeError>;

    fn fetch_faceit_accounts(&self) -> Result<Vec<FaceitAccount>, RuntimeError>;
    fn add_faceit_account(&mut self, nickname: &str) -> Result<FaceitAccount, RuntimeError>;
    fn delete_faceit_account(&mut self, account_id: &str) -> Result<(), RuntimeError>;
    fn update_current_faceit_account(&mut self, account_id: &str) -> Result<(), RuntimeError>;
    fn fetch_last_faceit_matches(&self, account_id: &str) -> Result<Vec<Value>, RuntimeError>;

    fn fetch_5eplay_accounts(&self) -> Result<Vec<FiveEPlayAccount>, RuntimeError>;
    fn add_5eplay_account(&mut self, domain_id: &str) -> Result<FiveEPlayAccount, RuntimeError>;
    fn delete_5eplay_account(&mut self, account_id: &str) -> Result<(), RuntimeError>;
    fn update_current_5eplay_account(&mut self, account_id: &str) -> Result<(), RuntimeError>;
    fn fetch_last_5eplay_matches(&self, account_id: &str) -> Result<Vec<Value>, RuntimeError>;

    fn fetch_renown_accounts(&self) -> Result<Vec<RenownAccount>, RuntimeError>;
    fn add_renown_account(&mut self, steam_id: &str) -> Result<RenownAccount, RuntimeError>;
    fn delete_renown_account(&mut self, steam_id: &str) -> Result<(), RuntimeError>;
    fn update_current_renown_account(&mut self, steam_id: &str) -> Result<(), RuntimeError>;
    fn fetch_last_renown_matches(&self, steam_id: &str) -> Result<Vec<Value>, RuntimeError>;

    // --- Video & External Tooling ---
    fn assert_video_generation_is_possible(
        &self,
        payload: &AddVideoPayload,
    ) -> Result<(), RuntimeError>;
    fn add_video_to_queue(
        &mut self,
        payload: AddVideoPayload,
        client_id: Option<&str>,
    ) -> Result<Video, RuntimeError>;
    fn get_videos(&self) -> Vec<Video>;
    fn is_video_queue_paused(&self) -> bool;
    fn pause_video_queue(&mut self);
    fn resume_video_queue(&mut self);
    fn remove_videos_from_queue(&mut self, video_ids: &[String]);
    fn watch_video_sequences(
        &mut self,
        payload: &WatchVideoSequencesPayload,
    ) -> Result<(), RuntimeError>;
    fn get_video_output_folder_path(&self, demo_file_path: &str) -> Result<String, RuntimeError>;
    fn path_exists(&self, path: &str) -> bool;
    fn default_ffmpeg_executable_path(&self) -> String;
    fn get_ffmpeg_version_from_executable(&self, path: &str) -> Result<String, RuntimeError>;
    fn get_installed_ffmpeg_version(&self) -> Result<Option<String>, RuntimeError>;
    fn check_for_ffmpeg_update(&self, version: &str) -> Result<bool, RuntimeError>;
    fn is_ffmpeg_update_available(&self) -> Result<bool, RuntimeError>;
    fn install_ffmpeg(&mut self) -> Result<String, RuntimeError>;
    fn default_hlae_executable_path(&self) -> String;
    fn get_hlae_version_from_executable(&self, path: &str) -> Result<Option<String>, RuntimeError>;
    fn get_installed_hlae_version(&self) -> Result<Option<String>, RuntimeError>;
    fn check_for_hlae_update(&self, version: &str) -> Result<bool, RuntimeError>;
    fn is_hlae_update_available(&self) -> Result<bool, RuntimeError>;
    fn install_hlae(&mut self) -> Result<String, RuntimeError>;
    fn update_hlae(&mut self) -> Result<String, RuntimeError>;
    fn get_installed_virtual_dub_version(&self) -> Result<Option<String>, RuntimeError>;
    fn install_virtual_dub(&mut self) -> Result<String, RuntimeError>;
}

/// Deterministic in-memory `HandlerRuntime` useful for testing and offline simulation.
#[derive(Debug, Default)]
pub struct InMemoryHandlerRuntime {
    pub version: String,
    pub is_dev_mode: bool,
    pub busy: bool,
    pub connected_client_count: usize,
    pub connected_cli_clients: HashSet<String>,
    pub game_connected: bool,
    pub windows_platform: bool,
    pub cs_running: bool,
    pub use_hlae: bool,
    pub push_messages: Vec<ServerPushMessage>,
    pub daemon_info_deleted: bool,
    pub scheduled_exit_delay_ms: Option<u64>,
    pub background_tasks_running: bool,
    pub abort_count: usize,
    pub db_connected: bool,
    pub embedded_pg_running: bool,
    pub fail_ensure_db: Option<RuntimeError>,
    pub fail_destroy_db: Option<RuntimeError>,
    pub fail_stop_embedded_pg: Option<RuntimeError>,
    pub db_settings: Option<DatabaseSettings>,
    pub pg_version: String,
    pub db_size: String,
    pub demos_by_path: HashMap<String, Demo>,
    pub checksums_by_path: HashMap<String, String>,
    pub match_checksums: Vec<String>,
    pub matches_by_checksum: HashMap<String, Value>,
    pub analyses: Vec<Analysis>,
    pub queued_analysis_demos: Vec<Demo>,
    pub downloads: Vec<Download>,
    pub videos: Vec<Video>,
    pub video_queue_paused: bool,
    pub tags: Vec<Tag>,
    pub maps: Vec<Map>,
    pub cameras: Vec<Camera>,
    pub faceit_accounts: Vec<FaceitAccount>,
    pub five_eplay_accounts: Vec<FiveEPlayAccount>,
    pub renown_accounts: Vec<RenownAccount>,
    pub ignored_steam_accounts: Vec<IgnoredSteamAccount>,
    pub bomb_damage_by_map: HashMap<(String, Game), MapBombDamage>,
    pub shots_by_checksum: HashMap<String, Vec<ShotRecord>>,
    pub bounces_by_checksum: HashMap<String, Vec<GrenadeBounceRecord>>,
    pub destroys_by_checksum: HashMap<String, Vec<GrenadeProjectileDestroyRecord>>,
    pub existing_paths: HashSet<String>,
    pub ffmpeg_versions: HashMap<String, String>,
    pub hlae_versions: HashMap<String, Option<String>>,
    pub voice_extractor_errors: HashMap<String, RuntimeError>,
    pub voice_extracted_paths: Vec<String>,
    pub watch_demo_starts_game: bool,
    pub last_search_tag: Option<String>,
    pub last_heatmap_tag: Option<String>,
    pub vacuum_called: bool,
    pub orphan_demos_cleared: bool,
    pub all_demos_cleared: bool,
    pub positions_cleared: bool,
    pub written_files: BTreeMap<String, String>,
    pub written_map_assets: Vec<String>,
    pub written_camera_previews: Vec<(String, ImageFormat)>,
    pub camera_previews: HashMap<String, String>,
    pub map_thumbnails: HashMap<String, String>,
    pub map_radars: HashMap<String, String>,
    pub map_lower_radars: HashMap<String, String>,
    pub last_migrations_limit: usize,
}

impl InMemoryHandlerRuntime {
    pub fn new() -> Self {
        Self {
            version: "3.15.0".to_string(),
            pg_version: "16.4".to_string(),
            db_size: "42 MB".to_string(),
            windows_platform: true,
            watch_demo_starts_game: true,
            db_settings: Some(DatabaseSettings {
                mode: DatabaseMode::Embedded,
                hostname: "127.0.0.1".to_string(),
                port: 5432,
                username: "postgres".to_string(),
                password: "password".to_string(),
                database: "csdm".to_string(),
            }),
            ..Self::default()
        }
    }
}

impl HandlerRuntime for InMemoryHandlerRuntime {
    fn daemon_version(&self) -> String {
        self.version.clone()
    }
    fn is_dev(&self) -> bool {
        self.is_dev_mode
    }
    fn has_work_in_progress(&self) -> bool {
        self.busy
    }
    fn client_count(&self) -> usize {
        self.connected_client_count
    }
    fn is_cli_client_connected(&self, client_id: &str) -> bool {
        self.connected_cli_clients.contains(client_id)
    }
    fn is_game_connected(&self) -> bool {
        self.game_connected
    }
    fn is_windows(&self) -> bool {
        self.windows_platform
    }
    fn send_push_message(&mut self, message: ServerPushMessage) {
        self.push_messages.push(message);
    }
    fn delete_daemon_info_file(&mut self) -> Result<(), RuntimeError> {
        self.daemon_info_deleted = true;
        Ok(())
    }
    fn schedule_exit_daemon(&mut self, delay_ms: u64) {
        self.scheduled_exit_delay_ms = Some(delay_ms);
    }
    fn abort_renderer_controller(&mut self) {
        self.abort_count += 1;
    }
    fn create_renderer_abort_controller(&mut self) {}
    fn start_background_tasks(&mut self) {
        self.background_tasks_running = true;
    }
    fn stop_background_tasks(&mut self) {
        self.background_tasks_running = false;
    }

    fn initialize_settings(&mut self) -> Result<Value, RuntimeError> {
        Ok(json!({ "schemaVersion": 1 }))
    }
    fn get_settings(&self) -> Result<Value, RuntimeError> {
        Ok(json!({ "schemaVersion": 1 }))
    }
    fn get_database_settings_from_config(&self) -> Result<DatabaseSettings, RuntimeError> {
        self.db_settings
            .clone()
            .ok_or_else(|| RuntimeError::unexpected("missing database settings"))
    }
    fn playback_use_hlae(&self) -> Result<bool, RuntimeError> {
        Ok(self.use_hlae)
    }
    fn update_ffmpeg_settings_and_notify(
        &mut self,
        settings: PartialFfmpegSettings,
    ) -> Result<(), RuntimeError> {
        self.push_messages.push(ServerPushMessage::with_payload(
            ServerPushMessageName::SettingsUpdated,
            &json!({ "video": { "ffmpegSettings": settings } }),
        ));
        Ok(())
    }
    fn update_hlae_settings_and_notify(
        &mut self,
        settings: PartialHlaeSettings,
    ) -> Result<(), RuntimeError> {
        self.push_messages.push(ServerPushMessage::with_payload(
            ServerPushMessageName::SettingsUpdated,
            &json!({ "video": { "hlae": settings } }),
        ));
        Ok(())
    }
    fn remove_tag_id_from_settings(&mut self, _tag_id: &str) -> Result<(), RuntimeError> {
        Ok(())
    }
    fn reset_tables_state(&mut self) -> Result<(), RuntimeError> {
        Ok(())
    }

    fn ensure_database_connection(&mut self) -> Result<(), RuntimeError> {
        if let Some(err) = &self.fail_ensure_db {
            return Err(err.clone());
        }
        self.db_connected = true;
        Ok(())
    }
    fn start_database_connection(
        &mut self,
        settings: &DatabaseSettings,
    ) -> Result<(), RuntimeError> {
        if let Some(err) = &self.fail_ensure_db {
            return Err(err.clone());
        }
        self.db_settings = Some(settings.clone());
        self.db_connected = true;
        Ok(())
    }
    fn destroy_database_connection(&mut self) -> Result<(), RuntimeError> {
        if let Some(err) = &self.fail_destroy_db {
            return Err(err.clone());
        }
        self.db_connected = false;
        Ok(())
    }
    fn stop_embedded_postgresql_if_unused(&mut self) -> Result<(), RuntimeError> {
        if let Some(err) = &self.fail_stop_embedded_pg {
            return Err(err.clone());
        }
        self.embedded_pg_running = false;
        Ok(())
    }
    fn delete_embedded_database_data(&mut self) -> Result<(), RuntimeError> {
        Ok(())
    }
    fn get_database_connection_settings(&self) -> Result<DatabaseConnectionSettings, RuntimeError> {
        let s = self.get_database_settings_from_config()?;
        Ok(DatabaseConnectionSettings {
            hostname: s.hostname,
            port: s.port,
            username: s.username,
            password: s.password,
            database: s.database,
        })
    }
    fn get_postgresql_version(&self) -> Result<String, RuntimeError> {
        Ok(self.pg_version.clone())
    }
    fn get_database_size(&self) -> Result<String, RuntimeError> {
        Ok(self.db_size.clone())
    }
    fn reset_database(&mut self) -> Result<(), RuntimeError> {
        self.match_checksums.clear();
        self.matches_by_checksum.clear();
        Ok(())
    }
    fn delete_all_demos_from_db(&mut self) -> Result<(), RuntimeError> {
        self.all_demos_cleared = true;
        Ok(())
    }
    fn delete_orphan_demo_paths(&mut self) -> Result<(), RuntimeError> {
        self.orphan_demos_cleared = true;
        Ok(())
    }
    fn delete_positions(&mut self) -> Result<(), RuntimeError> {
        self.positions_cleared = true;
        Ok(())
    }
    fn vacuum_full(&mut self) -> Result<(), RuntimeError> {
        self.vacuum_called = true;
        Ok(())
    }
    fn import_data_from_v2_backup(
        &mut self,
        _options: &ImportV2BackupOptions,
    ) -> Result<ImportV2BackupResult, RuntimeError> {
        Ok(ImportV2BackupResult::default())
    }
    fn fetch_migrations(&self, _limit: usize) -> Result<Vec<Migration>, RuntimeError> {
        Ok(vec![Migration {
            version: 1,
            date: "2026-01-01T00:00:00.000Z".to_string(),
        }])
    }

    fn get_demo_from_file_path(&self, demo_path: &str) -> Result<Demo, RuntimeError> {
        self.demos_by_path
            .get(demo_path)
            .cloned()
            .ok_or_else(|| RuntimeError::coded(ErrorCode::DemoNotFound, "Demo not found"))
    }
    fn load_demo_by_path(&self, demo_path: &str) -> Result<Demo, RuntimeError> {
        self.get_demo_from_file_path(demo_path)
    }
    fn get_demo_checksum_from_demo_path(&self, demo_path: &str) -> Result<String, RuntimeError> {
        if let Some(cs) = self.checksums_by_path.get(demo_path) {
            return Ok(cs.clone());
        }
        self.demos_by_path
            .get(demo_path)
            .map(|d| d.checksum.clone())
            .ok_or_else(|| RuntimeError::coded(ErrorCode::DemoNotFound, "Demo not found"))
    }
    fn is_demo_by_path_in_database(&self, demo_path: &str) -> Result<bool, RuntimeError> {
        Ok(self.demos_by_path.contains_key(demo_path))
    }
    fn fetch_match_checksums(&self) -> Result<Vec<String>, RuntimeError> {
        Ok(self.match_checksums.clone())
    }
    fn get_analyses(&self) -> Vec<Analysis> {
        self.analyses.clone()
    }
    fn add_demos_to_analyses(
        &mut self,
        demos: Vec<Demo>,
        _options: AddDemosToAnalysesOptions,
    ) -> Result<(), RuntimeError> {
        self.queued_analysis_demos.extend(demos);
        Ok(())
    }
    fn remove_demos_from_analyses(&mut self, checksums: &[String]) {
        self.analyses
            .retain(|a| !checksums.contains(&a.demo_checksum));
        self.queued_analysis_demos
            .retain(|d| !checksums.contains(&d.checksum));
    }
    fn clear_analyses(&mut self) {
        self.analyses.clear();
        self.queued_analysis_demos.clear();
    }
    fn fetch_demos_table(
        &mut self,
        _filter: &DemosTableFilter,
        on_progress: &mut dyn FnMut(LoadDemosProgress),
    ) -> Result<Vec<Demo>, RuntimeError> {
        let demos: Vec<Demo> = self.demos_by_path.values().cloned().collect();
        on_progress(LoadDemosProgress {
            step: super::types::LoadDemosStep::LoadingDemos,
            current: demos.len(),
            total: demos.len(),
        });
        Ok(demos)
    }
    fn delete_demos(&mut self, demos: Vec<Demo>) -> Result<(Vec<Demo>, Vec<Demo>), RuntimeError> {
        for d in &demos {
            self.demos_by_path.remove(&d.file_path);
        }
        Ok((demos, Vec::new()))
    }
    fn rename_demo(&mut self, _checksum: &str, _name: &str) -> Result<(), RuntimeError> {
        Ok(())
    }
    fn update_demos_source(
        &mut self,
        _checksums: &[String],
        _source: DemoSource,
    ) -> Result<(), RuntimeError> {
        Ok(())
    }
    fn update_demos_type(
        &mut self,
        _checksums: &[String],
        _demo_type: DemoType,
    ) -> Result<(), RuntimeError> {
        Ok(())
    }
    fn start_csgo_voice_extractor(
        &mut self,
        demo_path: &str,
        _output_folder_path: &str,
        _mode: ExportVoiceMode,
        _steam_ids: &[String],
    ) -> Result<(), RuntimeError> {
        if let Some(err) = self.voice_extractor_errors.get(demo_path) {
            return Err(err.clone());
        }
        self.voice_extracted_paths.push(demo_path.to_string());
        Ok(())
    }

    fn fetch_matches_table(&self, _filters: &MatchFilters) -> Result<Vec<Value>, RuntimeError> {
        Ok(self.matches_by_checksum.values().cloned().collect())
    }
    fn fetch_matches_by_checksums(&self, checksums: &[String]) -> Result<Vec<Value>, RuntimeError> {
        Ok(checksums
            .iter()
            .filter_map(|cs| self.matches_by_checksum.get(cs).cloned())
            .collect())
    }
    fn delete_matches_by_checksums(&mut self, checksums: &[String]) -> Result<(), RuntimeError> {
        for cs in checksums {
            self.matches_by_checksum.remove(cs);
            self.match_checksums.retain(|c| c != cs);
        }
        Ok(())
    }
    fn fetch_match_duels_matrix_rows(&self, _checksum: &str) -> Result<Vec<Value>, RuntimeError> {
        Ok(Vec::new())
    }
    fn fetch_match_flashbang_matrix_rows(
        &self,
        _checksum: &str,
    ) -> Result<Vec<Value>, RuntimeError> {
        Ok(Vec::new())
    }
    fn fetch_grenade_shots(&self, checksum: &str) -> Result<Vec<ShotRecord>, RuntimeError> {
        Ok(self
            .shots_by_checksum
            .get(checksum)
            .cloned()
            .unwrap_or_default())
    }
    fn fetch_grenade_bounces(
        &self,
        checksum: &str,
    ) -> Result<Vec<GrenadeBounceRecord>, RuntimeError> {
        Ok(self
            .bounces_by_checksum
            .get(checksum)
            .cloned()
            .unwrap_or_default())
    }
    fn fetch_grenade_projectiles_destroy(
        &self,
        checksum: &str,
    ) -> Result<Vec<GrenadeProjectileDestroyRecord>, RuntimeError> {
        Ok(self
            .destroys_by_checksum
            .get(checksum)
            .cloned()
            .unwrap_or_default())
    }
    fn fetch_2d_viewer_data(
        &self,
        _checksum: &str,
        _round_number: i32,
        _demo_file_path: &str,
        _tickrate: f64,
    ) -> Result<Fetch2dViewerDataSuccessPayload, RuntimeError> {
        Ok(Fetch2dViewerDataSuccessPayload::default())
    }
    fn read_map_bomb_damage(
        &self,
        map_name: &str,
        game: Game,
    ) -> Result<Option<MapBombDamage>, RuntimeError> {
        Ok(self
            .bomb_damage_by_map
            .get(&(map_name.to_string(), game))
            .cloned())
    }
    fn generate_match_positions(
        &mut self,
        _demo_path: &str,
        _checksum: &str,
        _source: DemoSource,
        on_insertion_start: &mut dyn FnMut(),
    ) -> Result<(), RuntimeError> {
        on_insertion_start();
        Ok(())
    }
    fn insert_or_update_comment(
        &mut self,
        _checksum: &str,
        _comment: &str,
    ) -> Result<(), RuntimeError> {
        Ok(())
    }
    fn insert_or_update_round_comment(
        &mut self,
        _checksum: &str,
        _round_number: i32,
        _comment: &str,
    ) -> Result<(), RuntimeError> {
        Ok(())
    }
    fn update_match_demo_location(
        &mut self,
        _checksum: &str,
        _demo_file_path: &str,
    ) -> Result<(), RuntimeError> {
        Ok(())
    }
    fn update_matches_team_names(
        &mut self,
        checksums: &[String],
        team_name_a: &str,
        team_name_b: &str,
        on_progress: &mut dyn FnMut(usize),
    ) -> Result<TeamNamesPerChecksum, RuntimeError> {
        let mut res = TeamNamesPerChecksum::new();
        for (idx, cs) in checksums.iter().enumerate() {
            res.insert(
                cs.clone(),
                super::types::TeamNamesPair {
                    team_name_a: team_name_a.to_string(),
                    team_name_b: team_name_b.to_string(),
                },
            );
            on_progress(idx + 1);
        }
        Ok(res)
    }
    fn export_match_chat_messages(
        &mut self,
        _payload: &ExportChatMessagesPayload,
    ) -> Result<bool, RuntimeError> {
        Ok(true)
    }
    fn export_matches_chat_messages(
        &mut self,
        _payload: &ExportMatchesChatMessagesPayload,
    ) -> Result<bool, RuntimeError> {
        Ok(true)
    }
    fn export_matches_to_json(
        &mut self,
        _payload: &ExportMatchesToJsonPayload,
    ) -> Result<(), RuntimeError> {
        Ok(())
    }
    fn export_single_match_to_xlsx(
        &mut self,
        _checksum: &str,
        _output_file_path: &str,
        _sheets: &MatchSheetsVisibility,
    ) -> Result<(), RuntimeError> {
        Ok(())
    }
    fn export_matches_to_single_xlsx(
        &mut self,
        _checksums: &[String],
        _output_file_path: &str,
        _sheets: &MatchSheetsVisibility,
        on_sheet_start: &mut dyn FnMut(&str),
    ) -> Result<(), RuntimeError> {
        on_sheet_start("general");
        Ok(())
    }

    fn fetch_match_kills_points(
        &self,
        _filter: &MatchHeatmapFilter,
    ) -> Result<Vec<Point>, RuntimeError> {
        Ok(vec![Point { x: 1.0, y: 1.0 }])
    }
    fn fetch_match_shots_points(
        &self,
        _filter: &MatchHeatmapFilter,
    ) -> Result<Vec<Point>, RuntimeError> {
        Ok(vec![Point { x: 2.0, y: 2.0 }])
    }
    fn fetch_match_positions_points(
        &self,
        _filter: &MatchHeatmapFilter,
    ) -> Result<Vec<Point>, RuntimeError> {
        Ok(vec![Point { x: 3.0, y: 3.0 }])
    }
    fn fetch_match_grenade_points(
        &self,
        _filter: &MatchHeatmapFilter,
    ) -> Result<Vec<Point>, RuntimeError> {
        Ok(vec![Point { x: 4.0, y: 4.0 }])
    }
    fn fetch_player_kills_points(
        &self,
        _filter: &PlayerHeatmapFilter,
    ) -> Result<Vec<Point>, RuntimeError> {
        Ok(vec![Point { x: 10.0, y: 10.0 }])
    }
    fn fetch_player_shots_points(
        &self,
        _filter: &PlayerHeatmapFilter,
    ) -> Result<Vec<Point>, RuntimeError> {
        Ok(vec![Point { x: 20.0, y: 20.0 }])
    }
    fn fetch_player_positions_points(
        &self,
        _filter: &PlayerHeatmapFilter,
    ) -> Result<Vec<Point>, RuntimeError> {
        Ok(vec![Point { x: 30.0, y: 30.0 }])
    }
    fn fetch_player_grenade_points(
        &self,
        _filter: &PlayerHeatmapFilter,
    ) -> Result<Vec<Point>, RuntimeError> {
        Ok(vec![Point { x: 40.0, y: 40.0 }])
    }
    fn fetch_team_kills_points(
        &self,
        _filter: &TeamHeatmapFilter,
    ) -> Result<Vec<Point>, RuntimeError> {
        Ok(vec![Point { x: 100.0, y: 100.0 }])
    }
    fn fetch_team_shots_points(
        &self,
        _filter: &TeamHeatmapFilter,
    ) -> Result<Vec<Point>, RuntimeError> {
        Ok(vec![Point { x: 200.0, y: 200.0 }])
    }
    fn fetch_team_positions_points(
        &self,
        _filter: &TeamHeatmapFilter,
    ) -> Result<Vec<Point>, RuntimeError> {
        Ok(vec![Point { x: 300.0, y: 300.0 }])
    }
    fn fetch_team_grenade_points(
        &self,
        _filter: &TeamHeatmapFilter,
    ) -> Result<Vec<Point>, RuntimeError> {
        Ok(vec![Point { x: 400.0, y: 400.0 }])
    }

    fn fetch_players_table(&self, _filter: &PlayersTableFilter) -> Result<Vec<Value>, RuntimeError> {
        Ok(Vec::new())
    }
    fn fetch_player_profile(&self, payload: &FetchPlayerPayload) -> Result<Value, RuntimeError> {
        Ok(json!({ "steamId": payload.steam_id }))
    }
    fn fetch_player_sprays(&self, _payload: &FetchPlayerPayload) -> Result<Vec<Value>, RuntimeError> {
        Ok(Vec::new())
    }
    fn insert_or_update_player_comment(
        &mut self,
        _steam_id: &str,
        _comment: &str,
    ) -> Result<(), RuntimeError> {
        Ok(())
    }
    fn export_single_player_to_xlsx(
        &mut self,
        _steam_id: &str,
        _filters: Option<&MatchFilters>,
        _output_file_path: &str,
        _sheets: &PlayerSheetsVisibility,
    ) -> Result<(), RuntimeError> {
        Ok(())
    }
    fn export_players_to_single_xlsx(
        &mut self,
        _steam_ids: &[String],
        _output_file_path: &str,
        _sheets: &PlayerSheetsVisibility,
        on_sheet_start: &mut dyn FnMut(&str),
    ) -> Result<(), RuntimeError> {
        on_sheet_start("general");
        Ok(())
    }
    fn fetch_teams_table(&self, _filter: &TeamsTableFilter) -> Result<Vec<Value>, RuntimeError> {
        Ok(Vec::new())
    }
    fn fetch_team(&self, filters: &TeamFilters) -> Result<Value, RuntimeError> {
        Ok(json!({ "name": filters.name }))
    }
    fn search_multi_kills(
        &self,
        _filter: &SearchFilter,
        kill_count: u8,
    ) -> Result<Vec<Value>, RuntimeError> {
        Ok(vec![json!({ "kind": "multi-kill", "killCount": kill_count })])
    }
    fn search_clutches(
        &self,
        _filter: &SearchFilter,
        opponent_count: u8,
    ) -> Result<Vec<Value>, RuntimeError> {
        Ok(vec![json!({ "kind": "clutch", "opponentCount": opponent_count })])
    }
    fn search_ninja_defuse(&self, _filter: &SearchFilter) -> Result<Vec<Value>, RuntimeError> {
        Ok(vec![json!({ "kind": "ninja-defuse" })])
    }
    fn search_rounds(&self, _filter: &SearchFilter) -> Result<Vec<Value>, RuntimeError> {
        Ok(vec![json!({ "kind": "round-start" })])
    }
    fn search_kills(&self, _payload: &SearchPayload) -> Result<Vec<Value>, RuntimeError> {
        Ok(vec![json!({ "kind": "kills" })])
    }
    fn search_map_names(&self, filter: &MapNamesFilter) -> Result<Vec<String>, RuntimeError> {
        Ok(vec![filter.name.clone()])
    }
    fn search_players(&self, filter: &PlayersFilter) -> Result<Vec<PlayerResult>, RuntimeError> {
        Ok(vec![PlayerResult {
            steam_id: "76561198000000001".to_string(),
            name: filter.steam_id_or_name.clone(),
        }])
    }
    fn fetch_tags(&self) -> Result<Vec<Tag>, RuntimeError> {
        Ok(self.tags.clone())
    }
    fn insert_tag(&mut self, tag: &InsertTagPayload) -> Result<Tag, RuntimeError> {
        let created = Tag {
            id: (self.tags.len() + 1).to_string(),
            name: tag.name.clone(),
            color: tag.color.clone(),
        };
        self.tags.push(created.clone());
        Ok(created)
    }
    fn update_tag(&mut self, tag: &Tag) -> Result<(), RuntimeError> {
        if let Some(existing) = self.tags.iter_mut().find(|t| t.id == tag.id) {
            *existing = tag.clone();
            Ok(())
        } else {
            Err(RuntimeError::coded(ErrorCode::TagNotFound, "Tag not found"))
        }
    }
    fn delete_tag(&mut self, tag_id: &str) -> Result<(), RuntimeError> {
        self.tags.retain(|t| t.id != tag_id);
        Ok(())
    }
    fn update_checksums_tags(
        &mut self,
        _checksums: &[String],
        _tag_ids: &[String],
    ) -> Result<(), RuntimeError> {
        Ok(())
    }
    fn update_players_tags(
        &mut self,
        _steam_ids: &[String],
        _tag_ids: &[String],
    ) -> Result<(), RuntimeError> {
        Ok(())
    }
    fn update_round_tags(
        &mut self,
        _checksum: &str,
        _round_number: i32,
        _tag_ids: &[String],
    ) -> Result<(), RuntimeError> {
        Ok(())
    }

    fn ensure_map_images_folders_exist(&mut self) -> Result<(), RuntimeError> {
        Ok(())
    }
    fn fetch_maps(&self) -> Result<Vec<Map>, RuntimeError> {
        Ok(self.maps.clone())
    }
    fn insert_map(&mut self, payload: &MapPayload) -> Result<Map, RuntimeError> {
        let map = Map {
            id: payload
                .id
                .clone()
                .unwrap_or_else(|| (self.maps.len() + 1).to_string()),
            name: payload.name.clone(),
            game: payload.game,
            pos_x: payload.pos_x,
            pos_y: payload.pos_y,
            threshold_z: payload.threshold_z,
            scale: payload.scale,
            radar_size: 1024,
            radar_file_path: None,
            lower_radar_file_path: None,
            thumbnail_file_path: None,
        };
        self.maps.push(map.clone());
        Ok(map)
    }
    fn update_map(&mut self, payload: &MapPayload) -> Result<Map, RuntimeError> {
        let map = Map {
            id: payload.id.clone().unwrap_or_else(|| "1".to_string()),
            name: payload.name.clone(),
            game: payload.game,
            pos_x: payload.pos_x,
            pos_y: payload.pos_y,
            threshold_z: payload.threshold_z,
            scale: payload.scale,
            radar_size: 1024,
            radar_file_path: None,
            lower_radar_file_path: None,
            thumbnail_file_path: None,
        };
        Ok(map)
    }
    fn delete_map(&mut self, map: &Map) -> Result<(), RuntimeError> {
        self.maps.retain(|m| m.id != map.id);
        Ok(())
    }
    fn reset_default_maps(&mut self, _game: Game) -> Result<(), RuntimeError> {
        Ok(())
    }
    fn get_map_thumbnail_base64(&self, name: &str, _game: Game) -> Result<Option<String>, RuntimeError> {
        Ok(self.map_thumbnails.get(name).cloned())
    }
    fn get_map_radar_base64(&self, name: &str, _game: Game) -> Result<Option<String>, RuntimeError> {
        Ok(self.map_radars.get(name).cloned())
    }
    fn get_map_lower_radar_base64(
        &self,
        name: &str,
        _game: Game,
    ) -> Result<Option<String>, RuntimeError> {
        Ok(self.map_lower_radars.get(name).cloned())
    }
    fn write_map_thumbnail_base64(
        &mut self,
        name: &str,
        _game: Game,
        base64: &str,
    ) -> Result<(), RuntimeError> {
        self.map_thumbnails.insert(name.to_string(), base64.to_string());
        self.written_map_assets.push(format!("thumb:{name}"));
        Ok(())
    }
    fn write_map_radar_base64(
        &mut self,
        name: &str,
        _game: Game,
        base64: &str,
    ) -> Result<(), RuntimeError> {
        self.map_radars.insert(name.to_string(), base64.to_string());
        self.written_map_assets.push(format!("radar:{name}"));
        Ok(())
    }
    fn write_map_lower_radar_base64(
        &mut self,
        name: &str,
        _game: Game,
        base64: &str,
    ) -> Result<(), RuntimeError> {
        self.map_lower_radars
            .insert(name.to_string(), base64.to_string());
        self.written_map_assets.push(format!("lower:{name}"));
        Ok(())
    }

    fn ensure_cameras_previews_folder_exist(&mut self) -> Result<(), RuntimeError> {
        Ok(())
    }
    fn fetch_cameras(&self) -> Result<Vec<Camera>, RuntimeError> {
        Ok(self.cameras.clone())
    }
    fn insert_camera(&mut self, payload: &CameraPayload) -> Result<Camera, RuntimeError> {
        let cam = Camera {
            id: payload
                .id
                .clone()
                .unwrap_or_else(|| (self.cameras.len() + 1).to_string()),
            name: payload.name.clone(),
            game: payload.game,
            map_name: payload.map_name.clone(),
            x: payload.x,
            y: payload.y,
            z: payload.z,
            yaw: payload.yaw,
            pitch: payload.pitch,
            comment: payload.comment.clone(),
            color: payload.color.clone(),
            image_path: None,
        };
        self.cameras.push(cam.clone());
        Ok(cam)
    }
    fn update_camera(&mut self, payload: &UpdateCameraPayload) -> Result<Camera, RuntimeError> {
        let cam = Camera {
            id: payload.id.clone(),
            name: payload.name.clone(),
            game: payload.game,
            map_name: payload.map_name.clone(),
            x: payload.x,
            y: payload.y,
            z: payload.z,
            yaw: payload.yaw,
            pitch: payload.pitch,
            comment: payload.comment.clone(),
            color: payload.color.clone(),
            image_path: None,
        };
        Ok(cam)
    }
    fn delete_camera(&mut self, camera_id: &str) -> Result<(), RuntimeError> {
        self.cameras.retain(|c| c.id != camera_id);
        Ok(())
    }
    fn get_camera_preview_base64(&self, camera_id: &str) -> Result<Option<String>, RuntimeError> {
        Ok(self.camera_previews.get(camera_id).cloned())
    }
    fn write_camera_preview_image(
        &mut self,
        camera_id: &str,
        base64: &str,
        format: ImageFormat,
    ) -> Result<(), RuntimeError> {
        self.camera_previews
            .insert(camera_id.to_string(), base64.to_string());
        self.written_camera_previews
            .push((camera_id.to_string(), format));
        Ok(())
    }
    fn write_base64_file(&mut self, file_path: &str, data: &str) -> Result<(), RuntimeError> {
        self.written_files
            .insert(file_path.to_string(), data.to_string());
        Ok(())
    }

    fn is_counter_strike_running(&self) -> Result<bool, RuntimeError> {
        Ok(self.cs_running)
    }
    fn start_counter_strike(
        &mut self,
        _payload: &StartCounterStrikePayload,
        on_game_start: &mut dyn FnMut(),
    ) -> Result<(), RuntimeError> {
        on_game_start();
        Ok(())
    }
    fn start_counter_strike_with_hlae(
        &mut self,
        _game: Game,
        on_game_start: &mut dyn FnMut(),
    ) -> Result<(), RuntimeError> {
        on_game_start();
        Ok(())
    }
    fn watch_demo(
        &mut self,
        _payload: &WatchDemoPayload,
        on_game_start: &mut dyn FnMut(),
    ) -> Result<(), RuntimeError> {
        if self.watch_demo_starts_game {
            on_game_start();
        }
        Ok(())
    }
    fn watch_player_as_suspect(
        &mut self,
        _payload: &WatchPlayerAsSuspectPayload,
        on_game_start: &mut dyn FnMut(),
    ) -> Result<(), RuntimeError> {
        on_game_start();
        Ok(())
    }
    fn watch_player_highlights(
        &mut self,
        _payload: &WatchPlayerHighlightsPayload,
        on_game_start: &mut dyn FnMut(),
    ) -> Result<(), RuntimeError> {
        on_game_start();
        Ok(())
    }
    fn watch_player_lowlights(
        &mut self,
        _payload: &WatchPlayerLowlightsPayload,
        on_game_start: &mut dyn FnMut(),
    ) -> Result<(), RuntimeError> {
        on_game_start();
        Ok(())
    }
    fn watch_player_rounds(
        &mut self,
        _payload: &WatchPlayerRoundsPayload,
        on_game_start: &mut dyn FnMut(),
    ) -> Result<(), RuntimeError> {
        on_game_start();
        Ok(())
    }
    fn capture_player_view(&mut self, game: Game) -> Result<CapturePlayerViewPayload, RuntimeError> {
        match game {
            Game::Csgo => Ok(CapturePlayerViewPayload::Csgo {
                screenshot_path: "/tmp/csdmcamera0001.jpg".to_string(),
                x: 0.0,
                y: 0.0,
                z: 0.0,
                pitch: 0.0,
                yaw: 0.0,
            }),
            Game::Cs2 | Game::Cs2Lt => Ok(CapturePlayerViewPayload::Cs2 {
                screenshot_path: "/tmp/csdmcamera0001.jpg".to_string(),
            }),
        }
    }

    fn get_downloads(&self) -> Vec<Download> {
        self.downloads.clone()
    }
    fn add_download(&mut self, download: Download) -> Result<(), RuntimeError> {
        self.downloads.push(download);
        Ok(())
    }
    fn add_downloads(&mut self, downloads: Vec<Download>) -> Result<(), RuntimeError> {
        self.downloads.extend(downloads);
        Ok(())
    }
    fn build_download_from_share_code(&self, share_code: &str) -> Result<Download, RuntimeError> {
        if !share_code.starts_with("CSGO-") {
            return Err(RuntimeError::coded(
                ErrorCode::InvalidShareCode,
                "Invalid share code",
            ));
        }
        Ok(Download {
            source: super::types::DownloadSource::Valve,
            game: Game::Cs2,
            match_id: share_code.to_string(),
            file_name: format!("{share_code}.dem"),
            demo_url: "https://example.invalid/demo.dem.bz2".to_string(),
            match_data: json!({ "shareCode": share_code }),
        })
    }
    fn abort_download(&mut self, match_id: &str) -> Result<(), RuntimeError> {
        self.downloads.retain(|d| d.match_id != match_id);
        Ok(())
    }
    fn abort_downloads(&mut self) -> Result<(), RuntimeError> {
        self.downloads.clear();
        Ok(())
    }
    fn fetch_last_valve_matches(
        &mut self,
        on_steam_id_detected: &mut dyn FnMut(&str),
    ) -> Result<Vec<Value>, RuntimeError> {
        on_steam_id_detected("76561198000000001");
        Ok(vec![json!({ "id": "valve-1" })])
    }
    fn fetch_ban_stats(&self) -> Result<BanStats, RuntimeError> {
        Ok(BanStats {
            account_count: 10,
            banned_account_count: 1,
            banned_account_percentage: 10.0,
            banned_accounts: Vec::new(),
            average_banned_account_per_match: 0.5,
            average_banned_account_age_in_months: None,
            median_banned_account_age_in_months: None,
        })
    }
    fn fetch_ignored_steam_accounts(&self) -> Result<Vec<IgnoredSteamAccount>, RuntimeError> {
        Ok(self.ignored_steam_accounts.clone())
    }
    fn add_ignored_steam_account(
        &mut self,
        steam_identifier: &str,
    ) -> Result<IgnoredSteamAccount, RuntimeError> {
        let acc = IgnoredSteamAccount {
            steam_id: steam_identifier.to_string(),
            name: "Player".to_string(),
            avatar: String::new(),
            last_ban_date: None,
        };
        self.ignored_steam_accounts.push(acc.clone());
        Ok(acc)
    }
    fn delete_ignored_steam_account(&mut self, steam_id: &str) -> Result<(), RuntimeError> {
        self.ignored_steam_accounts
            .retain(|a| a.steam_id != steam_id);
        Ok(())
    }
    fn update_steam_account_name(
        &mut self,
        _steam_id: &str,
        name: &str,
    ) -> Result<String, RuntimeError> {
        Ok(name.to_string())
    }

    fn fetch_faceit_accounts(&self) -> Result<Vec<FaceitAccount>, RuntimeError> {
        Ok(self.faceit_accounts.clone())
    }
    fn add_faceit_account(&mut self, nickname: &str) -> Result<FaceitAccount, RuntimeError> {
        let acc = FaceitAccount {
            id: format!("faceit-{nickname}"),
            nickname: nickname.to_string(),
            avatar_url: String::new(),
            is_current: self.faceit_accounts.is_empty(),
        };
        self.faceit_accounts.push(acc.clone());
        Ok(acc)
    }
    fn delete_faceit_account(&mut self, account_id: &str) -> Result<(), RuntimeError> {
        self.faceit_accounts.retain(|a| a.id != account_id);
        Ok(())
    }
    fn update_current_faceit_account(&mut self, account_id: &str) -> Result<(), RuntimeError> {
        for acc in &mut self.faceit_accounts {
            acc.is_current = acc.id == account_id;
        }
        Ok(())
    }
    fn fetch_last_faceit_matches(&self, _account_id: &str) -> Result<Vec<Value>, RuntimeError> {
        Ok(Vec::new())
    }

    fn fetch_5eplay_accounts(&self) -> Result<Vec<FiveEPlayAccount>, RuntimeError> {
        Ok(self.five_eplay_accounts.clone())
    }
    fn add_5eplay_account(&mut self, domain_id: &str) -> Result<FiveEPlayAccount, RuntimeError> {
        let acc = FiveEPlayAccount {
            id: format!("5e-{domain_id}"),
            nickname: domain_id.to_string(),
            avatar_url: String::new(),
            is_current: self.five_eplay_accounts.is_empty(),
            domain_id: domain_id.to_string(),
        };
        self.five_eplay_accounts.push(acc.clone());
        Ok(acc)
    }
    fn delete_5eplay_account(&mut self, account_id: &str) -> Result<(), RuntimeError> {
        self.five_eplay_accounts.retain(|a| a.id != account_id);
        Ok(())
    }
    fn update_current_5eplay_account(&mut self, account_id: &str) -> Result<(), RuntimeError> {
        for acc in &mut self.five_eplay_accounts {
            acc.is_current = acc.id == account_id;
        }
        Ok(())
    }
    fn fetch_last_5eplay_matches(&self, _account_id: &str) -> Result<Vec<Value>, RuntimeError> {
        Ok(Vec::new())
    }

    fn fetch_renown_accounts(&self) -> Result<Vec<RenownAccount>, RuntimeError> {
        Ok(self.renown_accounts.clone())
    }
    fn add_renown_account(&mut self, steam_id: &str) -> Result<RenownAccount, RuntimeError> {
        let acc = RenownAccount {
            id: steam_id.to_string(),
            nickname: steam_id.to_string(),
            avatar_url: String::new(),
            is_current: self.renown_accounts.is_empty(),
        };
        self.renown_accounts.push(acc.clone());
        Ok(acc)
    }
    fn delete_renown_account(&mut self, steam_id: &str) -> Result<(), RuntimeError> {
        self.renown_accounts.retain(|a| a.id != steam_id);
        Ok(())
    }
    fn update_current_renown_account(&mut self, steam_id: &str) -> Result<(), RuntimeError> {
        for acc in &mut self.renown_accounts {
            acc.is_current = acc.id == steam_id;
        }
        Ok(())
    }
    fn fetch_last_renown_matches(&self, _steam_id: &str) -> Result<Vec<Value>, RuntimeError> {
        Ok(Vec::new())
    }

    fn assert_video_generation_is_possible(
        &self,
        payload: &AddVideoPayload,
    ) -> Result<(), RuntimeError> {
        if payload.sequences.is_empty() {
            return Err(RuntimeError::coded(
                ErrorCode::NoSequencesFound,
                "No video sequences provided",
            ));
        }
        Ok(())
    }
    fn add_video_to_queue(
        &mut self,
        payload: AddVideoPayload,
        _client_id: Option<&str>,
    ) -> Result<Video, RuntimeError> {
        let video = Video {
            id: payload
                .id
                .unwrap_or_else(|| format!("video-{}", self.videos.len() + 1)),
            date: payload
                .date
                .unwrap_or_else(|| chrono::Utc::now().to_rfc3339()),
            checksum: payload.checksum,
            demo_path: payload.demo_path,
            map_name: payload.map_name,
            game: payload.game,
            tickrate: payload.tickrate,
            recording_system: payload.recording_system,
            recording_output: payload.recording_output,
            encoder_software: payload.encoder_software,
            framerate: payload.framerate,
            width: payload.width,
            height: payload.height,
            close_game_after_recording: payload.close_game_after_recording,
            keep_raw_files_on_game_error: payload.keep_raw_files_on_game_error,
            concatenate_sequences: payload.concatenate_sequences,
            output_file_name: payload.output_file_name,
            ffmpeg_settings: payload.ffmpeg_settings,
            output_folder_path: payload.output_folder_path,
            sequences: payload.sequences,
            output: String::new(),
            status: VideoStatus::Pending,
            true_view: payload.true_view,
            error_code: payload.error_code,
            current_sequence: payload.current_sequence,
            current_sequence_position: payload.current_sequence_position,
        };
        self.videos.push(video.clone());
        Ok(video)
    }
    fn get_videos(&self) -> Vec<Video> {
        self.videos.clone()
    }
    fn is_video_queue_paused(&self) -> bool {
        self.video_queue_paused
    }
    fn pause_video_queue(&mut self) {
        self.video_queue_paused = true;
    }
    fn resume_video_queue(&mut self) {
        self.video_queue_paused = false;
    }
    fn remove_videos_from_queue(&mut self, video_ids: &[String]) {
        self.videos.retain(|v| !video_ids.contains(&v.id));
    }
    fn watch_video_sequences(
        &mut self,
        _payload: &WatchVideoSequencesPayload,
    ) -> Result<(), RuntimeError> {
        Ok(())
    }
    fn get_video_output_folder_path(&self, _demo_file_path: &str) -> Result<String, RuntimeError> {
        Ok("/videos".to_string())
    }
    fn path_exists(&self, path: &str) -> bool {
        self.existing_paths.contains(path)
    }
    fn default_ffmpeg_executable_path(&self) -> String {
        "/default/ffmpeg".to_string()
    }
    fn get_ffmpeg_version_from_executable(&self, path: &str) -> Result<String, RuntimeError> {
        Ok(self
            .ffmpeg_versions
            .get(path)
            .cloned()
            .unwrap_or_else(|| "7.0".to_string()))
    }
    fn get_installed_ffmpeg_version(&self) -> Result<Option<String>, RuntimeError> {
        Ok(Some("7.0".to_string()))
    }
    fn check_for_ffmpeg_update(&self, _version: &str) -> Result<bool, RuntimeError> {
        Ok(false)
    }
    fn is_ffmpeg_update_available(&self) -> Result<bool, RuntimeError> {
        Ok(false)
    }
    fn install_ffmpeg(&mut self) -> Result<String, RuntimeError> {
        Ok("7.0".to_string())
    }
    fn default_hlae_executable_path(&self) -> String {
        "/default/hlae.exe".to_string()
    }
    fn get_hlae_version_from_executable(
        &self,
        path: &str,
    ) -> Result<Option<String>, RuntimeError> {
        Ok(self
            .hlae_versions
            .get(path)
            .cloned()
            .unwrap_or_else(|| Some("2.160.0".to_string())))
    }
    fn get_installed_hlae_version(&self) -> Result<Option<String>, RuntimeError> {
        Ok(Some("2.160.0".to_string()))
    }
    fn check_for_hlae_update(&self, _version: &str) -> Result<bool, RuntimeError> {
        Ok(false)
    }
    fn is_hlae_update_available(&self) -> Result<bool, RuntimeError> {
        Ok(false)
    }
    fn install_hlae(&mut self) -> Result<String, RuntimeError> {
        Ok("2.160.0".to_string())
    }
    fn update_hlae(&mut self) -> Result<String, RuntimeError> {
        Ok("2.161.0".to_string())
    }
    fn get_installed_virtual_dub_version(&self) -> Result<Option<String>, RuntimeError> {
        Ok(Some("1.10.4".to_string()))
    }
    fn install_virtual_dub(&mut self) -> Result<String, RuntimeError> {
        Ok("1.10.4".to_string())
    }
}
