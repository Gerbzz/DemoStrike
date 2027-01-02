use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::super::match_queries::{MatchFilters, apply_match_filters};
use super::super::sql::{ParamCollector, SqlQuery, is_blank_string};
use super::super::types::{DatabasePart2Error, Team, TeamLetter, TeamRow, WeaponType};
use super::mappers::{CollateralKillPerMatch, MatchTablePlayer};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/matches/delete-matches-by-checksums.ts
pub fn build_delete_matches_by_checksums_query(checksums: &[String]) -> Option<SqlQuery> {
    if checksums.is_empty() {
        return None;
    }
    let mut p = ParamCollector::new();
    let list = p.bind_in(checksums.iter().cloned());
    Some(p.finish(format!("DELETE FROM \"matches\" WHERE \"checksum\" IN {list}")))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/matches/fetch-collateral-kill-count-per-match.ts
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CollateralKillCountRow {
    pub collateral_kill_count: i32,
    pub checksum: String,
}

pub fn build_fetch_collateral_kill_count_per_match_query(checksums: Option<&[String]>) -> SqlQuery {
    let mut p = ParamCollector::new();
    let excluded = [
        WeaponType::Equipment.as_str(),
        WeaponType::Grenade.as_str(),
        WeaponType::Unknown.as_str(),
        WeaponType::World.as_str(),
    ];
    let excl_in = p.bind_in(excluded);
    let mut wheres = vec![format!("\"weapon_type\" NOT IN {excl_in}")];
    if let Some(list) = checksums.filter(|s| !s.is_empty()) {
        let chk_in = p.bind_in(list.iter().cloned());
        wheres.push(format!("\"match_checksum\" IN {chk_in}"));
    }
    p.finish(format!(
        "WITH \"collateral_kills\" AS (SELECT \"match_checksum\" AS \"checksum\", COUNT(\"tick\") AS \"tick\" FROM \"kills\" WHERE {} GROUP BY \"tick\", \"killer_steam_id\", \"match_checksum\" HAVING COUNT(\"tick\") > 1) SELECT \"checksum\", COUNT(\"checksum\") AS \"collateralKillCount\" FROM \"collateral_kills\" GROUP BY \"tick\", \"checksum\"",
        wheres.join(" AND ")
    ))
}

pub fn fold_collateral_kill_counts(rows: &[CollateralKillCountRow]) -> CollateralKillPerMatch {
    let mut map = HashMap::new();
    for row in rows {
        map.insert(row.checksum.clone(), row.collateral_kill_count);
    }
    map
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/matches/fetch-match-checksums.ts
pub fn build_fetch_match_checksums_query() -> SqlQuery {
    SqlQuery::static_sql("SELECT \"checksum\" FROM \"matches\"")
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/matches/fetch-match-count.ts
pub fn build_fetch_match_count_query() -> SqlQuery {
    SqlQuery::static_sql("SELECT COUNT(\"checksum\") AS \"matchCount\" FROM \"matches\"")
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/matches/fetch-match-table.ts
pub fn build_fetch_match_table_query(checksum: &str) -> SqlQuery {
    let mut p = ParamCollector::new();
    let a = p.bind(TeamLetter::A.as_str());
    let b = p.bind(TeamLetter::B.as_str());
    let c = p.bind(checksum);
    p.finish(format!(
        "SELECT \"matches\".*, \"demos\".\"name\", \"demos\".\"game\", \"demos\".\"source\", \"demos\".\"type\", \"demos\".\"date\", \"demos\".\"map_name\", \"demos\".\"tick_count\", \"demos\".\"tickrate\", \"demos\".\"framerate\", \"demos\".\"duration\", \"demos\".\"server_name\", \"demos\".\"client_name\", \"demos\".\"network_protocol\", \"demos\".\"build_number\", \"demos\".\"share_code\", \"teamA\".\"name\" AS \"teamAName\", \"teamA\".\"score\" AS \"teamAScore\", \"teamB\".\"name\" AS \"teamBName\", \"teamB\".\"score\" AS \"teamBScore\", SUM(\"players\".\"five_kill_count\") AS \"fiveKillCount\", SUM(\"players\".\"four_kill_count\") AS \"fourKillCount\", SUM(\"players\".\"three_kill_count\") AS \"threeKillCount\", ROUND(AVG(players.hltv_rating_2)::numeric, 2) AS \"hltvRating2\", \"comments\".\"comment\", \"player_ban_count\" AS \"banned_player_count\" FROM \"matches\" INNER JOIN \"demos\" ON \"demos\".\"checksum\" = \"matches\".\"checksum\" INNER JOIN \"teams\" AS \"teamA\" ON \"teamA\".\"letter\" = {a} AND \"teamA\".\"match_checksum\" = \"matches\".\"checksum\" INNER JOIN \"teams\" AS \"teamB\" ON \"teamB\".\"letter\" = {b} AND \"teamB\".\"match_checksum\" = \"matches\".\"checksum\" LEFT JOIN \"players\" ON \"players\".\"match_checksum\" = \"matches\".\"checksum\" LEFT JOIN \"player_ban_per_match\" ON \"player_ban_per_match\".\"match_checksum\" = \"matches\".\"checksum\" LEFT JOIN \"comments\" ON \"comments\".\"checksum\" = \"matches\".\"checksum\" WHERE \"matches\".\"checksum\" = {c} GROUP BY \"matches\".\"checksum\", \"demos\".\"name\", \"demos\".\"game\", \"demos\".\"source\", \"demos\".\"type\", \"demos\".\"date\", \"demos\".\"map_name\", \"demos\".\"tick_count\", \"demos\".\"tickrate\", \"demos\".\"framerate\", \"demos\".\"duration\", \"demos\".\"server_name\", \"demos\".\"client_name\", \"demos\".\"network_protocol\", \"demos\".\"build_number\", \"demos\".\"share_code\", \"comment\", \"teamA\".\"name\", \"teamB\".\"name\", \"teamA\".\"score\", \"teamB\".\"score\", \"banned_player_count\""
    ))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/matches/fetch-match-team-a.ts
pub fn build_fetch_match_team_a_query(checksum: &str) -> SqlQuery {
    let mut p = ParamCollector::new();
    let c = p.bind(checksum);
    let a = p.bind(TeamLetter::A.as_str());
    p.finish(format!(
        "SELECT * FROM \"teams\" WHERE \"match_checksum\" = {c} AND \"letter\" = {a}"
    ))
}

pub fn unwrap_team_a(row: Option<TeamRow>) -> Result<Team, DatabasePart2Error> {
    row.map(Team::from).ok_or(DatabasePart2Error::TeamANotFound)
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/matches/fetch-match-team-b.ts
pub fn build_fetch_match_team_b_query(checksum: &str) -> SqlQuery {
    let mut p = ParamCollector::new();
    let c = p.bind(checksum);
    let b = p.bind(TeamLetter::B.as_str());
    p.finish(format!(
        "SELECT * FROM \"teams\" WHERE \"match_checksum\" = {c} AND \"letter\" = {b}"
    ))
}

pub fn unwrap_team_b(row: Option<TeamRow>) -> Result<Team, DatabasePart2Error> {
    row.map(Team::from).ok_or(DatabasePart2Error::TeamBNotFound)
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/matches/fetch-matches-by-checksums.ts
pub const MATCH_HYDRATION_CHILD_TABLES: &[&str] = &[
    "players",
    "rounds",
    "kills",
    "clutches",
    "bombs_planted",
    "bombs_defused",
    "bombs_exploded",
    "hostage_rescued",
    "damages",
    "player_blinds",
    "player_economies",
    "player_buys",
    "shots",
    "chat_messages",
    "chicken_deaths",
    "teams_economy_stats",
];

pub fn build_fetch_matches_by_checksums_query(checksums: &[String]) -> Option<SqlQuery> {
    if checksums.is_empty() {
        return None;
    }
    let mut p = ParamCollector::new();
    let list = p.bind_in(checksums.iter().cloned());
    Some(p.finish(format!(
        "SELECT \"matches\".*, \"demos\".*, \"comments\".\"comment\" FROM \"matches\" INNER JOIN \"demos\" ON \"demos\".\"checksum\" = \"matches\".\"checksum\" LEFT JOIN \"comments\" ON \"comments\".\"checksum\" = \"matches\".\"checksum\" WHERE \"matches\".\"checksum\" IN {list}"
    )))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/matches/fetch-matches-table.ts
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchTableFilters {
    #[serde(flatten)]
    pub base: MatchFilters,
    pub steam_id: Option<String>,
    pub team_name: Option<String>,
}

pub fn build_fetch_matches_table_query(filters: &MatchTableFilters) -> SqlQuery {
    let mut p = ParamCollector::new();
    let a = p.bind(TeamLetter::A.as_str());
    let b = p.bind(TeamLetter::B.as_str());
    let mut joins = vec![
        "INNER JOIN \"demos\" ON \"demos\".\"checksum\" = \"matches\".\"checksum\"".to_owned(),
        format!(
            "INNER JOIN \"teams\" AS \"teamA\" ON \"teamA\".\"match_checksum\" = \"matches\".\"checksum\" AND \"teamA\".\"letter\" = {a}"
        ),
        format!(
            "INNER JOIN \"teams\" AS \"teamB\" ON \"teamB\".\"match_checksum\" = \"matches\".\"checksum\" AND \"teamB\".\"letter\" = {b}"
        ),
        "LEFT JOIN \"players\" ON \"players\".\"match_checksum\" = \"matches\".\"checksum\"".to_owned(),
        "LEFT JOIN \"comments\" ON \"comments\".\"checksum\" = \"matches\".\"checksum\"".to_owned(),
        "LEFT JOIN \"player_ban_per_match\" ON \"player_ban_per_match\".\"match_checksum\" = \"matches\".\"checksum\"".to_owned(),
    ];
    let mut wheres = Vec::new();
    apply_match_filters(&filters.base, &mut p, &mut joins, &mut wheres);
    if let Some(steam_id) = filters.steam_id.as_deref().filter(|s| !s.is_empty()) {
        let s = p.bind(steam_id);
        wheres.push(format!("\"players\".\"steam_id\" = {s}"));
    }
    if let Some(team_name) = filters.team_name.as_deref().filter(|s| !s.is_empty()) {
        let t1 = p.bind(team_name);
        let t2 = p.bind(team_name);
        wheres.push(format!("(\"teamA\".\"name\" = {t1} OR \"teamB\".\"name\" = {t2})"));
    }
    let where_clause = if wheres.is_empty() {
        String::new()
    } else {
        format!(" WHERE {}", wheres.join(" AND "))
    };
    p.finish(format!(
        "SELECT \"matches\".\"checksum\", \"matches\".\"demo_path\", \"matches\".\"game_type\", \"matches\".\"game_mode\", \"matches\".\"game_mode_str\", \"matches\".\"is_ranked\", \"matches\".\"kill_count\", \"matches\".\"death_count\", \"matches\".\"assist_count\", \"matches\".\"shot_count\", \"matches\".\"analyze_date\", \"matches\".\"winner_name\", \"matches\".\"winner_side\", \"matches\".\"overtime_count\", \"matches\".\"max_rounds\", \"matches\".\"has_vac_live_ban\", \"demos\".\"name\", \"demos\".\"game\", \"demos\".\"source\", \"demos\".\"type\", \"demos\".\"date\", \"demos\".\"map_name\", \"demos\".\"tick_count\", \"demos\".\"tickrate\", \"demos\".\"framerate\", \"demos\".\"duration\", \"demos\".\"server_name\", \"demos\".\"client_name\", \"demos\".\"network_protocol\", \"demos\".\"build_number\", \"demos\".\"share_code\", \"teamA\".\"name\" AS \"teamAName\", \"teamA\".\"score\" AS \"teamAScore\", \"teamB\".\"name\" AS \"teamBName\", \"teamB\".\"score\" AS \"teamBScore\", SUM(\"players\".\"five_kill_count\") AS \"fiveKillCount\", SUM(\"players\".\"four_kill_count\") AS \"fourKillCount\", SUM(\"players\".\"three_kill_count\") AS \"threeKillCount\", ROUND(AVG(players.hltv_rating_2)::numeric, 2) AS \"hltvRating2\", \"comments\".\"comment\", \"player_ban_count\" AS \"banned_player_count\" FROM \"matches\" {}{where_clause} GROUP BY \"matches\".\"checksum\", \"demos\".\"name\", \"demos\".\"game\", \"demos\".\"source\", \"demos\".\"type\", \"demos\".\"date\", \"demos\".\"map_name\", \"demos\".\"tick_count\", \"demos\".\"tickrate\", \"demos\".\"framerate\", \"demos\".\"duration\", \"demos\".\"server_name\", \"demos\".\"client_name\", \"demos\".\"network_protocol\", \"demos\".\"build_number\", \"demos\".\"share_code\", \"comment\", \"teamAName\", \"teamBName\", \"teamAScore\", \"teamBScore\", \"banned_player_count\"",
        joins.join(" ")
    ))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/matches/fetch-players-per-match.ts
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchPlayerSummaryRow {
    pub steam_id: String,
    pub name: String,
    pub team_name: String,
    pub checksum: String,
}

pub fn build_fetch_players_per_match_query(checksums: &[String]) -> SqlQuery {
    let mut p = ParamCollector::new();
    let arr = p.bind(super::super::sql::SqlParam::TextArray(checksums.to_vec()));
    p.finish(format!(
        "SELECT \"steam_id\" AS \"steamId\", \"name\", \"team_name\" AS \"teamName\", \"match_checksum\" AS \"checksum\" FROM \"players\" WHERE \"players\".\"match_checksum\" = ANY({arr}) ORDER BY \"players\".\"name\" ASC"
    ))
}

pub fn group_players_per_match(
    rows: Vec<MatchPlayerSummaryRow>,
) -> HashMap<String, Vec<MatchTablePlayer>> {
    let mut map: HashMap<String, Vec<MatchTablePlayer>> = HashMap::new();
    for row in rows {
        map.entry(row.checksum).or_default().push(MatchTablePlayer {
            steam_id: row.steam_id,
            name: row.name,
            team_name: row.team_name,
        });
    }
    map
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/matches/fetch-team-names-per-checksum.ts
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamNamesRow {
    pub checksum: String,
    pub team_name_a: String,
    pub team_name_b: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchTeamNames {
    pub team_name_a: String,
    pub team_name_b: String,
}

pub type TeamNamesPerChecksum = HashMap<String, MatchTeamNames>;

pub fn build_fetch_team_names_per_checksum_query(checksums: &[String]) -> Option<SqlQuery> {
    if checksums.is_empty() {
        return None;
    }
    let mut p = ParamCollector::new();
    let list = p.bind_in(checksums.iter().cloned());
    let a = p.bind(TeamLetter::A.as_str());
    let b = p.bind(TeamLetter::B.as_str());
    Some(p.finish(format!(
        "SELECT \"ta\".\"match_checksum\" AS \"checksum\", \"ta\".\"name\" AS \"teamNameA\", \"tb\".\"name\" AS \"teamNameB\" FROM \"teams\" AS \"ta\" INNER JOIN \"teams\" AS \"tb\" ON \"ta\".\"match_checksum\" = \"tb\".\"match_checksum\" WHERE \"ta\".\"match_checksum\" IN {list} AND \"ta\".\"letter\" = {a} AND \"tb\".\"letter\" = {b}"
    )))
}

pub fn fold_team_names_per_checksum(rows: Vec<TeamNamesRow>) -> TeamNamesPerChecksum {
    rows.into_iter()
        .map(|row| {
            (
                row.checksum,
                MatchTeamNames {
                    team_name_a: row.team_name_a,
                    team_name_b: row.team_name_b,
                },
            )
        })
        .collect()
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/matches/update-match-demo-location.ts
pub fn build_update_match_demo_location_query(checksum: &str, demo_path: &str) -> SqlQuery {
    let sanitized = demo_path.replace('\\', "/");
    let mut p = ParamCollector::new();
    let path_p = p.bind(sanitized);
    let chk_p = p.bind(checksum);
    p.finish(format!(
        "UPDATE \"matches\" SET \"demo_path\" = {path_p} WHERE \"checksum\" = {chk_p}"
    ))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/matches/update-matches-teams-names.ts
pub fn build_update_team_name_queries(
    checksum: &str,
    old_name: &str,
    new_name: &str,
    opponent_team_name: &str,
    letter: TeamLetter,
) -> Result<Vec<SqlQuery>, DatabasePart2Error> {
    if is_blank_string(new_name) || new_name == old_name {
        return Ok(Vec::new());
    }
    if new_name == opponent_team_name {
        return Err(DatabasePart2Error::DuplicateTeamName(new_name.to_owned()));
    }

    let round_col = match letter {
        TeamLetter::A => "team_a_name",
        TeamLetter::B => "team_b_name",
    };

    let make_update = |table: &str, set_col: &str, chk_col: &str, where_col: &str| {
        let mut p = ParamCollector::new();
        let new_p = p.bind(new_name);
        let chk_p = p.bind(checksum);
        let old_p = p.bind(old_name);
        p.finish(format!(
            "UPDATE \"{table}\" SET \"{set_col}\" = {new_p} WHERE \"{chk_col}\" = {chk_p} AND \"{where_col}\" = {old_p}"
        ))
    };

    let mut team_p = ParamCollector::new();
    let t_new = team_p.bind(new_name);
    let t_chk = team_p.bind(checksum);
    let t_letter = team_p.bind(letter.as_str());
    let team_update = team_p.finish(format!(
        "UPDATE \"teams\" SET \"name\" = {t_new} WHERE \"match_checksum\" = {t_chk} AND \"letter\" = {t_letter}"
    ));

    Ok(vec![
        team_update,
        make_update("matches", "winner_name", "checksum", "winner_name"),
        make_update("players", "team_name", "match_checksum", "team_name"),
        make_update("rounds", round_col, "match_checksum", round_col),
        make_update("rounds", "winner_name", "match_checksum", "winner_name"),
        make_update("kills", "killer_team_name", "match_checksum", "killer_team_name"),
        make_update("kills", "victim_team_name", "match_checksum", "victim_team_name"),
        make_update("kills", "assister_team_name", "match_checksum", "assister_team_name"),
        make_update("damages", "attacker_team_name", "match_checksum", "attacker_team_name"),
        make_update("damages", "victim_team_name", "match_checksum", "victim_team_name"),
        make_update("decoys_start", "thrower_team_name", "match_checksum", "thrower_team_name"),
        make_update("flashbangs_explode", "thrower_team_name", "match_checksum", "thrower_team_name"),
        make_update("grenade_bounces", "thrower_team_name", "match_checksum", "thrower_team_name"),
        make_update("grenade_positions", "thrower_team_name", "match_checksum", "thrower_team_name"),
        make_update("grenade_projectiles_destroy", "thrower_team_name", "match_checksum", "thrower_team_name"),
        make_update("he_grenades_explode", "thrower_team_name", "match_checksum", "thrower_team_name"),
        make_update("shots", "player_team_name", "match_checksum", "player_team_name"),
        make_update("smokes_start", "thrower_team_name", "match_checksum", "thrower_team_name"),
    ])
}

#[derive(Debug, Clone, PartialEq)]
pub struct MatchTeamRenamePlan {
    pub checksum: String,
    pub queries: Vec<SqlQuery>,
    pub updated_names: Option<MatchTeamNames>,
}

pub fn plan_update_matches_teams_names(
    checksums: &[String],
    team_name_a: &str,
    team_name_b: &str,
    existing: &TeamNamesPerChecksum,
) -> Result<Vec<MatchTeamRenamePlan>, DatabasePart2Error> {
    if team_name_a == team_name_b {
        return Err(DatabasePart2Error::DuplicateTeamName(team_name_a.to_owned()));
    }
    let mut plans = Vec::with_capacity(checksums.len());
    for checksum in checksums {
        let names = existing
            .get(checksum)
            .ok_or(DatabasePart2Error::TeamsNotFound)?;
        let opp_a = if is_blank_string(team_name_b) {
            names.team_name_b.as_str()
        } else {
            team_name_b
        };
        let opp_b = if is_blank_string(team_name_a) {
            names.team_name_a.as_str()
        } else {
            team_name_a
        };
        let mut queries = build_update_team_name_queries(
            checksum,
            &names.team_name_a,
            team_name_a,
            opp_a,
            TeamLetter::A,
        )?;
        let new_a = if is_blank_string(team_name_a) || team_name_a == names.team_name_a {
            names.team_name_a.as_str()
        } else {
            team_name_a
        };
        let b_queries = build_update_team_name_queries(
            checksum,
            &names.team_name_b,
            team_name_b,
            opp_b,
            TeamLetter::B,
        )?;
        let new_b = if is_blank_string(team_name_b) || team_name_b == names.team_name_b {
            names.team_name_b.as_str()
        } else {
            team_name_b
        };
        queries.extend(b_queries);
        let updated_names = if new_a != names.team_name_a || new_b != names.team_name_b {
            Some(MatchTeamNames {
                team_name_a: new_a.to_owned(),
                team_name_b: new_b.to_owned(),
            })
        } else {
            None
        };
        plans.push(MatchTeamRenamePlan {
            checksum: checksum.clone(),
            queries,
            updated_names,
        });
    }
    Ok(plans)
}

#[cfg(test)]
mod tests {
    use super::super::super::sql::SqlParam;
    use super::*;

    #[test]
    fn match_queries_build_expected_sql() {
        assert!(build_delete_matches_by_checksums_query(&[]).is_none());
        let del = build_delete_matches_by_checksums_query(&["c1".to_owned(), "c2".to_owned()]).unwrap();
        assert_eq!(del.sql, "DELETE FROM \"matches\" WHERE \"checksum\" IN ($1, $2)");

        let collat = build_fetch_collateral_kill_count_per_match_query(Some(&["c1".to_owned()]));
        assert!(collat.sql.contains("WITH \"collateral_kills\" AS"));
        assert!(collat.sql.contains("HAVING COUNT(\"tick\") > 1"));

        assert_eq!(build_fetch_match_checksums_query().sql, "SELECT \"checksum\" FROM \"matches\"");
        assert_eq!(
            build_fetch_match_count_query().sql,
            "SELECT COUNT(\"checksum\") AS \"matchCount\" FROM \"matches\""
        );
        assert!(build_fetch_match_table_query("c1").sql.contains("player_ban_per_match"));
        assert!(build_fetch_match_team_a_query("c1").sql.contains("\"letter\" = $2"));
        assert!(build_fetch_match_team_b_query("c1").sql.contains("\"letter\" = $2"));
        assert!(unwrap_team_a(None).is_err());
        assert!(unwrap_team_b(None).is_err());
        assert!(build_fetch_matches_by_checksums_query(&["c1".to_owned()]).is_some());
        assert_eq!(MATCH_HYDRATION_CHILD_TABLES.len(), 16);

        let table_q = build_fetch_matches_table_query(&MatchTableFilters {
            steam_id: Some("7656".to_owned()),
            team_name: Some("Alpha".to_owned()),
            ..MatchTableFilters::default()
        });
        assert!(table_q.sql.contains("\"players\".\"steam_id\" ="));
        assert!(table_q.sql.contains("(\"teamA\".\"name\" ="));

        let ppm_q = build_fetch_players_per_match_query(&["c1".to_owned()]);
        assert!(ppm_q.sql.contains("= ANY($1)"));
        let grouped = group_players_per_match(vec![MatchPlayerSummaryRow {
            steam_id: "1".to_owned(),
            name: "A".to_owned(),
            team_name: "T".to_owned(),
            checksum: "c1".to_owned(),
        }]);
        assert_eq!(grouped["c1"].len(), 1);

        let loc = build_update_match_demo_location_query("c1", "C:\\demos\\m.dem");
        assert_eq!(loc.params[0], SqlParam::Text("C:/demos/m.dem".to_owned()));
    }

    #[test]
    fn update_matches_teams_names_plans_all_18_tables() {
        let mut existing = TeamNamesPerChecksum::new();
        existing.insert(
            "c1".to_owned(),
            MatchTeamNames {
                team_name_a: "OldA".to_owned(),
                team_name_b: "OldB".to_owned(),
            },
        );
        let err = plan_update_matches_teams_names(&["c1".to_owned()], "Same", "Same", &existing).unwrap_err();
        assert!(matches!(err, DatabasePart2Error::DuplicateTeamName(_)));

        let plans = plan_update_matches_teams_names(&["c1".to_owned()], "NewA", "OldB", &existing).unwrap();
        assert_eq!(plans[0].queries.len(), 18);
        assert_eq!(
            plans[0].updated_names,
            Some(MatchTeamNames {
                team_name_a: "NewA".to_owned(),
                team_name_b: "OldB".to_owned(),
            })
        );
    }
}
