// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/match-table.ts
use serde::{Deserialize, Serialize};

use super::counter_strike::{DemoSource, DemoType, Game, GameMode};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchTablePlayer {
    pub steam_id: String,
    pub name: String,
    pub team_name: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchTable {
    pub checksum: String,
    pub game: Game,
    pub assist_count: u32,
    pub demo_file_path: String,
    pub kill_count: u32,
    pub death_count: u32,
    pub collateral_kill_count: u32,
    pub name: String,
    pub map_name: String,
    pub source: DemoSource,
    #[serde(rename = "type")]
    pub demo_type: DemoType,
    pub client_name: String,
    pub duration: f64,
    pub tick_count: i64,
    pub tickrate: f64,
    pub frame_rate: f64,
    pub server_name: String,
    pub analyze_date: String,
    pub game_mode: GameMode,
    pub is_ranked: bool,
    pub comment: String,
    pub tag_ids: Vec<String>,
    pub share_code: String,
    pub date: String,
    pub banned_player_count: u32,
    pub team_a_name: String,
    pub team_b_name: String,
    pub team_a_score: i32,
    pub team_b_score: i32,
    pub five_kill_count: u32,
    pub four_kill_count: u32,
    pub three_kill_count: u32,
    pub hltv_rating2: f64,
    pub players: Vec<MatchTablePlayer>,
}
