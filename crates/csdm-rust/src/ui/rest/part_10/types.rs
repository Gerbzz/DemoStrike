//! Shared self-contained domain types, settings schema, defaults, and error types for `ui_rest_part_10`.
//!
//! All imports use `std`, `serde`, `serde_json`, `thiserror`, and `chrono` only.

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Current JSON settings schema version matching upstream `CURRENT_SCHEMA_VERSION`.
pub const CURRENT_SCHEMA_VERSION: u32 = 16;

/// Maximum number of concurrent demo analyses matching upstream `MAX_CONCURRENT_ANALYSES`.
pub const MAX_CONCURRENT_ANALYSES: u32 = 8;

/// Error type for `ui_rest_part_10` settings operations.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum SettingsError {
    #[error("Download folder not setup")]
    DownloadFolderNotSetup,
    #[error("Unknown settings category: {0}")]
    UnknownCategory(String),
    #[error("Invalid delay value {0}: expected 0..=30 seconds")]
    InvalidDelaySeconds(i32),
    #[error("Invalid max concurrent analyses {0}: expected 1..={MAX_CONCURRENT_ANALYSES}")]
    InvalidMaxConcurrentAnalyses(u32),
    #[error("Invalid spec_goto command format")]
    InvalidSpecGotoCommand,
    #[error("Invalid setpos command format")]
    InvalidSetposCommand,
    #[error("Invalid setang command format")]
    InvalidSetangCommand,
    #[error("Invalid setpos or setang command format")]
    InvalidSetposOrSetangCommand,
    #[error("Invalid game width {value}: must be >= {min}")]
    InvalidGameWidth { value: i32, min: u32 },
    #[error("Invalid game height {value}: must be >= {min}")]
    InvalidGameHeight { value: i32, min: u32 },
    #[error("Invalid date format")]
    InvalidDateFormat,
    #[error("Invalid timezone")]
    InvalidTimezone,
    #[error("Validation failed: {0}")]
    Validation(String),
    #[error("Serialization error: {0}")]
    Serialization(String),
    #[error("Error code: {0:?}")]
    Code(ErrorCode),
}

/// Platform discriminator mirroring `window.csdm.isWindows` / `isLinux` / `isMac`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Platform {
    #[default]
    Windows,
    Linux,
    Mac,
}

impl Platform {
    pub const fn is_windows(self) -> bool {
        matches!(self, Self::Windows)
    }

    pub const fn is_linux(self) -> bool {
        matches!(self, Self::Linux)
    }

    pub const fn is_mac(self) -> bool {
        matches!(self, Self::Mac)
    }

    pub const fn expected_cs2_executable(self) -> &'static str {
        if self.is_windows() { "cs2.exe" } else { "cs2.sh" }
    }

    pub const fn expected_csgo_executable(self) -> &'static str {
        if self.is_windows() { "csgo.exe" } else { "csgo.sh" }
    }

    pub const fn executable_extension(self) -> &'static str {
        if self.is_windows() { "exe" } else { "sh" }
    }
}

/// Upstream `csdm/common/error-code` variants referenced by `ui/settings/`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum ErrorCode {
    #[default]
    UnknownError,
    FileNotFound,
    SteamAccountAlreadyIgnored,
    SteamAccountNotFound,
    InvalidSteamCommunityUrl,
    SteamApiForbidden,
    SteamApiTooManyRequests,
    SteamApiError,
    InvalidBackupFile,
    TagNotFound,
    TagNameAlreadyTaken,
    TagNameTooLong,
    TagNameTooShort,
    InvalidTagColor,
    MapAlreadyExists,
    FiveEPlayApiResourceNotFound,
    FiveEPlayApiInvalidRequest,
    FaceItApiResourceNotFound,
    FaceItApiError,
    FaceItApiForbidden,
    FaceItApiInvalidRequest,
    FaceItApiUnauthorized,
    RenownApiResourceNotFound,
    RenownApiError,
    InvalidFfmpegExecutable,
    InvalidHlaeExecutable,
    RawFilesNotFound,
}

/// Upstream `csdm/common/types/status`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    #[default]
    Idle,
    Loading,
    Success,
    Error,
}

/// Toast severity used by settings UI hooks and dialogs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ToastKind {
    Success,
    Warning,
    Error,
    Info,
}

/// Toast notification emitted by settings operations.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SettingsToast {
    pub id: Option<String>,
    pub message: String,
    pub kind: ToastKind,
}

