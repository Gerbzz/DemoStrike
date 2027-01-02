// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/settings/default-settings.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/settings/get-all-migrations.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/settings/get-settings-file-path.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/settings/get-settings.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/settings/initialize-settings.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/settings/migrate-settings.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/settings/migration.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/settings/migrations/initialize-locale.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/settings/migrations/v2.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/settings/migrations/v3.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/settings/migrations/v4.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/settings/migrations/v5.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/settings/migrations/v6.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/settings/migrations/v7.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/settings/migrations/v8.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/settings/migrations/v9.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/settings/migrations/v10.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/settings/migrations/v11.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/settings/migrations/v12.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/settings/migrations/v13.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/settings/migrations/v14.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/settings/migrations/v15.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/settings/migrations/v16.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/settings/page.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/settings/remove-tag-id-from-settings.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/settings/reset-settings.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/settings/schema-version.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/settings/settings.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/settings/table/column-state.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/settings/table/get-table-state-file-path.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/settings/table/read-table-state.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/settings/table/reset-tables-state.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/settings/table/table-name.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/settings/table/write-table-state.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/settings/update-settings.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/settings/write-settings.ts

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use super::types::{
    AnalysisStatusFilter, ArchiveFormat, BanFilter, DatabaseMode, DemoSource, DemoType,
    DisplayMode, EncoderSoftware, Game, GameMode, RankingFilter, RecordingOutput, RecordingSystem,
    ThemeName, VideoContainer,
};

/// Current settings JSON schema version (`node/settings/schema-version.ts`).
pub const CURRENT_SCHEMA_VERSION: u32 = 16;

/// Initial application page (`node/settings/page.ts`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Page {
    Download,
    Demos,
    Matches,
    Players,
    Teams,
}

/// Configured demo scan folder (`node/settings/settings.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Folder {
    pub path: String,
    pub include_sub_folders: bool,
}

/// PostgreSQL connection parameters (`DatabaseConnectionSettings`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DatabaseConnectionSettings {
    pub hostname: String,
    pub port: u16,
    pub username: String,
    pub password: String,
    pub database: String,
}

/// Database settings including embedded vs external mode (`DatabaseSettings`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DatabaseSettings {
    pub mode: DatabaseMode,
    pub hostname: String,
    pub port: u16,
    pub username: String,
    pub password: String,
    pub database: String,
}

/// Demos browser filter & folder state (`DemosSettings`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DemosSettings {
    pub show_all_folders: bool,
    pub current_folder_path: String,
    pub sources: Vec<DemoSource>,
    pub tag_ids: Vec<String>,
    pub types: Vec<DemoType>,
    pub games: Vec<Game>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_date: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,
    pub analysis_status: AnalysisStatusFilter,
}

/// User interface preferences (`UISettings`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UISettings {
    pub locale: String,
    pub theme: ThemeName,
    pub initial_page: Page,
    pub redirect_demo_to_match: bool,
    pub enable_hardware_acceleration: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub date_format: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub date_timezone: Option<String>,
}

/// Demo analysis settings (`AnalyzeSettings`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnalyzeSettings {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_concurrent_analyses: Option<u32>,
    pub analyze_positions: bool,
    pub compute_time_to_damage: bool,
}

/// HLAE tool configuration (`HlaeSettings`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HlaeSettings {
    pub custom_location_enabled: bool,
    pub custom_executable_location: String,
    pub config_folder_enabled: bool,
    pub config_folder_path: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parameters: Option<String>,
}

/// Highlights / lowlights playback timing settings (`PlaybackTypeSettings`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaybackTypeSettings {
    pub before_kill_delay_in_seconds: u32,
    pub after_kill_delay_in_seconds: u32,
    pub include_damages: bool,
}

/// Round playback timing settings (`PlaybackSettings["round"]`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaybackRoundSettings {
    pub before_round_delay_in_seconds: u32,
    pub after_round_delay_in_seconds: u32,
    pub wait_for_round_end: bool,
}

/// In-game playback settings (`PlaybackSettings`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaybackSettings {
    pub height: u32,
    pub width: u32,
    pub display_mode: DisplayMode,
    pub use_custom_highlights: bool,
    pub use_custom_lowlights: bool,
    pub highlights: PlaybackTypeSettings,
    pub lowlights: PlaybackTypeSettings,
    pub round: PlaybackRoundSettings,
    pub launch_parameters: String,
    pub use_hlae: bool,
    pub player_voices_enabled: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cs2_plugin_version: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_cs2_location_enabled: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cs2_executable_path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_csgo_location_enabled: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub csgo_executable_path: Option<String>,
    pub follow_symbolic_links: bool,
    pub cs2_steam_runtime_script_path: String,
    pub custom_cs2_steam_runtime_script_location_enabled: bool,
}

/// Player profile filter settings (`PlayerProfileSettings`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerProfileSettings {
    pub demo_sources: Vec<DemoSource>,
    pub games: Vec<Game>,
    pub demo_types: Vec<DemoType>,
    pub ranking: RankingFilter,
    pub game_modes: Vec<GameMode>,
    pub tag_ids: Vec<String>,
    pub max_rounds: Vec<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_date: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,
}

/// FFmpeg video encoding settings (`FfmpegSettings`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FfmpegSettings {
    pub audio_bitrate: u32,
    pub constant_rate_factor: u32,
    pub custom_location_enabled: bool,
    pub custom_executable_location: String,
    pub video_container: VideoContainer,
    pub video_codec: String,
    pub audio_codec: String,
    pub input_parameters: String,
    pub output_parameters: String,
}

