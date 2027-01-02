// Self-contained domain types and constants for the `node::cs_demo` pure-Rust port.
// Supports all 8 manifest buckets: node/counter-strike, node/demo, node/demo-analyzer,
// node/boiler, node/valve-match, node/map-geometry, node/chat-messages, node.

use serde::{Deserialize, Serialize};
use std::path::Path;

/// Operating system platform selector (enables deterministic cross-platform path/command generation & tests).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Platform {
    Windows,
    MacOs,
    Linux,
}

impl Platform {
    pub const fn current() -> Self {
        #[cfg(target_os = "windows")]
        {
            Self::Windows
        }
        #[cfg(target_os = "macos")]
        {
            Self::MacOs
        }
        #[cfg(not(any(target_os = "windows", target_os = "macos")))]
        {
            Self::Linux
        }
    }

    pub const fn node_platform_str(self) -> &'static str {
        match self {
            Self::Windows => "win32",
            Self::MacOs => "darwin",
            Self::Linux => "linux",
        }
    }

    pub const fn is_windows(self) -> bool {
        matches!(self, Self::Windows)
    }

    pub const fn is_mac(self) -> bool {
        matches!(self, Self::MacOs)
    }

    pub const fn is_linux(self) -> bool {
        matches!(self, Self::Linux)
    }
}

/// Numeric error codes mirroring `src/common/error-code.ts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u16)]
pub enum ErrorCode {
    UnknownError = 1,
    NetworkError = 2,
    DemoNotFound = 404,
    CounterStrikeExecutableNotFound = 407,
    NoKillsFound = 408,
    NoDeathsFound = 409,
    FileNotFound = 410,
    InvalidDemoHeader = 418,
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
    BoilerInvalidArgs = 800,
    BoilerCommunicationFailure = 801,
    BoilerAlreadyConnected = 802,
    BoilerSteamRestartRequired = 803,
    BoilerSteamNotRunningOrLoggedIn = 804,
    BoilerUserNotConnected = 805,
    BoilerNoMatchesFound = 806,
    BoilerWriteFileFailure = 807,
    BoilerMatchesFileNotFound = 808,
    BoilerUnknownError = 809,
    InvalidShareCode = 850,
    HlaeNotInstalled = 900,
    FfmpegNotInstalled = 902,
    RawFilesNotFound = 907,
    HlaeError = 908,
    SteamApiError = 1001,
    AnalyzeCorruptedDemo = 3200,
    SteamNotRunning = 4000,
}

impl ErrorCode {
    pub const fn as_u16(self) -> u16 {
        self as u16
    }
}

/// Counter-Strike game variant (`@akiver/cs-demo-analyzer` `Game`).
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

    pub const fn is_csgo(self) -> bool {
        matches!(self, Self::Csgo)
    }

    pub const fn is_cs2_family(self) -> bool {
        matches!(self, Self::Cs2 | Self::Cs2Lt)
    }
}

impl std::fmt::Display for Game {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Demo recording source platform (`@akiver/cs-demo-analyzer` `DemoSource`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DemoSource {
    #[serde(rename = "cevo")]
    Cevo,
    #[serde(rename = "challengermode")]
    Challengermode,
    #[serde(rename = "ebot")]
    Ebot,
    #[serde(rename = "esea")]
    Esea,
    #[serde(rename = "esl")]
    Esl,
    #[serde(rename = "esplay")]
    Esplay,
    #[serde(rename = "esportal")]
    Esportal,
    #[serde(rename = "esportligaen")]
    Esportligaen,
    #[serde(rename = "faceit")]
    FaceIt,
    #[serde(rename = "fastcup")]
    Fastcup,
    #[serde(rename = "5eplay")]
    FiveEPlay,
    #[serde(rename = "gamersclub")]
    Gamersclub,
    #[serde(rename = "matchzy")]
    MatchZy,
    #[serde(rename = "perfectworld")]
    PerfectWorld,
    #[serde(rename = "popflash")]
    Popflash,
    #[serde(rename = "pracc")]
    Pracc,
    #[serde(rename = "renown")]
    Renown,
    #[serde(rename = "unknown")]
    Unknown,
    #[serde(rename = "valve")]
    Valve,
    #[serde(rename = "xplay")]
    Xplay,
}

impl DemoSource {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Cevo => "cevo",
            Self::Challengermode => "challengermode",
            Self::Ebot => "ebot",
            Self::Esea => "esea",
            Self::Esl => "esl",
            Self::Esplay => "esplay",
            Self::Esportal => "esportal",
            Self::Esportligaen => "esportligaen",
            Self::FaceIt => "faceit",
            Self::Fastcup => "fastcup",
            Self::FiveEPlay => "5eplay",
            Self::Gamersclub => "gamersclub",
            Self::MatchZy => "matchzy",
            Self::PerfectWorld => "perfectworld",
            Self::Popflash => "popflash",
            Self::Pracc => "pracc",
            Self::Renown => "renown",
            Self::Unknown => "unknown",
            Self::Valve => "valve",
            Self::Xplay => "xplay",
        }
    }
}