impl SettingsToast {
    pub fn success(id: Option<&str>, message: impl Into<String>) -> Self {
        Self {
            id: id.map(str::to_string),
            message: message.into(),
            kind: ToastKind::Success,
        }
    }

    pub fn warning(id: Option<&str>, message: impl Into<String>) -> Self {
        Self {
            id: id.map(str::to_string),
            message: message.into(),
            kind: ToastKind::Warning,
        }
    }

    pub fn error(id: Option<&str>, message: impl Into<String>) -> Self {
        Self {
            id: id.map(str::to_string),
            message: message.into(),
            kind: ToastKind::Error,
        }
    }
}

/// Counter-Strike game identifier matching upstream `Game`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum Game {
    #[serde(rename = "CSGO")]
    Csgo,
    #[default]
    #[serde(rename = "CS2")]
    Cs2,
    #[serde(rename = "CS2LT")]
    Cs2Lt,
}

impl Game {
    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Csgo => "CSGO",
            Self::Cs2 => "CS2",
            Self::Cs2Lt => "CS2 Limited Test",
        }
    }

    pub const fn short_log_name(self) -> &'static str {
        match self {
            Self::Cs2 | Self::Cs2Lt => "CS2",
            Self::Csgo => "CSGO",
        }
    }
}

/// Upstream `csdm/common/types/database-mode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum DatabaseMode {
    #[default]
    Embedded,
    External,
}

/// Upstream `csdm/common/types/archive-format`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ArchiveFormat {
    Zip,
    Gz,
    Bz2,
    Zst,
}

impl ArchiveFormat {
    pub const ALL: &'static [Self] = &[Self::Zip, Self::Gz, Self::Bz2, Self::Zst];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Zip => "zip",
            Self::Gz => "gz",
            Self::Bz2 => "bz2",
            Self::Zst => "zst",
        }
    }

    pub fn extension_label(self) -> String {
        format!(".{}", self.as_str())
    }

    pub const fn is_single_stream(self) -> bool {
        !matches!(self, Self::Zip)
    }
}

/// Upstream `csdm/node/settings/page`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Page {
    #[default]
    Matches,
    Demos,
    Players,
    Download,
    Teams,
}

impl Page {
    pub const ALL: &'static [Self] = &[
        Self::Matches,
        Self::Demos,
        Self::Players,
        Self::Download,
        Self::Teams,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Matches => "Matches",
            Self::Demos => "Demos",
            Self::Players => "Players",
            Self::Download => "Download",
            Self::Teams => "Teams",
        }
    }
}

/// Upstream `csdm/common/types/theme-name`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ThemeName {
    #[default]
    Dark,
    Light,
}

impl ThemeName {
    pub const ALL: &'static [Self] = &[Self::Light, Self::Dark];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Light => "Light",
            Self::Dark => "Dark",
        }
    }

    pub const fn document_class(self) -> &'static str {
        match self {
            Self::Dark => "dark",
            Self::Light => "",
        }
    }
}

/// Upstream `csdm/common/types/startup-behavior`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum StartupBehavior {
    #[default]
    Minimized,
    On,
    Off,
}

impl StartupBehavior {
    pub const ALL: &'static [Self] = &[Self::Minimized, Self::Off, Self::On];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Minimized => "Minimized",
            Self::Off => "No",
            Self::On => "Yes",
        }
    }
}

/// Upstream `csdm/common/types/display-mode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum DisplayMode {
    #[default]
    #[serde(rename = "windowed")]
    Windowed,
    #[serde(rename = "fullscreen")]
    Fullscreen,
    #[serde(rename = "fullscreen-windowed")]
    FullscreenWindowed,
}

impl DisplayMode {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Windowed => "Windowed",
            Self::FullscreenWindowed => "Fullscreen Windowed",
            Self::Fullscreen => "Fullscreen",
        }
    }
}

/// Upstream `csdm/common/types/cs2-plugin-version`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum Cs2PluginVersion {
    #[serde(rename = "14030")]
    V14030,
    #[serde(rename = "14088")]
    V14088,
    #[serde(rename = "14094")]
    V14094,
    #[serde(rename = "14103")]
    V14103,
    #[serde(rename = "14112")]
    V14112,
    #[serde(rename = "14152")]
    V14152,
    #[serde(rename = "14168")]
    V14168,
    #[serde(rename = "14196")]
    V14196,
    #[default]
    #[serde(rename = "latest")]
    Latest,
}

