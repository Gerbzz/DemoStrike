//! Shared self-contained domain types, enums, message names, route builders,
//! and UI descriptor structs for `ui::rest::part_4`.

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Errors produced by `ui::rest::part_4` state transitions and helpers.
#[derive(Debug, Clone, PartialEq, Eq, Error, Serialize, Deserialize)]
pub enum RestPart4Error {
    #[error("clearArguments not implemented")]
    ClearArgumentsNotImplemented,
    #[error("useTeamsTable must be used within a TeamsTableContext.Provider")]
    MissingTeamsTableContext,
    #[error("useArgumentsContext must be used within an ArgumentsContext.Provider")]
    MissingArgumentsContext,
    #[error("web socket client error: {0}")]
    WebSocket(String),
    #[error("comment update failed: {0}")]
    CommentUpdate(String),
    #[error("serialization error: {0}")]
    Serialization(String),
}

/// Asynchronous operation status matching `csdm/common/types/status`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    #[default]
    Idle,
    Loading,
    Success,
    Error,
}

/// PostgreSQL deployment mode matching `csdm/common/types/database-mode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DatabaseMode {
    #[default]
    Embedded,
    External,
}

/// Database connection settings mirroring `csdm/node/settings/settings#DatabaseSettings`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DatabaseSettings {
    pub mode: DatabaseMode,
    pub hostname: String,
    pub port: u16,
    pub database: String,
    pub username: String,
    pub password: String,
}

impl Default for DatabaseSettings {
    fn default() -> Self {
        Self {
            mode: DatabaseMode::Embedded,
            hostname: "127.0.0.1".to_string(),
            port: 5432,
            database: "csdm".to_string(),
            username: "postgres".to_string(),
            password: String::new(),
        }
    }
}

/// Upstream `ErrorCode` subset used by bootstrap, database, and ban listeners.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ErrorCode {
    UnknownError,
    NetworkError,
    DatabaseSchemaVersionMismatch,
    EmbeddedDatabaseBinariesNotFound,
    EmbeddedDatabaseInitializationFailed,
    EmbeddedDatabaseStartFailed,
    EmbeddedDatabaseVersionMismatch,
    SteamApiForbidden,
    SteamApiError,
    SteamApiTooManyRequests,
    Other(i32),
}

impl ErrorCode {
    pub const fn code(self) -> i32 {
        match self {
            Self::UnknownError => 1,
            Self::NetworkError => 2,
            Self::DatabaseSchemaVersionMismatch => 701,
            Self::EmbeddedDatabaseBinariesNotFound => 702,
            Self::EmbeddedDatabaseInitializationFailed => 703,
            Self::EmbeddedDatabaseStartFailed => 704,
            Self::EmbeddedDatabaseVersionMismatch => 705,
            Self::SteamApiForbidden => 1000,
            Self::SteamApiError => 1001,
            Self::SteamApiTooManyRequests => 1002,
            Self::Other(code) => code,
        }
    }

    pub const fn from_code(code: i32) -> Self {
        match code {
            1 => Self::UnknownError,
            2 => Self::NetworkError,
            701 => Self::DatabaseSchemaVersionMismatch,
            702 => Self::EmbeddedDatabaseBinariesNotFound,
            703 => Self::EmbeddedDatabaseInitializationFailed,
            704 => Self::EmbeddedDatabaseStartFailed,
            705 => Self::EmbeddedDatabaseVersionMismatch,
            1000 => Self::SteamApiForbidden,
            1001 => Self::SteamApiError,
            1002 => Self::SteamApiTooManyRequests,
            other => Self::Other(other),
        }
    }
}

/// CLI startup argument names matching `csdm/common/argument/argument-name`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ArgumentName {
    #[serde(rename = "start-path")]
    StartPath,
    #[serde(rename = "demo-path")]
    DemoPath,
    #[serde(rename = "app-opened-at-login")]
    AppOpenedAtLogin,
}

impl ArgumentName {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::StartPath => "start-path",
            Self::DemoPath => "demo-path",
            Self::AppOpenedAtLogin => "app-opened-at-login",
        }
    }
}

/// Key/value startup argument passed from the main/host process.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StartupArgument {
    pub name: ArgumentName,
    pub value: String,
}

/// Allowed startup route targets matching `csdm/common/argument/start-path`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StartPath {
    Bans,
    Demos,
    Downloads,
    Matches,
    Players,
    Search,
    Settings,
    Teams,
}

impl StartPath {
    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "bans" => Some(Self::Bans),
            "demos" => Some(Self::Demos),
            "downloads" => Some(Self::Downloads),
            "matches" => Some(Self::Matches),
            "players" => Some(Self::Players),
            "search" => Some(Self::Search),
            "settings" => Some(Self::Settings),
            "teams" => Some(Self::Teams),
            _ => None,
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Bans => "bans",
            Self::Demos => "demos",
            Self::Downloads => "downloads",
            Self::Matches => "matches",
            Self::Players => "players",
            Self::Search => "search",
            Self::Settings => "settings",
            Self::Teams => "teams",
        }
    }
}

