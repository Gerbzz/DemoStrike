//! Self-contained domain types, errors, and formatting helpers for `ui_components_part_1`.

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Unified error type for `ui_components_part_1` validation and state transitions.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ComponentError {
    #[error("showContextMenu not implemented")]
    ShowContextMenuNotImplemented,
    #[error("hideContextMenu not implemented")]
    HideContextMenuNotImplemented,
    #[error("context menu provider is not mounted")]
    ContextMenuNotMounted,
    #[error("demo path is missing")]
    MissingDemoPath,
    #[error("no demos selected")]
    EmptyDemosSelection,
    #[error("no matches selected")]
    EmptyMatchesSelection,
    #[error("demo source must be selected")]
    MissingDemoSource,
    #[error("invalid date string: {0}")]
    InvalidDateString(String),
    #[error("date {date} is before CS:GO release date ({min_date})")]
    DateBeforeMinimum { date: NaiveDate, min_date: NaiveDate },
    #[error("date range start ({from}) is after end ({to})")]
    InvertedDateRange { from: NaiveDate, to: NaiveDate },
    #[error("This demo is not the same as the one of the match")]
    ChecksumsMismatch,
    #[error("An error occurred")]
    GenericError,
}

/// Platform identifier used for OS-specific labels and shortcuts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Platform {
    #[serde(rename = "darwin")]
    Darwin,
    #[serde(rename = "win32")]
    Win32,
    #[serde(rename = "other")]
    Other,
}

impl Platform {
    pub const fn is_mac(self) -> bool {
        matches!(self, Self::Darwin)
    }

    pub const fn reveal_in_explorer_label(self) -> &'static str {
        match self {
            Self::Darwin => "Reveal in Finder",
            Self::Win32 => "Reveal in Explorer",
            Self::Other => "Reveal in files explorer",
        }
    }

    pub const fn modifier_key(self) -> &'static str {
        if self.is_mac() { "⌘" } else { "CTRL" }
    }
}

/// Counter-Strike player color matching upstream `PlayerColor` numeric values.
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

/// Counter-Strike game identifier.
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
    /// Mirrors `isCounterStrikeStartable(game)` from `use-counter-strike.tsx`.
    pub const fn is_counter_strike_startable(self, is_mac: bool) -> bool {
        if is_mac {
            matches!(self, Self::Csgo)
        } else {
            true
        }
    }

    /// Mirrors `isVideoGenerationAvailable(game)` from `use-counter-strike.tsx`.
    pub const fn is_video_generation_available(self, is_mac: bool) -> bool {
        if matches!(self, Self::Csgo) {
            true
        } else {
            !is_mac
        }
    }
}

/// Demo source enum mirroring `csdm/common/types/counter-strike`.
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

/// Option entry used by source selection dropdowns.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DemoSourceOption {
    pub value: DemoSource,
    pub label: String,
}

/// Demo recording type (`POV` or `GOTV`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DemoType {
    #[serde(rename = "POV")]
    Pov,
    #[serde(rename = "GOTV")]
    Gotv,
}

/// Async operation status mirroring `csdm/common/types/status`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum Status {
    #[default]
    #[serde(rename = "idle")]
    Idle,
    #[serde(rename = "loading")]
    Loading,
    #[serde(rename = "success")]
    Success,
    #[serde(rename = "error")]
    Error,
}

/// Voice export mode mirroring `csdm/node/csgo-voice-extractor/export-voice-mode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum ExportVoiceMode {
    #[serde(rename = "split-compact")]
    SplitCompact,
    #[serde(rename = "split-full")]
    SplitFull,
    #[default]
    #[serde(rename = "single-full")]
    SingleFull,
}

impl ExportVoiceMode {
    pub const ALL: &'static [Self] = &[Self::SplitCompact, Self::SplitFull, Self::SingleFull];

    pub const fn label(self) -> &'static str {
        match self {
            Self::SplitCompact => "One file per player (no silence, only voice)",
            Self::SplitFull => "One file per player (with silence, demo length)",
            Self::SingleFull => "Single file (all players, with silence, demo length)",
        }
    }
}

/// Watch playback mode mirroring `csdm/common/types/watch-type`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum WatchType {
    #[serde(rename = "lowlights")]
    Lowlights,
    #[serde(rename = "highlights")]
    Highlights,
}

