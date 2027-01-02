// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/table/table-types.ts
//! Self-contained domain types mirroring `csdm-rust`'s `common::types` so
//! `ui::components::part_3` compiles independently using only `super::` imports.

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Errors produced by UI component state machines and validation helpers in `part_3`.
#[derive(Debug, Clone, PartialEq, Error)]
pub enum UiComponentError {
    #[error("useMatchesFocus must be used within a MatchesFocusContext provider")]
    MissingMatchesFocusContext,
    #[error("Popover components must be wrapped in <Popover />")]
    MissingPopoverContext,
    #[error("showToast not implemented")]
    ToastNotImplemented,
    #[error("unknown demo source: {0}")]
    UnknownDemoSource(String),
    #[error("invalid hex color: {0}")]
    InvalidHexColor(String),
    #[error("invalid date string: {0}")]
    InvalidDate(String),
    #[error("invalid column width {width} (must be within {min}..={max})")]
    InvalidColumnWidth { width: u32, min: u32, max: u32 },
    #[error("invalid drag indices: from={from_index}, destination={destination}, len={len}")]
    InvalidDragIndices {
        from_index: usize,
        destination: usize,
        len: usize,
    },
    #[error("column not found: {0}")]
    ColumnNotFound(String),
    #[error("invalid timeline configuration: ticks_per_second must be positive (got {0})")]
    InvalidTicksPerSecond(f64),
    #[error("invalid progress range: max must be positive (got {0})")]
    InvalidProgressMax(f64),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Game {
    #[serde(rename = "CSGO")]
    CSGO,
    #[serde(rename = "CS2")]
    CS2,
    #[serde(rename = "CS2 LT")]
    CS2LT,
}

impl Game {
    pub const ALL: &'static [Self] = &[Self::CSGO, Self::CS2, Self::CS2LT];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::CSGO => "CSGO",
            Self::CS2 => "CS2",
            Self::CS2LT => "CS2 LT",
        }
    }
}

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
    pub const ALL: &'static [Self] = &[
        Self::Cevo,
        Self::Challengermode,
        Self::Ebot,
        Self::Esea,
        Self::Esl,
        Self::Esplay,
        Self::Esportal,
        Self::Esportligaen,
        Self::FaceIt,
        Self::Fastcup,
        Self::FiveEPlay,
        Self::Gamersclub,
        Self::MatchZy,
        Self::PerfectWorld,
        Self::Popflash,
        Self::Pracc,
        Self::Renown,
        Self::Unknown,
        Self::Valve,
        Self::Xplay,
    ];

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

    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Cevo => "CEVO",
            Self::Challengermode => "Challengermode",
            Self::Ebot => "eBot",
            Self::Esea => "ESEA",
            Self::Esl => "ESL",
            Self::Esplay => "Esplay",
            Self::Esportal => "Esportal",
            Self::Esportligaen => "Esportligaen",
            Self::FaceIt => "FACEIT",
            Self::Fastcup => "FASTCUP",
            Self::FiveEPlay => "5EPlay",
            Self::Gamersclub => "GamersClub",
            Self::MatchZy => "MatchZy",
            Self::PerfectWorld => "Perfect World",
            Self::Popflash => "Popflash",
            Self::Pracc => "PRACC",
            Self::Renown => "Renown",
            Self::Unknown => "Unknown",
            Self::Valve => "Valve",
            Self::Xplay => "xplay",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DemoType {
    #[serde(rename = "POV")]
    POV,
    #[serde(rename = "GOTV")]
    GOTV,
}

impl DemoType {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::POV => "POV",
            Self::GOTV => "GOTV",
        }
    }
}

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

