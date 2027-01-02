use chrono::{DateTime, Utc};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use thiserror::Error;

macro_rules! impl_int_enum {
    ($name:ident, $repr:ty, { $($variant:ident = $val:expr),+ $(,)? }) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        #[repr($repr)]
        pub enum $name {
            $($variant = $val),+
        }

        impl $name {
            pub fn as_i32(self) -> i32 {
                self as i32
            }

            pub fn from_int(value: $repr) -> Option<Self> {
                match value {
                    $($val => Some(Self::$variant),)+
                    _ => None,
                }
            }
        }

        impl Serialize for $name {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.serialize_i64(*self as $repr as i64)
            }
        }

        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                let value = <$repr>::deserialize(deserializer)?;
                Self::from_int(value).ok_or_else(|| {
                    serde::de::Error::custom(format!("invalid {} discriminant: {value}", stringify!($name)))
                })
            }
        }
    };
}

/// PostgreSQL SQLSTATE error codes used in `database/part_2`.
pub mod pg_error_code {
    pub const UNIQUE_VIOLATION: &str = "23505";
    pub const UNDEFINED_TABLE: &str = "42P01";
    pub const DUPLICATE_DATABASE: &str = "42P04";
}

impl_int_enum!(ErrorCode, i32, {
    MatchNotFound = 405,
    TeamsNotFound = 426,
    ChecksumsMismatch = 506,
    DuplicateTeamName = 507,
    MapAlreadyExists = 600,
    DatabaseSchemaVersionMismatch = 701,
    InvalidMatchDate = 3101,
    InsertMatchDuplicatedChecksum = 3201,
    InsertRoundsError = 3210,
});

/// Shared error type for `node/database/part_2` operations and validators.
#[derive(Debug, Error)]
pub enum DatabasePart2Error {
    #[error("Unsupported grenade event: {0:?}")]
    UnsupportedGrenadeEvent(HeatmapEvent),
    #[error("Unsupported kills points event: {0:?}")]
    UnsupportedKillsEvent(HeatmapEvent),
    #[error("Map name must be defined")]
    MapNameRequired,
    #[error("Map game must be defined")]
    MapGameRequired,
    #[error("Map ID must be defined")]
    MapIdRequired,
    #[error("Map already exists")]
    MapAlreadyExists,
    #[error("Checksums mismatch")]
    ChecksumsMismatch,
    #[error("Duplicated match checksum: {cause}")]
    DuplicatedMatchChecksum { cause: String },
    #[error("Insert rounds error: {cause}")]
    InsertRoundsError { cause: String },
    #[error("Invalid match date: {value}")]
    InvalidMatchDate { value: String },
    #[error("Match not found")]
    MatchNotFound,
    #[error("Team A not found")]
    TeamANotFound,
    #[error("Team B not found")]
    TeamBNotFound,
    #[error("Teams not found")]
    TeamsNotFound,
    #[error("Duplicate team name: {0}")]
    DuplicateTeamName(String),
    #[error("Table {0} not found")]
    TableNotFound(String),
    #[error("Database schema version mismatch (actual={actual}, expected={expected})")]
    DatabaseSchemaVersionMismatch { actual: i32, expected: i32 },
    #[error("Corrupted packed binary buffer `{field}`: byte length {byte_len} is not a multiple of 4")]
    UnalignedPackedBuffer { field: &'static str, byte_len: usize },
    #[error("Packed binary buffer length mismatch for `{field}`: expected {expected} elements, got {actual}")]
    PackedLengthMismatch {
        field: &'static str,
        expected: usize,
        actual: usize,
    },
    #[error("Invalid float value in inferno convex hull: `{0}`")]
    InvalidConvexHullFloat(String),
    #[error("PostgreSQL error ({code:?}): {message}")]
    Database {
        code: Option<String>,
        message: String,
    },
}

impl DatabasePart2Error {
    pub fn error_code(&self) -> Option<ErrorCode> {
        match self {
            Self::MapAlreadyExists => Some(ErrorCode::MapAlreadyExists),
            Self::ChecksumsMismatch => Some(ErrorCode::ChecksumsMismatch),
            Self::DuplicatedMatchChecksum { .. } => Some(ErrorCode::InsertMatchDuplicatedChecksum),
            Self::InsertRoundsError { .. } => Some(ErrorCode::InsertRoundsError),
            Self::InvalidMatchDate { .. } => Some(ErrorCode::InvalidMatchDate),
            Self::MatchNotFound => Some(ErrorCode::MatchNotFound),
            Self::TeamsNotFound => Some(ErrorCode::TeamsNotFound),
            Self::DuplicateTeamName(_) => Some(ErrorCode::DuplicateTeamName),
            Self::DatabaseSchemaVersionMismatch { .. } => {
                Some(ErrorCode::DatabaseSchemaVersionMismatch)
            }
            _ => None,
        }
    }
}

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
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Csgo => "CSGO",
            Self::Cs2 => "CS2",
            Self::Cs2Lt => "CS2 LT",
        }
    }
}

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
    PerfectWorld,
    Popflash,
    Pracc,
    Renown,
    Unknown,
    Valve,
    Xplay,
}

