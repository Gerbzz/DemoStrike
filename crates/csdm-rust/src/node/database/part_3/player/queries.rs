// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/player/fetch-collateral-kill-count-per-steam-ids.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/player/fetch-player-charts-data.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/player/fetch-player-clutches.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/player/fetch-player-collateral-kill-count.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/player/fetch-player-competitive-rank-history.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/player/fetch-player-enemy-count-per-rank.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/player/fetch-player-last-competitive-rank.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/player/fetch-player-last-matches.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/player/fetch-player-last-premier-rank.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/player/fetch-player-match-count-stats.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/player/fetch-player-opening-duels-stats.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/player/fetch-player-premier-rank-history.ts
//! SQL query builders, row mappers, and query helpers for single-player analytics.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use super::super::sql::{DbError, DbRow, MatchFilters, QueryBuilder, SqlExecutor, SqlQuery, apply_match_filters};
use super::super::types::{
    COMPETITIVE_RANK_GLOBAL_ELITE, COMPETITIVE_RANK_UNKNOWN, Clutch, CompetitiveRank,
    CompetitiveRankHistory, DemoSource, Game, LastMatch, PlayerChartsData, PlayerOpeningDuelsStats,
    PlayerOpeningDuelsStatsPerSide, PremierRank, PremierRankHistory, Rank, TeamLetter, TeamNumber,
    WeaponName, WeaponType,
};

fn excluded_collateral_weapon_types() -> Vec<String> {
    [
        WeaponType::Equipment,
        WeaponType::Grenade,
        WeaponType::Unknown,
        WeaponType::World,
    ]
    .into_iter()
    .map(|wt| wt.as_str().to_owned())
    .collect()
}

/// Builds collateral kill counts per steam ID query (`fetch-collateral-kill-count-per-steam-ids.ts`).
pub fn build_collateral_kill_count_per_steam_id_query(checksum: &str) -> SqlQuery {
    let excluded = excluded_collateral_weapon_types();
    let mut cte = QueryBuilder::new("SELECT killer_steam_id, COUNT(tick) AS tick FROM kills");
    cte.where_eq("match_checksum", checksum);
    cte.where_in_strings("weapon_type", &excluded);
    let mut cte_sql = cte.build();
    // Flip IN (...) into NOT IN (...) matching upstream `where('weapon_type', 'not in', ...)`.
    cte_sql.sql = cte_sql.sql.replace("weapon_type IN (", "weapon_type NOT IN (");
    cte_sql.sql.push_str(" GROUP BY tick, killer_steam_id HAVING COUNT(tick) > 1");
    SqlQuery::new(
        format!(
            "WITH collateral_kills AS ({}) \
             SELECT killer_steam_id AS \"steamId\", COUNT(killer_steam_id) AS \"collateralKillCount\" \
             FROM collateral_kills GROUP BY killer_steam_id",
            cte_sql.sql
        ),
        cte_sql.params,
    )
}

pub fn map_collateral_kill_count_per_steam_id(rows: &[DbRow]) -> Result<BTreeMap<String, i64>, DbError> {
    let mut map = BTreeMap::new();
    for row in rows {
        map.insert(row.get_string("steamId")?, row.get_i64("collateralKillCount")?);
    }
    Ok(map)
}

pub fn fetch_collateral_kill_count_per_steam_id<E: SqlExecutor>(
    executor: &E,
    checksum: &str,
) -> Result<BTreeMap<String, i64>, DbError> {
    let query = build_collateral_kill_count_per_steam_id_query(checksum);
    let rows = executor.query_all(&query)?;
    map_collateral_kill_count_per_steam_id(&rows)
}