impl GameMode {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Casual => "Casual",
            Self::Premier => "Premier",
            Self::Competitive => "Competitive",
            Self::Scrimmage2V2 => "Wingman",
            Self::Scrimmage5V5 => "Scrimmage 5v5",
            Self::Deathmatch => "Deathmatch",
            Self::GunGameProgressive => "Arms Race",
            Self::GunGameBomb => "Demolition",
            Self::Custom => "Custom",
            Self::CoOperative => "Co-op",
            Self::CoOperativeMission => "Co-op Mission",
            Self::Skirmish => "Skirmish",
            Self::Survival => "Danger Zone",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[repr(i32)]
pub enum TeamNumber {
    UNASSIGNED = 0,
    SPECTATOR = 1,
    T = 2,
    CT = 3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[repr(i32)]
pub enum PlayerColor {
    Grey = -1,
    Yellow = 0,
    Purple = 1,
    Green = 2,
    Blue = 3,
    Orange = 4,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[repr(i32)]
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
    pub const fn from_i32(value: i32) -> Option<Self> {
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

    pub const fn name(self) -> &'static str {
        match self {
            Self::Unknown => "Unranked",
            Self::SilverI => "Silver I",
            Self::SilverII => "Silver II",
            Self::SilverIII => "Silver III",
            Self::SilverIV => "Silver IV",
            Self::SilverElite => "Silver Elite",
            Self::SilverEliteMaster => "Silver Elite Master",
            Self::GoldNovaI => "Gold Nova I",
            Self::GoldNovaII => "Gold Nova II",
            Self::GoldNovaIII => "Gold Nova III",
            Self::GoldNovaMaster => "Gold Nova Master",
            Self::MasterGuardianI => "Master Guardian I",
            Self::MasterGuardianII => "Master Guardian II",
            Self::MasterGuardianElite => "Master Guardian Elite",
            Self::DistinguishedMasterGuardian => "Distinguished Master Guardian",
            Self::LegendaryEagle => "Legendary Eagle",
            Self::LegendaryEagleMaster => "Legendary Eagle Master",
            Self::SupremeMasterFirstClass => "Supreme Master First Class",
            Self::GlobalElite => "Global Elite",
        }
    }
}

pub type Rank = i32;
pub type PremierRating = i32;
pub type ColumnId = String;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ThemeName {
    #[serde(rename = "dark")]
    Dark,
    #[serde(rename = "light")]
    Light,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum WeaponName {
    #[serde(rename = "AK-47")]
    AK47,
    #[serde(rename = "AUG")]
    AUG,
    #[serde(rename = "AWP")]
    AWP,
    #[serde(rename = "C4")]
    Bomb,
    #[serde(rename = "CZ75 Auto")]
    CZ75,
    #[serde(rename = "Decoy Grenade")]
    Decoy,
    #[serde(rename = "Desert Eagle")]
    Deagle,
    #[serde(rename = "Defuse Kit")]
    DefuseKit,
    #[serde(rename = "Dual Berettas")]
    DualBerettas,
    #[serde(rename = "FAMAS")]
    Famas,
    #[serde(rename = "Five-SeveN")]
    FiveSeven,
    #[serde(rename = "Flashbang")]
    Flashbang,
    #[serde(rename = "G3SG1")]
    G3SG1,
    #[serde(rename = "Galil AR")]
    GalilAR,
    #[serde(rename = "Glock-18")]
    Glock,
    #[serde(rename = "HE Grenade")]
    HEGrenade,
    #[serde(rename = "Kevlar + Helmet")]
    Helmet,
    #[serde(rename = "Kevlar Vest")]
    Kevlar,
    #[serde(rename = "Incendiary Grenade")]
    Incendiary,
    #[serde(rename = "Knife")]
    Knife,
    #[serde(rename = "M249")]
    M249,
    #[serde(rename = "M4A1")]
    M4A1,
    #[serde(rename = "M4A4")]
    M4A4,
    #[serde(rename = "MAC-10")]
    Mac10,
    #[serde(rename = "MAG-7")]
    MAG7,
    #[serde(rename = "Molotov")]
    Molotov,
    #[serde(rename = "MP5-SD")]
    MP5,
    #[serde(rename = "MP7")]
    MP7,
    #[serde(rename = "MP9")]
    MP9,
    #[serde(rename = "Negev")]
    Negev,
    #[serde(rename = "Nova")]
    Nova,
    #[serde(rename = "P2000")]
    P2000,
    #[serde(rename = "P250")]
    P250,
    #[serde(rename = "P90")]
    P90,
    #[serde(rename = "PP-Bizon")]
    PPBizon,
    #[serde(rename = "R8 Revolver")]
    Revolver,
    #[serde(rename = "Sawed-Off")]
    SawedOff,
    #[serde(rename = "SCAR-20")]
    Scar20,
    #[serde(rename = "SSG 08")]
    Scout,
    #[serde(rename = "SG 553")]
    SG553,
    #[serde(rename = "Smoke Grenade")]
    Smoke,
    #[serde(rename = "Tec-9")]
    Tec9,
    #[serde(rename = "UMP-45")]
    UMP45,
    #[serde(rename = "Unknown")]
    Unknown,
    #[serde(rename = "USP-S")]
    USP,
    #[serde(rename = "World")]
    World,
    #[serde(rename = "XM1014")]
    XM1014,
    #[serde(rename = "Zeus x27")]
    Zeus,
}

impl WeaponName {
    pub const ALL: &'static [Self] = &[
        Self::AK47,
        Self::AUG,
        Self::AWP,
        Self::Bomb,
        Self::CZ75,
        Self::Decoy,
        Self::DefuseKit,
        Self::Deagle,
        Self::DualBerettas,
        Self::Famas,
        Self::FiveSeven,
        Self::Flashbang,
        Self::G3SG1,
        Self::GalilAR,
        Self::Glock,
        Self::HEGrenade,
        Self::Incendiary,
        Self::Kevlar,
        Self::Helmet,
        Self::Knife,
        Self::M249,
        Self::M4A1,
        Self::M4A4,
        Self::Mac10,
        Self::MAG7,
        Self::MP5,
        Self::MP7,
        Self::MP9,
        Self::Molotov,
        Self::Negev,
        Self::Nova,
        Self::P2000,
        Self::P250,
        Self::P90,
        Self::PPBizon,
        Self::Revolver,
        Self::SawedOff,
        Self::Scar20,
        Self::SG553,
        Self::Smoke,
        Self::Scout,
        Self::Tec9,
        Self::UMP45,
        Self::Unknown,
        Self::USP,
        Self::World,
        Self::XM1014,
        Self::Zeus,
    ];
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MapStats {
    pub map_name: String,
    pub match_count: u32,
    pub win_count: u32,
    pub lost_count: u32,
    pub tied_count: u32,
    pub round_count: u32,
    pub round_win_count: u32,
    pub round_lost_count: u32,
    pub round_win_count_as_ct: u32,
    pub round_count_as_ct: u32,
    pub round_win_count_as_t: u32,
    pub round_count_as_t: u32,
    pub kill_death_ratio: f64,
    pub average_damages_per_round: f64,
    pub kast: f64,
    pub headshot_percentage: f64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Clutch {
    pub opponent_count: u32,
    pub won: bool,
    pub has_clutcher_survived: bool,
    pub clutcher_kill_count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Tag {
    pub id: ColumnId,
    pub name: String,
    pub color: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KillAttributesData {
    pub is_headshot: bool,
    pub penetrated_objects: u32,
    pub is_killer_blinded: bool,
    pub is_killer_airborne: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchPlayerSummary {
    pub steam_id: String,
    pub team_name: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchTable {
    pub checksum: String,
    pub game: Game,
    pub source: DemoSource,
    #[serde(rename = "type")]
    pub demo_type: DemoType,
    pub map_name: String,
    pub team_a_name: String,
    pub team_b_name: String,
    pub team_a_score: i32,
    pub team_b_score: i32,
    pub kill_count: i32,
    pub assist_count: i32,
    pub death_count: i32,
    pub five_kill_count: i32,
    pub four_kill_count: i32,
    pub three_kill_count: i32,
    pub hltv_rating_2: f64,
    pub date: String,
    pub game_mode: GameMode,
    pub duration: f64,
    pub collateral_kill_count: i32,
    pub tick_count: u64,
    pub tickrate: f64,
    pub name: String,
    pub demo_file_path: String,
    pub server_name: String,
    pub client_name: String,
    pub analyze_date: String,
    pub comment: String,
    pub tag_ids: Vec<ColumnId>,
    pub banned_player_count: u32,
    pub players: Vec<MatchPlayerSummary>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ValvePlayerRound {
    pub number: u32,
    pub kill_count: u32,
    pub headshot_count: u32,
    pub death_count: u32,
    pub mvp_count: u32,
    pub has_won: bool,
    pub team_number: TeamNumber,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ValvePlayer {
    pub steam_id: String,
    pub name: String,
    pub avatar: Option<String>,
    pub kill_count: i32,
    pub assist_count: i32,
    pub death_count: i32,
    pub mvp: u32,
    pub score: i32,
    pub start_match_team_number: TeamNumber,
    pub rounds: Vec<ValvePlayerRound>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ValveMatch {
    pub demo_checksum: Option<String>,
    pub game: Game,
    pub score_team_started_ct: i32,
    pub team_name_started_ct: String,
    pub score_team_started_t: i32,
    pub team_name_started_t: String,
    pub players: Vec<ValvePlayer>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SortDirection {
    Asc,
    Desc,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TextAlign {
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RowSelection {
    None,
    Single,
    Multiple,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ColumnState {
    pub id: String,
    pub is_visible: bool,
    pub width: u32,
    pub sort_direction: Option<SortDirection>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Platform {
    Windows,
    Mac,
    Linux,
}