/// Demo auto-download settings (`DownloadSettings`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadSettings {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub folder_path: Option<String>,
    pub download_valve_demos_at_startup: bool,
    pub download_faceit_demos_at_startup: bool,
    pub download_renown_demos_at_startup: bool,
    pub download_valve_demos_in_background: bool,
    pub download_faceit_demos_in_background: bool,
    pub download_renown_demos_in_background: bool,
    #[serde(rename = "download5EPlayDemosAtStartup")]
    pub download_5eplay_demos_at_startup: bool,
    #[serde(rename = "download5EPlayDemosInBackground")]
    pub download_5eplay_demos_in_background: bool,
    pub analyze_downloaded_demos: bool,
}

/// Match list filters (`MatchesSettings` / `MatchFilters`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchesSettings {
    pub game_modes: Vec<GameMode>,
    pub demo_types: Vec<DemoType>,
    pub demo_sources: Vec<DemoSource>,
    pub games: Vec<Game>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ranking: Option<RankingFilter>,
    pub tag_ids: Vec<String>,
    pub max_rounds: Vec<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_date: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,
}

/// Players table filters (`PlayersSettings` / `PlayersTableFilter`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayersSettings {
    pub bans: Vec<BanFilter>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_date: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,
    pub tag_ids: Vec<String>,
}

/// Teams table filters (`TeamsSettings` / `TeamsTableFilter`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamsSettings {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_date: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,
}

/// Team profile filters (`TeamProfileSettings`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamProfileSettings {
    pub demo_sources: Vec<DemoSource>,
    pub games: Vec<Game>,
    pub demo_types: Vec<DemoType>,
    pub game_modes: Vec<GameMode>,
    pub tag_ids: Vec<String>,
    pub max_rounds: Vec<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_date: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,
}

/// Video recording & encoding settings (`VideoSettings`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoSettings {
    pub recording_system: RecordingSystem,
    pub recording_output: RecordingOutput,
    pub encoder_software: EncoderSoftware,
    pub framerate: u32,
    pub width: u32,
    pub height: u32,
    pub close_game_after_recording: bool,
    pub keep_raw_files_on_game_error: bool,
    pub show_only_death_notices: bool,
    pub show_x_ray: bool,
    pub show_assists: bool,
    pub record_audio: bool,
    pub concatenate_sequences: bool,
    pub output_file_name: String,
    pub player_voices_enabled: bool,
    pub ffmpeg_settings: FfmpegSettings,
    pub output_folder_path: String,
    pub death_notices_duration: u32,
    pub hlae: HlaeSettings,
    pub true_view: bool,
}

/// Ban tracking preferences (`BanSettings`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BanSettings {
    pub ignore_ban_before_first_seen: bool,
}

/// 2D replay viewer preferences (`Viewer2DSettings`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Viewer2DSettings {
    pub show_player_names: bool,
    pub show_chickens: bool,
    pub show_deaths: bool,
    pub show_shots: bool,
    pub show_kills_feed: bool,
    pub is_bomb_damage_visible: bool,
    pub bomb_damage_opacity: f64,
}

/// Complete CSDM settings schema (`node/settings/settings.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub schema_version: u32,
    pub auto_download_updates: bool,
    pub start_minimized_at_login: bool,
    pub database: DatabaseSettings,
    pub folders: Vec<Folder>,
    pub auto_extract_demos_from_archives: Vec<ArchiveFormat>,
    pub demos: DemosSettings,
    pub steam_api_key: String,
    pub faceit_api_key: String,
    pub ui: UISettings,
    pub analyze: AnalyzeSettings,
    pub playback: PlaybackSettings,
    pub player_profile: PlayerProfileSettings,
    pub pinned_player_steam_id: String,
    pub video: VideoSettings,
    pub download: DownloadSettings,
    pub matches: MatchesSettings,
    pub players: PlayersSettings,
    pub teams: TeamsSettings,
    pub team_profile: TeamProfileSettings,
    pub ban: BanSettings,
    #[serde(rename = "viewer2D")]
    pub viewer_2d: Viewer2DSettings,
}

