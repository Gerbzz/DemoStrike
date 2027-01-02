//! Shared domain enums, DTOs, and error types for `node::database::part_3`.
//! Mirrors `@akiver/cs-demo-analyzer` and `csdm/common/types/*`.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;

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

    pub fn from_db_str(s: &str) -> Option<Self> {
        match s {
            "CSGO" => Some(Self::Csgo),
            "CS2" => Some(Self::Cs2),
            "CS2 LT" => Some(Self::Cs2Lt),
            _ => None,
        }
    }
}

impl fmt::Display for Game {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Demo recording source platform (`DemoSource`).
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

/// Demo recording perspective (`DemoType`).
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

/// Game mode string values (`GameMode`).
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
    pub const fn as_str(self) -> &'static str {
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

/// Ranking filter (`csdm/common/types/ranking-filter.ts`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum RankingFilter {
    #[default]
    All,
    Ranked,
    Unranked,
}

/// Counter-Strike team number (`TeamNumber`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(i16)]
pub enum TeamNumber {
    Unassigned = 0,
    Spectator = 1,
    T = 2,
    Ct = 3,
}

impl TeamNumber {
    pub const fn as_i16(self) -> i16 {
        self as i16
    }

    pub const fn from_i64(value: i64) -> Self {
        match value {
            1 => Self::Spectator,
            2 => Self::T,
            3 => Self::Ct,
            _ => Self::Unassigned,
        }
    }
}

/// Match team letter (`TeamLetter`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TeamLetter {
    #[serde(rename = "A")]
    A,
    #[serde(rename = "B")]
    B,
}

impl TeamLetter {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::A => "A",
            Self::B => "B",
        }
    }
}

/// Weapon category (`WeaponType`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WeaponType {
    Unknown,
    Pistol,
    #[serde(rename = "smg")]
    Smg,
    Shotgun,
    Rifle,
    Sniper,
    MachineGun,
    Grenade,
    Equipment,
    Melee,
    World,
}

impl WeaponType {
    pub const fn as_str(self) -> &'static str {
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

/// Counter-Strike weapon name (`WeaponName`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct WeaponName(pub String);

impl WeaponName {
    pub const UNKNOWN: &'static str = "Unknown";
    pub const AK47: &'static str = "AK-47";
    pub const AUG: &'static str = "AUG";
    pub const AWP: &'static str = "AWP";
    pub const CZ75: &'static str = "CZ75 Auto";
    pub const FAMAS: &'static str = "FAMAS";
    pub const FLASHBANG: &'static str = "Flashbang";
    pub const GALIL_AR: &'static str = "Galil AR";
    pub const GLOCK: &'static str = "Glock-18";
    pub const HE_GRENADE: &'static str = "HE Grenade";
    pub const M249: &'static str = "M249";
    pub const M4A1: &'static str = "M4A1";
    pub const M4A4: &'static str = "M4A4";
    pub const MAC10: &'static str = "MAC-10";
    pub const MP5: &'static str = "MP5-SD";
    pub const MP7: &'static str = "MP7";
    pub const MP9: &'static str = "MP9";
    pub const NEGEV: &'static str = "Negev";
    pub const P90: &'static str = "P90";
    pub const PP_BIZON: &'static str = "PP-Bizon";
    pub const SG553: &'static str = "SG 553";
    pub const SMOKE: &'static str = "Smoke Grenade";
    pub const UMP45: &'static str = "UMP-45";

    pub fn new(name: impl Into<String>) -> Self {
        Self(name.into())
    }

    pub fn unknown() -> Self {
        Self(Self::UNKNOWN.to_owned())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Exact list of spray-tracked weapon names from `common/spray-control/spray-weapons.ts`.
    pub const fn spray_weapon_names() -> &'static [&'static str] {
        &[
            Self::AK47,
            Self::M4A4,
            Self::M4A1,
            Self::GALIL_AR,
            Self::FAMAS,
            Self::AUG,
            Self::SG553,
            Self::MAC10,
            Self::MP9,
            Self::MP7,
            Self::MP5,
            Self::UMP45,
            Self::P90,
            Self::PP_BIZON,
            Self::M249,
            Self::NEGEV,
            Self::CZ75,
        ]
    }
}

/// Round economy classification (`EconomyType`).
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

impl EconomyType {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pistol => "pistol",
            Self::Eco => "eco",
            Self::Semi => "semi",
            Self::ForceBuy => "force-buy",
            Self::Full => "full",
        }
    }

    pub fn from_db_str(s: &str) -> Option<Self> {
        match s {
            "pistol" => Some(Self::Pistol),
            "eco" => Some(Self::Eco),
            "semi" => Some(Self::Semi),
            "force-buy" => Some(Self::ForceBuy),
            "full" => Some(Self::Full),
            _ => None,
        }
    }
}