/// Builds player chart trend query (`fetch-player-charts-data.ts`).
pub fn build_fetch_player_charts_data_query(steam_id: &str, filters: &MatchFilters) -> SqlQuery {
    let mut qb = QueryBuilder::new(
        "SELECT headshot_percentage AS \"headshotPercentage\", \
         average_damage_per_round AS \"averageDamagePerRound\", \
         kill_death_ratio AS \"killDeathRatio\", \
         to_char(demos.date, 'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"') AS \"matchDate\", \
         ROUND(COUNT(clutches.id) FILTER (WHERE clutches.won = TRUE) * 100.0 / GREATEST(COUNT(clutches.id), 1), 1)::numeric AS \"clutchWonPercentage\" \
         FROM players",
    );
    qb.add_join("INNER JOIN matches ON matches.checksum = players.match_checksum");
    qb.add_join("INNER JOIN demos ON demos.checksum = matches.checksum");
    qb.add_join(
        "LEFT JOIN clutches ON clutches.match_checksum = players.match_checksum AND players.steam_id = clutches.clutcher_steam_id",
    );
    qb.where_eq("steam_id", steam_id);
    apply_match_filters(&mut qb, filters);
    for col in [
        "\"headshotPercentage\"",
        "\"averageDamagePerRound\"",
        "\"killDeathRatio\"",
        "demos.date",
    ] {
        qb.add_group_by(col);
    }
    qb.add_order_by("date ASC");
    qb.build()
}

pub fn row_to_player_charts_data(row: &DbRow) -> Result<PlayerChartsData, DbError> {
    Ok(PlayerChartsData {
        headshot_percentage: row.get_f64("headshotPercentage")?,
        kill_death_ratio: row.get_f64("killDeathRatio")?,
        average_damage_per_round: row.get_f64("averageDamagePerRound")?,
        clutch_won_percentage: row.get_f64("clutchWonPercentage")?,
        match_date: row.get_string("matchDate")?,
    })
}

pub fn fetch_player_charts_data<E: SqlExecutor>(
    executor: &E,
    steam_id: &str,
    filters: &MatchFilters,
) -> Result<Vec<PlayerChartsData>, DbError> {
    let query = build_fetch_player_charts_data_query(steam_id, filters);
    executor.query_all(&query)?.iter().map(row_to_player_charts_data).collect()
}

/// Builds player clutches query (`fetch-player-clutches.ts`).
pub fn build_fetch_player_clutches_query(steam_id: &str, filters: Option<&MatchFilters>) -> SqlQuery {
    let mut qb = QueryBuilder::new("SELECT clutches.* FROM clutches");
    qb.add_join("INNER JOIN matches ON matches.checksum = clutches.match_checksum");
    qb.add_join("INNER JOIN demos ON demos.checksum = matches.checksum");
    qb.where_eq("clutches.clutcher_steam_id", steam_id);
    if let Some(filters) = filters {
        apply_match_filters(&mut qb, filters);
    }
    qb.build()
}

pub fn row_to_clutch(row: &DbRow) -> Result<Clutch, DbError> {
    Ok(Clutch {
        id: row.get_column_id("id")?,
        match_checksum: row.get_string("match_checksum")?,
        round_number: row.get_i32("round_number")?,
        tick: row.get_i32("tick")?,
        opponent_count: row.get_i32("opponent_count")?,
        side: TeamNumber::from_i64(row.get_i64("side")?),
        won: row.get_bool("won")?,
        clutcher_steam_id: row.get_string("clutcher_steam_id")?,
        clutcher_name: row.get_string("clutcher_name")?,
        has_clutcher_survived: row.get_bool("has_clutcher_survived")?,
        clutcher_kill_count: row.get_i32("clutcher_kill_count")?,
    })
}

pub fn fetch_player_clutches<E: SqlExecutor>(
    executor: &E,
    steam_id: &str,
    filters: Option<&MatchFilters>,
) -> Result<Vec<Clutch>, DbError> {
    let query = build_fetch_player_clutches_query(steam_id, filters);
    executor.query_all(&query)?.iter().map(row_to_clutch).collect()
}

