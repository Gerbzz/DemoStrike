// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/postgresql-error-code.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/reset-database.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/schema.ts

use chrono::{DateTime, SecondsFormat, Utc};
use serde::{Deserialize, Serialize};
use super::sql_builder::BuiltQuery;

/// Formats a UTC timestamp as JavaScript `Date.prototype.toISOString()`.
pub fn format_iso_millis(dt: &DateTime<Utc>) -> String {
    dt.to_rfc3339_opts(SecondsFormat::Millis, true)
}

/// Primary key column ID (`BIGSERIAL` / `int8`) serialized as either integer or string.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ColumnId {
    Number(i64),
    String(String),
}

impl ColumnId {
    pub fn as_string(&self) -> String {
        match self {
            Self::Number(n) => n.to_string(),
            Self::String(s) => s.clone(),
        }
    }
}

impl From<i64> for ColumnId {
    fn from(n: i64) -> Self {
        Self::Number(n)
    }
}

impl From<String> for ColumnId {
    fn from(s: String) -> Self {
        Self::String(s)
    }
}

impl From<&str> for ColumnId {
    fn from(s: &str) -> Self {
        Self::String(s.to_owned())
    }
}

/// PostgreSQL error codes used by the database layer (`postgresql-error-code.ts`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PostgresqlErrorCode {
    #[serde(rename = "23505")]
    UniqueViolation,
    #[serde(rename = "42P01")]
    UndefinedTable,
    #[serde(rename = "42P04")]
    DuplicateDatabase,
}

impl PostgresqlErrorCode {
    pub const UNIQUE_VIOLATION: &'static str = "23505";
    pub const UNDEFINED_TABLE: &'static str = "42P01";
    pub const DUPLICATE_DATABASE: &'static str = "42P04";

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::UniqueViolation => Self::UNIQUE_VIOLATION,
            Self::UndefinedTable => Self::UNDEFINED_TABLE,
            Self::DuplicateDatabase => Self::DUPLICATE_DATABASE,
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        match code {
            Self::UNIQUE_VIOLATION => Some(Self::UniqueViolation),
            Self::UNDEFINED_TABLE => Some(Self::UndefinedTable),
            Self::DUPLICATE_DATABASE => Some(Self::DuplicateDatabase),
            _ => None,
        }
    }
}

/// SQL statements executed by `resetDatabase` (`reset-database.ts`).
pub fn reset_database_queries() -> [BuiltQuery; 3] {
    [
        BuiltQuery::simple("DROP SCHEMA public CASCADE"),
        BuiltQuery::simple("CREATE SCHEMA public"),
        BuiltQuery::simple("GRANT ALL ON SCHEMA public TO public"),
    ]
}

/// Complete registry of all 57 tables declared in `Database` (`schema.ts`).
pub const DATABASE_SCHEMA_TABLES: &[&str] = &[
    "bombs_defuse_start",
    "bombs_defused",
    "bombs_exploded",
    "bombs_plant_start",
    "bombs_planted",
    "cameras",
    "chicken_deaths",
    "clutches",
    "chat_messages",
    "checksum_tags",
    "chicken_positions",
    "comments",
    "damages",
    "decoys_start",
    "demo_paths",
    "demos",
    "download_history",
    "faceit_accounts",
    "faceit_match_players",
    "faceit_match_teams",
    "faceit_matches",
    "5eplay_accounts",
    "flashbangs_explode",
    "grenade_bounces",
    "grenade_positions",
    "grenade_projectiles_destroy",
    "he_grenades_explode",
    "hostage_pick_up_start",
    "hostage_picked_up",
    "hostage_positions",
    "hostage_rescued",
    "ignored_steam_accounts",
    "inferno_positions",
    "kills",
    "migrations",
    "timestamps",
    "maps",
    "matches",
    "player_ban_per_match",
    "player_comments",
    "round_comments",
    "player_blinds",
    "player_buys",
    "player_economies",
    "player_position_samples",
    "player_positions",
    "players",
    "renown_accounts",
    "round_tags",
    "rounds",
    "shots",
    "smokes_start",
    "steam_accounts",
    "steam_account_overrides",
    "steam_account_tags",
    "tags",
    "teams",
];