impl Cs2PluginVersion {
    pub const ALL: &'static [Self] = &[
        Self::V14030,
        Self::V14088,
        Self::V14094,
        Self::V14103,
        Self::V14112,
        Self::V14152,
        Self::V14168,
        Self::V14196,
        Self::Latest,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::V14030 => "14030",
            Self::V14088 => "14088",
            Self::V14094 => "14094",
            Self::V14103 => "14103",
            Self::V14112 => "14112",
            Self::V14152 => "14152",
            Self::V14168 => "14168",
            Self::V14196 => "14196",
            Self::Latest => "latest",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Latest => "Latest",
            other => other.as_str(),
        }
    }
}

/// Upstream `csdm/common/types/ranking-filter`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum RankingFilter {
    #[default]
    All,
    Ranked,
    Unranked,
}

/// Upstream `csdm/common/types/analysis-status-filter`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum AnalysisStatusFilter {
    #[default]
    All,
    Analyzed,
    NotAnalyzed,
}

/// Upstream `csdm/common/types/encoder-software`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum EncoderSoftware {
    #[default]
    #[serde(rename = "FFmpeg")]
    FFmpeg,
    #[serde(rename = "VirtualDub")]
    VirtualDub,
}

/// Upstream `csdm/common/types/video-container`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum VideoContainer {
    #[default]
    Avi,
    Mp4,
    Mkv,
}

/// Upstream `csdm/common/types/recording-system`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum RecordingSystem {
    #[default]
    #[serde(rename = "counter-strike")]
    CounterStrike,
    #[serde(rename = "HLAE")]
    Hlae,
}

/// Upstream `csdm/common/types/recording-output`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum RecordingOutput {
    #[default]
    Video,
    Images,
}

/// Generic select option mirroring upstream `SelectOption<T>`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelectOption<T> {
    pub value: T,
    pub label: String,
}

/// Database connection settings.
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

impl Default for DatabaseSettings {
    fn default() -> Self {
        Self {
            mode: DatabaseMode::Embedded,
            hostname: "127.0.0.1".to_string(),
            port: 5432,
            username: "postgres".to_string(),
            password: "password".to_string(),
            database: "csdm".to_string(),
        }
    }
}

/// Configured demo folder entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Folder {
    pub path: String,
    pub include_sub_folders: bool,
}

/// Demos table filter settings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DemosSettings {
    pub show_all_folders: bool,
    pub current_folder_path: String,
    pub sources: Vec<String>,
    pub tag_ids: Vec<String>,
    pub types: Vec<String>,
    pub games: Vec<Game>,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub analysis_status: AnalysisStatusFilter,
}

impl Default for DemosSettings {
    fn default() -> Self {
        Self {
            show_all_folders: false,
            current_folder_path: String::new(),
            sources: Vec::new(),
            tag_ids: Vec::new(),
            types: Vec::new(),
            games: Vec::new(),
            start_date: None,
            end_date: None,
            analysis_status: AnalysisStatusFilter::All,
        }
    }
}

/// UI preferences.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UiSettings {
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

impl Default for UiSettings {
    fn default() -> Self {
        Self {
            locale: "en".to_string(),
            theme: ThemeName::Dark,
            initial_page: Page::Matches,
            redirect_demo_to_match: false,
            enable_hardware_acceleration: true,
            date_format: None,
            date_timezone: None,
        }
    }
}

/// Analysis preferences.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnalyzeSettings {
    pub max_concurrent_analyses: u32,
    pub analyze_positions: bool,
    pub compute_time_to_damage: bool,
}

impl Default for AnalyzeSettings {
    fn default() -> Self {
        Self {
            max_concurrent_analyses: 4,
            analyze_positions: false,
            compute_time_to_damage: true,
        }
    }
}

/// Highlights/lowlights delay configuration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KillPlaybackSettings {
    pub before_kill_delay_in_seconds: u32,
    pub after_kill_delay_in_seconds: u32,
    pub include_damages: bool,
}

impl Default for KillPlaybackSettings {
    fn default() -> Self {
        Self {
            before_kill_delay_in_seconds: 5,
            after_kill_delay_in_seconds: 2,
            include_damages: false,
        }
    }
}

/// Round playback delay configuration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoundPlaybackSettings {
    pub before_round_delay_in_seconds: u32,
    pub after_round_delay_in_seconds: u32,
    pub wait_for_round_end: bool,
}

