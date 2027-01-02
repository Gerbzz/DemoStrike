// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/faceit-matches/faceit-match-player-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/faceit-matches/faceit-match-row-to-faceit-match.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/faceit-matches/faceit-match-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/faceit-matches/faceit-match-team-table.ts

use super::types::{ColumnId, DownloadStatus, Game};
use chrono::{DateTime, SecondsFormat, Utc};
use serde::{Deserialize, Serialize};

pub const FACEIT_MATCHES_TABLE: &str = "faceit_matches";
pub const FACEIT_MATCH_PLAYERS_TABLE: &str = "faceit_match_players";
pub const FACEIT_MATCH_TEAMS_TABLE: &str = "faceit_match_teams";

/// Row schema matching `FaceitMatchPlayerTable` / `FaceitMatchPlayerRow`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FaceitMatchPlayerRow {
    pub id: ColumnId,
    pub faceit_id: String,
    pub name: String,
    pub avatar_url: String,
    pub team_id: String,
    pub team_name: String,
    pub kill_count: i32,
    pub assist_count: i32,
    pub death_count: i32,
    pub headshot_count: i32,
    pub headshot_percentage: f64,
    pub kill_death_ratio: f64,
    pub kill_per_round: f64,
    pub mvp_count: i32,
    pub three_kill_count: i32,
    pub four_kill_count: i32,
    pub five_kill_count: i32,
    pub faceit_match_id: String,
}

/// Insert DTO matching `InsertableFaceitMatchPlayer`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InsertableFaceitMatchPlayer {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<ColumnId>,
    pub faceit_id: String,
    pub name: String,
    pub avatar_url: String,
    pub team_id: String,
    pub team_name: String,
    pub kill_count: i32,
    pub assist_count: i32,
    pub death_count: i32,
    pub headshot_count: i32,
    pub headshot_percentage: f64,
    pub kill_death_ratio: f64,
    pub kill_per_round: f64,
    pub mvp_count: i32,
    pub three_kill_count: i32,
    pub four_kill_count: i32,
    pub five_kill_count: i32,
    pub faceit_match_id: String,
}

/// Row schema matching `FaceitMatchTeamTable` / `FaceitMatchTeamRow`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FaceitMatchTeamRow {
    pub id: ColumnId,
    pub faceit_id: String,
    pub name: String,
    pub score: i32,
    pub first_half_score: i32,
    pub second_half_score: i32,
    pub overtime_score: i32,
    pub faceit_match_id: String,
}

/// Insert DTO matching `InsertableFaceitMatchTeam`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InsertableFaceitMatchTeam {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<ColumnId>,
    pub faceit_id: String,
    pub name: String,
    pub score: i32,
    pub first_half_score: i32,
    pub second_half_score: i32,
    pub overtime_score: i32,
    pub faceit_match_id: String,
}

/// Row schema matching `FaceitMatchTable` / `FaceitMatchRow`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FaceitMatchRow {
    pub id: String,
    pub game: Game,
    pub map_name: String,
    pub date: DateTime<Utc>,
    pub duration_in_seconds: i64,
    pub demo_url: String,
    pub url: String,
    pub game_mode: String,
    pub winner_id: String,
    pub winner_name: String,
}

/// Domain DTO matching `FaceitPlayer`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FaceitPlayer {
    pub id: String,
    pub assist_count: i32,
    pub avatar_url: String,
    pub death_count: i32,
    pub five_kill_count: i32,
    pub four_kill_count: i32,
    pub headshot_count: i32,
    pub headshot_percentage: f64,
    pub kill_count: i32,
    pub kill_death_ratio: f64,
    pub kill_per_round: f64,
    pub mvp_count: i32,
    pub name: String,
    pub team_id: String,
    pub team_name: String,
    pub three_kill_count: i32,
}

/// Domain DTO matching `FaceitTeam`.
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

/// Domain DTO matching `FaceitMatch`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FaceitMatch {
    pub id: String,
    pub game: Game,
    pub url: String,
    pub game_mode: String,
    pub map_name: String,
    pub date: String,
    pub duration_in_seconds: i64,
    pub demo_url: String,
    pub winner_id: String,
    pub winner_name: String,
    pub players: Vec<FaceitPlayer>,
    pub teams: Vec<FaceitTeam>,
    pub download_status: DownloadStatus,
}

pub fn faceit_match_player_row_to_player(row: &FaceitMatchPlayerRow) -> FaceitPlayer {
    FaceitPlayer {
        id: row.faceit_id.clone(),
        assist_count: row.assist_count,
        avatar_url: row.avatar_url.clone(),
        death_count: row.death_count,
        five_kill_count: row.five_kill_count,
        four_kill_count: row.four_kill_count,
        headshot_count: row.headshot_count,
        headshot_percentage: row.headshot_percentage,
        kill_count: row.kill_count,
        kill_death_ratio: row.kill_death_ratio,
        kill_per_round: row.kill_per_round,
        mvp_count: row.mvp_count,
        name: row.name.clone(),
        team_id: row.team_id.clone(),
        team_name: row.team_name.clone(),
        three_kill_count: row.three_kill_count,
    }
}

pub fn faceit_match_team_row_to_team(row: &FaceitMatchTeamRow) -> FaceitTeam {
    FaceitTeam {
        id: row.faceit_id.clone(),
        name: row.name.clone(),
        score: row.score,
        first_half_score: row.first_half_score,
        second_half_score: row.second_half_score,
        overtime_score: row.overtime_score,
    }
}

/// Port of `faceitMatchRowToFaceitMatch`.
pub fn faceit_match_row_to_faceit_match(
    row: &FaceitMatchRow,
    player_rows: &[FaceitMatchPlayerRow],
    team_rows: &[FaceitMatchTeamRow],
    download_status: DownloadStatus,
) -> FaceitMatch {
    FaceitMatch {
        id: row.id.clone(),
        game: row.game,
        url: row.url.clone(),
        game_mode: row.game_mode.clone(),
        map_name: row.map_name.clone(),
        date: row.date.to_rfc3339_opts(SecondsFormat::Millis, true),
        duration_in_seconds: row.duration_in_seconds,
        demo_url: row.demo_url.clone(),
        winner_id: row.winner_id.clone(),
        winner_name: row.winner_name.clone(),
        players: player_rows
            .iter()
            .map(faceit_match_player_row_to_player)
            .collect(),
        teams: team_rows
            .iter()
            .map(faceit_match_team_row_to_team)
            .collect(),
        download_status,
    }
}