/// Counter-Strike game identifier (`@akiver/cs-demo-analyzer` `Game`).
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

/// Demo source platform (`@akiver/cs-demo-analyzer` `DemoSource`).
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

/// Demo recording type (`@akiver/cs-demo-analyzer` `DemoType`).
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

/// Counter-Strike game mode (`@akiver/cs-demo-analyzer` `GameMode`).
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

/// Team numeric identifier matching `@akiver/cs-demo-analyzer` `TeamNumber`.
pub type TeamNumber = i32;

pub const TEAM_UNASSIGNED: TeamNumber = 0;
pub const TEAM_SPECTATOR: TeamNumber = 1;
pub const TEAM_T: TeamNumber = 2;
pub const TEAM_CT: TeamNumber = 3;

/// Competitive or Premier numeric rank matching `@akiver/cs-demo-analyzer` `Rank`.
pub type Rank = i32;

/// Team letter identifier (`TeamLetter` in `@akiver/cs-demo-analyzer`).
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

/// Round economy classification (`EconomyType` in `@akiver/cs-demo-analyzer`).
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
}

/// Weapon category (`WeaponType` in `@akiver/cs-demo-analyzer`).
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

    pub const fn excluded_from_collaterals() -> [&'static str; 4] {
        [
            Self::Equipment.as_str(),
            Self::Grenade.as_str(),
            Self::Unknown.as_str(),
            Self::World.as_str(),
        ]
    }
}

/// Canonical weapon name string constants used across `part_4` SQL queries.
pub mod weapon_names {
    pub const HE_GRENADE: &str = "HE Grenade";
    pub const FLASHBANG: &str = "Flashbang";
    pub const SMOKE_GRENADE: &str = "Smoke Grenade";
}

/// Numeric round end reason (`RoundEndReason` in `@akiver/cs-demo-analyzer`).
pub type RoundEndReason = i32;

/// Player ban filter matching `common/types/ban-filter.ts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum BanFilter {
    None,
    VacBanned,
    GameBanned,
    CommunityBanned,
}

/// Match ranking filter matching `common/types/ranking-filter.ts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RankingFilter {
    All,
    Ranked,
    Unranked,
}

/// Tri-state search filter matching `common/types/tri-state-filter.ts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TriStateFilter {
    All,
    Yes,
    No,
}

/// Playback watch mode matching `common/types/watch-type.ts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WatchType {
    Lowlights,
    Highlights,
}

/// Steam economy ban state (`node/steam-web-api/steam-constants.ts`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EconomyBan {
    None,
    Probation,
    Banned,
}

impl EconomyBan {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Probation => "probation",
            Self::Banned => "banned",
        }
    }
}

/// Numeric error codes matching `common/error-code.ts`.
pub mod error_code {
    pub const ROUND_NOT_FOUND: u16 = 403;
    pub const TEAM_NOT_FOUND: u16 = 424;
    pub const TEAMS_NOT_FOUND: u16 = 426;
    pub const DUPLICATE_TEAM_NAME: u16 = 507;
    pub const STEAM_ACCOUNT_ALREADY_IGNORED: u16 = 2000;
    pub const STEAM_ACCOUNT_NOT_FOUND: u16 = 2001;
    pub const INVALID_STEAM_COMMUNITY_URL: u16 = 2002;
    pub const STEAM_ACCOUNT_NAME_TOO_LONG: u16 = 2003;
    pub const TAG_NAME_ALREADY_TAKEN: u16 = 3000;
    pub const TAG_NAME_TOO_SHORT: u16 = 3001;
    pub const TAG_NAME_TOO_LONG: u16 = 3002;
    pub const INVALID_TAG_COLOR: u16 = 3003;
    pub const TAG_NOT_FOUND: u16 = 3004;
}

/// Common match table row DTO referenced by `TeamProfile` (`common/types/match-table.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchTablePlayer {
    pub steam_id: String,
    pub name: String,
    pub team_name: String,
}

/// Lightweight `MatchTable` summary DTO referenced by `TeamProfile`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchTableSummary {
    pub checksum: String,
    pub game: Game,
    pub name: String,
    pub map_name: String,
    pub source: DemoSource,
    pub r#type: DemoType,
    pub date: String,
    pub team_a_name: String,
    pub team_b_name: String,
    pub team_a_score: i32,
    pub team_b_score: i32,
    pub players: Vec<MatchTablePlayer>,
}

