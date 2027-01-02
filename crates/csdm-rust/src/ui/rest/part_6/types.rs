//! Shared pure-Rust domain types, enums, error types, IPC contracts, and lightweight
//! upstream helpers required by `ui_rest_part_6` (`ui/hooks`, `ui/left-bar`, `ui/shared`).
//!
//! All imports are `super::`-relative or from `std`, `serde`, `serde_json`, `thiserror`,
//! and `chrono` so this shard remains 100% self-contained.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use thiserror::Error;

/// Errors returned by pure-Rust hook, navigation, rendering, and shared helpers in `part_6`.
#[derive(Debug, Error, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Part6Error {
    #[error("WebSocket client not initialized")]
    WebSocketClientNotInitialized,

    #[error("Chart instance is null")]
    ChartInstanceNull,

    #[error("Unknown match result: {0}")]
    UnknownMatchResult(String),

    #[error("Unknown game: {0}")]
    UnknownGame(String),

    #[error("Unknown team number: {0}")]
    UnknownTeamNumber(i32),

    #[error("Invalid hex color: {0}")]
    InvalidHexColor(String),

    #[error("Invalid image dimensions: {width}x{height}")]
    InvalidImageDimensions { width: u32, height: u32 },

    #[error("Invalid date string: {0}")]
    InvalidDate(String),

    #[error("Invalid date format pattern: {0}")]
    InvalidDateFormat(String),

    #[error("Navigation is currently blocked")]
    NavigationBlocked,

    #[error("IPC error: {0}")]
    IpcError(String),

    #[error("Image load error: {0}")]
    ImageLoadError(String),
}

/// Counter-Strike game edition matching `@akiver/cs-demo-analyzer` `Game`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Game {
    #[serde(rename = "CSGO")]
    Csgo,
    #[serde(rename = "CS2")]
    Cs2,
    #[serde(rename = "CS2 LT")]
    Cs2Lt,
}

impl Game {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Csgo => "CSGO",
            Self::Cs2 => "CS2",
            Self::Cs2Lt => "CS2 LT",
        }
    }
}

/// Counter-Strike demo source matching `@akiver/cs-demo-analyzer` `DemoSource`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DemoSource {
    Cevo,
    Challengermode,
    Ebot,
    Esea,
    Esl,
    Esplay,
    Esportal,
    Esportligaen,
    FaceIt,
    Fastcup,
    #[serde(rename = "5eplay")]
    FiveEPlay,
    Gamersclub,
    MatchZy,
    PerfectWorld,
    Popflash,
    Pracc,
    Renown,
    Unknown,
    Valve,
    Xplay,
}

/// Counter-Strike demo recording type matching `@akiver/cs-demo-analyzer` `DemoType`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DemoType {
    #[serde(rename = "POV")]
    Pov,
    #[serde(rename = "GOTV")]
    Gotv,
}

/// Team side number matching `@akiver/cs-demo-analyzer` `TeamNumber`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum TeamNumber {
    Unassigned = 0,
    Spectator = 1,
    T = 2,
    Ct = 3,
}

impl TeamNumber {
    pub const fn as_u8(self) -> u8 {
        self as u8
    }
}

/// Game mode matching `@akiver/cs-demo-analyzer` `GameMode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GameMode {
    #[serde(rename = "casual")]
    Casual,
    #[serde(rename = "premier")]
    Premier,
    #[serde(rename = "competitive")]
    Competitive,
    #[serde(rename = "scrimcomp2v2")]
    Scrimmage2V2,
    #[serde(rename = "scrimcomp5v5")]
    Scrimmage5V5,
    #[serde(rename = "deathmatch")]
    Deathmatch,
    #[serde(rename = "gungameprogressive")]
    GunGameProgressive,
    #[serde(rename = "gungametrbomb")]
    GunGameBomb,
    #[serde(rename = "custom")]
    Custom,
    #[serde(rename = "cooperative")]
    CoOperative,
    #[serde(rename = "coopmission")]
    CoOperativeMission,
    #[serde(rename = "skirmish")]
    Skirmish,
    #[serde(rename = "survival")]
    Survival,
}

