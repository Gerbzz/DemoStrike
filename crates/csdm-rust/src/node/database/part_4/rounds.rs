// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/rounds/errors/round-not-found.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/rounds/fetch-round.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/rounds/fetch-rounds.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/rounds/round-row-to-round.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/rounds/round-table.ts

use serde::{Deserialize, Serialize};
use super::errors::DatabaseDomainError;
use super::sql_builder::{BuiltQuery, SelectQueryBuilder};
use super::tags::{RoundTagRow, build_fetch_round_tags_query};
use super::types::{ColumnId, EconomyType, RoundEndReason, TeamNumber};

/// Database row DTO for `rounds` (`round-table.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RoundRow {
    pub id: ColumnId,
    pub match_checksum: String,
    pub number: i32,
    pub start_tick: i32,
    pub freeze_time_end_tick: i32,
    pub end_tick: i32,
    pub end_officially_tick: i32,
    pub team_a_name: String,
    pub team_b_name: String,
    pub team_a_score: i32,
    pub team_b_score: i32,
    pub team_b_side: TeamNumber,
    pub team_a_side: TeamNumber,
    pub team_a_start_money: i32,
    pub team_b_start_money: i32,
    pub team_a_equipment_value: i32,
    pub team_b_equipment_value: i32,
    pub team_a_money_spent: i32,
    pub team_b_money_spent: i32,
    pub team_a_economy_type: EconomyType,
    pub team_b_economy_type: EconomyType,
    pub duration: f64,
    pub end_reason: RoundEndReason,
    pub winner_name: String,
    pub winner_side: TeamNumber,
    pub overtime_number: i32,
}

/// Domain round DTO (`common/types/round.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Round {
    pub id: ColumnId,
    pub match_checksum: String,
    pub number: i32,
    pub start_tick: i32,
    pub freezetime_end_tick: i32,
    pub end_tick: i32,
    pub end_officially_tick: i32,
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

/// Comment row paired with a round number when assembling `fetchRounds`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoundCommentEntry {
    pub number: i32,
    pub comment: String,
}

/// Converts a `RoundRow` plus tag IDs and optional comment to `Round` (`round-row-to-round.ts`).
pub fn round_row_to_round(row: RoundRow, tag_ids: Vec<String>, comment: Option<&str>) -> Round {
    Round {
        id: row.id,
        number: row.number,
        start_tick: row.start_tick,
        end_tick: row.end_tick,
        end_officially_tick: row.end_officially_tick,
        end_reason: row.end_reason,
        duration: row.duration,
        freezetime_end_tick: row.freeze_time_end_tick,
        match_checksum: row.match_checksum,
        team_a_score: row.team_a_score,
        team_b_score: row.team_b_score,
        team_a_side: row.team_a_side,
        team_b_side: row.team_b_side,
        winner_side: row.winner_side,
        winner_team_name: row.winner_name,
        team_a_start_money: row.team_a_start_money,
        team_b_start_money: row.team_b_start_money,
        team_a_money_spent: row.team_a_money_spent,
        team_b_money_spent: row.team_b_money_spent,
        team_a_equipment_value: row.team_a_equipment_value,
        team_b_equipment_value: row.team_b_equipment_value,
        team_a_economy_type: row.team_a_economy_type,
        team_b_economy_type: row.team_b_economy_type,
        tag_ids,
        comment: comment.unwrap_or_default().to_owned(),
    }
}

/// Builds SQL query to fetch a single round row (`fetch-round.ts`).
pub fn build_fetch_round_row_query(checksum: &str, round_number: i32) -> BuiltQuery {
    SelectQueryBuilder::new("rounds")
        .where_eq("match_checksum", checksum)
        .where_eq("number", round_number)
        .build()
}

/// Builds both SQL queries executed by `fetchRound` (`fetch-round.ts`).
pub fn build_fetch_round_queries(checksum: &str, round_number: i32) -> (BuiltQuery, BuiltQuery) {
    (
        build_fetch_round_row_query(checksum, round_number),
        build_fetch_round_tags_query(checksum, Some(round_number)),
    )
}

/// Maps fetched `fetchRound` results or returns `DatabaseDomainError::RoundNotFound`.
pub fn assemble_round(
    round_row: Option<RoundRow>,
    tag_rows: &[RoundTagRow],
) -> Result<Round, DatabaseDomainError> {
    let row = round_row.ok_or(DatabaseDomainError::RoundNotFound)?;
    let tag_ids = tag_rows.iter().map(|t| t.tag_id.as_string()).collect();
    Ok(round_row_to_round(row, tag_ids, None))
}

/// Builds SQL query to fetch all rounds for a match ordered by round number (`fetch-rounds.ts`).
pub fn build_fetch_rounds_query(checksum: &str) -> BuiltQuery {
    SelectQueryBuilder::new("rounds")
        .where_eq("match_checksum", checksum)
        .order_by("number")
        .build()
}

/// Builds SQL query to fetch round comments for a match (`fetch-rounds.ts` dependency).
pub fn build_fetch_rounds_comment_query(checksum: &str) -> BuiltQuery {
    SelectQueryBuilder::new("round_comments")
        .select_many(&["number", "comment"])
        .where_eq("match_checksum", checksum)
        .build()
}

/// Assembles `Round` DTOs with matching tags and comments (`fetch-rounds.ts`).
pub fn assemble_rounds(
    round_rows: Vec<RoundRow>,
    tag_rows: &[RoundTagRow],
    comment_rows: &[RoundCommentEntry],
) -> Vec<Round> {
    round_rows
        .into_iter()
        .map(|row| {
            let tag_ids: Vec<String> = tag_rows
                .iter()
                .filter(|t| t.round_number == row.number)
                .map(|t| t.tag_id.as_string())
                .collect();
            let comment = comment_rows
                .iter()
                .find(|c| c.number == row.number)
                .map(|c| c.comment.as_str());
            round_row_to_round(row, tag_ids, comment)
        })
        .collect()
}