impl std::fmt::Display for DemoSource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Demo recording perspective type (`POV` or `GOTV`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DemoType {
    #[serde(rename = "POV")]
    Pov,
    #[serde(rename = "GOTV")]
    Gotv,
}

impl DemoType {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pov => "POV",
            Self::Gotv => "GOTV",
        }
    }
}

/// CS team number (`@akiver/cs-demo-analyzer` `TeamNumber`).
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

    pub const fn from_u8(value: u8) -> Self {
        match value {
            1 => Self::Spectator,
            2 => Self::T,
            3 => Self::Ct,
            _ => Self::Unassigned,
        }
    }
}

/// CS competitive player color index (`@akiver/cs-demo-analyzer` `PlayerColor`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(i8)]
pub enum PlayerColor {
    Grey = -1,
    Yellow = 0,
    Purple = 1,
    Green = 2,
    Blue = 3,
    Orange = 4,
}

impl PlayerColor {
    pub const fn from_i32(value: i32) -> Self {
        match value {
            0 => Self::Yellow,
            1 => Self::Purple,
            2 => Self::Green,
            3 => Self::Blue,
            4 => Self::Orange,
            _ => Self::Grey,
        }
    }
}

/// Display mode for launching CS:GO / CS2.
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

/// Playback perspective (`player` vs `enemy`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Perspective {
    #[serde(rename = "player")]
    Player,
    #[serde(rename = "enemy")]
    Enemy,
}

/// Watch type for highlights/lowlights.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum WatchType {
    #[serde(rename = "highlights")]
    Highlights,
    #[serde(rename = "lowlights")]
    Lowlights,
}

/// Download status for Valve matchmaking demos.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum DownloadStatus {
    #[default]
    #[serde(rename = "not-downloaded")]
    NotDownloaded,
    #[serde(rename = "downloaded")]
    Downloaded,
    #[serde(rename = "downloading")]
    Downloading,
    #[serde(rename = "error")]
    Error,
    #[serde(rename = "expired")]
    Expired,
    #[serde(rename = "corrupted")]
    Corrupted,
}

/// Supported archive formats for demo extraction (`zip`, `gz`, `bz2`, `zst`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ArchiveFormat {
    #[serde(rename = "zip")]
    Zip,
    #[serde(rename = "gz")]
    Gz,
    #[serde(rename = "bz2")]
    Bz2,
    #[serde(rename = "zst")]
    Zst,
}

impl ArchiveFormat {
    pub const ALL: &'static [ArchiveFormat] = &[
        ArchiveFormat::Zip,
        ArchiveFormat::Gz,
        ArchiveFormat::Bz2,
        ArchiveFormat::Zst,
    ];

    pub const fn extension(self) -> &'static str {
        match self {
            Self::Zip => "zip",
            Self::Gz => "gz",
            Self::Bz2 => "bz2",
            Self::Zst => "zst",
        }
    }

    pub fn from_extension(ext: &str) -> Option<Self> {
        match ext.trim_start_matches('.').to_ascii_lowercase().as_str() {
            "zip" => Some(Self::Zip),
            "gz" => Some(Self::Gz),
            "bz2" => Some(Self::Bz2),
            "zst" => Some(Self::Zst),
            _ => None,
        }
    }

    pub const fn as_single_stream(self) -> Option<SingleStreamArchiveFormat> {
        match self {
            Self::Zip => None,
            Self::Gz => Some(SingleStreamArchiveFormat::Gz),
            Self::Bz2 => Some(SingleStreamArchiveFormat::Bz2),
            Self::Zst => Some(SingleStreamArchiveFormat::Zst),
        }
    }
}

/// Single-stream compressed archive format (excludes `.zip`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SingleStreamArchiveFormat {
    #[serde(rename = "gz")]
    Gz,
    #[serde(rename = "bz2")]
    Bz2,
    #[serde(rename = "zst")]
    Zst,
}

impl SingleStreamArchiveFormat {
    pub fn from_extension(ext: &str) -> Option<Self> {
        match ext.trim_start_matches('.').to_ascii_lowercase().as_str() {
            "gz" => Some(Self::Gz),
            "bz2" => Some(Self::Bz2),
            "zst" => Some(Self::Zst),
            _ => None,
        }
    }