/// Builds collateral kill count query for one player (`fetch-player-collateral-kill-count.ts`).
pub fn build_fetch_player_collateral_kill_count_query(steam_id: &str, filters: Option<&MatchFilters>) -> SqlQuery {
    let excluded = excluded_collateral_weapon_types();
    let mut cte = QueryBuilder::new("SELECT killer_steam_id, COUNT(tick) AS tick FROM kills");
    cte.add_join("INNER JOIN matches ON matches.checksum = kills.match_checksum");
    cte.add_join("INNER JOIN demos ON demos.checksum = matches.checksum");
    cte.where_eq("killer_steam_id", steam_id);
    cte.where_in_strings("weapon_type", &excluded);
    if let Some(filters) = filters {
        apply_match_filters(&mut cte, filters);
    }
    cte.add_group_by("tick");
    cte.add_group_by("killer_steam_id");
    cte.add_having("COUNT(tick) > 1");
    let mut cte_sql = cte.build();
    cte_sql.sql = cte_sql.sql.replace("weapon_type IN (", "weapon_type NOT IN (");
    SqlQuery::new(
        format!(
            "WITH collateral_kills AS ({}) \
             SELECT COUNT(killer_steam_id) AS \"collateralKillCount\" \
             FROM collateral_kills GROUP BY killer_steam_id, tick",
            cte_sql.sql
        ),
        cte_sql.params,
    )
}

pub fn fetch_player_collateral_kill_count<E: SqlExecutor>(
    executor: &E,
    steam_id: &str,
    filters: Option<&MatchFilters>,
) -> Result<i64, DbError> {
    let query = build_fetch_player_collateral_kill_count_query(steam_id, filters);
    match executor.query_one_opt(&query)? {
        Some(row) => row.get_i64("collateralKillCount"),
        None => Ok(0),
    }
}

/// Builds competitive rank history query (`fetch-player-competitive-rank-history.ts`).
pub fn build_fetch_player_competitive_rank_history_query(steam_id: &str, filters: &MatchFilters) -> SqlQuery {
    let mut qb = QueryBuilder::new(
        "SELECT rank AS rank, old_rank AS \"oldRank\", wins_count AS \"winCount\", demos.date FROM players",
    );
    qb.add_join("INNER JOIN demos ON demos.checksum = players.match_checksum");
    qb.where_eq("steam_id", steam_id);
    qb.where_gt("rank", COMPETITIVE_RANK_UNKNOWN);
    qb.where_le("rank", COMPETITIVE_RANK_GLOBAL_ELITE);
    if let (Some(start), Some(end)) = (&filters.start_date, &filters.end_date) {
        qb.where_between("demos.date", start.clone(), end.clone());
    }
    qb.add_order_by("date ASC");
    qb.build()
}

/// Collapses consecutive identical ranks into rank transition events.
pub fn map_competitive_rank_history(rows: &[DbRow]) -> Result<Vec<CompetitiveRankHistory>, DbError> {
    let mut history = Vec::new();
    let mut last_known_rank: Option<CompetitiveRank> = None;
    for row in rows {
        let rank = row.get_i32("rank")?;
        if last_known_rank != Some(rank) {
            let old_rank = match last_known_rank {
                Some(prev) => prev,
                None => row.get_i32("oldRank")?,
            };
            history.push(CompetitiveRankHistory {
                match_date: row.get_string("date")?,
                rank,
                win_count: row.get_i32("winCount")?,
                old_rank,
            });
        }
        last_known_rank = Some(rank);
    }
    Ok(history)
}

pub fn fetch_player_competitive_rank_history<E: SqlExecutor>(
    executor: &E,
    steam_id: &str,
    filters: &MatchFilters,
) -> Result<Vec<CompetitiveRankHistory>, DbError> {
    let query = build_fetch_player_competitive_rank_history_query(steam_id, filters);
    let rows = executor.query_all(&query)?;
    map_competitive_rank_history(&rows)
}

/// Builds the match checksum lookup query for enemy rank aggregation (`fetch-player-enemy-count-per-rank.ts`).
pub fn build_match_checksums_with_player_query(steam_id: &str, filters: &MatchFilters) -> SqlQuery {
    let mut valve_filters = filters.clone();
    valve_filters.demo_sources = vec![DemoSource::Valve];
    let mut qb = QueryBuilder::new("SELECT demos.checksum, demos.date FROM demos");
    qb.add_join("INNER JOIN matches ON matches.checksum = demos.checksum");
    qb.add_join("INNER JOIN players ON players.match_checksum = matches.checksum");
    qb.where_eq("steam_id", steam_id);
    apply_match_filters(&mut qb, &valve_filters);
    qb.build()
}

