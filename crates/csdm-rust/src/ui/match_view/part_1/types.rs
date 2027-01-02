//! Self-contained domain types and pure math/formatting helpers for `ui/match` (part 1).

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Error type for pure-Rust match view operations.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum MatchViewError {
    #[error("match checksum not provided in URL")]
    MissingChecksum,
    #[error("unsupported map for radar rendering")]
    UnsupportedMap,
    #[error("invalid tick value: {0}")]
    InvalidTick(String),
    #[error("unknown economy type: {0}")]
    UnknownEconomyType(String),
    #[error("unknown team number: {0}")]
    UnknownTeamNumber(i32),
}

/// CS game identifier matching upstream `Game`.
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
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::CSGO => "CSGO",
            Self::CS2 => "CS2",
            Self::CS2LT => "CS2 LT",
        }
    }
}

/// Demo source matching upstream `DemoSource`.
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

/// Demo type matching upstream `DemoType`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DemoType {
    #[serde(rename = "POV")]
    POV,
    #[serde(rename = "GOTV")]
    GOTV,
}

/// Team side integer enum matching upstream `TeamNumber`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[repr(i32)]
pub enum TeamNumber {
    UNASSIGNED = 0,
    SPECTATOR = 1,
    T = 2,
    CT = 3,
}

impl TeamNumber {
    pub const fn as_i32(self) -> i32 {
        self as i32
    }
}

/// Team letter matching upstream `TeamLetter`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TeamLetter {
    #[serde(rename = "A")]
    A,
    #[serde(rename = "B")]
    B,
}

/// Grenade name matching upstream `GrenadeName`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GrenadeName {
    #[serde(rename = "Smoke Grenade")]
    Smoke,
    #[serde(rename = "Flashbang")]
    Flashbang,
    #[serde(rename = "HE Grenade")]
    HE,
    #[serde(rename = "Decoy Grenade")]
    Decoy,
    #[serde(rename = "Molotov")]
    Molotov,
    #[serde(rename = "Incendiary Grenade")]
    Incendiary,
}

impl GrenadeName {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Smoke => "Smoke Grenade",
            Self::Flashbang => "Flashbang",
            Self::HE => "HE Grenade",
            Self::Decoy => "Decoy Grenade",
            Self::Molotov => "Molotov",
            Self::Incendiary => "Incendiary Grenade",
        }
    }

    pub const fn as_weapon_name(self) -> WeaponName {
        match self {
            Self::Smoke => WeaponName::Smoke,
            Self::Flashbang => WeaponName::Flashbang,
            Self::HE => WeaponName::HEGrenade,
            Self::Decoy => WeaponName::Decoy,
            Self::Molotov => WeaponName::Molotov,
            Self::Incendiary => WeaponName::Incendiary,
        }
    }
}

/// Weapon name matching upstream `WeaponName`.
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

impl From<GrenadeName> for WeaponName {
    fn from(value: GrenadeName) -> Self {
        value.as_weapon_name()
    }
}

/// Economy type matching upstream `EconomyType`.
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

/// Round end reason matching upstream `RoundEndReason`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(i32)]
pub enum RoundEndReason {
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
}

/// Player color matching upstream `PlayerColor`.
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

/// Async request status matching upstream `Status`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Status {
    #[serde(rename = "idle")]
    Idle,
    #[serde(rename = "loading")]
    Loading,
    #[serde(rename = "success")]
    Success,
    #[serde(rename = "error")]
    Error,
}

/// Error code subset used by match loader and entity state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(i32)]
pub enum ErrorCode {
    UnknownError = 1,
    NetworkError = 2,
    RoundNotFound = 403,
    DemoNotFound = 404,
    MatchNotFound = 405,
    PlayerNotFound = 406,
    CounterStrikeExecutableNotFound = 407,
    NoKillsFound = 408,
    NoDeathsFound = 409,
    FileNotFound = 410,
}

/// Heatmap event matching upstream `HeatmapEvent`.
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

/// Bomb plant phase matching upstream `BombPlantPhase`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BombPlantPhase {
    #[serde(rename = "pre-plant")]
    PrePlant,
    #[serde(rename = "post-plant")]
    PostPlant,
}

/// Opening duel result matching upstream `OpeningDuelResult`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum OpeningDuelResult {
    #[serde(rename = "won")]
    Won,
    #[serde(rename = "lost")]
    Lost,
}

