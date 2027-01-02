// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/faceit-match.ts
use serde::{Deserialize, Serialize};

use super::counter_strike::Game;
use super::download_status::DownloadStatus;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FaceitPlayer {
    pub id: String,
    pub name: String,
    pub avatar_url: String,
    pub team_id: String,
    pub team_name: String,
    pub kill_count: u32,
    pub assist_count: u32,
    pub death_count: u32,
    pub headshot_count: u32,
    pub headshot_percentage: f64,
    pub kill_death_ratio: f64,
    pub kill_per_round: f64,
    pub mvp_count: u32,
    pub three_kill_count: u32,
    pub four_kill_count: u32,
    pub five_kill_count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FaceitTeam {
    pub id: String,
    pub name: String,
    pub score: i32,
    pub first_half_score: i32,
    pub second_half_score: i32,
    pub overtime_score: i32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FaceitMatch {
    pub id: String,
    pub game: Game,
    pub date: String,
    pub duration_in_seconds: f64,
    pub demo_url: String,
    pub map_name: String,
    pub game_mode: String,
    pub url: String,
    pub players: Vec<FaceitPlayer>,
    pub teams: Vec<FaceitTeam>,
    pub winner_id: String,
    pub winner_name: String,
    pub download_status: DownloadStatus,
}