/// Builds the opponent rank query for `fetch_player_enemy_count_per_rank`.
pub fn build_player_enemies_rank_in_matches_query(
    steam_id: &str,
    checksums: &[String],
    filters: &MatchFilters,
) -> SqlQuery {
    let mut valve_filters = filters.clone();
    valve_filters.demo_sources = vec![DemoSource::Valve];
    let mut qb = QueryBuilder::new("SELECT rank, demos.date FROM players");
    qb.add_join("INNER JOIN matches ON matches.checksum = players.match_checksum");
    qb.add_join("INNER JOIN demos ON demos.checksum = players.match_checksum");
    qb.where_ne("steam_id", steam_id);
    if !checksums.is_empty() {
        qb.where_in_strings("demos.checksum", checksums);
    }
    apply_match_filters(&mut qb, &valve_filters);
    qb.build()
}

pub fn tally_enemy_count_per_rank(rows: &[DbRow]) -> Result<BTreeMap<Rank, i64>, DbError> {
    let mut counts: BTreeMap<Rank, i64> = BTreeMap::new();
    for row in rows {
        let rank = row.get_i32("rank")?;
        *counts.entry(rank).or_insert(0) += 1;
    }
    Ok(counts)
}

pub fn fetch_player_enemy_count_per_rank<E: SqlExecutor>(
    executor: &E,
    steam_id: &str,
    filters: &MatchFilters,
) -> Result<BTreeMap<Rank, i64>, DbError> {
    let checksum_query = build_match_checksums_with_player_query(steam_id, filters);
    let checksums: Vec<String> = executor
        .query_all(&checksum_query)?
        .iter()
        .map(|row| row.get_string("checksum"))
        .collect::<Result<_, _>>()?;
    let enemies_query = build_player_enemies_rank_in_matches_query(steam_id, &checksums, filters);
    let enemy_rows = executor.query_all(&enemies_query)?;
    tally_enemy_count_per_rank(&enemy_rows)
}

/// Builds latest Valve competitive rank query (`fetch-player-last-competitive-rank.ts`).
pub fn build_fetch_player_last_competitive_rank_query(
    steam_id: &str,
    filters: Option<&MatchFilters>,
) -> SqlQuery {
    let mut qb = QueryBuilder::new("SELECT rank FROM players");
    qb.add_join("INNER JOIN demos ON demos.checksum = players.match_checksum");
    qb.where_eq("steam_id", steam_id);
    qb.where_eq("demos.source", DemoSource::Valve.as_str());
    qb.where_gt("players.rank", COMPETITIVE_RANK_UNKNOWN);
    qb.where_le("players.rank", COMPETITIVE_RANK_GLOBAL_ELITE);
    if let Some(filters) = filters
        && let (Some(start), Some(end)) = (&filters.start_date, &filters.end_date)
    {
        qb.where_between("demos.date", start.clone(), end.clone());
    }
    qb.add_order_by("demos.date DESC");
    qb.build()
}

pub fn fetch_player_last_competitive_rank<E: SqlExecutor>(
    executor: &E,
    steam_id: &str,
    filters: Option<&MatchFilters>,
) -> Result<CompetitiveRank, DbError> {
    let query = build_fetch_player_last_competitive_rank_query(steam_id, filters);
    match executor.query_one_opt(&query)? {
        Some(row) => row.get_i32("rank"),
        None => Ok(COMPETITIVE_RANK_UNKNOWN),
    }
}