/// Competitive rank matching `@akiver/cs-demo-analyzer` `CompetitiveRank`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum CompetitiveRank {
    Unknown = 0,
    SilverI = 1,
    SilverII = 2,
    SilverIII = 3,
    SilverIV = 4,
    SilverElite = 5,
    SilverEliteMaster = 6,
    GoldNovaI = 7,
    GoldNovaII = 8,
    GoldNovaIII = 9,
    GoldNovaMaster = 10,
    MasterGuardianI = 11,
    MasterGuardianII = 12,
    MasterGuardianElite = 13,
    DistinguishedMasterGuardian = 14,
    LegendaryEagle = 15,
    LegendaryEagleMaster = 16,
    SupremeMasterFirstClass = 17,
    GlobalElite = 18,
}

impl CompetitiveRank {
    pub const fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Unknown),
            1 => Some(Self::SilverI),
            2 => Some(Self::SilverII),
            3 => Some(Self::SilverIII),
            4 => Some(Self::SilverIV),
            5 => Some(Self::SilverElite),
            6 => Some(Self::SilverEliteMaster),
            7 => Some(Self::GoldNovaI),
            8 => Some(Self::GoldNovaII),
            9 => Some(Self::GoldNovaIII),
            10 => Some(Self::GoldNovaMaster),
            11 => Some(Self::MasterGuardianI),
            12 => Some(Self::MasterGuardianII),
            13 => Some(Self::MasterGuardianElite),
            14 => Some(Self::DistinguishedMasterGuardian),
            15 => Some(Self::LegendaryEagle),
            16 => Some(Self::LegendaryEagleMaster),
            17 => Some(Self::SupremeMasterFirstClass),
            18 => Some(Self::GlobalElite),
            _ => None,
        }
    }
}

/// Steam economy ban status matching `csdm/node/steam-web-api/steam-constants.ts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EconomyBan {
    None,
    Probation,
    Banned,
}

/// Analysis status matching `csdm/common/types/analysis-status.ts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AnalysisStatus {
    #[serde(rename = "pending")]
    Pending,
    #[serde(rename = "analyzing")]
    Analyzing,
    #[serde(rename = "analyze-error")]
    AnalyzeError,
    #[serde(rename = "analyze-success")]
    AnalyzeSuccess,
    #[serde(rename = "inserting-match")]
    Inserting,
    #[serde(rename = "insert-error")]
    InsertError,
    #[serde(rename = "insert-success")]
    InsertSuccess,
}

/// Preserves upstream `ui/analyses/analysis-status.ts::isAnalysisDoneStatus` verbatim.
///
/// NOTE: Upstream named this helper backwards — it returns `true` while an analysis has
/// NOT reached a terminal status (`AnalyzeError`, `InsertSuccess`, or `InsertError`).
pub const fn is_analysis_done_status(status: AnalysisStatus) -> bool {
    !matches!(
        status,
        AnalysisStatus::AnalyzeError | AnalysisStatus::InsertSuccess | AnalysisStatus::InsertError
    )
}

/// Video status matching `csdm/common/types/video-status.ts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum VideoStatus {
    #[serde(rename = "pending")]
    Pending,
    #[serde(rename = "recording")]
    Recording,
    #[serde(rename = "moving-files")]
    MovingFiles,
    #[serde(rename = "converting")]
    Converting,
    #[serde(rename = "concatenating")]
    Concatenating,
    #[serde(rename = "success")]
    Success,
    #[serde(rename = "error")]
    Error,
}

/// Radar level matching `csdm/ui/maps/radar-level.ts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RadarLevel {
    Upper,
    Lower,
}

/// Error codes used by playback error mapping, matching `csdm/common/error-code.ts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u16)]
pub enum ErrorCode {
    UnknownError = 1,
    NetworkError = 2,
    DemoNotFound = 404,
    MatchNotFound = 405,
    CounterStrikeExecutableNotFound = 407,
    NoKillsFound = 408,
    NoDeathsFound = 409,
    StartCounterStrikeError = 419,
    UnsupportedGame = 420,
    GameError = 421,
    NoRoundsFound = 422,
    AccessDenied = 423,
    MissingPlayerSlot = 427,
    CustomCounterStrikeExecutableNotFound = 428,
    CounterStrikeAlreadyRunning = 429,
    CounterStrikeNotRunning = 430,
    CounterStrikeNotConnected = 431,
    CounterStrikeNoResponse = 432,
    CounterStrikeVideoConfigNotFound = 433,
    InvalidDemoPath = 505,
    HlaeNotInstalled = 900,
    NoSequencesFound = 901,
    FfmpegNotInstalled = 902,
    FfmpegError = 903,
    VirtualDubNotInstalled = 904,
    VirtualDubError = 905,
    WavFileNotFound = 906,
    RawFilesNotFound = 907,
    HlaeError = 908,
    SteamNotRunning = 4000,
}