/// Steam economy ban status (`node/steam-web-api/steam-constants.ts`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum EconomyBan {
    #[default]
    None,
    Probation,
    Banned,
}

impl EconomyBan {
    pub fn from_db_str(s: &str) -> Self {
        match s {
            "probation" => Self::Probation,
            "banned" => Self::Banned,
            _ => Self::None,
        }
    }
}

/// Competitive matchmaking rank (`0..=18`).
pub type CompetitiveRank = i32;
pub const COMPETITIVE_RANK_UNKNOWN: CompetitiveRank = 0;
pub const COMPETITIVE_RANK_GLOBAL_ELITE: CompetitiveRank = 18;

/// CS2 Premier rating (`> 18` when ranked).
pub type PremierRank = i32;
/// Either competitive or Premier rank.
pub type Rank = i32;

/// Radar level selector (`ui/maps/radar-level.ts`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RadarLevel {
    Upper,
    Lower,
}

/// Primary key ID representing PostgreSQL `bigserial` / `int8` (`ColumnID = number | string`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ColumnId {
    Number(i64),
    Text(String),
}

impl From<i64> for ColumnId {
    fn from(v: i64) -> Self {
        Self::Number(v)
    }
}

impl From<String> for ColumnId {
    fn from(v: String) -> Self {
        Self::Text(v)
    }
}

/// 2D radar coordinate (`common/types/point.ts`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

/// Player blind domain DTO (`common/types/player-blind.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerBlind {
    pub id: ColumnId,
    pub match_checksum: String,
    pub tick: i32,
    pub round_number: i32,
    pub duration: f64,
    pub flashed_name: String,
    pub flashed_steam_id: String,
    pub flashed_side: TeamNumber,
    pub is_flashed_controlling_bot: bool,
    pub flasher_name: String,
    pub flasher_steam_id: String,
    pub flasher_side: TeamNumber,
    pub is_flasher_controlling_bot: bool,
}

/// Grenade buy domain DTO (`common/types/grenade-buy.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GrenadeBuy {
    pub player_steam_id: String,
    pub weapon_name: WeaponName,
    pub weapon_unique_id: String,
}

/// Player economy domain DTO (`common/types/player-economy.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerEconomy {
    pub id: ColumnId,
    pub match_checksum: String,
    pub round_number: i32,
    pub player_steam_id: String,
    pub player_name: String,
    pub player_side: TeamNumber,
    pub start_money: i32,
    pub money_spent: i32,
    pub equipment_value: i32,
    #[serde(rename = "type")]
    pub economy_type: EconomyType,
}

/// Decoded player movement sample (`common/types/player-movement.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerMovement {
    pub tick: i32,
    pub player_steam_id: String,
    pub player_name: String,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub yaw: f32,
    pub flash_duration_remaining: f32,
    pub is_ducking: bool,
    pub is_airborne: bool,
}

/// Decoded player discrete state change (`common/types/player-state.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerState {
    pub tick: i32,
    pub player_steam_id: String,
    pub player_name: String,
    pub is_alive: bool,
    pub side: TeamNumber,
    pub money: i32,
    pub health: i32,
    pub armor: i32,
    pub has_helmet: bool,
    pub has_bomb: bool,
    pub has_defuse_kit: bool,
    pub is_scoping: bool,
    pub is_defusing: bool,
    pub is_planting: bool,
    pub is_grabbing_hostage: bool,
    pub active_weapon_name: WeaponName,
    pub equipments: String,
    pub grenades: String,
    pub pistols: String,
    pub smgs: String,
    pub rifles: String,
    pub heavy: String,
}