/// Builds latest 8 matches query (`fetch-player-last-matches.ts`).
pub fn build_fetch_player_last_matches_query(steam_id: &str) -> SqlQuery {
    let mut qb = QueryBuilder::new(
        "SELECT matches.checksum, demos.game, demos.map_name AS \"mapName\", \
         matches.winner_name AS \"winnerName\", \
         to_char(demos.date, 'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"') AS date, \
         players.team_name AS \"focusTeamName\", \
         \"teamA\".score AS \"scoreTeamA\", \"teamB\".score AS \"scoreTeamB\" \
         FROM matches",
    );
    qb.add_join("INNER JOIN demos ON demos.checksum = matches.checksum");
    qb.add_join("INNER JOIN players ON players.match_checksum = matches.checksum");
    qb.add_join(format!(
        "INNER JOIN teams AS \"teamA\" ON \"teamA\".letter = '{}' AND \"teamA\".match_checksum = matches.checksum",
        TeamLetter::A.as_str()
    ));
    qb.add_join(format!(
        "INNER JOIN teams AS \"teamB\" ON \"teamB\".letter = '{}' AND \"teamB\".match_checksum = matches.checksum",
        TeamLetter::B.as_str()
    ));
    qb.where_eq("players.steam_id", steam_id);
    qb.add_order_by("demos.date DESC");
    qb.set_limit(8);
    qb.build()
}

pub fn row_to_last_match(row: &DbRow) -> Result<LastMatch, DbError> {
    let raw_game = row.get_string("game")?;
    let game = Game::from_db_str(&raw_game).ok_or(DbError::InvalidEnumValue {
        column: "game".to_owned(),
        value: raw_game,
    })?;
    Ok(LastMatch {
        checksum: row.get_string("checksum")?,
        game,
        date: row.get_string("date")?,
        score_team_a: row.get_i32("scoreTeamA")?,
        score_team_b: row.get_i32("scoreTeamB")?,
        map_name: row.get_string("mapName")?,
        winner_name: row.get_opt_string("winnerName")?.unwrap_or_default(),
        focus_team_name: row.get_string("focusTeamName")?,
    })
}

pub fn fetch_player_last_matches<E: SqlExecutor>(executor: &E, steam_id: &str) -> Result<Vec<LastMatch>, DbError> {
    let query = build_fetch_player_last_matches_query(steam_id);
    executor.query_all(&query)?.iter().map(row_to_last_match).collect()
}

/// Builds latest Valve CS2 Premier rating query (`fetch-player-last-premier-rank.ts`).
pub fn build_fetch_player_last_premier_rank_query(steam_id: &str, filters: Option<&MatchFilters>) -> SqlQuery {
    let mut qb = QueryBuilder::new("SELECT rank FROM players");
    qb.add_join("INNER JOIN demos ON demos.checksum = players.match_checksum");
    qb.where_eq("steam_id", steam_id);
    qb.where_eq("demos.source", DemoSource::Valve.as_str());
    qb.where_ne("demos.game", Game::Csgo.as_str());
    qb.where_gt("players.rank", COMPETITIVE_RANK_UNKNOWN);
    qb.where_gt("players.rank", COMPETITIVE_RANK_GLOBAL_ELITE);
    if let Some(filters) = filters
        && let (Some(start), Some(end)) = (&filters.start_date, &filters.end_date)
    {
        qb.where_between("demos.date", start.clone(), end.clone());
    }
    qb.add_order_by("demos.date DESC");
    qb.build()
}

pub fn fetch_player_last_premier_rank<E: SqlExecutor>(
    executor: &E,
    steam_id: &str,
    filters: Option<&MatchFilters>,
) -> Result<PremierRank, DbError> {
    let query = build_fetch_player_last_premier_rank_query(steam_id, filters);
    match executor.query_one_opt(&query)? {
        Some(row) => row.get_i32("rank"),
        None => Ok(0),
    }
}

/// Player match outcome totals (`fetch-player-match-count-stats.ts`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerMatchCountStats {
    pub won_match_count: i64,
    pub tied_match_count: i64,
    pub lost_match_count: i64,
}

fn base_match_count_query(steam_id: &str, filters: Option<&MatchFilters>) -> QueryBuilder {
    let mut qb = QueryBuilder::new("SELECT COUNT(matches.checksum) AS \"matchCount\" FROM matches");
    qb.add_join("INNER JOIN demos ON demos.checksum = matches.checksum");
    qb.add_join("INNER JOIN players ON players.match_checksum = matches.checksum");
    qb.where_eq("players.steam_id", steam_id);
    if let Some(filters) = filters {
        apply_match_filters(&mut qb, filters);
    }
    qb
}