/// Constructs the exact upstream default settings (`node/settings/default-settings.ts`).
pub fn default_settings() -> Settings {
    Settings {
        schema_version: CURRENT_SCHEMA_VERSION,
        auto_download_updates: true,
        start_minimized_at_login: false,
        database: DatabaseSettings {
            mode: DatabaseMode::Embedded,
            hostname: "127.0.0.1".to_string(),
            port: 5432,
            username: "postgres".to_string(),
            password: "password".to_string(),
            database: "csdm".to_string(),
        },
        folders: Vec::new(),
        auto_extract_demos_from_archives: Vec::new(),
        demos: DemosSettings {
            show_all_folders: false,
            current_folder_path: String::new(),
            sources: Vec::new(),
            tag_ids: Vec::new(),
            types: Vec::new(),
            games: Vec::new(),
            start_date: None,
            end_date: None,
            analysis_status: AnalysisStatusFilter::All,
        },
        pinned_player_steam_id: String::new(),
        steam_api_key: String::new(),
        faceit_api_key: String::new(),
        ui: UISettings {
            locale: "en".to_string(),
            theme: ThemeName::Dark,
            initial_page: Page::Matches,
            redirect_demo_to_match: false,
            enable_hardware_acceleration: true,
            date_format: None,
            date_timezone: None,
        },
        analyze: AnalyzeSettings {
            max_concurrent_analyses: Some(4),
            analyze_positions: false,
            compute_time_to_damage: true,
        },
        playback: PlaybackSettings {
            width: 1024,
            height: 768,
            display_mode: DisplayMode::Windowed,
            use_custom_highlights: true,
            use_custom_lowlights: true,
            highlights: PlaybackTypeSettings {
                before_kill_delay_in_seconds: 5,
                after_kill_delay_in_seconds: 2,
                include_damages: false,
            },
            lowlights: PlaybackTypeSettings {
                before_kill_delay_in_seconds: 5,
                after_kill_delay_in_seconds: 2,
                include_damages: false,
            },
            round: PlaybackRoundSettings {
                before_round_delay_in_seconds: 0,
                after_round_delay_in_seconds: 2,
                wait_for_round_end: false,
            },
            launch_parameters: String::new(),
            use_hlae: false,
            player_voices_enabled: true,
            cs2_plugin_version: None,
            custom_cs2_location_enabled: None,
            cs2_executable_path: None,
            custom_csgo_location_enabled: None,
            csgo_executable_path: None,
            follow_symbolic_links: false,
            custom_cs2_steam_runtime_script_location_enabled: false,
            cs2_steam_runtime_script_path: String::new(),
        },
        video: VideoSettings {
            recording_system: RecordingSystem::CounterStrike,
            recording_output: RecordingOutput::Video,
            close_game_after_recording: true,
            keep_raw_files_on_game_error: false,
            concatenate_sequences: false,
            output_file_name: String::new(),
            show_x_ray: true,
            show_assists: true,
            show_only_death_notices: true,
            death_notices_duration: 5,
            player_voices_enabled: true,
            record_audio: true,
            true_view: false,
            encoder_software: EncoderSoftware::FFmpeg,
            ffmpeg_settings: FfmpegSettings {
                audio_bitrate: 256,
                constant_rate_factor: 23,
                custom_location_enabled: false,
                custom_executable_location: String::new(),
                video_container: VideoContainer::Avi,
                video_codec: "libx264".to_string(),
                audio_codec: "libmp3lame".to_string(),
                input_parameters: String::new(),
                output_parameters: String::new(),
            },
            framerate: 30,
            height: 720,
            width: 1280,
            output_folder_path: String::new(),
            hlae: HlaeSettings {
                custom_location_enabled: false,
                custom_executable_location: String::new(),
                config_folder_enabled: false,
                config_folder_path: String::new(),
                parameters: None,
            },
        },
        player_profile: PlayerProfileSettings {
            game_modes: Vec::new(),
            games: Vec::new(),
            demo_sources: Vec::new(),
            demo_types: Vec::new(),
            ranking: RankingFilter::All,
            tag_ids: Vec::new(),
            max_rounds: Vec::new(),
            start_date: None,
            end_date: None,
        },
        download: DownloadSettings {
            folder_path: None,
            download_valve_demos_at_startup: true,
            download_valve_demos_in_background: true,
            download_faceit_demos_at_startup: true,
            download_faceit_demos_in_background: true,
            download_5eplay_demos_at_startup: true,
            download_5eplay_demos_in_background: true,
            download_renown_demos_at_startup: true,
            download_renown_demos_in_background: true,
            analyze_downloaded_demos: false,
        },
        matches: MatchesSettings {
            game_modes: Vec::new(),
            demo_types: Vec::new(),
            demo_sources: Vec::new(),
            games: Vec::new(),
            ranking: Some(RankingFilter::All),
            tag_ids: Vec::new(),
            max_rounds: Vec::new(),
            start_date: None,
            end_date: None,
        },
        players: PlayersSettings {
            bans: Vec::new(),
            start_date: None,
            end_date: None,
            tag_ids: Vec::new(),
        },
        teams: TeamsSettings {
            start_date: None,
            end_date: None,
        },
        team_profile: TeamProfileSettings {
            game_modes: Vec::new(),
            games: Vec::new(),
            demo_sources: Vec::new(),
            demo_types: Vec::new(),
            tag_ids: Vec::new(),
            max_rounds: Vec::new(),
            start_date: None,
            end_date: None,
        },
        ban: BanSettings {
            ignore_ban_before_first_seen: true,
        },
        viewer_2d: Viewer2DSettings {
            show_player_names: true,
            show_chickens: true,
            show_deaths: true,
            show_shots: true,
            show_kills_feed: true,
            is_bomb_damage_visible: true,
            bomb_damage_opacity: 0.8,
        },
    }
}

impl Default for Settings {
    fn default() -> Self {
        default_settings()
    }
}

/// Environment context injected into settings migrations (locale & platform).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MigrationContext {
    pub locale: Option<String>,
    pub is_windows: bool,
}

impl Default for MigrationContext {
    fn default() -> Self {
        Self {
            locale: None,
            is_windows: cfg!(windows),
        }
    }
}

/// Migration descriptor ported from `node/settings/migration.ts`.
pub struct SettingsMigration {
    pub schema_version: u32,
    pub name: &'static str,
    pub run: fn(&mut Value, &MigrationContext),
}

fn ensure_object<'a>(root: &'a mut Map<String, Value>, key: &str) -> &'a mut Map<String, Value> {
    if !root.get(key).is_some_and(Value::is_object) {
        root.insert(key.to_string(), Value::Object(Map::new()));
    }
    root.get_mut(key)
        .and_then(Value::as_object_mut)
        .expect("object inserted")
}

