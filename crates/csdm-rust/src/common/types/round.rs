// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/round.ts
use serde::{Deserialize, Serialize};

use super::column_id::ColumnID;
use super::counter_strike::{EconomyType, RoundEndReason, TeamNumber};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Round {
    pub id: ColumnID,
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
    pub team_a_start_money: i32,
    pub team_b_start_money: i32,
    pub team_a_money_spent: i32,
    pub team_b_money_spent: i32,
    pub team_a_equipment_value: i32,
    pub team_b_equipment_value: i32,
    pub team_a_economy_type: EconomyType,
    pub team_b_economy_type: EconomyType,
    pub duration: f64,
    pub end_reason: RoundEndReason,
    pub winner_team_name: String,
    pub winner_side: TeamNumber,
    pub tag_ids: Vec<String>,
    pub comment: String,
}