/// Default initial page preference matching `csdm/node/settings/page`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Page {
    Download,
    Demos,
    #[default]
    Matches,
    Players,
    Teams,
}

/// Persistent table keys matching `csdm/node/settings/table/table-name`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TableName {
    #[serde(rename = "analyses")]
    Analyses,
    #[serde(rename = "demos")]
    Demos,
    #[serde(rename = "matches")]
    Matches,
    #[serde(rename = "match-scoreboard")]
    MatchScoreboard,
    #[serde(rename = "players")]
    Players,
    #[serde(rename = "teams")]
    Teams,
}

impl TableName {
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

/// Host OS platform used for documentation URLs and UI hints.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Platform {
    #[default]
    Windows,
    MacOs,
    Linux,
}

impl Platform {
    pub const fn docs_os_param(self) -> &'static str {
        match self {
            Self::Windows => "windows",
            Self::MacOs => "macos",
            Self::Linux => "linux",
        }
    }
}

/// Counter-Strike game identifier matching `csdm/common/types/counter-strike#Game`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum Game {
    #[serde(rename = "CSGO")]
    Csgo,
    #[default]
    #[serde(rename = "CS2")]
    Cs2,
    #[serde(rename = "CS2 LT")]
    Cs2Lt,
}

/// Player color numeric mapping matching `csdm/common/types/counter-strike#PlayerColor`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(i32)]
pub enum PlayerColor {
    Grey = -1,
    Yellow = 0,
    Purple = 1,
    Green = 2,
    Blue = 3,
    Orange = 4,
}

/// Team side number matching CS demo analyzer `TeamNumber`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum TeamNumber {
    Unassigned = 0,
    Spectator = 1,
    Terrorist = 2,
    CounterTerrorist = 3,
}

/// Route path constants mirroring `csdm/ui/routes-paths`.
pub mod route_path {
    pub const DEMOS: &str = "/demos";
    pub const MATCHES: &str = "/matches";
    pub const MATCH_VIDEO: &str = "video";
    pub const ANALYSES: &str = "/analyses";
    pub const PLAYERS: &str = "/players";
    pub const SEARCH: &str = "/search";
    pub const DOWNLOADS: &str = "/downloads";
    pub const DOWNLOADS_PENDING: &str = "pending";
    pub const BAN: &str = "/ban";
    pub const TEAMS: &str = "/teams";
    pub const VIDEOS: &str = "/videos";

    pub fn build_pending_download_path() -> String {
        format!("{DOWNLOADS}/{DOWNLOADS_PENDING}")
    }

    pub fn build_match_path(checksum: &str) -> String {
        format!("{MATCHES}/{checksum}")
    }

    pub fn build_match_video_path(checksum: &str) -> String {
        format!("{}/{MATCH_VIDEO}", build_match_path(checksum))
    }

    pub fn build_team_path(name: &str) -> String {
        format!("{TEAMS}/{name}")
    }
}

/// DOM element IDs mirroring `csdm/ui/shared/element-ids`.
pub mod element_ids {
    pub const ROOT_ELEMENT_ID: &str = "root";
    pub const APP_ELEMENT_ID: &str = "app";
    pub const SETTINGS_ELEMENT_ID: &str = "settings";
    pub const CAMERA_FORM_ELEMENT_ID: &str = "camera-form";
}

/// Renderer -> server message names referenced by `part_4`.
pub mod renderer_client_messages {
    pub const INITIALIZE_APPLICATION: &str = "initialize-application";
    pub const CONNECT_DATABASE: &str = "connect-database";
    pub const NAVIGATE_TO_DEMO_OR_MATCH: &str = "navigate-to-demo-or-match";
    pub const FETCH_TEAMS_TABLE: &str = "fetch-teams-table";
    pub const UPDATE_COMMENT: &str = "update-comment";
}