impl Default for RoundPlaybackSettings {
    fn default() -> Self {
        Self {
            before_round_delay_in_seconds: 0,
            after_round_delay_in_seconds: 2,
            wait_for_round_end: false,
        }
    }
}

/// Playback settings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaybackSettings {
    pub width: u32,
    pub height: u32,
    pub display_mode: DisplayMode,
    pub use_custom_highlights: bool,
    pub use_custom_lowlights: bool,
    pub highlights: KillPlaybackSettings,
    pub lowlights: KillPlaybackSettings,
    pub round: RoundPlaybackSettings,
    pub launch_parameters: String,
    pub use_hlae: bool,
    pub player_voices_enabled: bool,
    pub follow_symbolic_links: bool,
    pub custom_cs2_steam_runtime_script_location_enabled: bool,
    pub cs2_steam_runtime_script_path: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cs2_plugin_version: Option<Cs2PluginVersion>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_cs2_location_enabled: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cs2_executable_path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_csgo_location_enabled: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub csgo_executable_path: Option<String>,
}

impl Default for PlaybackSettings {
    fn default() -> Self {
        Self {
            width: 1024,
            height: 768,
            display_mode: DisplayMode::Windowed,
            use_custom_highlights: true,
            use_custom_lowlights: true,
            highlights: KillPlaybackSettings::default(),
            lowlights: KillPlaybackSettings::default(),
            round: RoundPlaybackSettings::default(),
            launch_parameters: String::new(),
            use_hlae: false,
            player_voices_enabled: true,
            follow_symbolic_links: false,
            custom_cs2_steam_runtime_script_location_enabled: false,
            cs2_steam_runtime_script_path: String::new(),
            cs2_plugin_version: None,
            custom_cs2_location_enabled: None,
            cs2_executable_path: None,
            custom_csgo_location_enabled: None,
            csgo_executable_path: None,
        }
    }
}

/// FFmpeg video settings.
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

impl Default for FfmpegSettings {
    fn default() -> Self {
        Self {
            audio_bitrate: 256,
            constant_rate_factor: 23,
            custom_location_enabled: false,
            custom_executable_location: String::new(),
            video_container: VideoContainer::Avi,
            video_codec: "libx264".to_string(),
            audio_codec: "libmp3lame".to_string(),
            input_parameters: String::new(),
            output_parameters: String::new(),
        }
    }
}

/// HLAE settings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct HlaeSettings {
    pub custom_location_enabled: bool,
    pub custom_executable_location: String,
    pub config_folder_enabled: bool,
    pub config_folder_path: String,
}

/// Video recording settings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoSettings {
    pub recording_system: RecordingSystem,
    pub recording_output: RecordingOutput,
    pub close_game_after_recording: bool,
    pub keep_raw_files_on_game_error: bool,
    pub concatenate_sequences: bool,
    pub output_file_name: String,
    pub show_x_ray: bool,
    pub show_assists: bool,
    pub show_only_death_notices: bool,
    pub death_notices_duration: u32,
    pub player_voices_enabled: bool,
    pub record_audio: bool,
    pub true_view: bool,
    pub encoder_software: EncoderSoftware,
    pub ffmpeg_settings: FfmpegSettings,
    pub framerate: u32,
    pub height: u32,
    pub width: u32,
    pub output_folder_path: String,
    pub hlae: HlaeSettings,
}

impl Default for VideoSettings {
    fn default() -> Self {
        Self {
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
            ffmpeg_settings: FfmpegSettings::default(),
            framerate: 30,
            height: 720,
            width: 1280,
            output_folder_path: String::new(),
            hlae: HlaeSettings::default(),
        }
    }
}

/// Player profile filter settings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct PlayerProfileSettings {
    pub game_modes: Vec<String>,
    pub games: Vec<Game>,
    pub demo_sources: Vec<String>,
    pub demo_types: Vec<String>,
    pub ranking: RankingFilter,
    pub tag_ids: Vec<String>,
    pub max_rounds: Vec<u32>,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
}

/// Download settings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadSettings {
    pub folder_path: Option<String>,
    pub download_valve_demos_at_startup: bool,
    pub download_valve_demos_in_background: bool,
    pub download_faceit_demos_at_startup: bool,
    pub download_faceit_demos_in_background: bool,
    #[serde(rename = "download5EPlayDemosAtStartup")]
    pub download_5eplay_demos_at_startup: bool,
    #[serde(rename = "download5EPlayDemosInBackground")]
    pub download_5eplay_demos_in_background: bool,
    pub download_renown_demos_at_startup: bool,
    pub download_renown_demos_in_background: bool,
    pub analyze_downloaded_demos: bool,
}