// Migration v1: `migrations/initialize-locale.ts`
fn migrate_v1_initialize_locale(settings: &mut Value, ctx: &MigrationContext) {
    if let (Some(root), Some(locale)) = (settings.as_object_mut(), ctx.locale.as_ref()) {
        let ui = ensure_object(root, "ui");
        ui.insert("locale".to_string(), Value::String(locale.clone()));
    }
}

// Migration v2: `migrations/v2.ts`
fn migrate_v2(settings: &mut Value, _ctx: &MigrationContext) {
    if let Some(root) = settings.as_object_mut() {
        let defaults = default_settings();
        let video = ensure_object(root, "video");
        let ffmpeg = ensure_object(video, "ffmpegSettings");
        ffmpeg.insert(
            "videoContainer".to_string(),
            serde_json::to_value(defaults.video.ffmpeg_settings.video_container)
                .unwrap_or(Value::String("avi".to_string())),
        );
        let playback = ensure_object(root, "playback");
        playback.insert(
            "round".to_string(),
            serde_json::to_value(defaults.playback.round).unwrap_or_else(|_| {
                json!({
                    "beforeRoundDelayInSeconds": 0,
                    "afterRoundDelayInSeconds": 2,
                    "waitForRoundEnd": false
                })
            }),
        );
    }
}

// Migration v3: `migrations/v3.ts`
fn migrate_v3(settings: &mut Value, _ctx: &MigrationContext) {
    if let Some(root) = settings.as_object_mut() {
        let playback = ensure_object(root, "playback");
        playback.insert("useHlae".to_string(), Value::Bool(default_settings().playback.use_hlae));
    }
}

// Migration v4: `migrations/v4.ts`
fn migrate_v4(settings: &mut Value, _ctx: &MigrationContext) {
    if let Some(root) = settings.as_object_mut() {
        let defaults = default_settings();
        root.insert(
            "teams".to_string(),
            serde_json::to_value(defaults.teams).unwrap_or_else(|_| json!({})),
        );
        root.insert(
            "teamProfile".to_string(),
            serde_json::to_value(defaults.team_profile).unwrap_or_else(|_| json!({})),
        );
        let playback = ensure_object(root, "playback");
        playback.insert(
            "playerVoicesEnabled".to_string(),
            Value::Bool(defaults.playback.player_voices_enabled),
        );
    }
}

// Migration v5: `migrations/v5.ts`
fn migrate_v5(settings: &mut Value, _ctx: &MigrationContext) {
    if let Some(root) = settings.as_object_mut() {
        let defaults = default_settings();
        let players = ensure_object(root, "players");
        players.insert(
            "tagIds".to_string(),
            serde_json::to_value(defaults.players.tag_ids).unwrap_or_else(|_| json!([])),
        );
        let playback = ensure_object(root, "playback");
        let highlights = ensure_object(playback, "highlights");
        highlights.insert(
            "includeDamages".to_string(),
            Value::Bool(defaults.playback.highlights.include_damages),
        );
        let lowlights = ensure_object(playback, "lowlights");
        lowlights.insert(
            "includeDamages".to_string(),
            Value::Bool(defaults.playback.lowlights.include_damages),
        );
    }
}

// Migration v6: `migrations/v6.ts`
fn migrate_v6(settings: &mut Value, ctx: &MigrationContext) {
    if let Some(root) = settings.as_object_mut() {
        let download = ensure_object(root, "download");
        download.insert("download5EPlayDemosAtStartup".to_string(), Value::Bool(true));
        download.insert("download5EPlayDemosInBackground".to_string(), Value::Bool(true));

        let video = ensure_object(root, "video");
        video.insert("showXRay".to_string(), Value::Bool(true));
        video.insert("playerVoicesEnabled".to_string(), Value::Bool(true));
        let recording_system = if ctx.is_windows {
            RecordingSystem::Hlae
        } else {
            RecordingSystem::CounterStrike
        };
        video.insert(
            "recordingSystem".to_string(),
            serde_json::to_value(recording_system).unwrap_or(Value::String("CS".to_string())),
        );
        video.insert(
            "recordingOutput".to_string(),
            serde_json::to_value(RecordingOutput::Video).unwrap_or(Value::String("video".to_string())),
        );

        let ui = ensure_object(root, "ui");
        ui.insert("redirectDemoToMatch".to_string(), Value::Bool(false));
    }
}

// Migration v7: `migrations/v7.ts`
fn migrate_v7(settings: &mut Value, _ctx: &MigrationContext) {
    if let Some(root) = settings.as_object_mut() {
        let matches = ensure_object(root, "matches");
        if let Some(sources) = matches.remove("sources") {
            matches.insert("demoSources".to_string(), sources);
        }
    }
}

// Migration v8: `migrations/v8.ts`
fn migrate_v8(settings: &mut Value, _ctx: &MigrationContext) {
    if let Some(root) = settings.as_object_mut() {
        let matches = ensure_object(root, "matches");
        let missing_or_null = matches
            .get("demoSources")
            .is_none_or(|v| v.is_null());
        if missing_or_null {
            matches.insert("demoSources".to_string(), Value::Array(Vec::new()));
        }
    }
}

// Migration v9: `migrations/v9.ts`
fn migrate_v9(settings: &mut Value, _ctx: &MigrationContext) {
    if let Some(root) = settings.as_object_mut() {
        let video = ensure_object(root, "video");
        video.insert("showAssists".to_string(), Value::Bool(true));

        let playback = ensure_object(root, "playback");
        playback.insert("followSymbolicLinks".to_string(), Value::Bool(false));
        playback.insert(
            "customCs2SteamRuntimeScriptLocationEnabled".to_string(),
            Value::Bool(false),
        );
        playback.insert("cs2SteamRuntimeScriptPath".to_string(), Value::String(String::new()));

        let ui = ensure_object(root, "ui");
        ui.insert("enableHardwareAcceleration".to_string(), Value::Bool(true));
    }
}

