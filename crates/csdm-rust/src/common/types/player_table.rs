// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/player-table.ts
use serde::{Deserialize, Serialize};

use super::counter_strike::{Game, Rank};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerTable {
    pub steam_id: String,
    pub name: String,
    pub game: Game,
    pub avatar: Option<String>,
    pub match_count: u32,
    pub kill_count: u32,
    pub assist_count: u32,
    pub death_count: u32,
    pub headshot_count: u32,
    pub mvp_count: u32,
    pub headshot_percentage: f64,
    pub utility_damage: i32,
    pub average_damage_per_round: f64,
    pub utility_damage_per_round: f64,
    pub rank: Rank,
    pub kill_death_ratio: f64,
    pub kast: f64,
    pub three_kill_count: u32,
    pub four_kill_count: u32,
    pub five_kill_count: u32,
    pub last_match_date: String,
    pub last_ban_date: Option<String>,
    pub is_community_banned: bool,
    pub is_vac_banned: bool,
    pub is_game_banned: bool,
    pub hltv_rating: f64,
    pub hltv_rating2: f64,
    /// Milliseconds, `None` when not available.
    pub average_time_to_damage: Option<f64>,
    pub average_time_to_kill: Option<f64>,
    pub comment: String,
    pub tag_ids: Vec<String>,
}