/// Combined movement and state timeline for a player in one round (`common/types/player-timeline.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerTimeline {
    pub movements: Vec<PlayerMovement>,
    pub states: Vec<PlayerState>,
}

/// Clutch row mapped to domain DTO (`common/types/clutch.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Clutch {
    pub id: ColumnId,
    pub match_checksum: String,
    pub round_number: i32,
    pub tick: i32,
    pub opponent_count: i32,
    pub side: TeamNumber,
    pub won: bool,
    pub clutcher_steam_id: String,
    pub clutcher_name: String,
    pub has_clutcher_survived: bool,
    pub clutcher_kill_count: i32,
}

/// Recent match summary (`common/types/last-match.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LastMatch {
    pub checksum: String,
    pub game: Game,
    pub date: String,
    pub score_team_a: i32,
    pub score_team_b: i32,
    pub map_name: String,
    pub winner_name: String,
    pub focus_team_name: String,
}

/// Per-map aggregate stats (`common/types/map-stats.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MapStats {
    pub map_name: String,
    pub match_count: i64,
    pub win_count: i64,
    pub lost_count: i64,
    pub tied_count: i64,
    pub round_count: i64,
    pub round_count_as_t: i64,
    pub round_count_as_ct: i64,
    pub round_win_count: i64,
    pub round_lost_count: i64,
    pub round_win_count_as_ct: i64,
    pub round_win_count_as_t: i64,
    pub kill_death_ratio: f64,
    pub average_damages_per_round: f64,
    pub kast: f64,
    pub headshot_percentage: f64,
}

/// Chart time-series data point (`common/types/charts/player-charts-data.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerChartsData {
    pub headshot_percentage: f64,
    pub kill_death_ratio: f64,
    pub average_damage_per_round: f64,
    pub clutch_won_percentage: f64,
    pub match_date: String,
}

/// Competitive rank transition record (`common/types/charts/competitive-rank-history.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompetitiveRankHistory {
    pub match_date: String,
    pub old_rank: CompetitiveRank,
    pub rank: CompetitiveRank,
    pub win_count: i32,
}

/// Premier rating history record (`common/types/charts/premier-rank-history.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PremierRankHistory {
    pub match_date: String,
    pub rank: PremierRank,
    pub win_count: i32,
}

/// Match table player summary (`common/types/match-table.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchTablePlayer {
    pub steam_id: String,
    pub name: String,
    pub team_name: String,
}

/// Match table row DTO (`common/types/match-table.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchTable {
    pub checksum: String,
    pub game: Game,
    pub map_name: String,
    pub date: String,
    pub banned_player_count: i32,
    pub team_a_name: String,
    pub team_b_name: String,
    pub team_a_score: i32,
    pub team_b_score: i32,
    pub players: Vec<MatchTablePlayer>,
}

/// Opening duel stats for one side (`fetch-player-opening-duels-stats.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerOpeningDuelsStats {
    pub success_percentage: f64,
    pub trade_percentage: f64,
    pub best_weapon: WeaponName,
}

impl Default for PlayerOpeningDuelsStats {
    fn default() -> Self {
        Self {
            success_percentage: 0.0,
            trade_percentage: 0.0,
            best_weapon: WeaponName::unknown(),
        }
    }
}

/// Per-side opening duel breakdown.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerOpeningDuelsStatsPerSide {
    pub ct: PlayerOpeningDuelsStats,
    pub t: PlayerOpeningDuelsStats,
    pub all: PlayerOpeningDuelsStats,
}

/// Player utility statistics (`fetch-players-utility-stats.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerUtilityStats {
    pub steam_id: String,
    pub average_blind_time: f64,
    pub average_enemies_flashed: f64,
    pub average_he_grenade_damage: f64,
    pub average_smokes_thrown_per_match: f64,
}

impl PlayerUtilityStats {
    pub fn zero(steam_id: impl Into<String>) -> Self {
        Self {
            steam_id: steam_id.into(),
            average_blind_time: 0.0,
            average_enemies_flashed: 0.0,
            average_he_grenade_damage: 0.0,
            average_smokes_thrown_per_match: 0.0,
        }
    }
}

/// Player round count statistics (`fetch-players-round-count-stats.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerRoundCountStats {
    pub steam_id: String,
    pub total_count: i64,
    pub round_count_as_ct: i64,
    pub round_count_as_t: i64,
}