// Migration v10: `migrations/v10.ts`
fn migrate_v10(settings: &mut Value, _ctx: &MigrationContext) {
    if let Some(root) = settings.as_object_mut() {
        let video = ensure_object(root, "video");
        video.insert("recordAudio".to_string(), Value::Bool(true));

        let download = ensure_object(root, "download");
        download.insert("downloadRenownDemosAtStartup".to_string(), Value::Bool(true));
        download.insert("downloadRenownDemosInBackground".to_string(), Value::Bool(true));
    }
}

// Migration v11: `migrations/v11.ts`
fn migrate_v11(settings: &mut Value, _ctx: &MigrationContext) {
    if let Some(root) = settings.as_object_mut() {
        let playback = ensure_object(root, "playback");
        playback.remove("fullscreen");
        playback.insert(
            "displayMode".to_string(),
            serde_json::to_value(DisplayMode::Windowed)
                .unwrap_or(Value::String("windowed".to_string())),
        );

        let video = ensure_object(root, "video");
        video.insert("trueView".to_string(), Value::Bool(false));
    }
}

// Migration v12: `migrations/v12.ts`
fn migrate_v12(settings: &mut Value, _ctx: &MigrationContext) {
    if let Some(root) = settings.as_object_mut() {
        let playback = ensure_object(root, "playback");
        let round = ensure_object(playback, "round");
        round.insert("waitForRoundEnd".to_string(), Value::Bool(false));
    }
}

// Migration v13: `migrations/v13.ts`
fn migrate_v13(settings: &mut Value, _ctx: &MigrationContext) {
    if let Some(root) = settings.as_object_mut() {
        root.insert("autoExtractDemosFromArchives".to_string(), Value::Array(Vec::new()));
    }
}

// Migration v14: `migrations/v14.ts`
fn migrate_v14(settings: &mut Value, _ctx: &MigrationContext) {
    if let Some(root) = settings.as_object_mut() {
        let database = ensure_object(root, "database");
        let has_mode = database.get("mode").is_some_and(|v| !v.is_null());
        if !has_mode {
            database.insert(
                "mode".to_string(),
                serde_json::to_value(DatabaseMode::External)
                    .unwrap_or(Value::String("external".to_string())),
            );
        }

        root.insert("startMinimizedAtLogin".to_string(), Value::Bool(false));

        let video = ensure_object(root, "video");
        video.insert("keepRawFilesOnGameError".to_string(), Value::Bool(false));

        root.insert(
            "viewer2D".to_string(),
            json!({
                "showPlayerNames": true,
                "showChickens": true,
                "showDeaths": true,
                "showShots": true,
                "showKillsFeed": true,
                "isBombDamageVisible": true,
                "bombDamageOpacity": 0.8
            }),
        );
    }
}

// Migration v15: `migrations/v15.ts`
fn migrate_v15(settings: &mut Value, _ctx: &MigrationContext) {
    if let Some(root) = settings.as_object_mut() {
        let download = ensure_object(root, "download");
        download.insert("analyzeDownloadedDemos".to_string(), Value::Bool(false));
    }
}

// Migration v16: `migrations/v16.ts`
fn migrate_v16(settings: &mut Value, _ctx: &MigrationContext) {
    if let Some(root) = settings.as_object_mut() {
        let analyze = ensure_object(root, "analyze");
        analyze.insert("computeTimeToDamage".to_string(), Value::Bool(true));
    }
}

/// Returns all settings migrations sorted by ascending `schema_version` (`node/settings/get-all-migrations.ts`).
pub fn get_all_migrations() -> Vec<SettingsMigration> {
    let mut migrations = vec![
        SettingsMigration { schema_version: 1, name: "initialize-locale", run: migrate_v1_initialize_locale },
        SettingsMigration { schema_version: 2, name: "v2", run: migrate_v2 },
        SettingsMigration { schema_version: 3, name: "v3", run: migrate_v3 },
        SettingsMigration { schema_version: 4, name: "v4", run: migrate_v4 },
        SettingsMigration { schema_version: 5, name: "v5", run: migrate_v5 },
        SettingsMigration { schema_version: 6, name: "v6", run: migrate_v6 },
        SettingsMigration { schema_version: 7, name: "v7", run: migrate_v7 },
        SettingsMigration { schema_version: 8, name: "v8", run: migrate_v8 },
        SettingsMigration { schema_version: 9, name: "v9", run: migrate_v9 },
        SettingsMigration { schema_version: 10, name: "v10", run: migrate_v10 },
        SettingsMigration { schema_version: 11, name: "v11", run: migrate_v11 },
        SettingsMigration { schema_version: 12, name: "v12", run: migrate_v12 },
        SettingsMigration { schema_version: 13, name: "v13", run: migrate_v13 },
        SettingsMigration { schema_version: 14, name: "v14", run: migrate_v14 },
        SettingsMigration { schema_version: 15, name: "v15", run: migrate_v15 },
        SettingsMigration { schema_version: 16, name: "v16", run: migrate_v16 },
    ];
    migrations.sort_by_key(|m| m.schema_version);
    migrations
}

/// Returns `<appFolderPath>/settings.json` (`node/settings/get-settings-file-path.ts`).
pub fn get_settings_file_path(app_folder_path: &Path) -> PathBuf {
    app_folder_path.join("settings.json")
}