/// Database row DTO for `clutches` (`node/database/clutches/clutch-table.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClutchTableRow {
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

/// Domain clutch DTO (`common/types/clutch.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Clutch {
    pub id: ColumnId,
    pub match_checksum: String,
    pub round_number: i32,
    pub tick: i32,
    pub clutcher_name: String,
    pub clutcher_steam_id: String,
    pub won: bool,
    pub opponent_count: i32,
    pub side: TeamNumber,
    pub has_clutcher_survived: bool,
    pub clutcher_kill_count: i32,
}

/// Converts `ClutchTableRow` to `Clutch` (`clutch-row-to-clutch.ts`).
pub fn clutch_row_to_clutch(row: ClutchTableRow) -> Clutch {
    Clutch {
        id: row.id,
        match_checksum: row.match_checksum,
        round_number: row.round_number,
        tick: row.tick,
        clutcher_name: row.clutcher_name,
        clutcher_steam_id: row.clutcher_steam_id,
        won: row.won,
        opponent_count: row.opponent_count,
        side: row.side,
        has_clutcher_survived: row.has_clutcher_survived,
        clutcher_kill_count: row.clutcher_kill_count,
    }
}

/// Database row DTO for `kills` (`node/database/kills/kill-table.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct KillTableRow {
    pub id: ColumnId,
    pub match_checksum: String,
    pub tick: i32,
    pub round_number: i32,
    pub killer_steam_id: String,
    pub killer_name: String,
    pub killer_side: TeamNumber,
    pub killer_team_name: Option<String>,
    pub is_killer_controlling_bot: bool,
    pub is_victim_controlling_bot: bool,
    pub is_assister_controlling_bot: bool,
    pub penetrated_objects: i32,
    pub victim_steam_id: String,
    pub victim_name: String,
    pub victim_side: TeamNumber,
    pub victim_team_name: Option<String>,
    pub assister_steam_id: String,
    pub assister_name: Option<String>,
    pub assister_side: TeamNumber,
    pub assister_team_name: Option<String>,
    pub is_headshot: bool,
    pub is_assisted_flash: bool,
    pub killer_x: f64,
    pub killer_y: f64,
    pub killer_z: f64,
    pub is_killer_airborne: bool,
    pub is_killer_blinded: bool,
    pub victim_x: f64,
    pub victim_y: f64,
    pub victim_z: f64,
    pub is_victim_airborne: bool,
    pub is_victim_blinded: bool,
    pub is_victim_inspecting_weapon: bool,
    pub assister_x: f64,
    pub assister_y: f64,
    pub assister_z: f64,
    pub weapon_name: String,
    pub weapon_type: WeaponType,
    pub is_trade_kill: bool,
    pub is_trade_death: bool,
    pub is_through_smoke: bool,
    pub is_no_scope: bool,
    pub distance: f64,
    pub time_to_kill: i32,
}

/// Domain kill DTO (`common/types/kill.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Kill {
    pub id: ColumnId,
    pub match_checksum: String,
    pub round_number: i32,
    pub tick: i32,
    pub weapon_name: String,
    pub weapon_type: WeaponType,
    pub is_headshot: bool,
    pub killer_name: String,
    pub killer_side: TeamNumber,
    pub killer_team_name: String,
    pub killer_steam_id: String,
    pub killer_x: f64,
    pub killer_y: f64,
    pub killer_z: f64,
    pub victim_name: String,
    pub victim_side: TeamNumber,
    pub victim_team_name: String,
    pub victim_steam_id: String,
    pub victim_x: f64,
    pub victim_y: f64,
    pub victim_z: f64,
    pub assister_name: String,
    pub assister_side: TeamNumber,
    pub assister_steam_id: String,
    pub assister_team_name: String,
    pub assister_x: f64,
    pub assister_y: f64,
    pub assister_z: f64,
    pub is_killer_controlling_bot: bool,
    pub is_killer_airborne: bool,
    pub is_killer_blinded: bool,
    pub is_victim_controlling_bot: bool,
    pub is_victim_airborne: bool,
    pub is_assister_controlling_bot: bool,
    pub is_victim_blinded: bool,
    pub is_assisted_flash: bool,
    pub is_trade_death: bool,
    pub is_trade_kill: bool,
    pub penetrated_objects: i32,
    pub is_through_smoke: bool,
    pub is_no_scope: bool,
    pub distance: f64,
    pub time_to_kill: Option<i32>,
}

