// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/teams/errors/duplicate-team-name-error.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/teams/errors/teams-not-found.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/teams/fetch-teams-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/teams/team-row-to-team.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/teams/team-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/teams/teams-table-filter.ts

use serde::{Deserialize, Serialize};
use super::errors::DatabaseDomainError;
use super::sql_builder::{BuiltQuery, SelectQueryBuilder};
use super::types::{ColumnId, TeamLetter, TeamNumber};

/// Database row DTO for `teams` (`team-table.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TeamRow {
    pub id: ColumnId,
    pub match_checksum: String,
    pub current_side: TeamNumber,
    pub name: String,
    pub letter: TeamLetter,
    pub score: i32,
    pub score_first_half: i32,
    pub score_second_half: i32,
}

/// Domain team DTO (`common/types/team.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Team {
    pub id: ColumnId,
    pub match_checksum: String,
    pub current_side: TeamNumber,
    pub name: String,
    pub letter: TeamLetter,
    pub score: i32,
    pub score_first_half: i32,
    pub score_second_half: i32,
}

/// Filter for `fetchTeamsTable` (`teams-table-filter.ts`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamsTableFilter {
    pub start_date: Option<String>,
    pub end_date: Option<String>,
}

/// Aggregated row DTO returned by `fetchTeamsTable` (`common/types/team-table.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamTableRow {
    pub name: String,
    pub match_count: i64,
    pub kill_count: i64,
    pub assist_count: i64,
    pub death_count: i64,
    pub headshot_count: i64,
    pub headshot_percentage: f64,
    pub average_damage_per_round: f64,
    pub kill_death_ratio: f64,
    pub kast: f64,
    pub three_kill_count: i64,
    pub four_kill_count: i64,
    pub five_kill_count: i64,
    pub last_match_date: String,
    pub hltv_rating: f64,
    pub hltv_rating_2: f64,
}

/// Converts a `TeamRow` into domain `Team` (`team-row-to-team.ts`).
pub fn team_row_to_team(row: TeamRow) -> Team {
    Team {
        current_side: row.current_side,
        id: row.id,
        letter: row.letter,
        match_checksum: row.match_checksum,
        name: row.name,
        score: row.score,
        score_first_half: row.score_first_half,
        score_second_half: row.score_second_half,
    }
}

/// Helper creating `DatabaseDomainError::DuplicateTeamName` (`duplicate-team-name-error.ts`).
pub fn duplicate_team_name_error(team_name: impl Into<String>) -> DatabaseDomainError {
    DatabaseDomainError::DuplicateTeamName {
        team_name: team_name.into(),
    }
}

/// Builds SQL SELECT matching `fetchTeamsTable` (`fetch-teams-table.ts`).
pub fn build_fetch_teams_table_query(filter: &TeamsTableFilter) -> BuiltQuery {
    let mut query = SelectQueryBuilder::new("teams")
        .select_many(&[
            "teams.name AS name",
            "COUNT(DISTINCT teams.match_checksum) AS matchCount",
            "SUM(players.kill_count) AS killCount",
            "SUM(players.death_count) AS deathCount",
            "SUM(players.assist_count) AS assistCount",
            "SUM(players.headshot_count) AS headshotCount",
            "SUM(three_kill_count) AS threeKillCount",
            "SUM(four_kill_count) AS fourKillCount",
            "SUM(five_kill_count) AS fiveKillCount",
            "AVG(headshot_percentage) AS headshotPercentage",
            "AVG(kast) AS kast",
            "SUM(players.kill_count)::NUMERIC / NULLIF(SUM(players.death_count), 0)::NUMERIC AS killDeathRatio",
            "AVG(hltv_rating) AS hltvRating",
            "AVG(hltv_rating_2) AS hltvRating2",
            "AVG(average_damage_per_round) AS averageDamagePerRound",
            "MAX(to_char(demos.date, 'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"')) AS lastMatchDate",
        ])
        .inner_join("demos", "demos.checksum = teams.match_checksum")
        .left_join(
            "players",
            "players.match_checksum = teams.match_checksum AND players.team_name = teams.name",
        )
        .group_by("teams.name")
        .order_by("teams.name");

    if let (Some(start), Some(end)) = (&filter.start_date, &filter.end_date)
        && !start.is_empty()
        && !end.is_empty()
    {
        query = query.where_between_dates("demos.date", start, end);
    }

    query.build()
}