/// Writes `settings.json` formatted with 2-space indentation (`node/settings/write-settings.ts`).
pub fn write_settings(app_folder_path: &Path, settings: &Settings) -> io::Result<()> {
    fs::create_dir_all(app_folder_path)?;
    let path = get_settings_file_path(app_folder_path);
    let json = serde_json::to_string_pretty(settings)
        .map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))?;
    fs::write(path, json)
}

/// Reads settings from `<appFolderPath>/settings.json`, writing defaults if absent (`node/settings/get-settings.ts`).
pub fn get_settings(app_folder_path: &Path) -> io::Result<Settings> {
    let path = get_settings_file_path(app_folder_path);
    if !path.exists() {
        let defaults = default_settings();
        write_settings(app_folder_path, &defaults)?;
        return Ok(defaults);
    }

    match fs::read_to_string(&path)
        .ok()
        .and_then(|raw| serde_json::from_str::<Settings>(&raw).ok())
    {
        Some(settings) => Ok(settings),
        None => Ok(default_settings()),
    }
}

/// Synchronous read without creating the file if missing (`getSettingsSync`).
pub fn get_settings_sync(app_folder_path: &Path) -> Settings {
    let path = get_settings_file_path(app_folder_path);
    if !path.exists() {
        return default_settings();
    }

    fs::read_to_string(&path)
        .ok()
        .and_then(|raw| serde_json::from_str::<Settings>(&raw).ok())
        .unwrap_or_else(default_settings)
}

/// Returns `settings.ban` (`getBanSettings`).
pub fn get_ban_settings(app_folder_path: &Path) -> io::Result<BanSettings> {
    Ok(get_settings(app_folder_path)?.ban)
}

/// Runs schema migrations in-memory on a JSON value (`node/settings/migrate-settings.ts`).
/// - If `existing` is `None` (fresh install), starts from `default_settings()` with `schemaVersion = 0`
///   and runs all migrations `1..=CURRENT_SCHEMA_VERSION`.
/// - If `schemaVersion > CURRENT_SCHEMA_VERSION` (downgrade), resets cleanly to `default_settings()`.
/// - If `schemaVersion == CURRENT_SCHEMA_VERSION`, deserializes unchanged.
pub fn migrate_settings_value(
    existing: Option<Value>,
    ctx: &MigrationContext,
) -> Result<Settings, serde_json::Error> {
    let (mut raw_value, schema_version) = match existing {
        Some(val) => {
            let ver = val
                .get("schemaVersion")
                .and_then(Value::as_u64)
                .unwrap_or(0) as u32;
            (val, ver)
        }
        None => (serde_json::to_value(default_settings())?, 0),
    };

    if schema_version > CURRENT_SCHEMA_VERSION {
        return Ok(default_settings());
    }

    if schema_version < CURRENT_SCHEMA_VERSION {
        for migration in get_all_migrations() {
            if migration.schema_version > schema_version
                && migration.schema_version <= CURRENT_SCHEMA_VERSION
            {
                (migration.run)(&mut raw_value, ctx);
            }
        }
        if let Some(root) = raw_value.as_object_mut() {
            root.insert(
                "schemaVersion".to_string(),
                Value::Number(CURRENT_SCHEMA_VERSION.into()),
            );
        }
    }

    // Merge onto default_settings baseline so any older legacy keys missing from sparse test fixtures
    // still deserialize cleanly after migrations run.
    let mut base = serde_json::to_value(default_settings())?;
    deep_merge_json(&mut base, raw_value, true);
    serde_json::from_value(base)
}

/// Migrates `<appFolderPath>/settings.json` on disk (`migrateSettings`).
pub fn migrate_settings(
    app_folder_path: &Path,
    ctx: &MigrationContext,
) -> io::Result<Settings> {
    let path = get_settings_file_path(app_folder_path);
    let existing = if path.exists() {
        let content = fs::read_to_string(&path)?;
        serde_json::from_str::<Value>(&content).ok()
    } else {
        None
    };

    let had_existing = existing.is_some();
    let old_version = existing
        .as_ref()
        .and_then(|v| v.get("schemaVersion"))
        .and_then(Value::as_u64)
        .unwrap_or(0) as u32;

    let migrated = migrate_settings_value(existing, ctx)
        .map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))?;

    if !had_existing || old_version != CURRENT_SCHEMA_VERSION {
        write_settings(app_folder_path, &migrated)?;
    }

    Ok(migrated)
}

/// Deep-merges `source` into `target`, mirroring `deepmerge` in `node/settings/update-settings.ts`.
pub fn deep_merge_json(target: &mut Value, source: Value, preserve_source_array: bool) {
    match (target, source) {
        (Value::Object(t_map), Value::Object(s_map)) => {
            for (k, v) in s_map {
                match t_map.get_mut(&k) {
                    Some(existing) => deep_merge_json(existing, v, preserve_source_array),
                    None => {
                        t_map.insert(k, v);
                    }
                }
            }
        }
        (Value::Array(t_arr), Value::Array(s_arr)) => {
            if preserve_source_array {
                *t_arr = s_arr;
            } else {
                t_arr.extend(s_arr);
            }
        }
        (slot, replacement) => {
            *slot = replacement;
        }
    }
}

/// Options for `update_settings` (`node/settings/update-settings.ts`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct UpdateSettingsOptions {
    pub preserve_source_array: bool,
}