/// Server -> renderer push message names referenced by `part_4`.
pub mod server_push_messages {
    pub const SETTINGS_UPDATED: &str = "settings-updated";
    pub const NAVIGATE_TO_DEMO: &str = "navigate-to-demo";
    pub const NAVIGATE_TO_MATCH: &str = "navigate-to-match";
    pub const DEMOS_ADDED_TO_ANALYSES: &str = "demos-added-to-analyses";
    pub const DEMOS_REMOVED_FROM_ANALYSES: &str = "demos-removed-from-analyses";
    pub const VIDEO_ADDED_TO_QUEUE: &str = "video-added-to-queue";
    pub const VIDEOS_REMOVED_FROM_QUEUE: &str = "videos-removed-from-queue";
    pub const VIDEO_UPDATED: &str = "video-updated";
    pub const VIDEO_QUEUE_PAUSED: &str = "video-queue-paused";
    pub const VIDEO_QUEUE_RESUMED: &str = "video-queue-resumed";
    pub const ANALYSIS_UPDATED: &str = "analysis-status-changed";
    pub const MATCH_INSERTED: &str = "match-inserted";
    pub const FETCH_LAST_VALVE_MATCHES_START: &str = "fetch-last-valve-matches-start";
    pub const FETCH_LAST_VALVE_MATCHES_SUCCESS: &str = "fetch-last-valve-matches-success";
    pub const FETCH_LAST_VALVE_MATCHES_ERROR: &str = "fetch-last-valve-matches-error";
    pub const FETCH_LAST_VALVE_MATCHES_STEAM_ID_DETECTED: &str =
        "fetch-last-valve-matches-steam-id-detected";
    pub const DOWNLOADS_ADDED: &str = "downloads-added";
    pub const DOWNLOAD_DEMO_EXPIRED: &str = "download-demo-expired";
    pub const DOWNLOAD_DEMO_PROGRESS: &str = "download-demo-progress";
    pub const DOWNLOAD_DEMO_SUCCESS: &str = "download-demo-success";
    pub const DOWNLOAD_DEMO_CORRUPTED: &str = "download-demo-corrupted";
    pub const DOWNLOAD_DEMO_ERROR: &str = "download-demo-error";
    pub const DOWNLOAD_DEMO_IN_CURRENT_FOLDER_LOADED: &str =
        "download-demo-in-current-folder-loaded";
    pub const STARTING_COUNTER_STRIKE: &str = "starting-counter-strike";
    pub const COUNTER_STRIKE_ERROR: &str = "counter-strike-error";
    pub const ADD_VIDEO_SEQUENCE: &str = "add-video-sequence";
}

/// Shared server message names referenced by `part_4`.
pub mod shared_server_messages {
    pub const NEW_BANNED_ACCOUNTS_ERROR: &str = "new-banned-accounts-error";
}

/// Toast notification severity matching `csdm/ui/components/toasts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ToastType {
    #[default]
    Info,
    Success,
    Warning,
    Error,
}

/// Serializable toast descriptor emitted by listeners and hooks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToastDescriptor {
    pub id: String,
    pub content: String,
    pub toast_type: ToastType,
}

/// Serializable UI component descriptor for view-tree parity checks and rendering layers.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ComponentDescriptor {
    pub name: String,
    pub class_name: Option<String>,
    pub element_id: Option<String>,
    pub props: serde_json::Value,
    pub children: Vec<ComponentDescriptor>,
}

impl ComponentDescriptor {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            class_name: None,
            element_id: None,
            props: serde_json::Value::Object(serde_json::Map::new()),
            children: Vec::new(),
        }
    }

    pub fn with_class(mut self, class_name: impl Into<String>) -> Self {
        self.class_name = Some(class_name.into());
        self
    }

    pub fn with_id(mut self, element_id: impl Into<String>) -> Self {
        self.element_id = Some(element_id.into());
        self
    }

    pub fn with_props(mut self, props: serde_json::Value) -> Self {
        self.props = props;
        self
    }

    pub fn with_children(mut self, children: Vec<ComponentDescriptor>) -> Self {
        self.children = children;
        self
    }
}

/// UI settings subset used by bootstrap and locale redirection.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UiSettings {
    pub locale: String,
    pub initial_page: Page,
}

impl Default for UiSettings {
    fn default() -> Self {
        Self {
            locale: "en".to_string(),
            initial_page: Page::Matches,
        }
    }
}

/// Video settings subset consumed by `use-register-game-video-sequence-listener`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoSettings {
    pub show_x_ray: bool,
    pub show_assists: bool,
    pub show_only_death_notices: bool,
    pub death_notices_duration: f64,
    pub player_voices_enabled: bool,
    pub record_audio: bool,
}

impl Default for VideoSettings {
    fn default() -> Self {
        Self {
            show_x_ray: true,
            show_assists: false,
            show_only_death_notices: true,
            death_notices_duration: 5.0,
            player_voices_enabled: true,
            record_audio: true,
        }
    }
}

/// Teams page period filter settings matching `defaultSettings.teams` / `players`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamsSettings {
    pub start_date: Option<String>,
    pub end_date: Option<String>,
}

/// Application settings snapshot pushed over WebSocket and loaded at startup.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub database: DatabaseSettings,
    pub ui: UiSettings,
    pub video: VideoSettings,
    pub teams: TeamsSettings,
}

/// Mirrors `csdm/common/math/round-number#roundNumber`.
pub fn round_number(number: f64, places: Option<u32>) -> f64 {
    if number.is_nan() {
        return 0.0;
    }

    match places {
        None | Some(0) => number.round(),
        Some(p) => {
            let precision = 10_f64.powi(p as i32);
            ((number + f64::EPSILON) * precision).round() / precision
        }
    }
}

/// Resolves locale translation folder name (fallback `"en"` for empty/invalid values).
pub fn get_locale_folder_name(locale: &str) -> String {
    let trimmed = locale.trim();
    if trimmed.is_empty() {
        "en".to_string()
    } else {
        trimmed.to_lowercase()
    }
}