/// Converts `KillTableRow` to `Kill` (`kill-row-to-kill.ts`).
pub fn kill_row_to_kill(row: KillTableRow) -> Kill {
    Kill {
        id: row.id,
        match_checksum: row.match_checksum,
        round_number: row.round_number,
        tick: row.tick,
        weapon_name: row.weapon_name,
        weapon_type: row.weapon_type,
        is_headshot: row.is_headshot,
        killer_name: row.killer_name,
        killer_side: row.killer_side,
        killer_team_name: row.killer_team_name.unwrap_or_default(),
        killer_steam_id: row.killer_steam_id,
        killer_x: row.killer_x,
        killer_y: row.killer_y,
        killer_z: row.killer_z,
        victim_name: row.victim_name,
        victim_side: row.victim_side,
        victim_team_name: row.victim_team_name.unwrap_or_default(),
        victim_steam_id: row.victim_steam_id,
        victim_x: row.victim_x,
        victim_y: row.victim_y,
        victim_z: row.victim_z,
        assister_name: row.assister_name.unwrap_or_default(),
        assister_side: row.assister_side,
        assister_steam_id: row.assister_steam_id,
        assister_team_name: row.assister_team_name.unwrap_or_default(),
        assister_x: row.assister_x,
        assister_y: row.assister_y,
        assister_z: row.assister_z,
        is_killer_controlling_bot: row.is_killer_controlling_bot,
        is_killer_airborne: row.is_killer_airborne,
        is_killer_blinded: row.is_killer_blinded,
        is_victim_controlling_bot: row.is_victim_controlling_bot,
        is_victim_airborne: row.is_victim_airborne,
        is_assister_controlling_bot: row.is_assister_controlling_bot,
        is_victim_blinded: row.is_victim_blinded,
        is_assisted_flash: row.is_assisted_flash,
        is_trade_death: row.is_trade_death,
        is_trade_kill: row.is_trade_kill,
        penetrated_objects: row.penetrated_objects,
        is_through_smoke: row.is_through_smoke,
        is_no_scope: row.is_no_scope,
        distance: row.distance,
        time_to_kill: (row.time_to_kill >= 0).then_some(row.time_to_kill),
    }
}

/// Database row DTO for `bombs_defused` (`node/database/bomb-defused/bomb-defused-table.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BombDefusedTableRow {
    pub id: ColumnId,
    pub match_checksum: String,
    pub round_number: i32,
    pub tick: i32,
    pub site: String,
    pub defuser_steam_id: String,
    pub defuser_name: String,
    pub is_defuser_controlling_bot: bool,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub ct_alive_count: i32,
    pub t_alive_count: i32,
}

/// Domain bomb defused DTO (`common/types/bomb-defused.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BombDefused {
    pub id: ColumnId,
    pub match_checksum: String,
    pub tick: i32,
    pub round_number: i32,
    pub is_defuser_controlling_bot: bool,
    pub defuser_name: String,
    pub defuser_steam_id: String,
    pub site: String,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub ct_alive_count: i32,
    pub t_alive_count: i32,
}

/// Converts `BombDefusedTableRow` to `BombDefused` (`bomb-defused-row-to-bomb-defused.ts`).
pub fn bomb_defused_row_to_bomb_defused(row: BombDefusedTableRow) -> BombDefused {
    BombDefused {
        id: row.id,
        match_checksum: row.match_checksum,
        tick: row.tick,
        round_number: row.round_number,
        is_defuser_controlling_bot: row.is_defuser_controlling_bot,
        defuser_name: row.defuser_name,
        defuser_steam_id: row.defuser_steam_id,
        site: row.site,
        x: row.x,
        y: row.y,
        z: row.z,
        ct_alive_count: row.ct_alive_count,
        t_alive_count: row.t_alive_count,
    }
}