/// Partially updates settings on disk using deep merge (`updateSettings`).
pub fn update_settings(
    app_folder_path: &Path,
    partial_settings: Value,
    options: UpdateSettingsOptions,
) -> io::Result<Settings> {
    let current = get_settings(app_folder_path)?;
    let mut merged = serde_json::to_value(current)
        .map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))?;
    deep_merge_json(&mut merged, partial_settings, options.preserve_source_array);
    let updated: Settings = serde_json::from_value(merged)
        .map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))?;
    write_settings(app_folder_path, &updated)?;
    Ok(updated)
}

/// Resets settings to defaults while preserving database settings (`node/settings/reset-settings.ts`).
pub fn reset_settings(app_folder_path: &Path) -> io::Result<Settings> {
    let current = get_settings(app_folder_path)?;
    let mut new_settings = default_settings();
    new_settings.database = current.database;
    write_settings(app_folder_path, &new_settings)?;
    Ok(new_settings)
}

/// Removes a deleted tag ID from `demos.tagIds`, `matches.tagIds`, and `playerProfile.tagIds`
/// (`node/settings/remove-tag-id-from-settings.ts`). Returns `true` if any array changed.
pub fn remove_tag_id_from_settings(settings: &mut Settings, tag_id: &str) -> bool {
    let mut changed = false;
    for list in [
        &mut settings.demos.tag_ids,
        &mut settings.matches.tag_ids,
        &mut settings.player_profile.tag_ids,
    ] {
        let before = list.len();
        list.retain(|id| id != tag_id);
        if list.len() != before {
            changed = true;
        }
    }
    changed
}

/// Initializes empty `folders`, `demos.currentFolderPath`, and `download.folderPath` from
/// discovered CS2 / CS:GO default folders (`node/settings/initialize-settings.ts`).
/// Returns `true` when settings were mutated.
pub fn initialize_settings_from_default_folders(
    settings: &mut Settings,
    default_folders: &[String],
) -> bool {
    if default_folders.len() < 2 {
        return false;
    }

    let mut changed = false;
    if settings.folders.is_empty() {
        settings.folders = default_folders
            .iter()
            .map(|folder_path| Folder {
                path: folder_path.clone(),
                include_sub_folders: false,
            })
            .collect();
        settings.demos.current_folder_path = default_folders[1].clone();
        changed = true;
    }

    if settings.download.folder_path.is_none() {
        settings.download.folder_path = Some(default_folders[1].clone());
        changed = true;
    }

    changed
}

// ============================================================================
// Table state persistence (`node/settings/table/*.ts`)
// ============================================================================

/// Persisted table identifiers (`node/settings/table/table-name.ts`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum TableName {
    Analyses,
    Demos,
    Matches,
    MatchScoreboard,
    Players,
    Teams,
}

impl TableName {
    pub const ALL: &'static [TableName] = &[
        TableName::Analyses,
        TableName::Demos,
        TableName::Matches,
        TableName::MatchScoreboard,
        TableName::Players,
        TableName::Teams,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Analyses => "analyses",
            Self::Demos => "demos",
            Self::Matches => "matches",
            Self::MatchScoreboard => "match-scoreboard",
            Self::Players => "players",
            Self::Teams => "teams",
        }
    }
}

/// Column sort direction (`ui/components/table/table-types.ts`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SortDirection {
    Asc,
    Desc,
}

/// Persisted column UI state (`node/settings/table/column-state.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ColumnState {
    pub id: String,
    pub is_visible: bool,
    pub width: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sort_direction: Option<SortDirection>,
}

/// Returns `<appFolderPath>/tables/<tableName>.json` (`node/settings/table/get-table-state-file-path.ts`).
pub fn get_table_state_file_path(app_folder_path: &Path, table_name: TableName) -> PathBuf {
    app_folder_path
        .join("tables")
        .join(format!("{}.json", table_name.as_str()))
}

/// Reads persisted column state for `table_name`, returning empty `Vec` if missing or invalid
/// (`node/settings/table/read-table-state.ts`).
pub fn read_table_state(app_folder_path: &Path, table_name: TableName) -> Vec<ColumnState> {
    let path = get_table_state_file_path(app_folder_path, table_name);
    if !path.exists() {
        return Vec::new();
    }
    fs::read_to_string(&path)
        .ok()
        .and_then(|raw| serde_json::from_str::<Vec<ColumnState>>(&raw).ok())
        .unwrap_or_default()
}

/// Writes persisted column state JSON (`node/settings/table/write-table-state.ts`).
pub fn write_table_state(
    app_folder_path: &Path,
    table_name: TableName,
    columns: &[ColumnState],
) -> io::Result<()> {
    let path = get_table_state_file_path(app_folder_path, table_name);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let json = serde_json::to_string_pretty(columns)
        .map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))?;
    fs::write(path, json)
}