impl PlayerRoundCountStats {
    pub fn zero(steam_id: impl Into<String>) -> Self {
        Self {
            steam_id: steam_id.into(),
            total_count: 0,
            round_count_as_ct: 0,
            round_count_as_t: 0,
        }
    }
}

/// Player aggregate DTO (`common/types/player.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Player {
    pub steam_id: String,
    pub name: String,
    pub avatar: Option<String>,
    pub match_count: i64,
    pub premier_rank: PremierRank,
    pub competitive_rank: CompetitiveRank,
    pub comment: String,
    pub lost_match_count: i64,
    pub tied_match_count: i64,
    pub won_match_count: i64,
    pub round_count: i64,
    pub round_count_as_ct: i64,
    pub round_count_as_t: i64,
    pub kill_count: i64,
    pub death_count: i64,
    pub assist_count: i64,
    pub damage_health: i64,
    pub damage_armor: i64,
    pub average_damage_per_round: f64,
    pub average_kills_per_round: f64,
    pub average_deaths_per_round: f64,
    pub average_utility_damage_per_round: f64,
    pub headshot_count: i64,
    pub headshot_percentage: f64,
    pub mvp_count: i64,
    pub first_kill_count: i64,
    pub first_death_count: i64,
    pub bomb_planted_count: i64,
    pub bomb_defused_count: i64,
    pub kill_death_ratio: f64,
    pub kast: f64,
    pub utility_damage: i64,
    pub trade_kill_count: i64,
    pub trade_death_count: i64,
    pub first_trade_kill_count: i64,
    pub first_trade_death_count: i64,
    pub one_kill_count: i64,
    pub two_kill_count: i64,
    pub three_kill_count: i64,
    pub four_kill_count: i64,
    pub five_kill_count: i64,
    pub collateral_kill_count: i64,
    pub wallbang_kill_count: i64,
    pub hostage_rescued_count: i64,
    pub hltv_rating: f64,
    pub hltv_rating_2: f64,
    pub wins_count: i32,
    pub last_ban_date: Option<String>,
    pub vac_ban_count: i32,
    pub game_ban_count: i32,
    pub is_community_banned: bool,
    pub economy_ban: EconomyBan,
    pub has_private_profile: bool,
    pub inspect_weapon_count: i64,
    pub average_time_to_damage: Option<f64>,
    pub average_time_to_kill: Option<f64>,
    pub death_while_inspecting_weapon_count: i64,
    pub opening_duels_stats: PlayerOpeningDuelsStats,
    pub average_blind_time: f64,
    pub average_enemies_flashed: f64,
    pub average_he_grenade_damage: f64,
    pub average_smokes_thrown_per_match: f64,
}

/// Complete player profile DTO (`common/types/player-profile.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerProfile {
    #[serde(flatten)]
    pub player: Player,
    pub clutches: Vec<Clutch>,
    pub enemy_count_per_rank: BTreeMap<Rank, i64>,
    pub competitive_rank_history: Vec<CompetitiveRankHistory>,
    pub premier_rank_history: Vec<PremierRankHistory>,
    pub maps_stats: Vec<MapStats>,
    pub last_matches: Vec<LastMatch>,
    pub matches: Vec<MatchTable>,
    pub charts_data: Vec<PlayerChartsData>,
    pub tag_ids: Vec<String>,
}

/// Default map `threshold_z` seed entry for migration v3.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MapThresholdSeed {
    pub name: &'static str,
    pub threshold_z: i32,
}

/// Default map `threshold_z` entries mirroring `node/database/maps/default-maps.mts`.
pub const DEFAULT_MAP_THRESHOLDS: &[MapThresholdSeed] = &[
    MapThresholdSeed { name: "cs_militia", threshold_z: 25 },
    MapThresholdSeed { name: "de_boulder", threshold_z: 62 },
    MapThresholdSeed { name: "de_nuke", threshold_z: -495 },
    MapThresholdSeed { name: "de_palais", threshold_z: 103 },
    MapThresholdSeed { name: "de_thera", threshold_z: -4 },
    MapThresholdSeed { name: "de_vertigo", threshold_z: 11700 },
];