pub fn build_fetch_player_match_count_queries(
    steam_id: &str,
    filters: Option<&MatchFilters>,
) -> (SqlQuery, SqlQuery, SqlQuery) {
    let mut won = base_match_count_query(steam_id, filters);
    won.add_where("matches.winner_name = players.team_name");

    let mut lost = base_match_count_query(steam_id, filters);
    lost.add_where("matches.winner_name IS NOT NULL");
    lost.add_where("matches.winner_name != players.team_name");

    let mut tied = base_match_count_query(steam_id, filters);
    tied.add_where("matches.winner_name IS NULL");

    (won.build(), lost.build(), tied.build())
}

pub fn fetch_player_match_count_stats<E: SqlExecutor>(
    executor: &E,
    steam_id: &str,
    filters: Option<&MatchFilters>,
) -> Result<PlayerMatchCountStats, DbError> {
    let (won_q, lost_q, tied_q) = build_fetch_player_match_count_queries(steam_id, filters);
    let won = executor
        .query_one_opt(&won_q)?
        .map(|r| r.get_i64("matchCount"))
        .transpose()?
        .unwrap_or(0);
    let lost = executor
        .query_one_opt(&lost_q)?
        .map(|r| r.get_i64("matchCount"))
        .transpose()?
        .unwrap_or(0);
    let tied = executor
        .query_one_opt(&tied_q)?
        .map(|r| r.get_i64("matchCount"))
        .transpose()?
        .unwrap_or(0);
    Ok(PlayerMatchCountStats {
        won_match_count: won,
        lost_match_count: lost,
        tied_match_count: tied,
    })
}

/// Builds opening duels CTE query (`fetch-player-opening-duels-stats.ts`).
pub fn build_fetch_player_opening_duels_stats_query(
    steam_id: &str,
    filters: Option<&MatchFilters>,
) -> SqlQuery {
    let mut first_kill = QueryBuilder::new(
        "SELECT MIN(tick) AS first_tick, match_checksum, round_number FROM kills",
    );
    first_kill.add_join("INNER JOIN matches ON matches.checksum = kills.match_checksum");
    first_kill.add_join("INNER JOIN demos ON demos.checksum = matches.checksum");
    if let Some(filters) = filters {
        apply_match_filters(&mut first_kill, filters);
    }
    first_kill.add_group_by("match_checksum");
    first_kill.add_group_by("round_number");
    let first_kill_built = first_kill.build();

    let mut params = first_kill_built.params;
    let p_steam = format!("${}", params.len() + 1);
    params.push(steam_id.into());

    let sql = format!(
        "WITH first_kill_per_round AS ({}), \
         opening_duels AS (\
           SELECT kills.id, kills.weapon_name, \
           CASE WHEN killer_steam_id = {p_steam} THEN 1 ELSE 0 END AS is_success, \
           CASE WHEN is_trade_death = true THEN 1 ELSE 0 END AS is_traded, \
           CASE WHEN killer_steam_id = {p_steam} THEN killer_side ELSE victim_side END AS player_side \
           FROM kills \
           INNER JOIN first_kill_per_round ON kills.match_checksum = first_kill_per_round.match_checksum \
             AND kills.round_number = first_kill_per_round.round_number \
             AND kills.tick = first_kill_per_round.first_tick \
           WHERE kills.killer_steam_id = {p_steam} OR kills.victim_steam_id = {p_steam}\
         ), \
         weapon_stats AS (\
           SELECT player_side, weapon_name, COUNT(id) AS weapon_kills, \
           ROW_NUMBER() OVER (PARTITION BY player_side ORDER BY COUNT(*) DESC) AS rn \
           FROM opening_duels WHERE is_success = 1 GROUP BY player_side, weapon_name\
         ) \
         SELECT opening_duels.player_side, \
         ROUND(SUM(is_success)::numeric / COUNT(*) * 100) AS success_percentage, \
         ROUND(SUM(is_traded)::numeric / COUNT(*) * 100) AS trade_percentage, \
         MAX(CASE WHEN weapon_stats.rn = 1 THEN weapon_stats.weapon_name END) AS best_weapon \
         FROM opening_duels \
         LEFT JOIN weapon_stats ON weapon_stats.player_side = opening_duels.player_side \
         GROUP BY opening_duels.player_side \
         UNION ALL \
         SELECT 0 AS player_side, \
         ROUND(SUM(is_success)::numeric / COUNT(*) * 100) AS success_percentage, \
         ROUND(SUM(is_traded)::numeric / COUNT(*) * 100) AS trade_percentage, \
         (SELECT weapon_name FROM opening_duels WHERE is_success = 1 GROUP BY weapon_name ORDER BY COUNT(*) DESC LIMIT 1) AS best_weapon \
         FROM opening_duels \
         LEFT JOIN weapon_stats ON weapon_stats.player_side = opening_duels.player_side",
        first_kill_built.sql
    );
    SqlQuery::new(sql, params)
}