    pub const fn extension(self) -> &'static str {
        match self {
            Self::Gz => "gz",
            Self::Bz2 => "bz2",
            Self::Zst => "zst",
        }
    }
}

/// Supported audio file extensions alongside demos (`common/types/audio-extensions.ts`).
pub const SUPPORTED_AUDIO_EXTENSIONS: &[&str] = &["mp3", "wav", "flac", "aac", "m4a", "ogg"];

/// CS2 server plugin snapshot versions (`common/types/cs2-plugin-version.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum Cs2PluginVersion {
    V14030,
    V14088,
    V14094,
    V14103,
    V14112,
    V14152,
    V14168,
    V14196,
    #[default]
    Latest,
    Custom(String),
}

impl Cs2PluginVersion {
    pub fn as_str(&self) -> &str {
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
            Self::Custom(s) => s.as_str(),
        }
    }

    pub fn is_latest(&self) -> bool {
        self.as_str() == "latest"
    }
}

/// In-game camera coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CameraCoordinates {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub yaw: f64,
    pub pitch: f64,
}

/// Stored map camera preset (`common/types/camera.ts`).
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
    pub image_path: Option<String>,
}

/// Match chat message (`common/types/chat-message.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatMessage {
    pub id: String,
    pub match_checksum: String,
    pub tick: i64,
    pub round_number: u32,
    pub message: String,
    pub sender_is_alive: bool,
    pub sender_side: TeamNumber,
    pub sender_steam_id: String,
    pub sender_name: String,
}

/// Valve matchmaking match result (`common/types/valve-match.ts`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum ValveMatchResult {
    Tied = 0,
    TWon = 1,
    CtWon = 2,
}

/// Per-round player stats inside a Valve match `.info` record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ValvePlayerRound {
    pub number: u32,
    pub kill_count: i32,
    pub death_count: i32,
    pub assist_count: i32,
    pub headshot_count: i32,
    pub mvp_count: i32,
    pub has_won: bool,
    pub team_number: TeamNumber,
}

/// Player summary inside a Valve match `.info` record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ValvePlayer {
    pub start_match_team_number: TeamNumber,
    pub steam_id: String,
    pub name: String,
    pub avatar: String,
    pub kill_count: i32,
    pub death_count: i32,
    pub assist_count: i32,
    pub score: i32,
    pub mvp: i32,
    pub headshot_count: i32,
    pub rounds: Vec<ValvePlayerRound>,
}

/// Decoded Valve matchmaking record (`common/types/valve-match.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ValveMatch {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub demo_checksum: Option<String>,
    pub name: String,
    pub game: Game,
    pub map_name: String,
    pub date: String,
    pub duration_in_seconds: i32,
    pub score_team_started_ct: i32,
    pub score_team_started_t: i32,
    pub result: ValveMatchResult,
    #[serde(rename = "teamNameStartedCT")]
    pub team_name_started_ct: String,
    pub team_name_started_t: String,
    pub kill_count: i32,
    pub assist_count: i32,
    pub death_count: i32,
    pub players: Vec<ValvePlayer>,
    pub demo_url: String,
    pub sharecode: String,
    pub download_status: DownloadStatus,
    pub protobuf_bytes: Vec<u8>,
}

/// Demo metadata record (`common/types/demo.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Demo {
    pub checksum: String,
    pub game: Game,
    pub file_path: String,
    pub name: String,
    pub source: DemoSource,
    #[serde(rename = "type")]
    pub demo_type: DemoType,
    pub date: String,
    pub network_protocol: u32,
    pub build_number: u32,
    pub server_name: String,
    pub client_name: String,
    pub tick_count: u32,
    pub tickrate: f64,
    pub frame_rate: f64,
    pub duration: f64,
    pub map_name: String,
    pub comment: String,
    pub share_code: String,
    pub tag_ids: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub valve_match: Option<ValveMatch>,
    pub analyze_date: Option<String>,
}

/// Watched demo folder configuration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FolderConfig {
    pub path: String,
    pub include_sub_folders: bool,
}

/// Highlights/lowlights delay configuration.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HighlightsSettings {
    pub before_kill_delay_in_seconds: f64,
    pub after_kill_delay_in_seconds: f64,
    pub include_damages: bool,
}

impl Default for HighlightsSettings {
    fn default() -> Self {
        Self {
            before_kill_delay_in_seconds: 2.0,
            after_kill_delay_in_seconds: 4.0,
            include_damages: false,
        }
    }
}