/// Supported demo sources per game matching `csdm/common/counter-strike/supported-demo-sources.ts`.
pub fn supported_demo_sources_for_game(game: Game) -> &'static [DemoSource] {
    match game {
        Game::Csgo => &[
            DemoSource::Challengermode,
            DemoSource::Ebot,
            DemoSource::Esea,
            DemoSource::Esl,
            DemoSource::Esportal,
            DemoSource::FaceIt,
            DemoSource::Fastcup,
            DemoSource::FiveEPlay,
            DemoSource::PerfectWorld,
            DemoSource::Popflash,
            DemoSource::Valve,
        ],
        Game::Cs2 => &[
            DemoSource::Challengermode,
            DemoSource::Ebot,
            DemoSource::Esl,
            DemoSource::Esplay,
            DemoSource::Esportal,
            DemoSource::Esportligaen,
            DemoSource::FaceIt,
            DemoSource::Fastcup,
            DemoSource::FiveEPlay,
            DemoSource::MatchZy,
            DemoSource::PerfectWorld,
            DemoSource::Pracc,
            DemoSource::Renown,
            DemoSource::Valve,
            DemoSource::Xplay,
        ],
        Game::Cs2Lt => &[
            DemoSource::Challengermode,
            DemoSource::FaceIt,
            DemoSource::Valve,
        ],
    }
}

/// Returns the hex color for a team side matching `csdm/ui/styles/get-team-color.ts`.
pub const fn get_team_color(team_number: TeamNumber) -> &'static str {
    match team_number {
        TeamNumber::Ct => "#378ef0",
        _ => "#f29423",
    }
}

/// Returns `true` if `value` contains no non-whitespace characters (`csdm/common/string/is-empty-string.ts`).
pub fn is_blank_string(value: &str) -> bool {
    !value.chars().any(|ch| !ch.is_whitespace())
}

/// Converts a Unix timestamp in seconds to a UTC `DateTime` (`csdm/common/date/unix-timestamp-to-date.ts`).
pub fn unix_timestamp_to_date(timestamp_secs: i64) -> Option<DateTime<Utc>> {
    DateTime::from_timestamp(timestamp_secs, 0)
}

/// Route paths matching `csdm/ui/routes-paths.ts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RoutePath {
    Demos,
    Matches,
    Analyses,
    Players,
    PinnedPlayer,
    Search,
    Downloads,
    Ban,
    Teams,
    Videos,
}

impl RoutePath {
    /// Upstream route URL string (note upstream key typo `PinnerPlayer` maps to `/pinned-player`).
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Demos => "/demos",
            Self::Matches => "/matches",
            Self::Analyses => "/analyses",
            Self::Players => "/players",
            Self::PinnedPlayer => "/pinned-player",
            Self::Search => "/search",
            Self::Downloads => "/downloads",
            Self::Ban => "/ban",
            Self::Teams => "/teams",
            Self::Videos => "/videos",
        }
    }
}

/// Minimal percent-encoder matching JavaScript's `encodeURIComponent` unreserved set.
pub fn encode_uri_component(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for byte in input.bytes() {
        let is_unreserved = byte.is_ascii_alphanumeric()
            || matches!(
                byte,
                b'-' | b'_' | b'.' | b'!' | b'~' | b'*' | b'\'' | b'(' | b')'
            );
        if is_unreserved {
            out.push(byte as char);
        } else {
            out.push('%');
            let hex = b"0123456789ABCDEF";
            out.push(hex[(byte >> 4) as usize] as char);
            out.push(hex[(byte & 0x0F) as usize] as char);
        }
    }
    out
}

pub fn build_demo_path(demo_path: &str) -> String {
    format!("{}/{}", RoutePath::Demos.as_str(), encode_uri_component(demo_path))
}

pub fn build_match_path(checksum: &str) -> String {
    format!("{}/{}", RoutePath::Matches.as_str(), checksum)
}

pub fn build_match_player_path(checksum: &str, steam_id: &str) -> String {
    format!("{}/{}/players/{}", RoutePath::Matches.as_str(), checksum, steam_id)
}

pub fn build_player_path(steam_id: &str) -> String {
    format!("{}/{}", RoutePath::Players.as_str(), steam_id)
}

pub fn build_team_path(name: &str) -> String {
    format!("{}/{}", RoutePath::Teams.as_str(), name)
}