pub fn map_opening_duels_stats(rows: &[DbRow]) -> Result<PlayerOpeningDuelsStatsPerSide, DbError> {
    let build_for_side = |target: TeamNumber| -> Result<PlayerOpeningDuelsStats, DbError> {
        let mut matched: Option<&DbRow> = None;
        for row in rows {
            if TeamNumber::from_i64(row.get_i64("player_side")?) == target {
                matched = Some(row);
                break;
            }
        }
        match matched {
            Some(row) => Ok(PlayerOpeningDuelsStats {
                success_percentage: row.get_opt_f64("success_percentage")?.unwrap_or(0.0),
                trade_percentage: row.get_opt_f64("trade_percentage")?.unwrap_or(0.0),
                best_weapon: row
                    .get_opt_string("best_weapon")?
                    .map(WeaponName::new)
                    .unwrap_or_else(WeaponName::unknown),
            }),
            None => Ok(PlayerOpeningDuelsStats::default()),
        }
    };

    Ok(PlayerOpeningDuelsStatsPerSide {
        ct: build_for_side(TeamNumber::Ct)?,
        t: build_for_side(TeamNumber::T)?,
        all: build_for_side(TeamNumber::Unassigned)?,
    })
}

pub fn fetch_player_opening_duels_stats<E: SqlExecutor>(
    executor: &E,
    steam_id: &str,
    filters: Option<&MatchFilters>,
) -> Result<PlayerOpeningDuelsStatsPerSide, DbError> {
    let query = build_fetch_player_opening_duels_stats_query(steam_id, filters);
    let rows = executor.query_all(&query)?;
    map_opening_duels_stats(&rows)
}

/// Builds Premier rank history query (`fetch-player-premier-rank-history.ts`).
pub fn build_fetch_player_premier_rank_history_query(steam_id: &str, filters: &MatchFilters) -> SqlQuery {
    let mut qb = QueryBuilder::new(
        "SELECT rank AS rank, wins_count AS \"winCount\", \
         to_char(demos.date, 'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"') AS \"matchDate\" FROM players",
    );
    qb.add_join("INNER JOIN demos ON demos.checksum = players.match_checksum");
    qb.where_eq("steam_id", steam_id);
    qb.where_gt("rank", COMPETITIVE_RANK_GLOBAL_ELITE);
    if let (Some(start), Some(end)) = (&filters.start_date, &filters.end_date) {
        qb.where_between("demos.date", start.clone(), end.clone());
    }
    qb.add_order_by("demos.date ASC");
    qb.build()
}

pub fn row_to_premier_rank_history(row: &DbRow) -> Result<PremierRankHistory, DbError> {
    Ok(PremierRankHistory {
        match_date: row.get_string("matchDate")?,
        rank: row.get_i32("rank")?,
        win_count: row.get_i32("winCount")?,
    })
}

pub fn fetch_player_premier_rank_history<E: SqlExecutor>(
    executor: &E,
    steam_id: &str,
    filters: &MatchFilters,
) -> Result<Vec<PremierRankHistory>, DbError> {
    let query = build_fetch_player_premier_rank_history_query(steam_id, filters);
    executor
        .query_all(&query)?
        .iter()
        .map(row_to_premier_rank_history)
        .collect()
}