impl DemoSource {
    pub fn as_str(self) -> &'static str {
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DemoType {
    #[serde(rename = "POV")]
    Pov,
    #[serde(rename = "GOTV")]
    Gotv,
}

impl DemoType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pov => "POV",
            Self::Gotv => "GOTV",
        }
    }
}

impl_int_enum!(GameType, i32, {
    Classic = 0,
    GunGame = 1,
    Training = 2,
    Custom = 3,
    CoOperative = 4,
    Skirmish = 5,
    Ffa = 6,
});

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
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Casual => "casual",
            Self::Premier => "premier",
            Self::Competitive => "competitive",
            Self::Scrimmage2V2 => "scrimcomp2v2",
            Self::Scrimmage5V5 => "scrimcomp5v5",
            Self::Deathmatch => "deathmatch",
            Self::GunGameProgressive => "gungameprogressive",
            Self::GunGameBomb => "gungametrbomb",
            Self::Custom => "custom",
            Self::CoOperative => "cooperative",
            Self::CoOperativeMission => "coopmission",
            Self::Skirmish => "skirmish",
            Self::Survival => "survival",
        }
    }
}

impl_int_enum!(TeamNumber, i32, {
    Unassigned = 0,
    Spectator = 1,
    T = 2,
    Ct = 3,
});

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TeamLetter {
    #[serde(rename = "A")]
    A,
    #[serde(rename = "B")]
    B,
}

