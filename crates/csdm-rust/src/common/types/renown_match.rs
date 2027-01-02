// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/renown-match.ts
use serde::{Deserialize, Serialize};

use super::counter_strike::Game;
use super::download_status::DownloadStatus;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RenownTeam {
    pub name: String,
    pub score: i32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RenownPlayer {
    pub steam_id: String,
    pub name: String,
    pub avatar_url: String,
    pub team_name: String,
    pub adr: f64,
    pub kill_count: u32,
    pub assist_count: u32,
    pub death_count: u32,
    pub kill_death_ratio: f64,
    pub mvp_count: u32,
    pub three_kill_count: u32,
    pub four_kill_count: u32,
    pub five_kill_count: u32,
    pub headshot_count: u32,
    pub headshot_percentage: f64,
    pub damage_dealt: i32,
    pub utility_damage: i32,
    pub elo_before: Option<i32>,
    pub elo_change: Option<i32>,
    pub leetify_rating: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RenownMatch {
    pub id: String,
    pub game: Game,
    pub date: String,
    pub duration_in_seconds: f64,
    pub demo_url: String,
    pub map_name: String,
    pub url: String,
    pub download_status: DownloadStatus,
    pub players: Vec<RenownPlayer>,
    pub team1: RenownTeam,
    pub team2: RenownTeam,
    pub winner_team_name: String,
    pub leetify_match_url: Option<String>,
}