/// Round playback configuration.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoundPlaybackSettings {
    pub before_round_delay_in_seconds: f64,
    pub after_round_delay_in_seconds: f64,
    pub wait_for_round_end: bool,
}

impl Default for RoundPlaybackSettings {
    fn default() -> Self {
        Self {
            before_round_delay_in_seconds: 2.0,
            after_round_delay_in_seconds: 6.0,
            wait_for_round_end: false,
        }
    }
}

/// HLAE settings subset required by launcher.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct HlaeSettings {
    pub config_folder_enabled: bool,
    pub config_folder_path: String,
    pub parameters: String,
}

/// Playback settings subset used by Counter-Strike launcher & JSON actions generators.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaybackSettings {
    pub width: u32,
    pub height: u32,
    pub display_mode: DisplayMode,
    pub launch_parameters: String,
    pub custom_csgo_location_enabled: bool,
    pub csgo_executable_path: String,
    pub custom_cs2_location_enabled: bool,
    pub cs2_executable_path: String,
    pub custom_cs2_steam_runtime_script_location_enabled: bool,
    pub cs2_steam_runtime_script_path: String,
    pub follow_symbolic_links: bool,
    pub use_hlae: bool,
    pub player_voices_enabled: bool,
    pub use_custom_highlights: bool,
    pub use_custom_lowlights: bool,
    pub highlights: HighlightsSettings,
    pub lowlights: HighlightsSettings,
    pub round: RoundPlaybackSettings,
    pub cs2_plugin_version: Cs2PluginVersion,
}

impl Default for PlaybackSettings {
    fn default() -> Self {
        Self {
            width: 1280,
            height: 720,
            display_mode: DisplayMode::Windowed,
            launch_parameters: String::new(),
            custom_csgo_location_enabled: false,
            csgo_executable_path: String::new(),
            custom_cs2_location_enabled: false,
            cs2_executable_path: String::new(),
            custom_cs2_steam_runtime_script_location_enabled: false,
            cs2_steam_runtime_script_path: String::new(),
            follow_symbolic_links: true,
            use_hlae: false,
            player_voices_enabled: true,
            use_custom_highlights: true,
            use_custom_lowlights: true,
            highlights: HighlightsSettings::default(),
            lowlights: HighlightsSettings::default(),
            round: RoundPlaybackSettings::default(),
            cs2_plugin_version: Cs2PluginVersion::Latest,
        }
    }
}

/// Playback action entry (`node/database/watch/get-match-playback.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DemoPlaybackAction {
    pub tick: i64,
    pub round_number: u32,
    pub player_slot: Option<i32>,
    pub player_steam_id: Option<String>,
    pub opponent_slot: Option<i32>,
    pub opponent_steam_id: Option<String>,
}

/// Playback match payload (`node/database/watch/get-match-playback.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaybackMatch {
    pub checksum: String,
    pub demo_path: String,
    pub tick_count: i64,
    pub tickrate: f64,
    pub actions: Vec<DemoPlaybackAction>,
}

/// Player slot mapping (`fetchMatchPlayersSlots`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchPlayerSlot {
    pub steam_id: String,
    pub slot: i32,
}

/// Two actions of a player further apart than this are played as separate sequences.
pub const MAX_SECONDS_BETWEEN_PLAYBACK_ACTIONS: f64 = 15.0;

/// Normalizes Windows path separators (`\`) to Unix separators (`/`), matching `windowsToUnixPathSeparator`.
pub fn windows_to_unix_path_separator(path: &str) -> String {
    path.replace('\\', "/")
}

/// Returns `true` if `path` contains chars unsupported by CS:GO playback (`&`, `;`, `@`, `^`).
pub fn path_contains_invalid_csgo_chars(path: &str) -> bool {
    path.chars().any(|c| matches!(c, '&' | ';' | '@' | '^'))
}

/// Returns `true` if `value` contains only basic Latin ASCII chars (`0x00..=0x7F`).
pub fn string_contains_only_basic_latin_chars(value: &str) -> bool {
    value.bytes().all(|b| b <= 0x7F)
}

/// Converts a Unix timestamp in seconds to an ISO-8601 UTC string (`YYYY-MM-DDTHH:MM:SS.000Z`).
pub fn unix_timestamp_to_iso8601(seconds: i64) -> String {
    chrono::DateTime::from_timestamp(seconds, 0)
        .unwrap_or(chrono::DateTime::UNIX_EPOCH)
        .format("%Y-%m-%dT%H:%M:%S.000Z")
        .to_string()
}

/// Extracts file stem (name without extension), matching Node's `path.parse(filePath).name`.
pub fn file_stem_string(path: &str) -> String {
    Path::new(path)
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default()
}