/// Radar level matching upstream `RadarLevel`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RadarLevel {
    #[serde(rename = "upper")]
    Upper,
    #[serde(rename = "lower")]
    Lower,
}

/// Persisted table name matching upstream `TableName`.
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

/// Route path constants matching upstream `ui/routes-paths.ts`.
pub struct RoutePath;

impl RoutePath {
    pub const MATCHES: &'static str = "/matches";
    pub const MATCH_HEATMAP: &'static str = "heatmap";
    pub const MATCH_ROUNDS: &'static str = "rounds";
    pub const MATCH_PLAYERS: &'static str = "players";
    pub const MATCH_WEAPONS: &'static str = "weapons";
    pub const MATCH_DUELS: &'static str = "duels";
    pub const MATCH_OPENING_DUELS_STATS: &'static str = "opening-duels-stats";
    pub const MATCH_OPENING_DUELS_MAP: &'static str = "opening-duels-map";
    pub const MATCH_GRENADES: &'static str = "grenades";
    pub const MATCH_GRENADES_FINDER: &'static str = "finder";
    pub const MATCH_2D_VIEWER: &'static str = "viewer-2d";
    pub const MATCH_VIDEO: &'static str = "video";
    pub const MATCH_CHAT: &'static str = "chat";
    pub const MATCH_ECONOMY: &'static str = "economy";
}

