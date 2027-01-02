// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/match.ts
use serde::{Deserialize, Serialize};

use super::bomb_defused::BombDefused;
use super::bomb_exploded::BombExploded;
use super::bomb_planted::BombPlanted;
use super::chat_message::ChatMessage;
use super::chicken_death::ChickenDeath;
use super::chicken_position::ChickenPosition;
use super::clutch::Clutch;
use super::counter_strike::{DemoSource, DemoType, Game, GameMode, TeamNumber};
use super::damage::Damage;
use super::grenade_buy::GrenadeBuy;
use super::grenade_position::GrenadePosition;
use super::hostage_rescued::HostageRescued;
use super::kill::Kill;
use super::match_player::MatchPlayer;
use super::player_blind::PlayerBlind;
use super::player_economy::PlayerEconomy;
use super::player_position::PlayerPosition;
use super::round::Round;
use super::shot::Shot;
use super::team::Team;
use super::team_economy_stats::TeamEconomyStats;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Match {
    pub checksum: String,
    pub demo_file_path: String,
    pub game: Game,
    pub name: String,
    pub source: DemoSource,
    #[serde(rename = "type")]
    pub demo_type: DemoType,
    pub server_name: String,
    pub client_name: String,
    pub network_protocol: i32,
    pub tick_count: i64,
    pub tickrate: f64,
    pub frame_rate: f64,
    pub duration: f64,
    pub game_mode: GameMode,
    pub is_ranked: bool,
    pub map_name: String,
    pub kill_count: u32,
    pub death_count: u32,
    pub assist_count: u32,
    pub collateral_kill_count: u32,
    pub shot_count: u32,
    pub players: Vec<MatchPlayer>,
    pub rounds: Vec<Round>,
    pub kills: Vec<Kill>,
    pub blinds: Vec<PlayerBlind>,
    pub clutches: Vec<Clutch>,
    pub shots: Vec<Shot>,
    pub bombs_planted: Vec<BombPlanted>,
    pub bombs_defused: Vec<BombDefused>,
    pub bombs_exploded: Vec<BombExploded>,
    pub hostages_rescued: Vec<HostageRescued>,
    pub chat_messages: Vec<ChatMessage>,
    pub players_economies: Vec<PlayerEconomy>,
    pub grenade_buys: Vec<GrenadeBuy>,
    pub player_positions: Vec<PlayerPosition>,
    pub grenade_positions: Vec<GrenadePosition>,
    pub chicken_positions: Vec<ChickenPosition>,
    pub chicken_deaths: Vec<ChickenDeath>,
    pub team_a: Team,
    pub team_b: Team,
    pub winner_name: String,
    pub winner_side: TeamNumber,
    pub max_rounds: u32,
    pub date: String,
    pub comment: String,
    pub analyze_date: String,
    pub damages: Vec<Damage>,
    pub tag_ids: Vec<String>,
    pub share_code: String,
    pub has_vac_live_ban: bool,
    /// SHA-256 of the map geometry used to compute the time to damage/kill, `None` if it was not available.
    pub map_geometry_checksum: Option<String>,
    pub teams_economy_stats: Vec<TeamEconomyStats>,
}