/// Map radar metadata matching `csdm/common/types/map.ts`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MapInfo {
    pub id: String,
    pub name: String,
    pub game: Game,
    pub pos_x: f64,
    pub pos_y: f64,
    pub threshold_z: f64,
    pub scale: f64,
    /// May be 2048px instead of 1024px since the May 9, 2025 CS2 update.
    pub radar_size: f64,
    pub radar_file_path: Option<String>,
    pub lower_radar_file_path: Option<String>,
    pub thumbnail_file_path: Option<String>,
}

/// Scales a demo world X coordinate into radar image pixels (`csdm/ui/maps/get-scaled-coordinate-x.ts`).
pub fn get_scaled_coordinate_x(map: &MapInfo, image_size: f64, x_from_demo: f64) -> f64 {
    let x_for_default = (x_from_demo - map.pos_x) / map.scale;
    (x_for_default * image_size) / map.radar_size
}

/// Scales a demo world Y coordinate into radar image pixels (`csdm/ui/maps/get-scaled-coordinate-y.ts`).
pub fn get_scaled_coordinate_y(map: &MapInfo, image_size: f64, y_from_demo: f64) -> f64 {
    let y_for_default = (map.pos_y - y_from_demo) / map.scale;
    (y_for_default * image_size) / map.radar_size
}

/// Host OS flags matching `window.csdm.isMac` / `isWindows` / `isLinux`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct PlatformInfo {
    pub is_mac: bool,
    pub is_windows: bool,
    pub is_linux: bool,
}

impl PlatformInfo {
    pub const fn macos() -> Self {
        Self {
            is_mac: true,
            is_windows: false,
            is_linux: false,
        }
    }

    pub const fn windows() -> Self {
        Self {
            is_mac: false,
            is_windows: true,
            is_linux: false,
        }
    }

    pub const fn linux() -> Self {
        Self {
            is_mac: false,
            is_windows: false,
            is_linux: true,
        }
    }

    /// Keyboard modifier glyph matching `csdm/ui/keyboard/keyboard-shortcut.ts`.
    pub const fn modifier_key(self) -> &'static str {
        if self.is_mac { "⌘" } else { "CTRL" }
    }
}

/// Select option model matching `csdm/ui/components/inputs/select`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelectOption<T> {
    pub value: T,
    pub label: String,
}

/// Minimal demo model for analysis classification hooks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DemoSummary {
    pub checksum: String,
    pub file_path: String,
    pub game: Game,
    pub source: DemoSource,
    pub demo_type: DemoType,
}

/// Chat message record for export hooks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatMessage {
    pub sender_steam_id: String,
    pub sender_name: String,
    pub message: String,
    pub tick: i64,
}

/// Analysis list entry used by `PendingAnalysesBadge`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnalysisEntry {
    pub checksum: String,
    pub status: AnalysisStatus,
}

/// Video queue entry used by `PendingVideosBadge`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VideoEntry {
    pub id: String,
    pub status: VideoStatus,
}

/// Toast notification severity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ToastKind {
    Success,
    Warning,
    Error,
    Info,
}

/// Toast notification model emitted by clipboard/export hooks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToastMessage {
    pub id: Option<String>,
    pub content: String,
    pub kind: ToastKind,
    pub reveal_file_path: Option<String>,
}

/// File dialog filter entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DialogFilter {
    pub name: String,
    pub extensions: Vec<String>,
}

/// Save dialog options matching Electron `SaveDialogOptions`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SaveDialogOptions {
    pub default_path: String,
    pub title: String,
    pub filters: Vec<DialogFilter>,
}

/// Save dialog result matching Electron `SaveDialogReturnValue`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SaveDialogReturnValue {
    pub canceled: bool,
    pub file_path: Option<String>,
}

/// Open dialog options matching Electron `OpenDialogOptions`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpenDialogOptions {
    pub title: String,
    pub filters: Vec<DialogFilter>,
    pub properties: Vec<String>,
}

/// Open dialog result matching Electron `OpenDialogReturnValue`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpenDialogReturnValue {
    pub canceled: bool,
    pub file_paths: Vec<String>,
}

/// Renderer-to-server WebSocket message names used by `part_6` hooks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RendererClientMessageName {
    AddDemosToAnalyses,
    IsCsRunning,
    IsCs2ConnectedToServer,
    StartCounterStrike,
    WatchDemo,
    WatchPlayerLowlights,
    WatchPlayerHighlights,
    WatchPlayerAsSuspect,
    WatchPlayerRounds,
    ExportMatchChatMessages,
    UpdateMatchDemoLocation,
}