pub fn build_match_path(checksum: &str) -> String {
    format!("{}/{}", RoutePath::MATCHES, checksum)
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Coordinates {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HeatmapTimeRange {
    pub start_seconds: f64,
    pub end_seconds: Option<f64>,
}

impl Default for HeatmapTimeRange {
    fn default() -> Self {
        Self {
            start_seconds: 0.0,
            end_seconds: None,
        }
    }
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

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PartialMatchHeatmapFilter {
    pub event: Option<HeatmapEvent>,
    pub rounds: Option<Vec<i32>>,
    pub sides: Option<Vec<TeamNumber>>,
    pub team_names: Option<Vec<String>>,
    pub steam_ids: Option<Vec<String>>,
    pub radar_level: Option<RadarLevel>,
    pub threshold_z: Option<Option<f64>>,
    pub time_range: Option<HeatmapTimeRange>,
    pub plant_phase: Option<Option<BombPlantPhase>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Round {
    pub id: String,
    pub match_checksum: String,
    pub number: i32,
    pub start_tick: i64,
    pub freezetime_end_tick: i64,
    pub end_tick: i64,
    pub end_officially_tick: i64,
    pub team_a_score: i32,
    pub team_b_score: i32,
    pub team_a_side: TeamNumber,
    pub team_b_side: TeamNumber,
    pub team_a_start_money: i64,
    pub team_b_start_money: i64,
    pub team_a_money_spent: i64,
    pub team_b_money_spent: i64,
    pub team_a_equipment_value: i64,
    pub team_b_equipment_value: i64,
    pub team_a_economy_type: EconomyType,
    pub team_b_economy_type: EconomyType,
    pub duration: f64,
    pub end_reason: RoundEndReason,
    pub winner_team_name: String,
    pub winner_side: TeamNumber,
    pub tag_ids: Vec<String>,
    pub comment: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchPlayer {
    pub steam_id: String,
    pub name: String,
    pub team_name: String,
    pub avatar: Option<String>,
    pub last_ban_date: Option<String>,
    pub color: PlayerColor,
    pub tag_ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Kill {
    pub id: String,
    pub match_checksum: String,
    pub tick: i64,
    pub round_number: i32,
    pub killer_steam_id: String,
    pub killer_name: String,
    pub killer_side: TeamNumber,
    pub killer_team_name: String,
    pub killer_x: f64,
    pub killer_y: f64,
    pub killer_z: f64,
    pub is_killer_controlling_bot: bool,
    pub victim_steam_id: String,
    pub victim_name: String,
    pub victim_side: TeamNumber,
    pub victim_team_name: String,
    pub victim_x: f64,
    pub victim_y: f64,
    pub victim_z: f64,
    pub assister_steam_id: String,
    pub assister_name: String,
    pub weapon_name: WeaponName,
    pub time_to_kill: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Damage {
    pub id: String,
    pub match_checksum: String,
    pub tick: i64,
    pub round_number: i32,
    pub health_damage: i64,
    pub weapon_name: WeaponName,
    pub attacker_steam_id: String,
    pub attacker_side: TeamNumber,
    pub is_attacker_controlling_bot: bool,
    pub victim_steam_id: String,
    pub victim_side: TeamNumber,
    pub weapon_unique_id: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Shot {
    pub id: String,
    pub match_checksum: String,
    pub tick: i64,
    pub round_number: i32,
    pub weapon_name: WeaponName,
    pub weapon_id: String,
    pub projectile_id: String,
    pub player_steam_id: String,
    pub is_player_controlling_bot: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerBlind {
    pub id: String,
    pub match_checksum: String,
    pub tick: i64,
    pub round_number: i32,
    pub duration: f64,
    pub flasher_steam_id: String,
    pub flasher_side: TeamNumber,
    pub is_flasher_controlling_bot: bool,
    pub flashed_steam_id: String,
    pub flashed_side: TeamNumber,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GrenadeBuy {
    pub player_steam_id: String,
    pub weapon_name: WeaponName,
    pub weapon_unique_id: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GrenadeThrow {
    pub id: String,
    pub tick: i64,
    pub round_number: i32,
    pub projectile_id: String,
    pub grenade_name: GrenadeName,
    pub positions: Vec<Coordinates>,
    pub thrower_steam_id: String,
    pub thrower_name: String,
    pub thrower_side: TeamNumber,
    pub thrower_velocity_x: f64,
    pub thrower_velocity_y: f64,
    pub thrower_velocity_z: f64,
    pub thrower_yaw: f64,
    pub thrower_pitch: f64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatMessage {
    pub id: String,
    pub match_checksum: String,
    pub tick: i64,
    pub round_number: i32,
    pub message: String,
    pub sender_is_alive: bool,
    pub sender_side: TeamNumber,
    pub sender_steam_id: String,
    pub sender_name: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BombPlanted {
    pub id: String,
    pub match_checksum: String,
    pub tick: i64,
    pub round_number: i32,
    pub site: String,
    pub planter_steam_id: String,
    pub planter_name: String,
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamEconomyStats {
    pub team_name: String,
    pub pistol_count: i32,
    pub pistol_won_count: i32,
    pub pistol_lost_count: i32,
    pub pistol_won_as_ct_count: i32,
    pub pistol_lost_as_ct_count: i32,
    pub pistol_won_as_t_count: i32,
    pub pistol_lost_as_t_count: i32,
    pub eco_count: i32,
    pub eco_won_count: i32,
    pub eco_lost_count: i32,
    pub eco_won_as_ct_count: i32,
    pub eco_lost_as_ct_count: i32,
    pub eco_won_as_t_count: i32,
    pub eco_lost_as_t_count: i32,
    pub semi_count: i32,
    pub semi_won_count: i32,
    pub semi_lost_count: i32,
    pub semi_won_as_ct_count: i32,
    pub semi_lost_as_ct_count: i32,
    pub semi_won_as_t_count: i32,
    pub semi_lost_as_t_count: i32,
    pub force_buy_count: i32,
    pub force_buy_won_count: i32,
    pub force_buy_lost_count: i32,
    pub force_buy_won_as_ct_count: i32,
    pub force_buy_lost_as_ct_count: i32,
    pub force_buy_won_as_t_count: i32,
    pub force_buy_lost_as_t_count: i32,
    pub full_count: i32,
    pub full_won_count: i32,
    pub full_lost_count: i32,
    pub full_won_as_ct_count: i32,
    pub full_lost_as_ct_count: i32,
    pub full_won_as_t_count: i32,
    pub full_lost_as_t_count: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DuelMatrixRow {
    pub killer_steam_id: String,
    pub killer_name: String,
    pub killer_team_side: TeamNumber,
    pub victim_steam_id: String,
    pub victim_name: String,
    pub victim_team_side: TeamNumber,
    pub kill_count: i32,
    pub death_count: i32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FlashbangMatrixRow {
    pub flasher_steam_id: String,
    pub flasher_name: String,
    pub flasher_team_side: TeamNumber,
    pub flashed_steam_id: String,
    pub flashed_name: String,
    pub flashed_team_side: TeamNumber,
    pub duration: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameMap {
    pub id: String,
    pub name: String,
    pub game: Game,
    pub pos_x: f64,
    pub pos_y: f64,
    pub threshold_z: f64,
    pub scale: f64,
    pub radar_size: i32,
    pub radar_file_path: Option<String>,
    pub lower_radar_file_path: Option<String>,
    pub thumbnail_file_path: Option<String>,
}

/// Subset of upstream `Match` consumed across all 91 files in `ui_match_part_1`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchData {
    pub checksum: String,
    pub demo_file_path: String,
    pub game: Game,
    pub name: String,
    pub source: DemoSource,
    #[serde(rename = "type")]
    pub demo_type: DemoType,
    pub tickrate: f64,
    pub map_name: String,
    pub players: Vec<MatchPlayer>,
    pub rounds: Vec<Round>,
    pub kills: Vec<Kill>,
    pub blinds: Vec<PlayerBlind>,
    pub shots: Vec<Shot>,
    pub damages: Vec<Damage>,
    pub bombs_planted: Vec<BombPlanted>,
    pub chat_messages: Vec<ChatMessage>,
    pub grenade_buys: Vec<GrenadeBuy>,
    pub team_a: Team,
    pub team_b: Team,
    pub comment: String,
    pub tag_ids: Vec<String>,
    pub share_code: String,
    pub teams_economy_stats: Vec<TeamEconomyStats>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SelectOption<T> {
    pub value: T,
    pub label: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SortDirection {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    Desc,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SortedColumn {
    pub id: String,
    pub direction: SortDirection,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ColumnDef {
    pub id: String,
    pub accessor: String,
    pub header_text: String,
    pub header_tooltip: String,
    pub width: u32,
    pub max_width: u32,
    pub text_align: Option<String>,
    pub formatter_id: Option<String>,
    pub sort_function_id: Option<String>,
    pub cell_renderer_id: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rgb(pub u8, pub u8, pub u8);

impl Rgb {
    pub fn to_css_rgb(self) -> String {
        format!("rgb({},{},{})", self.0, self.1, self.2)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChartColors {
    pub team_a: String,
    pub team_b: String,
    pub legend_text_color: String,
    pub tooltip_background_color: String,
    pub tooltip_border_color: String,
    pub tooltip_text_color: String,
    pub axis_color: String,
}

impl Default for ChartColors {
    fn default() -> Self {
        Self {
            team_a: "#378ef0".to_string(),
            team_b: "#f29423".to_string(),
            legend_text_color: "#e2e8f0".to_string(),
            tooltip_background_color: "#1e293b".to_string(),
            tooltip_border_color: "#334155".to_string(),
            tooltip_text_color: "#f8fafc".to_string(),
            axis_color: "#94a3b8".to_string(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WatchDemoPayload {
    pub demo_path: String,
    pub start_tick: i64,
    pub focus_steam_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AddToVideoSequencesPayload {
    pub start_tick: i64,
    pub end_tick: i64,
    pub player_focus_steam_id: String,
    pub player_focus_name: String,
}

/// Faithful port of `common/math/round-number.ts`.
pub fn round_number(number: f64, places: Option<i32>) -> f64 {
    if number.is_nan() {
        return 0.0;
    }

    match places {
        None | Some(..=0) => js_round(number),
        Some(p) => {
            let precision = 10_f64.powi(p);
            js_round((number + f64::EPSILON) * precision) / precision
        }
    }
}

/// Matches JS `Math.round` (half toward +infinity) instead of Rust half-away-from-zero.
pub fn js_round(x: f64) -> f64 {
    (x + 0.5).floor()
}

/// Faithful port of `common/math/round-number-percentage.ts`.
pub fn round_number_percentage(number: f64, places: Option<i32>) -> f64 {
    if number.is_nan() {
        return 0.0;
    }

    round_number(number * 100.0, places)
}

/// Faithful port of `common/math/sum-by.ts`.
pub fn sum_by<T, F>(items: &[T], get_value: F) -> f64
where
    F: Fn(&T) -> f64,
{
    items.iter().fold(0.0, |total, item| total + get_value(item))
}

/// Faithful port of `common/counter-strike/is-defuse-map-from-name.ts`.
pub fn is_defuse_map_from_name(map_name: &str) -> bool {
    map_name.starts_with("de_")
}

/// Faithful port of `hexToRgb` in `ui/shared/colors.ts`.
pub fn hex_to_rgb(hex: &str) -> Option<Rgb> {
    let stripped = hex.strip_prefix('#')?;
    if stripped.len() < 6 {
        return None;
    }
    let r = u8::from_str_radix(&stripped[0..2], 16).ok()?;
    let g = u8::from_str_radix(&stripped[2..4], 16).ok()?;
    let b = u8::from_str_radix(&stripped[4..6], 16).ok()?;
    Some(Rgb(r, g, b))
}

/// Faithful port of `getColorAtPercentage` in `ui/shared/colors.ts`.
pub fn get_color_at_percentage(start_color: Rgb, end_color: Rgb, percentage: f64) -> String {
    let lerp = |s: u8, e: u8| -> i32 {
        let val = f64::from(s) + (f64::from(e) - f64::from(s)) * (percentage / 100.0);
        val.floor() as i32
    };
    format!(
        "rgb({},{},{})",
        lerp(start_color.0, end_color.0),
        lerp(start_color.1, end_color.1),
        lerp(start_color.2, end_color.2),
    )
}

/// Faithful port of `ui/shared/format-milliseconds-to-timer.ts`.
pub fn format_milliseconds_to_timer(milliseconds: f64) -> String {
    if milliseconds < 0.0 || milliseconds.is_nan() {
        return "00:00".to_string();
    }

    let seconds = ((milliseconds / 1000.0) % 60.0).floor() as i64;
    let minutes = ((milliseconds / (1000.0 * 60.0)) % 60.0).floor() as i64;
    format!("{minutes:02}:{seconds:02}")
}

/// Faithful port of `ui/components/heatmap/clamp-heatmap-time-range.ts`.
pub fn clamp_heatmap_time_range(time_range: HeatmapTimeRange, max_seconds: f64) -> HeatmapTimeRange {
    let end_seconds = match time_range.end_seconds {
        Some(end) if end < max_seconds => Some(end),
        _ => None,
    };
    let upper = end_seconds.unwrap_or(max_seconds);
    let start_seconds = time_range.start_seconds.min(upper).max(0.0);
    HeatmapTimeRange {
        start_seconds,
        end_seconds,
    }
}

/// Faithful port of `ui/styles/get-team-color.ts`.
pub const fn get_team_color(team_number: TeamNumber) -> &'static str {
    match team_number {
        TeamNumber::CT => "#378ef0",
        _ => "#f29423",
    }
}

/// Faithful port of `ui/hooks/use-translate-team-number.ts`.
pub const fn translate_team_number(team_number: TeamNumber) -> &'static str {
    match team_number {
        TeamNumber::CT => "CT",
        TeamNumber::T => "T",
        TeamNumber::SPECTATOR => "SPEC",
        TeamNumber::UNASSIGNED => "Unassigned",
    }
}

/// Faithful port of `ui/hooks/use-format-time-to-damage.ts` (en-US formatting).
pub fn format_time_to_damage(milliseconds: Option<f64>, show_unit: bool) -> String {
    match milliseconds {
        None => "-".to_string(),
        Some(ms) => {
            let rounded = ms.round() as i64;
            if show_unit {
                format!("{rounded} ms")
            } else {
                rounded.to_string()
            }
        }
    }
}

/// Faithful port of `ui/components/table/nullable-number-sort-function.ts`.
/// Null values (`None`) are always placed last regardless of sort direction.
pub fn compare_nullable_f64(
    a: Option<f64>,
    b: Option<f64>,
    direction: SortDirection,
) -> std::cmp::Ordering {
    match (a, b) {
        (None, None) => std::cmp::Ordering::Equal,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (Some(_), None) => std::cmp::Ordering::Less,
        (Some(va), Some(vb)) => {
            let ord = va.total_cmp(&vb);
            match direction {
                SortDirection::Asc => ord,
                SortDirection::Desc => ord.reverse(),
            }
        }
    }
}

/// Faithful port of `isCounterStrikeStartable` in `ui/hooks/use-counter-strike.tsx`.
pub const fn is_counter_strike_startable(game: Game, is_mac: bool) -> bool {
    if is_mac {
        matches!(game, Game::CSGO)
    } else {
        true
    }
}

/// Formats integer dollar amounts with commas (matching USD currency formatting).
pub fn format_money_usd(amount: i64) -> String {
    let abs = amount.unsigned_abs();
    let s = abs.to_string();
    let mut out = String::with_capacity(s.len() + s.len() / 3 + 2);
    if amount < 0 {
        out.push('-');
    }
    out.push('$');
    for (idx, ch) in s.chars().enumerate() {
        let remaining = s.len() - idx;
        if idx > 0 && remaining % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

/// Formats the current UTC timestamp in milliseconds for export filenames.
pub fn current_timestamp_millis() -> i64 {
    chrono::Utc::now().timestamp_millis()
}