impl Default for DownloadSettings {
    fn default() -> Self {
        Self {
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
        }
    }
}

/// Matches table filter settings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct MatchesSettings {
    pub game_modes: Vec<String>,
    pub demo_types: Vec<String>,
    pub demo_sources: Vec<String>,
    pub games: Vec<Game>,
    pub ranking: RankingFilter,
    pub tag_ids: Vec<String>,
    pub max_rounds: Vec<u32>,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
}

/// Players table filter settings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct PlayersSettings {
    pub bans: Vec<String>,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub tag_ids: Vec<String>,
}

/// Teams table filter settings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct TeamsSettings {
    pub start_date: Option<String>,
    pub end_date: Option<String>,
}

/// Team profile filter settings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct TeamProfileSettings {
    pub game_modes: Vec<String>,
    pub games: Vec<Game>,
    pub demo_sources: Vec<String>,
    pub demo_types: Vec<String>,
    pub tag_ids: Vec<String>,
    pub max_rounds: Vec<u32>,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
}

/// Ban statistics settings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BanSettings {
    pub ignore_ban_before_first_seen: bool,
}

impl Default for BanSettings {
    fn default() -> Self {
        Self {
            ignore_ban_before_first_seen: true,
        }
    }
}

/// 2D viewer settings.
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

impl Default for Viewer2DSettings {
    fn default() -> Self {
        Self {
            show_player_names: true,
            show_chickens: true,
            show_deaths: true,
            show_shots: true,
            show_kills_feed: true,
            is_bomb_damage_visible: true,
            bomb_damage_opacity: 0.8,
        }
    }
}

/// Root settings object mirroring upstream `csdm/node/settings/settings`.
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
    pub pinned_player_steam_id: String,
    pub steam_api_key: String,
    pub faceit_api_key: String,
    pub ui: UiSettings,
    pub analyze: AnalyzeSettings,
    pub playback: PlaybackSettings,
    pub video: VideoSettings,
    pub player_profile: PlayerProfileSettings,
    pub download: DownloadSettings,
    pub matches: MatchesSettings,
    pub players: PlayersSettings,
    pub teams: TeamsSettings,
    pub team_profile: TeamProfileSettings,
    pub ban: BanSettings,
    #[serde(rename = "viewer2D")]
    pub viewer_2d: Viewer2DSettings,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            schema_version: CURRENT_SCHEMA_VERSION,
            auto_download_updates: true,
            start_minimized_at_login: false,
            database: DatabaseSettings::default(),
            folders: Vec::new(),
            auto_extract_demos_from_archives: Vec::new(),
            demos: DemosSettings::default(),
            pinned_player_steam_id: String::new(),
            steam_api_key: String::new(),
            faceit_api_key: String::new(),
            ui: UiSettings::default(),
            analyze: AnalyzeSettings::default(),
            playback: PlaybackSettings::default(),
            video: VideoSettings::default(),
            player_profile: PlayerProfileSettings::default(),
            download: DownloadSettings::default(),
            matches: MatchesSettings::default(),
            players: PlayersSettings::default(),
            teams: TeamsSettings::default(),
            team_profile: TeamProfileSettings::default(),
            ban: BanSettings::default(),
            viewer_2d: Viewer2DSettings::default(),
        }
    }
}

/// Returns the default settings object matching upstream `defaultSettings`.
pub fn default_settings() -> Settings {
    Settings::default()
}

/// Options passed to settings updates matching upstream `UpdateSettingsOptions`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateSettingsOptions {
    pub preserve_source_array: bool,
}

/// Resets settings while preserving `database`, matching upstream reset semantics.
pub fn reset_settings_preserving_database(current: &Settings) -> Settings {
    let mut reset = Settings::default();
    reset.database = current.database.clone();
    reset
}

/// Deep-merges a JSON partial patch into `Settings`, honoring `preserve_source_array`.
pub fn apply_settings_patch(
    current: &Settings,
    patch: &serde_json::Value,
    options: UpdateSettingsOptions,
) -> Result<Settings, SettingsError> {
    let mut base = serde_json::to_value(current)
        .map_err(|e| SettingsError::Serialization(e.to_string()))?;
    deep_merge_json(&mut base, patch, options.preserve_source_array);
    serde_json::from_value(base).map_err(|e| SettingsError::Serialization(e.to_string()))
}