/// Watch camera perspective mirroring `csdm/common/types/perspective`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Perspective {
    #[serde(rename = "player")]
    Player,
    #[serde(rename = "enemy")]
    Enemy,
}

/// Toast severity level.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ToastKind {
    #[serde(rename = "success")]
    Success,
    #[serde(rename = "warning")]
    Warning,
    #[serde(rename = "error")]
    Error,
    #[serde(rename = "info")]
    Info,
}

/// Serializable toast notification emitted by UI actions and dialogs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToastPayload {
    pub id: Option<String>,
    pub content: String,
    pub kind: ToastKind,
    pub on_click_browse_folder: Option<String>,
}

/// Relevant subset of `ErrorCode` values used by shard components.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(i32)]
pub enum UiErrorCode {
    UnknownError = 1,
    DemoNotFound = 404,
    ChecksumsMismatch = 506,
    CsVoiceExtractorInvalidArgs = 820,
    CsVoiceExtractorLoadCsgoLibError = 821,
    CsVoiceExtractorParsingError = 822,
    CsVoiceExtractorUnsupportedAudioCodec = 823,
    CsVoiceExtractorNoVoiceDataFound = 824,
    CsVoiceExtractorDecodingError = 825,
    CsVoiceExtractorCreateAudioFileError = 826,
    CsVoiceExtractorOpenDemoError = 827,
    CsVoiceExtractorUnsupportedDemoFormat = 828,
    CsVoiceExtractorMissingLibraryFiles = 829,
    BadCpuType = 830,
}

/// Minimal demo representation used by analyze/delete buttons, menu items, and dialogs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UiDemo {
    pub checksum: String,
    pub name: String,
    pub file_path: String,
    pub game: Game,
    pub source: DemoSource,
}

/// Minimal match-table player record used by export dialogs and menus.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UiMatchTablePlayer {
    pub steam_id: String,
    pub name: String,
}

/// Minimal match-table row used by export/navigation/location menu items.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UiMatchTable {
    pub checksum: String,
    pub share_code: String,
    pub demo_file_path: String,
    pub players: Vec<UiMatchTablePlayer>,
}

/// Ignored Steam account record used by ban-ignore menu toggle.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IgnoredSteamAccount {
    pub steam_id: String,
}

/// Video settings subset consumed by `AddToVideoSequencesItem`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VideoSettingsSnapshot {
    pub show_only_death_notices: bool,
    pub death_notices_duration: f64,
    pub record_audio: bool,
}

/// Player camera entry created when appending a sequence from a context menu.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerCameraDraft {
    pub tick: i64,
    pub player_steam_id: String,
    pub player_name: String,
}

/// Sequence payload created by `AddToVideoSequencesItem`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VideoSequenceDraft {
    pub demo_file_path: String,
    pub start_tick: i64,
    pub end_tick: i64,
    pub number: usize,
    pub show_only_death_notices: bool,
    pub death_notices_duration: f64,
    pub player_cameras: Vec<PlayerCameraDraft>,
    pub show_x_ray: bool,
    pub show_assists: bool,
    pub record_audio: bool,
    pub player_voices_enabled: bool,
}

/// Lingui-compatible singular/plural formatter substituting `#` with `count`.
pub fn format_plural(count: usize, one: &str, other: &str) -> String {
    let template = if count == 1 { one } else { other };
    template.replace('#', &count.to_string())
}

/// Shared keyboard shortcut constant from `csdm/ui/keyboard/keyboard-shortcut`.
pub const SHOW_COMMENT_KEY: &str = "C";

/// Shared route helper matching `buildPlayerMatchesPath(steamId)`.
pub fn build_player_matches_path(steam_id: &str) -> String {
    format!("/players/{steam_id}/matches")
}

/// Shared URL helper matching `buildPlayerSteamProfileUrl(steamId)`.
pub fn build_player_steam_profile_url(steam_id: &str) -> String {
    format!("https://steamcommunity.com/profiles/{steam_id}")
}

/// Keyboard shortcut description for a menu item or control.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ComponentDescriptor {
    pub kind: String,
    pub label: String,
    pub disabled: bool,
    pub visible: bool,
    pub shortcut: Option<String>,
}
