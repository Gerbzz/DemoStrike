// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/5eplay-match.ts
use serde::{Deserialize, Serialize};

use super::counter_strike::Game;
use super::download_status::DownloadStatus;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FiveEPlayPlayer {
    /// UUID retrieved from the player's "domain".
    pub id: String,
    /// The ID used in the player's page URL.
    pub domain_id: String,
    /// Unique int player's id, used to know the player's team.
    pub uid: i64,
    pub name: String,
    pub avatar_url: String,
    pub has_won: bool,
    pub kill_count: u32,
    pub assist_count: u32,
    pub death_count: u32,
    pub headshot_count: u32,
    pub headshot_percentage: f64,
    pub kill_death_ratio: f64,
    pub kill_per_round: f64,
    pub kast: f64,
    pub three_kill_count: u32,
    pub four_kill_count: u32,
    pub five_kill_count: u32,
    pub first_kill_count: u32,
    pub first_death_count: u32,
    pub bomb_defused_count: u32,
    pub bomb_planted_count: u32,
    pub average_damage_per_round: f64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FiveEPlayTeam {
    pub name: String,
    pub score: i32,
    pub first_half_score: i32,
    pub second_half_score: i32,
    pub player_ids: Vec<i64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FiveEPlayMatch {
    pub id: String,
    pub game: Game,
    pub date: String,
    pub duration_in_seconds: f64,
    pub demo_url: String,
    pub map_name: String,
    pub url: String,
    pub players: Vec<FiveEPlayPlayer>,
    pub teams: Vec<FiveEPlayTeam>,
    pub download_status: DownloadStatus,
}