impl TeamLetter {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::A => "A",
            Self::B => "B",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum WeaponType {
    #[serde(rename = "unknown")]
    Unknown,
    #[serde(rename = "pistol")]
    Pistol,
    #[serde(rename = "smg")]
    Smg,
    #[serde(rename = "shotgun")]
    Shotgun,
    #[serde(rename = "rifle")]
    Rifle,
    #[serde(rename = "sniper")]
    Sniper,
    #[serde(rename = "machine_gun")]
    MachineGun,
    #[serde(rename = "grenade")]
    Grenade,
    #[serde(rename = "equipment")]
    Equipment,
    #[serde(rename = "melee")]
    Melee,
    #[serde(rename = "world")]
    World,
}

impl WeaponType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Unknown => "unknown",
            Self::Pistol => "pistol",
            Self::Smg => "smg",
            Self::Shotgun => "shotgun",
            Self::Rifle => "rifle",
            Self::Sniper => "sniper",
            Self::MachineGun => "machine_gun",
            Self::Grenade => "grenade",
            Self::Equipment => "equipment",
            Self::Melee => "melee",
            Self::World => "world",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GrenadeName {
    #[serde(rename = "Smoke Grenade")]
    Smoke,
    #[serde(rename = "Flashbang")]
    Flashbang,
    #[serde(rename = "HE Grenade")]
    He,
    #[serde(rename = "Decoy Grenade")]
    Decoy,
    #[serde(rename = "Molotov")]
    Molotov,
    #[serde(rename = "Incendiary Grenade")]
    Incendiary,
}

impl GrenadeName {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Smoke => "Smoke Grenade",
            Self::Flashbang => "Flashbang",
            Self::He => "HE Grenade",
            Self::Decoy => "Decoy Grenade",
            Self::Molotov => "Molotov",
            Self::Incendiary => "Incendiary Grenade",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EconomyType {
    #[serde(rename = "pistol")]
    Pistol,
    #[serde(rename = "eco")]
    Eco,
    #[serde(rename = "semi")]
    Semi,
    #[serde(rename = "force-buy")]
    ForceBuy,
    #[serde(rename = "full")]
    Full,
}

impl_int_enum!(RoundEndReason, i32, {
    StillInProgress = 0,
    TargetBombed = 1,
    VipEscaped = 2,
    VipKilled = 3,
    TerroristsEscaped = 4,
    CounterTerroristsStoppedEscape = 5,
    TerroristsStopped = 6,
    BombDefused = 7,
    CtWin = 8,
    TerroristWin = 9,
    Draw = 10,
    HostagesRescued = 11,
    TargetSaved = 12,
    HostagesNotRescued = 13,
    TerroristsNotEscaped = 14,
    VipNotEscaped = 15,
    GameStart = 16,
    TerroristsSurrender = 17,
    CounterTerroristsSurrender = 18,
    TerroristsPlanted = 19,
    CounterTerroristsReachedHostage = 20,
});

impl_int_enum!(HostageState, i32, {
    Idle = 0,
    BeingUntied = 1,
    GettingPickedUp = 2,
    BeingCarried = 3,
    FollowingPlayer = 4,
    GettingDropped = 5,
    Rescued = 6,
    Dead = 7,
});

impl_int_enum!(PlayerColor, i32, {
    Grey = -1,
    Yellow = 0,
    Purple = 1,
    Green = 2,
    Blue = 3,
    Orange = 4,
});

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BombPlantPhase {
    #[serde(rename = "pre-plant")]
    PrePlant,
    #[serde(rename = "post-plant")]
    PostPlant,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum HeatmapEvent {
    #[serde(rename = "kills")]
    Kills,
    #[serde(rename = "deaths")]
    Deaths,
    #[serde(rename = "shots")]
    Shots,
    #[serde(rename = "positions")]
    Positions,
    #[serde(rename = "heGrenade")]
    HeGrenade,
    #[serde(rename = "flashbang")]
    Flashbang,
    #[serde(rename = "smoke")]
    Smoke,
    #[serde(rename = "molotov")]
    Molotov,
    #[serde(rename = "decoy")]
    Decoy,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RankingFilter {
    #[serde(rename = "all")]
    All,
    #[serde(rename = "ranked")]
    Ranked,
    #[serde(rename = "unranked")]
    Unranked,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RadarLevel {
    #[serde(rename = "upper")]
    Upper,
    #[serde(rename = "lower")]
    Lower,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum WatchType {
    #[serde(rename = "lowlights")]
    Lowlights,
    #[serde(rename = "highlights")]
    Highlights,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct TimelinePosition {
    pub tick: i32,
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HeatmapTimeRange {
    pub start_seconds: f64,
    pub end_seconds: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerResult {
    pub steam_id: String,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchHeatmapFilter {
    pub checksum: String,
    pub event: HeatmapEvent,
    pub rounds: Vec<i32>,
    pub sides: Vec<TeamNumber>,
    pub steam_ids: Vec<String>,
    pub team_names: Vec<String>,
    pub radar_level: RadarLevel,
    pub threshold_z: Option<f64>,
    pub time_range: HeatmapTimeRange,
    pub plant_phase: Option<BombPlantPhase>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamHeatmapFilter {
    pub demo_types: Vec<DemoType>,
    pub end_date: Option<String>,
    pub event: HeatmapEvent,
    pub game_modes: Vec<GameMode>,
    pub games: Vec<Game>,
    pub map_name: String,
    pub max_rounds: Vec<i32>,
    pub sides: Vec<TeamNumber>,
    pub sources: Vec<DemoSource>,
    pub start_date: Option<String>,
    pub tag_ids: Vec<String>,
    pub team_name: String,
    pub radar_level: RadarLevel,
    pub threshold_z: Option<f64>,
    pub players: Vec<PlayerResult>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerHeatmapFilter {
    pub steam_id: String,
    pub event: HeatmapEvent,
    pub games: Vec<Game>,
    pub map_name: String,
    pub demo_types: Vec<DemoType>,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub game_modes: Vec<GameMode>,
    pub max_rounds: Vec<i32>,
    pub sides: Vec<TeamNumber>,
    pub sources: Vec<DemoSource>,
    pub radar_level: RadarLevel,
    pub threshold_z: Option<f64>,
    pub tag_ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DemoRow {
    pub checksum: String,
    pub name: String,
    pub game: Game,
    pub source: DemoSource,
    #[serde(rename = "type")]
    pub demo_type: DemoType,
    pub date: DateTime<Utc>,
    pub network_protocol: i32,
    pub build_number: i32,
    pub server_name: String,
    pub client_name: String,
    pub tick_count: i32,
    pub tickrate: i32,
    pub framerate: f64,
    pub duration: f64,
    pub map_name: String,
    pub share_code: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TeamRow {
    pub id: String,
    pub match_checksum: String,
    pub current_side: TeamNumber,
    pub name: String,
    pub letter: TeamLetter,
    pub score: i32,
    pub score_first_half: i32,
    pub score_second_half: i32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Team {
    pub id: String,
    pub match_checksum: String,
    pub current_side: TeamNumber,
    pub name: String,
    pub letter: TeamLetter,
    pub score: i32,
    pub score_first_half: i32,
    pub score_second_half: i32,
}

impl From<TeamRow> for Team {
    fn from(row: TeamRow) -> Self {
        Self {
            id: row.id,
            match_checksum: row.match_checksum,
            current_side: row.current_side,
            name: row.name,
            letter: row.letter,
            score: row.score,
            score_first_half: row.score_first_half,
            score_second_half: row.score_second_half,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerPositionSamplePacked {
    pub ticks: Vec<u8>,
    pub x: Vec<u8>,
    pub y: Vec<u8>,
    pub z: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaybackAction {
    pub tick: i32,
    pub round_number: i32,
    pub player_slot: Option<i32>,
    pub player_steam_id: Option<String>,
    pub opponent_slot: Option<i32>,
    pub opponent_steam_id: Option<String>,
    pub player_side: TeamNumber,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerWatchInfo {
    pub steam_id: String,
    pub side: TeamNumber,
    pub slot: i32,
    pub user_id: i32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamEconomyStats {
    pub match_checksum: String,
    pub team_name: String,
    pub round_count: i32,
    pub full_count: i32,
    pub semi_count: i32,
    pub force_buy_count: i32,
    pub eco_count: i32,
    pub pistol_count: i32,
}

/// Checks whether a PostgreSQL `SqlQuery` error represents a specific SQLSTATE code.
pub fn is_pg_error_code(err: &DatabasePart2Error, expected_code: &str) -> bool {
    matches!(
        err,
        DatabasePart2Error::Database { code: Some(code), .. } if code == expected_code
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enum_wire_representations_match_upstream() {
        assert_eq!(serde_json::to_string(&TeamNumber::Ct).unwrap(), "3");
        assert_eq!(serde_json::to_string(&HostageState::BeingUntied).unwrap(), "1");
        assert_eq!(serde_json::to_string(&RoundEndReason::TargetSaved).unwrap(), "12");
        assert_eq!(
            serde_json::to_string(&GrenadeName::Incendiary).unwrap(),
            "\"Incendiary Grenade\""
        );
        assert_eq!(
            serde_json::to_string(&GameMode::Scrimmage2V2).unwrap(),
            "\"scrimcomp2v2\""
        );
        assert_eq!(
            serde_json::to_string(&BombPlantPhase::PostPlant).unwrap(),
            "\"post-plant\""
        );
        assert_eq!(serde_json::to_string(&RadarLevel::Upper).unwrap(), "\"upper\"");
        assert_eq!(
            serde_json::to_string(&HeatmapEvent::HeGrenade).unwrap(),
            "\"heGrenade\""
        );
        assert_eq!(serde_json::to_string(&Game::Cs2Lt).unwrap(), "\"CS2 LT\"");
    }

    #[test]
    fn int_enum_rejects_unknown_discriminant() {
        assert!(serde_json::from_str::<TeamNumber>("99").is_err());
        assert_eq!(serde_json::from_str::<PlayerColor>("-1").unwrap(), PlayerColor::Grey);
    }
}