fn deep_merge_json(target: &mut serde_json::Value, patch: &serde_json::Value, preserve_source_array: bool) {
    match (target, patch) {
        (serde_json::Value::Object(target_map), serde_json::Value::Object(patch_map)) => {
            for (key, value) in patch_map {
                match target_map.get_mut(key) {
                    Some(existing) => deep_merge_json(existing, value, preserve_source_array),
                    None => {
                        target_map.insert(key.clone(), value.clone());
                    }
                }
            }
        }
        (serde_json::Value::Array(target_arr), serde_json::Value::Array(patch_arr)) => {
            if preserve_source_array {
                *target_arr = patch_arr.clone();
            } else {
                target_arr.extend(patch_arr.iter().cloned());
            }
        }
        (target_val, patch_val) => {
            *target_val = patch_val.clone();
        }
    }
}

/// Tag entity matching upstream `csdm/common/types/tag`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tag {
    pub id: String,
    pub name: String,
    pub color: String,
}

/// Map entity matching upstream `csdm/common/types/map`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Map {
    pub id: String,
    pub name: String,
    pub game: Game,
    pub pos_x: f64,
    pub pos_y: f64,
    pub threshold_z: f64,
    pub scale: f64,
}

/// Camera coordinates matching upstream `csdm/common/types/camera`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CameraCoordinates {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub yaw: f64,
    pub pitch: f64,
}

/// Camera entity matching upstream `csdm/common/types/camera`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Camera {
    pub id: String,
    pub name: String,
    pub game: Game,
    pub map_name: String,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub yaw: f64,
    pub pitch: f64,
    pub comment: String,
    pub color: String,
}

/// Ignored Steam account matching upstream `IgnoredSteamAccount`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IgnoredSteamAccount {
    pub steam_id: String,
    pub name: String,
    pub avatar: String,
}

/// Third-party account descriptor matching upstream `ThirdPartyAccount`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ThirdPartyAccount {
    pub id: String,
    pub nickname: String,
    pub avatar_url: String,
    pub is_current: bool,
}

/// FACEIT account descriptor matching upstream `FaceitAccount`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FaceitAccount {
    pub id: String,
    pub nickname: String,
    pub avatar_url: String,
    pub is_current: bool,
}

/// Renown account descriptor.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RenownAccount {
    pub id: String,
    pub nickname: String,
    pub avatar_url: String,
    pub is_current: bool,
}

/// 5EPlay account descriptor.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FiveEPlayAccount {
    pub id: String,
    pub domain_id: String,
    pub nickname: String,
    pub avatar_url: String,
    pub is_current: bool,
}

/// Database migration metadata displayed in About settings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Migration {
    pub version: String,
    pub date: String,
}

/// Runtime application metadata returned by `window.csdm.getAppInformation()`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInformation {
    pub app_version: String,
    pub platform: String,
    pub arch: String,
    pub os_version: String,
    pub electron_version: String,
    pub chrome_version: String,
}

/// Result of importing a CS:DM V2 backup file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportV2BackupResult {
    pub demo_found_count: usize,
    pub demo_to_import_count: usize,
    pub updated_demo_paths: Vec<String>,
}

/// Payload for optimizing the database.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OptimizeDatabasePayload {
    pub clear_positions: bool,
    pub clear_orphan_demos: bool,
    pub clear_demos: bool,
}

/// Deduplicates a slice preserving first-seen order (`uniqueArray`).
pub fn unique_vec<T: Clone + PartialEq>(items: Vec<T>) -> Vec<T> {
    let mut out = Vec::with_capacity(items.len());
    for item in items {
        if !out.contains(&item) {
            out.push(item);
        }
    }
    out
}

/// Rounds a float to `decimals` decimal places matching upstream `roundNumber`.
pub fn round_number(value: f64, decimals: u32) -> f64 {
    let factor = 10_f64.powi(decimals as i32);
    (value * factor).round() / factor
}

/// Formats a float like JS `Number.prototype.toString()` for clean coordinates.
pub fn format_js_number(value: f64) -> String {
    if value == 0.0 {
        "0".to_string()
    } else {
        format!("{value}")
    }
}

/// Validates PNG image dimensions returned by `window.csdm.getImageInformation`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImageInfo {
    pub width: u32,
    pub height: u32,
}