/// Removes all persisted table state files (`node/settings/table/reset-tables-state.ts`).
pub fn reset_tables_state(app_folder_path: &Path) -> io::Result<()> {
    for &table_name in TableName::ALL {
        let path = get_table_state_file_path(app_folder_path, table_name);
        if path.exists() {
            fs::remove_file(path)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_settings_match_upstream_schema_v16() {
        let settings = default_settings();
        assert_eq!(settings.schema_version, 16);
        assert_eq!(settings.database.mode, DatabaseMode::Embedded);
        assert_eq!(settings.database.port, 5432);
        assert_eq!(settings.ui.locale, "en");
        assert_eq!(settings.ui.theme, ThemeName::Dark);
        assert_eq!(settings.ui.initial_page, Page::Matches);
        assert_eq!(settings.analyze.max_concurrent_analyses, Some(4));
        assert!(settings.analyze.compute_time_to_damage);
        assert_eq!(settings.playback.display_mode, DisplayMode::Windowed);
        assert_eq!(settings.video.ffmpeg_settings.video_container, VideoContainer::Avi);
        assert_eq!(settings.viewer_2d.bomb_damage_opacity, 0.8);

        // Verify exact camelCase JSON keys including 5EPlay and viewer2D
        let serialized = serde_json::to_value(&settings).expect("serialize");
        assert_eq!(serialized["download"]["download5EPlayDemosAtStartup"], Value::Bool(true));
        assert_eq!(serialized["viewer2D"]["showKillsFeed"], Value::Bool(true));
        assert_eq!(serialized["video"]["recordingSystem"], json!("CS"));
    }

    #[test]
    fn fresh_install_runs_all_16_migrations_preserving_embedded_mode() {
        let ctx = MigrationContext {
            locale: Some("fr".to_string()),
            is_windows: true,
        };
        let migrated = migrate_settings_value(None, &ctx).expect("fresh migrate");
        assert_eq!(migrated.schema_version, CURRENT_SCHEMA_VERSION);
        assert_eq!(migrated.ui.locale, "fr");
        // Fresh installation defaults to embedded mode (v14 preserves existing mode)
        assert_eq!(migrated.database.mode, DatabaseMode::Embedded);
        // v6 selects HLAE on Windows
        assert_eq!(migrated.video.recording_system, RecordingSystem::Hlae);
        assert!(migrated.analyze.compute_time_to_damage);
    }

    #[test]
    fn legacy_v6_settings_migrate_through_v16() {
        let legacy = json!({
            "schemaVersion": 6,
            "database": {
                "hostname": "10.0.0.5",
                "port": 5433,
                "username": "admin",
                "password": "secret",
                "database": "csdm_prod"
            },
            "matches": {
                "sources": ["faceit", "valve"]
            },
            "playback": {
                "fullscreen": true
            }
        });
        let ctx = MigrationContext {
            locale: Some("de".to_string()),
            is_windows: false,
        };
        let migrated = migrate_settings_value(Some(legacy), &ctx).expect("migrate legacy");
        assert_eq!(migrated.schema_version, 16);
        // v1 did not re-run since schemaVersion was 6
        assert_eq!(migrated.ui.locale, "en");
        // v7 renamed matches.sources -> matches.demoSources
        assert_eq!(
            migrated.matches.demo_sources,
            vec![DemoSource::FaceIt, DemoSource::Valve]
        );
        // v11 replaced fullscreen with windowed displayMode
        assert_eq!(migrated.playback.display_mode, DisplayMode::Windowed);
        // v14 defaulted missing database.mode to External for pre-v14 installs
        assert_eq!(migrated.database.mode, DatabaseMode::External);
        assert_eq!(migrated.database.hostname, "10.0.0.5");
        assert_eq!(migrated.database.port, 5433);
        // v15 & v16
        assert!(!migrated.download.analyze_downloaded_demos);
        assert!(migrated.analyze.compute_time_to_damage);
    }

    #[test]
    fn downgrade_resets_settings_to_defaults() {
        let future = json!({
            "schemaVersion": 99,
            "steamApiKey": "FUTURE_KEY"
        });
        let migrated =
            migrate_settings_value(Some(future), &MigrationContext::default()).expect("downgrade");
        assert_eq!(migrated.schema_version, CURRENT_SCHEMA_VERSION);
        assert_eq!(migrated.steam_api_key, "");
    }

    #[test]
    fn update_reset_tag_cleanup_initialize_and_table_state_work() {
        let dir = std::env::temp_dir().join(format!("csdm-settings-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);

        let updated = update_settings(
            &dir,
            json!({
                "database": { "hostname": "db.local", "port": 6000 },
                "demos": { "tagIds": ["tag-1", "tag-2"] },
                "matches": { "tagIds": ["tag-1"] }
            }),
            UpdateSettingsOptions {
                preserve_source_array: true,
            },
        )
        .expect("update");
        assert_eq!(updated.database.hostname, "db.local");
        assert_eq!(updated.demos.tag_ids, vec!["tag-1", "tag-2"]);

        let mut cleaned = updated.clone();
        assert!(remove_tag_id_from_settings(&mut cleaned, "tag-1"));
        assert_eq!(cleaned.demos.tag_ids, vec!["tag-2"]);
        assert!(cleaned.matches.tag_ids.is_empty());

        assert!(initialize_settings_from_default_folders(
            &mut cleaned,
            &["/cs2".to_string(), "/cs2/replays".to_string()]
        ));
        assert_eq!(cleaned.folders.len(), 2);
        assert_eq!(cleaned.demos.current_folder_path, "/cs2/replays");
        assert_eq!(cleaned.download.folder_path.as_deref(), Some("/cs2/replays"));

        let reset = reset_settings(&dir).expect("reset");
        assert_eq!(reset.database.hostname, "db.local");
        assert_eq!(reset.database.port, 6000);
        assert!(reset.demos.tag_ids.is_empty());

        let cols = vec![ColumnState {
            id: "date".to_string(),
            is_visible: true,
            width: 140.0,
            sort_direction: Some(SortDirection::Desc),
        }];
        write_table_state(&dir, TableName::Matches, &cols).expect("write table");
        assert_eq!(read_table_state(&dir, TableName::Matches), cols);
        reset_tables_state(&dir).expect("reset tables");
        assert!(read_table_state(&dir, TableName::Matches).is_empty());

        let _ = fs::remove_dir_all(&dir);
    }
}
