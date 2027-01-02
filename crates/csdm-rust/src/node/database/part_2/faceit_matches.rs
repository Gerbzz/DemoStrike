use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::sql::{ParamCollector, SqlQuery, format_iso_millis};
use super::types::{DatabasePart2Error, Game, is_pg_error_code, pg_error_code};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum FaceitDownloadStatus {
    NotDownloaded,
    Downloaded,
    Downloading,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FaceitPlayer {
    pub id: String,
    pub name: String,
    pub avatar_url: String,
    pub team_id: String,
    pub team_name: String,
    pub kill_count: i32,
    pub assist_count: i32,
    pub death_count: i32,
    pub kill_death_ratio: f64,
    pub kill_per_round: f64,
    pub headshot_count: i32,
    pub headshot_percentage: f64,
    pub mvp_count: i32,
    pub five_kill_count: i32,
    pub four_kill_count: i32,
    pub three_kill_count: i32,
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
    pub duration_in_seconds: i32,
    pub demo_url: String,
    pub map_name: String,
    pub url: String,
    pub game_mode: String,
    pub winner_id: String,
    pub winner_name: String,
    pub teams: Vec<FaceitTeam>,
    pub players: Vec<FaceitPlayer>,
    pub download_status: FaceitDownloadStatus,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FaceitMatchRow {
    pub id: String,
    pub game: Game,
    pub date: DateTime<Utc>,
    pub duration_in_seconds: i32,
    pub demo_url: String,
    pub map_name: String,
    pub url: String,
    pub game_mode: String,
    pub winner_id: String,
    pub winner_name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InsertableFaceitMatchTeam {
    pub faceit_id: String,
    pub name: String,
    pub score: i32,
    pub first_half_score: i32,
    pub second_half_score: i32,
    pub overtime_score: i32,
    pub faceit_match_id: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InsertableFaceitMatchPlayer {
    pub faceit_id: String,
    pub name: String,
    pub avatar_url: String,
    pub team_id: String,
    pub team_name: String,
    pub kill_count: i32,
    pub assist_count: i32,
    pub death_count: i32,
    pub kill_death_ratio: f64,
    pub kill_per_round: f64,
    pub headshot_count: i32,
    pub headshot_percentage: f64,
    pub mvp_count: i32,
    pub five_kill_count: i32,
    pub four_kill_count: i32,
    pub three_kill_count: i32,
    pub faceit_match_id: String,
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/faceit-matches/fetch-faceit-matches.ts
#[derive(Debug, Clone, PartialEq)]
pub struct FetchFaceitMatchesPlan {
    pub matches_query: SqlQuery,
    pub players_query: SqlQuery,
    pub teams_query: SqlQuery,
}

pub fn build_fetch_faceit_matches_queries(ids: &[String]) -> Option<FetchFaceitMatchesPlan> {
    if ids.is_empty() {
        return None;
    }

    let mut mp = ParamCollector::new();
    let m_in = mp.bind_in(ids.iter().cloned());
    let matches_query = mp.finish(format!("SELECT * FROM \"faceit_matches\" WHERE \"id\" IN {m_in}"));

    let mut pp = ParamCollector::new();
    let p_in = pp.bind_in(ids.iter().cloned());
    let players_query = pp.finish(format!(
        "SELECT * FROM \"faceit_match_players\" WHERE \"faceit_match_id\" IN {p_in}"
    ));

    let mut tp = ParamCollector::new();
    let t_in = tp.bind_in(ids.iter().cloned());
    let teams_query = tp.finish(format!(
        "SELECT * FROM \"faceit_match_teams\" WHERE \"faceit_match_id\" IN {t_in}"
    ));

    Some(FetchFaceitMatchesPlan {
        matches_query,
        players_query,
        teams_query,
    })
}

pub fn assemble_faceit_matches<F>(
    match_rows: &[FaceitMatchRow],
    player_rows: &[InsertableFaceitMatchPlayer],
    team_rows: &[InsertableFaceitMatchTeam],
    download_folder_path: Option<&str>,
    mut resolve_download_status: F,
) -> Vec<FaceitMatch>
where
    F: FnMut(Option<&str>, &str, &str) -> FaceitDownloadStatus,
{
    match_rows
        .iter()
        .map(|row| {
            let players = player_rows
                .iter()
                .filter(|p| p.faceit_match_id == row.id)
                .map(|p| FaceitPlayer {
                    id: p.faceit_id.clone(),
                    name: p.name.clone(),
                    avatar_url: p.avatar_url.clone(),
                    team_id: p.team_id.clone(),
                    team_name: p.team_name.clone(),
                    kill_count: p.kill_count,
                    assist_count: p.assist_count,
                    death_count: p.death_count,
                    kill_death_ratio: p.kill_death_ratio,
                    kill_per_round: p.kill_per_round,
                    headshot_count: p.headshot_count,
                    headshot_percentage: p.headshot_percentage,
                    mvp_count: p.mvp_count,
                    five_kill_count: p.five_kill_count,
                    four_kill_count: p.four_kill_count,
                    three_kill_count: p.three_kill_count,
                })
                .collect();
            let teams = team_rows
                .iter()
                .filter(|t| t.faceit_match_id == row.id)
                .map(|t| FaceitTeam {
                    id: t.faceit_id.clone(),
                    name: t.name.clone(),
                    score: t.score,
                    first_half_score: t.first_half_score,
                    second_half_score: t.second_half_score,
                    overtime_score: t.overtime_score,
                })
                .collect();

            FaceitMatch {
                id: row.id.clone(),
                game: row.game,
                date: format_iso_millis(&row.date),
                duration_in_seconds: row.duration_in_seconds,
                demo_url: row.demo_url.clone(),
                map_name: row.map_name.clone(),
                url: row.url.clone(),
                game_mode: row.game_mode.clone(),
                winner_id: row.winner_id.clone(),
                winner_name: row.winner_name.clone(),
                teams,
                players,
                download_status: resolve_download_status(download_folder_path, &row.id, &row.demo_url),
            }
        })
        .collect()
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/faceit-matches/insert-faceit-match.ts
pub fn match_to_row(m: &FaceitMatch) -> Result<FaceitMatchRow, DatabasePart2Error> {
    let date = DateTime::parse_from_rfc3339(&m.date)
        .map(|dt| dt.with_timezone(&Utc))
        .map_err(|_| DatabasePart2Error::InvalidMatchDate {
            value: m.date.clone(),
        })?;

    Ok(FaceitMatchRow {
        id: m.id.clone(),
        game: m.game,
        date,
        duration_in_seconds: m.duration_in_seconds,
        demo_url: m.demo_url.clone(),
        map_name: m.map_name.clone(),
        url: m.url.clone(),
        game_mode: m.game_mode.clone(),
        winner_id: m.winner_id.clone(),
        winner_name: m.winner_name.clone(),
    })
}

pub fn build_team_rows(m: &FaceitMatch) -> Vec<InsertableFaceitMatchTeam> {
    m.teams
        .iter()
        .map(|team| InsertableFaceitMatchTeam {
            faceit_id: team.id.clone(),
            name: team.name.clone(),
            score: team.score,
            first_half_score: team.first_half_score,
            second_half_score: team.second_half_score,
            overtime_score: team.overtime_score,
            faceit_match_id: m.id.clone(),
        })
        .collect()
}

pub fn build_player_rows(m: &FaceitMatch) -> Vec<InsertableFaceitMatchPlayer> {
    m.players
        .iter()
        .map(|player| InsertableFaceitMatchPlayer {
            faceit_id: player.id.clone(),
            name: player.name.clone(),
            avatar_url: player.avatar_url.clone(),
            team_id: player.team_id.clone(),
            team_name: player.team_name.clone(),
            kill_count: player.kill_count,
            assist_count: player.assist_count,
            death_count: player.death_count,
            kill_death_ratio: player.kill_death_ratio,
            kill_per_round: player.kill_per_round,
            headshot_count: player.headshot_count,
            headshot_percentage: player.headshot_percentage,
            mvp_count: player.mvp_count,
            five_kill_count: player.five_kill_count,
            four_kill_count: player.four_kill_count,
            three_kill_count: player.three_kill_count,
            faceit_match_id: m.id.clone(),
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq)]
pub struct InsertFaceitMatchPlan {
    pub match_insert: SqlQuery,
    pub teams_insert: Option<SqlQuery>,
    pub players_insert: Option<SqlQuery>,
}

pub fn build_insert_faceit_match_plan(
    m: &FaceitMatch,
) -> Result<InsertFaceitMatchPlan, DatabasePart2Error> {
    let row = match_to_row(m)?;
    let mut mp = ParamCollector::new();
    let match_cols = [
        mp.bind(row.id),
        mp.bind(row.game.as_str()),
        mp.bind(format_iso_millis(&row.date)),
        mp.bind(row.duration_in_seconds),
        mp.bind(row.demo_url),
        mp.bind(row.map_name),
        mp.bind(row.url),
        mp.bind(row.game_mode),
        mp.bind(row.winner_id),
        mp.bind(row.winner_name),
    ];
    let match_insert = mp.finish(format!(
        "INSERT INTO \"faceit_matches\" (\"id\", \"game\", \"date\", \"duration_in_seconds\", \"demo_url\", \"map_name\", \"url\", \"game_mode\", \"winner_id\", \"winner_name\") VALUES ({})",
        match_cols.join(", ")
    ));

    let teams = build_team_rows(m);
    let teams_insert = if teams.is_empty() {
        None
    } else {
        let mut tp = ParamCollector::new();
        let value_groups: Vec<String> = teams
            .into_iter()
            .map(|t| {
                let vals = [
                    tp.bind(t.faceit_id),
                    tp.bind(t.name),
                    tp.bind(t.score),
                    tp.bind(t.first_half_score),
                    tp.bind(t.second_half_score),
                    tp.bind(t.overtime_score),
                    tp.bind(t.faceit_match_id),
                ];
                format!("({})", vals.join(", "))
            })
            .collect();
        Some(tp.finish(format!(
            "INSERT INTO \"faceit_match_teams\" (\"faceit_id\", \"name\", \"score\", \"first_half_score\", \"second_half_score\", \"overtime_score\", \"faceit_match_id\") VALUES {}",
            value_groups.join(", ")
        )))
    };

    let players = build_player_rows(m);
    let players_insert = if players.is_empty() {
        None
    } else {
        let mut pp = ParamCollector::new();
        let value_groups: Vec<String> = players
            .into_iter()
            .map(|p| {
                let vals = [
                    pp.bind(p.faceit_id),
                    pp.bind(p.name),
                    pp.bind(p.avatar_url),
                    pp.bind(p.team_id),
                    pp.bind(p.team_name),
                    pp.bind(p.kill_count),
                    pp.bind(p.assist_count),
                    pp.bind(p.death_count),
                    pp.bind(p.kill_death_ratio),
                    pp.bind(p.kill_per_round),
                    pp.bind(p.headshot_count),
                    pp.bind(p.headshot_percentage),
                    pp.bind(p.mvp_count),
                    pp.bind(p.five_kill_count),
                    pp.bind(p.four_kill_count),
                    pp.bind(p.three_kill_count),
                    pp.bind(p.faceit_match_id),
                ];
                format!("({})", vals.join(", "))
            })
            .collect();
        Some(pp.finish(format!(
            "INSERT INTO \"faceit_match_players\" (\"faceit_id\", \"name\", \"avatar_url\", \"team_id\", \"team_name\", \"kill_count\", \"assist_count\", \"death_count\", \"kill_death_ratio\", \"kill_per_round\", \"headshot_count\", \"headshot_percentage\", \"mvp_count\", \"five_kill_count\", \"four_kill_count\", \"three_kill_count\", \"faceit_match_id\") VALUES {}",
            value_groups.join(", ")
        )))
    };

    Ok(InsertFaceitMatchPlan {
        match_insert,
        teams_insert,
        players_insert,
    })
}

/// Mirrors upstream `insertFaceitMatch` catch block: silently ignores PostgreSQL `23505` unique violation.
pub fn ignore_faceit_unique_violation(result: Result<(), DatabasePart2Error>) -> Result<(), DatabasePart2Error> {
    match result {
        Err(ref err) if is_pg_error_code(err, pg_error_code::UNIQUE_VIOLATION) => Ok(()),
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fetch_faceit_matches_empty_returns_none() {
        assert!(build_fetch_faceit_matches_queries(&[]).is_none());
        let plan = build_fetch_faceit_matches_queries(&["m1".to_owned(), "m2".to_owned()]).unwrap();
        assert_eq!(
            plan.matches_query.sql,
            "SELECT * FROM \"faceit_matches\" WHERE \"id\" IN ($1, $2)"
        );
        assert_eq!(plan.players_query.params.len(), 2);
        assert_eq!(plan.teams_query.params.len(), 2);
    }

    #[test]
    fn insert_and_assemble_faceit_match_roundtrip() {
        let m = FaceitMatch {
            id: "1-abc".to_owned(),
            game: Game::Cs2,
            date: "2026-01-01T12:00:00.000Z".to_owned(),
            duration_in_seconds: 2400,
            demo_url: "https://example.invalid/demo.dem.gz".to_owned(),
            map_name: "de_mirage".to_owned(),
            url: "https://www.faceit.com/en/cs2/room/1-abc".to_owned(),
            game_mode: "5v5".to_owned(),
            winner_id: "t1".to_owned(),
            winner_name: "Alpha".to_owned(),
            teams: vec![FaceitTeam {
                id: "t1".to_owned(),
                name: "Alpha".to_owned(),
                score: 13,
                first_half_score: 7,
                second_half_score: 6,
                overtime_score: 0,
            }],
            players: vec![FaceitPlayer {
                id: "p1".to_owned(),
                name: "Alice".to_owned(),
                avatar_url: String::new(),
                team_id: "t1".to_owned(),
                team_name: "Alpha".to_owned(),
                kill_count: 20,
                assist_count: 5,
                death_count: 10,
                kill_death_ratio: 2.0,
                kill_per_round: 1.0,
                headshot_count: 12,
                headshot_percentage: 60.0,
                mvp_count: 4,
                five_kill_count: 0,
                four_kill_count: 1,
                three_kill_count: 2,
            }],
            download_status: FaceitDownloadStatus::NotDownloaded,
        };
        let plan = build_insert_faceit_match_plan(&m).unwrap();
        assert!(plan.match_insert.sql.contains("INSERT INTO \"faceit_matches\""));
        assert!(plan.teams_insert.is_some());
        assert!(plan.players_insert.is_some());

        let row = match_to_row(&m).unwrap();
        let assembled = assemble_faceit_matches(
            &[row],
            &build_player_rows(&m),
            &build_team_rows(&m),
            Some("/downloads"),
            |_, _, _| FaceitDownloadStatus::Downloaded,
        );
        assert_eq!(assembled.len(), 1);
        assert_eq!(assembled[0].download_status, FaceitDownloadStatus::Downloaded);
        assert_eq!(assembled[0].players[0].name, "Alice");
    }

    #[test]
    fn unique_violation_is_ignored() {
        let dup = DatabasePart2Error::Database {
            code: Some(pg_error_code::UNIQUE_VIOLATION.to_owned()),
            message: "duplicate key".to_owned(),
        };
        assert!(ignore_faceit_unique_violation(Err(dup)).is_ok());
        let other = DatabasePart2Error::Database {
            code: Some("42P01".to_owned()),
            message: "missing table".to_owned(),
        };
        assert!(ignore_faceit_unique_violation(Err(other)).is_err());
    }
}
