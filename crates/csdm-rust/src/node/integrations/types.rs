// Shared pure-Rust domain types and helpers for `node/integrations` (self-contained).

use chrono::{DateTime, SecondsFormat, Utc};
use serde::{Deserialize, Serialize};

/// Counter-Strike game identifier matching `@akiver/cs-demo-analyzer` `Game`.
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

/// Demo source platform matching `@akiver/cs-demo-analyzer` `DemoSource`.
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
    #[serde(rename = "faceit")]
    FaceIt,
    Fastcup,
    #[serde(rename = "5eplay")]
    FiveEPlay,
    Gamersclub,
    #[serde(rename = "matchzy")]
    MatchZy,
    #[serde(rename = "perfectworld")]
    PerfectWorld,
    Popflash,
    Pracc,
    Renown,
    Unknown,
    Valve,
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

/// Demo recording type matching `@akiver/cs-demo-analyzer` `DemoType`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DemoType {
    #[serde(rename = "POV")]
    Pov,
    #[serde(rename = "GOTV")]
    Gotv,
}

/// Counter-Strike game mode string matching `@akiver/cs-demo-analyzer` `GameMode`.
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

/// Team numeric identifier matching `@akiver/cs-demo-analyzer` `TeamNumber`.
pub type TeamNumber = i32;

pub const TEAM_UNASSIGNED: TeamNumber = 0;
pub const TEAM_SPECTATOR: TeamNumber = 1;
pub const TEAM_T: TeamNumber = 2;
pub const TEAM_CT: TeamNumber = 3;

/// Player color numeric identifier matching `@akiver/cs-demo-analyzer` `PlayerColor`.
pub type PlayerColor = i32;

pub const PLAYER_COLOR_GREY: PlayerColor = -1;
pub const PLAYER_COLOR_YELLOW: PlayerColor = 0;
pub const PLAYER_COLOR_PURPLE: PlayerColor = 1;
pub const PLAYER_COLOR_GREEN: PlayerColor = 2;
pub const PLAYER_COLOR_BLUE: PlayerColor = 3;
pub const PLAYER_COLOR_ORANGE: PlayerColor = 4;

/// Converts a CS player color value into its human-readable label.
pub fn player_color_to_string(color: PlayerColor) -> &'static str {
    match color {
        PLAYER_COLOR_GREY => "Grey",
        PLAYER_COLOR_YELLOW => "Yellow",
        PLAYER_COLOR_PURPLE => "Purple",
        PLAYER_COLOR_GREEN => "Green",
        PLAYER_COLOR_BLUE => "Blue",
        PLAYER_COLOR_ORANGE => "Orange",
        _ => "Grey",
    }
}

/// Supported archive formats from which demos can be automatically extracted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ArchiveFormat {
    Zip,
    Gz,
    Bz2,
    Zst,
}

impl ArchiveFormat {
    pub const ALL: &'static [ArchiveFormat] = &[
        ArchiveFormat::Zip,
        ArchiveFormat::Gz,
        ArchiveFormat::Bz2,
        ArchiveFormat::Zst,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Zip => "zip",
            Self::Gz => "gz",
            Self::Bz2 => "bz2",
            Self::Zst => "zst",
        }
    }

    pub const fn is_single_stream(self) -> bool {
        !matches!(self, Self::Zip)
    }
}

/// Download status of a remote demo matching `common/types/download-status.ts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DownloadStatus {
    NotDownloaded,
    Downloaded,
    Downloading,
    Error,
    Expired,
    Corrupted,
}

/// Remote download source matching `common/download/download-types.ts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DownloadSource {
    #[serde(rename = "valve")]
    Valve,
    #[serde(rename = "faceit")]
    Faceit,
    #[serde(rename = "5eplay")]
    FiveEPlay,
    #[serde(rename = "renown")]
    Renown,
}

/// Database mode matching `common/types/database-mode.ts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DatabaseMode {
    Embedded,
    External,
}

/// Game display mode matching `common/types/display-mode.ts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DisplayMode {
    Windowed,
    Fullscreen,
    FullscreenWindowed,
}

/// Video encoder software matching `common/types/encoder-software.ts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EncoderSoftware {
    #[serde(rename = "VirtualDub")]
    VirtualDub,
    #[serde(rename = "FFmpeg")]
    FFmpeg,
}

/// Recording output mode matching `common/types/recording-output.ts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum RecordingOutput {
    Images,
    ImagesAndVideo,
    Video,
}

/// Recording system matching `common/types/recording-system.ts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RecordingSystem {
    #[serde(rename = "CS")]
    CounterStrike,
    #[serde(rename = "HLAE")]
    Hlae,
}

/// Video container extension matching `common/types/video-container.ts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum VideoContainer {
    Avi,
    Mp4,
    Mkv,
    Mov,
}

/// UI theme name matching `common/types/theme-name.ts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeName {
    Dark,
    Light,
}

/// Ranking filter matching `common/types/ranking-filter.ts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RankingFilter {
    All,
    Ranked,
    Unranked,
}

/// Analysis status filter matching `common/types/analysis-status-filter.ts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AnalysisStatusFilter {
    All,
    NotInDatabase,
    Pending,
    InProgress,
    InDatabase,
    Error,
}

/// Player ban filter matching `common/types/ban-filter.ts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum BanFilter {
    None,
    VacBanned,
    GameBanned,
    CommunityBanned,
}

/// Rounds a number matching `common/math/round-number.ts`:
/// - NaN returns 0.0
/// - `places` None or 0 rounds to nearest integer (JS `Math.round` semantics)
/// - `places > 0` rounds to `places` decimal digits with `f64::EPSILON` bias
pub fn round_number(number: f64, places: Option<u32>) -> f64 {
    if number.is_nan() {
        return 0.0;
    }

    match places {
        None | Some(0) => (number + 0.5).floor(),
        Some(p) => {
            let precision = 10_f64.powi(p as i32);
            ((number + f64::EPSILON) * precision + 0.5).floor() / precision
        }
    }
}

/// Formats a Unix timestamp in seconds as an ISO-8601 UTC string with millisecond precision,
/// matching JavaScript's `new Date(ts * 1000).toISOString()`.
pub fn unix_timestamp_to_iso(unix_seconds: i64) -> String {
    DateTime::<Utc>::from_timestamp(unix_seconds, 0)
        .unwrap_or_else(|| DateTime::<Utc>::from_timestamp(0, 0).expect("epoch is valid"))
        .to_rfc3339_opts(SecondsFormat::Millis, true)
}

/// Helper to sum numeric values across a slice, matching `common/math/sum-by.ts`.
pub fn sum_by<T, F>(items: &[T], selector: F) -> f64
where
    F: Fn(&T) -> f64,
{
    items.iter().map(selector).sum()
}
