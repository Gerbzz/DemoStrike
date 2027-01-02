// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/search/multi-kill-result.ts
use serde::{Deserialize, Serialize};

use super::super::counter_strike::{Game, TeamNumber};
use super::super::kill::Kill;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MultiKillResult {
    pub id: String,
    pub match_checksum: String,
    pub match_tickrate: f64,
    pub demo_path: String,
    pub game: Game,
    pub tick: i64,
    pub killer_steam_id: String,
    pub killer_name: String,
    pub round_number: i32,
    pub map_name: String,
    pub date: String,
    pub side: TeamNumber,
    pub kills: Vec<Kill>,
    pub round_comment: String,
}