/// Server-to-renderer WebSocket event names used by `part_6` left-bar items.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SharedServerMessageName {
    NewBannedAccounts,
}

/// Outbound WebSocket request envelope captured by `WebSocketClient`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WebSocketMessage {
    pub name: RendererClientMessageName,
    pub payload: serde_json::Value,
}

/// Pure-Rust stand-in for Electron's `WebSocketClient`, suitable for runtime and unit tests.
pub trait WebSocketClient {
    fn send(&mut self, message: WebSocketMessage) -> Result<serde_json::Value, Part6Error>;
}

/// Navigation options matching `react-router` `NavigateOptions`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct NavigateOptions {
    pub replace: bool,
    pub state: Option<serde_json::Value>,
}

/// Recorded navigation event emitted by navigation hooks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NavigationEvent {
    pub path: String,
    pub options: NavigateOptions,
}

/// CSS variable store used by `get_css_variable_value` and `use_css_variable_value`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CssVariableStore {
    pub theme_class: String,
    pub values: HashMap<String, String>,
    pub revision: u64,
}

impl CssVariableStore {
    pub fn new(theme_class: impl Into<String>) -> Self {
        Self {
            theme_class: theme_class.into(),
            values: HashMap::new(),
            revision: 0,
        }
    }

    pub fn set_variable(&mut self, name: impl Into<String>, value: impl Into<String>) {
        self.values.insert(name.into(), value.into());
    }

    /// Updates the root `class` attribute and bumps the revision (mirroring `MutationObserver`).
    pub fn set_theme_class(&mut self, theme_class: impl Into<String>) -> bool {
        let next = theme_class.into();
        if self.theme_class == next {
            return false;
        }
        self.theme_class = next;
        self.revision += 1;
        true
    }
}

/// 2D point.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Point2D {
    pub x: f64,
    pub y: f64,
}

/// 2D integer/float size.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct CanvasSize {
    pub width: f64,
    pub height: f64,
}

/// Minimal UI locale & date formatting preferences matching `useUiSettings`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UiDateSettings {
    pub locale: String,
    pub date_format: Option<String>,
    pub date_timezone: Option<String>,
}

impl Default for UiDateSettings {
    fn default() -> Self {
        Self {
            locale: "en-US".to_string(),
            date_format: None,
            date_timezone: None,
        }
    }
}

/// Counter-Strike launch/watch payloads referenced by `useCounterStrike`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StartCounterStrikePayload {
    pub game: Game,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WatchDemoPayload {
    pub demo_path: String,
    pub start_tick: Option<i64>,
    pub focus_steam_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WatchPlayerHighlightsPayload {
    pub demo_path: String,
    pub steam_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WatchPlayerLowlightsPayload {
    pub demo_path: String,
    pub steam_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WatchPlayerAsSuspectPayload {
    pub demo_path: String,
    pub steam_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WatchPlayerRoundsPayload {
    pub demo_path: String,
    pub steam_id: String,
    pub round_numbers: Vec<i32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExportChatMessagesPayload {
    pub checksum: String,
    pub file_path: String,
    pub messages: Option<Vec<ChatMessage>>,
    pub steam_ids: Option<Vec<String>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateMatchDemoLocationPayload {
    pub checksum: String,
    pub demo_file_path: String,
}

/// Store action emitted after updating a match's demo location.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateMatchDemoLocationSuccessAction {
    pub checksum: String,
    pub demo_file_path: String,
}

/// Result of `useProcessDemosToAnalyze`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum AnalyzeSelectionOutcome {
    Submitted {
        analyzable_demos: Vec<DemoSummary>,
    },
    ConfirmationRequired(AnalyzeConfirmationDialogProps),
}

/// Props passed to `AnalyzeConfirmationDialog`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnalyzeConfirmationDialogProps {
    pub analyzable_demos: Vec<DemoSummary>,
    pub demos_already_in_database: Vec<DemoSummary>,
    pub demos_analyses_in_progress_count: usize,
    pub demos_source_not_supported_count: usize,
}

/// Simple translation lookup key for pure-Rust localization.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LocaleKind {
    English,
    French,
}

impl LocaleKind {
    pub fn from_locale_tag(tag: &str) -> Self {
        let lower = tag.to_ascii_lowercase();
        if lower.starts_with("fr") {
            Self::French
        } else {
            Self::English
        }
    }
}
