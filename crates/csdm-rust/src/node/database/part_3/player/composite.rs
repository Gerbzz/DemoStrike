// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/player/fetch-last-player-data.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/player/fetch-player-maps-stats.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/player/fetch-player-profile.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/player/fetch-player-round-count-stats.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/player/fetch-player-sprays.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/player/fetch-player-utility-stats.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/player/fetch-player.ts
//! Composite player loaders, spray input builders, and profile assembly helpers.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use super::super::players::{AverageTimesToDamageOptions, fetch_players_average_times_to_damage};
use super::super::sql::{DbError, DbRow, MatchFilters, QueryBuilder, SqlExecutor, SqlQuery, apply_match_filters};
use super::super::types::{
    CompetitiveRank, EconomyBan, Game, GameMode, MapStats, MatchTable, Player, PlayerProfile,
    PlayerRoundCountStats, PlayerUtilityStats, PremierRank, TeamNumber, WeaponName,
};
use super::queries::{
    fetch_player_charts_data, fetch_player_clutches, fetch_player_collateral_kill_count,
    fetch_player_competitive_rank_history, fetch_player_enemy_count_per_rank,
    fetch_player_last_competitive_rank, fetch_player_last_matches, fetch_player_last_premier_rank,
    fetch_player_match_count_stats, fetch_player_opening_duels_stats,
    fetch_player_premier_rank_history,
};

/// Latest known identity and rank fields for a single player (`fetch-last-player-data.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LastPlayerData {
    pub name: String,
    pub avatar: String,
    pub comment: String,
    pub wins_count: i32,
    pub competitive_rank: CompetitiveRank,
    pub premier_rank: PremierRank,
}

pub fn build_last_player_data_queries(
    steam_id: &str,
    filters: Option<&MatchFilters>,
) -> (SqlQuery, SqlQuery, SqlQuery) {
    let mut player_q = QueryBuilder::new(
        "SELECT COALESCE(steam_account_overrides.name, players.name) AS name, wins_count AS \"winsCount\" FROM players",
    );
    player_q.add_join("INNER JOIN demos ON demos.checksum = players.match_checksum");
    player_q.add_join("LEFT JOIN steam_account_overrides ON players.steam_id = steam_account_overrides.steam_id");
    player_q.where_eq("players.steam_id", steam_id);
    if let Some(filters) = filters {
        if !filters.games.is_empty() {
            let games: Vec<String> = filters.games.iter().map(|g| g.as_str().to_owned()).collect();
            player_q.where_in_strings("demos.game", &games);
        }
        if let (Some(start), Some(end)) = (&filters.start_date, &filters.end_date) {
            player_q.where_between("demos.date", start.clone(), end.clone());
        }
    }
    player_q.add_order_by("demos.date DESC");

    let mut account_q = QueryBuilder::new(
        "SELECT COALESCE(steam_account_overrides.name, steam_accounts.name) AS name, avatar FROM steam_accounts",
    );
    account_q
        .add_join("LEFT JOIN steam_account_overrides ON steam_accounts.steam_id = steam_account_overrides.steam_id");
    account_q.where_eq("steam_accounts.steam_id", steam_id);

    let mut comment_q = QueryBuilder::new("SELECT comment FROM player_comments");
    comment_q.where_eq("steam_id", steam_id);

    (player_q.build(), account_q.build(), comment_q.build())
}

pub fn fetch_last_player_data<E: SqlExecutor>(
    executor: &E,
    steam_id: &str,
    filters: Option<&MatchFilters>,
) -> Result<LastPlayerData, DbError> {
    let (player_q, account_q, comment_q) = build_last_player_data_queries(steam_id, filters);
    let player_row = executor.query_one_opt(&player_q)?.ok_or(DbError::PlayerNotFound)?;
    let account_row = executor.query_one_opt(&account_q)?;
    let comment_row = executor.query_one_opt(&comment_q)?;
    let premier_rank = fetch_player_last_premier_rank(executor, steam_id, filters)?;
    let competitive_rank = fetch_player_last_competitive_rank(executor, steam_id, filters)?;

    let fallback_name = player_row.get_string("name")?;
    let name = match &account_row {
        Some(row) => row.get_opt_string("name")?.unwrap_or(fallback_name),
        None => fallback_name,
    };
    let avatar = match &account_row {
        Some(row) => row.get_opt_string("avatar")?.unwrap_or_default(),
        None => String::new(),
    };
    let comment = match &comment_row {
        Some(row) => row.get_opt_string("comment")?.unwrap_or_default(),
        None => String::new(),
    };

    Ok(LastPlayerData {
        name,
        avatar,
        comment,
        wins_count: player_row.get_i32("winsCount")?,
        competitive_rank,
        premier_rank,
    })
}

/// Builds round count query supporting `fetch_player_round_count_stats` (`fetch-player-round-count-stats.ts`).
pub fn build_player_round_count_stats_query(steam_ids: &[String], filters: Option<&MatchFilters>) -> SqlQuery {
    let mut qb = QueryBuilder::new(format!(
        "SELECT COUNT(rounds.id) AS \"totalCount\", \
         COUNT(rounds.id) FILTER (WHERE rounds.team_a_name = players.team_name AND rounds.team_a_side = {} OR (rounds.team_b_name = players.team_name AND rounds.team_b_side = {})) AS \"roundCountAsCt\", \
         COUNT(rounds.id) FILTER (WHERE rounds.team_a_name = players.team_name AND rounds.team_a_side = {} OR (rounds.team_b_name = players.team_name AND rounds.team_b_side = {})) AS \"roundCountAsT\", \
         players.steam_id AS \"steamId\" FROM rounds",
        TeamNumber::Ct.as_i16(),
        TeamNumber::Ct.as_i16(),
        TeamNumber::T.as_i16(),
        TeamNumber::T.as_i16(),
    ));
    qb.add_join("INNER JOIN matches ON matches.checksum = rounds.match_checksum");
    qb.add_join("INNER JOIN demos ON demos.checksum = matches.checksum");
    qb.add_join("INNER JOIN players ON players.match_checksum = rounds.match_checksum");
    qb.where_in_strings("players.steam_id", steam_ids);
    if let Some(filters) = filters {
        apply_match_filters(&mut qb, filters);
    }
    qb.add_group_by("players.steam_id");
    qb.add_order_by("players.steam_id");
    qb.build()
}

pub fn fetch_player_round_count_stats<E: SqlExecutor>(
    executor: &E,
    steam_id: &str,
    filters: Option<&MatchFilters>,
) -> Result<PlayerRoundCountStats, DbError> {
    let query = build_player_round_count_stats_query(&[steam_id.to_owned()], filters);
    match executor.query_one_opt(&query)? {
        Some(row) => Ok(PlayerRoundCountStats {
            steam_id: row.get_string("steamId")?,
            total_count: row.get_i64("totalCount")?,
            round_count_as_ct: row.get_i64("roundCountAsCt")?,
            round_count_as_t: row.get_i64("roundCountAsT")?,
        }),
        None => Ok(PlayerRoundCountStats::zero(steam_id)),
    }
}

/// Builds utility stat queries backing `fetch_player_utility_stats` (`fetch-player-utility-stats.ts`).
pub fn build_player_utility_stats_queries(
    steam_ids: &[String],
    filters: Option<&MatchFilters>,
) -> [SqlQuery; 4] {
    let mut blind_q = QueryBuilder::new(
        "SELECT blinds.flasher_steam_id AS \"steamId\", ROUND(AVG(blinds.duration)::numeric, 1) AS average_duration FROM blinds",
    );
    blind_q.add_join("INNER JOIN matches ON matches.checksum = blinds.match_checksum");
    blind_q.add_join("INNER JOIN demos ON demos.checksum = matches.checksum");
    if let Some(filters) = filters {
        apply_match_filters(&mut blind_q, filters);
    }
    blind_q.add_group_by("blinds.flasher_steam_id");
    blind_q.add_order_by("\"steamId\"");
    let blind_built = blind_q.build();
    let mut blind_params = vec![SqlParamTextArray::from(steam_ids).into()];
    blind_params.extend(blind_built.params);
    let blind_sql = SqlQuery::new(
        format!(
            "WITH max_durations AS (SELECT match_checksum, tick, flasher_steam_id, MAX(duration) AS max_duration FROM player_blinds GROUP BY match_checksum, tick, flasher_steam_id), \
             blinds AS (SELECT DISTINCT player_blinds.match_checksum, player_blinds.duration, player_blinds.flasher_steam_id FROM player_blinds \
               INNER JOIN max_durations ON max_durations.match_checksum = player_blinds.match_checksum \
                 AND max_durations.tick = player_blinds.tick \
                 AND max_durations.flasher_steam_id = player_blinds.flasher_steam_id \
                 AND max_durations.max_duration = player_blinds.duration \
               WHERE player_blinds.flasher_steam_id = ANY($1) AND player_blinds.flasher_side != player_blinds.flashed_side \
                 AND player_blinds.is_flasher_controlling_bot = false) {}",
            shift_placeholders(&blind_built.sql, 1)
        ),
        blind_params,
    );

    let mut flashed_sub = QueryBuilder::new(
        "SELECT flasher_steam_id, COUNT(player_blinds.id) AS flashed_count FROM player_blinds",
    );
    flashed_sub.add_join("INNER JOIN matches ON matches.checksum = player_blinds.match_checksum");
    flashed_sub.add_join("INNER JOIN demos ON demos.checksum = matches.checksum");
    flashed_sub.where_any_strings("flasher_steam_id", steam_ids);
    flashed_sub.add_where("player_blinds.flasher_side != player_blinds.flashed_side");
    flashed_sub.where_eq("player_blinds.is_flasher_controlling_bot", false);
    flashed_sub.where_gt("player_blinds.duration", 1);
    flashed_sub.where_ne("matches.game_mode_str", GameMode::Scrimmage2V2.as_str());
    if let Some(filters) = filters {
        apply_match_filters(&mut flashed_sub, filters);
    }
    flashed_sub.add_group_by("flasher_steam_id");
    let flashed_built = flashed_sub.build();

    let mut flashes_thrown = QueryBuilder::new("SELECT player_steam_id, COUNT(id) AS total_count FROM shots");
    flashes_thrown.add_join("INNER JOIN matches ON matches.checksum = shots.match_checksum");
    flashes_thrown.add_join("INNER JOIN demos ON demos.checksum = matches.checksum");
    flashes_thrown.where_in_strings("player_steam_id", steam_ids);
    flashes_thrown.where_eq("shots.weapon_name", WeaponName::FLASHBANG);
    flashes_thrown.where_eq("shots.is_player_controlling_bot", false);
    flashes_thrown.where_ne("matches.game_mode_str", GameMode::Scrimmage2V2.as_str());
    if let Some(filters) = filters {
        apply_match_filters(&mut flashes_thrown, filters);
    }
    flashes_thrown.add_group_by("player_steam_id");
    let thrown_built = flashes_thrown.build();
    let offset = flashed_built.params.len();
    let mut ef_params = flashed_built.params;
    ef_params.extend(thrown_built.params);
    let enemies_flashed_sql = SqlQuery::new(
        format!(
            "WITH enemies_flashed AS ({}), flashbangs_thrown AS ({}) \
             SELECT enemies_flashed.flasher_steam_id AS \"steamId\", \
             ROUND((flashed_count::NUMERIC / NULLIF(total_count, 0)::NUMERIC), 1) AS average_enemies_flashed \
             FROM enemies_flashed LEFT JOIN flashbangs_thrown ON flashbangs_thrown.player_steam_id = enemies_flashed.flasher_steam_id \
             ORDER BY \"steamId\"",
            flashed_built.sql,
            shift_placeholders(&thrown_built.sql, offset)
        ),
        ef_params,
    );

    let mut he_dmg = QueryBuilder::new(
        "SELECT attacker_steam_id, SUM(health_damage) AS total_health_damage FROM damages",
    );
    he_dmg.add_join("INNER JOIN matches ON matches.checksum = damages.match_checksum");
    he_dmg.add_join("INNER JOIN demos ON demos.checksum = matches.checksum");
    he_dmg.where_any_strings("attacker_steam_id", steam_ids);
    he_dmg.where_eq("weapon_name", WeaponName::HE_GRENADE);
    he_dmg.add_where("attacker_side != victim_side");
    he_dmg.where_eq("is_attacker_controlling_bot", false);
    if let Some(filters) = filters {
        apply_match_filters(&mut he_dmg, filters);
    }
    he_dmg.add_group_by("attacker_steam_id");
    let he_dmg_built = he_dmg.build();

    let mut he_thrown = QueryBuilder::new("SELECT player_steam_id, COUNT(id) AS total_count FROM shots");
    he_thrown.add_join("INNER JOIN matches ON matches.checksum = shots.match_checksum");
    he_thrown.add_join("INNER JOIN demos ON demos.checksum = matches.checksum");
    he_thrown.where_any_strings("player_steam_id", steam_ids);
    he_thrown.where_eq("shots.weapon_name", WeaponName::HE_GRENADE);
    he_thrown.where_eq("shots.is_player_controlling_bot", false);
    if let Some(filters) = filters {
        apply_match_filters(&mut he_thrown, filters);
    }
    he_thrown.add_group_by("player_steam_id");
    let he_thrown_built = he_thrown.build();
    let he_offset = he_dmg_built.params.len();
    let mut he_params = he_dmg_built.params;
    he_params.extend(he_thrown_built.params);
    let he_sql = SqlQuery::new(
        format!(
            "WITH he_grenades_damages_done AS ({}), he_grenades_thrown AS ({}) \
             SELECT he_grenades_damages_done.attacker_steam_id AS \"steamId\", \
             ROUND((total_health_damage::NUMERIC / NULLIF(total_count, 0)::NUMERIC), 1) AS average_damage \
             FROM he_grenades_damages_done \
             LEFT JOIN he_grenades_thrown ON he_grenades_thrown.player_steam_id = he_grenades_damages_done.attacker_steam_id \
             ORDER BY \"steamId\"",
            he_dmg_built.sql,
            shift_placeholders(&he_thrown_built.sql, he_offset)
        ),
        he_params,
    );

    let mut smokes_sub = QueryBuilder::new("SELECT shots.player_steam_id, COUNT(id) AS total_count FROM shots");
    smokes_sub.add_join("INNER JOIN matches ON matches.checksum = shots.match_checksum");
    smokes_sub.add_join("INNER JOIN demos ON demos.checksum = matches.checksum");
    smokes_sub.where_any_strings("player_steam_id", steam_ids);
    smokes_sub.where_eq("shots.weapon_name", WeaponName::SMOKE);
    smokes_sub.where_eq("shots.is_player_controlling_bot", false);
    smokes_sub.where_ne("matches.game_mode_str", GameMode::Scrimmage2V2.as_str());
    if let Some(filters) = filters {
        apply_match_filters(&mut smokes_sub, filters);
    }
    smokes_sub.add_group_by("match_checksum");
    smokes_sub.add_group_by("shots.player_steam_id");
    let smokes_built = smokes_sub.build();
    let smokes_sql = SqlQuery::new(
        format!(
            "WITH smokes_thrown AS ({}) \
             SELECT smokes_thrown.player_steam_id AS \"steamId\", \
             AVG(total_count)::numeric(10,1) AS average_smokes_thrown_per_match \
             FROM smokes_thrown GROUP BY \"steamId\" ORDER BY \"steamId\"",
            smokes_built.sql
        ),
        smokes_built.params,
    );

    [blind_sql, enemies_flashed_sql, he_sql, smokes_sql]
}

struct SqlParamTextArray<'a>(&'a [String]);

impl<'a> From<&'a [String]> for SqlParamTextArray<'a> {
    fn from(value: &'a [String]) -> Self {
        Self(value)
    }
}

impl From<SqlParamTextArray<'_>> for super::super::sql::SqlParam {
    fn from(value: SqlParamTextArray<'_>) -> Self {
        Self::TextArray(value.0.to_vec())
    }
}

fn shift_placeholders(sql: &str, delta: usize) -> String {
    if delta == 0 {
        return sql.to_owned();
    }
    let bytes = sql.as_bytes();
    let mut out = String::with_capacity(sql.len() + 16);
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'$' && i + 1 < bytes.len() && bytes[i + 1].is_ascii_digit() {
            let mut j = i + 1;
            while j < bytes.len() && bytes[j].is_ascii_digit() {
                j += 1;
            }
            if let Ok(n) = sql[i + 1..j].parse::<usize>() {
                out.push('$');
                out.push_str(&(n + delta).to_string());
                i = j;
                continue;
            }
        }
        out.push(bytes[i] as char);
        i += 1;
    }
    out
}

pub fn fetch_player_utility_stats<E: SqlExecutor>(
    executor: &E,
    steam_id: &str,
    filters: Option<&MatchFilters>,
) -> Result<PlayerUtilityStats, DbError> {
    let ids = [steam_id.to_owned()];
    let [blind_q, flashed_q, he_q, smoke_q] = build_player_utility_stats_queries(&ids, filters);
    let avg_blind = executor
        .query_one_opt(&blind_q)?
        .and_then(|r| r.get_opt_f64("average_duration").ok().flatten())
        .unwrap_or(0.0);
    let avg_flashed = executor
        .query_one_opt(&flashed_q)?
        .and_then(|r| r.get_opt_f64("average_enemies_flashed").ok().flatten())
        .unwrap_or(0.0);
    let avg_he = executor
        .query_one_opt(&he_q)?
        .and_then(|r| r.get_opt_f64("average_damage").ok().flatten())
        .unwrap_or(0.0);
    let avg_smokes = executor
        .query_one_opt(&smoke_q)?
        .and_then(|r| r.get_opt_f64("average_smokes_thrown_per_match").ok().flatten())
        .unwrap_or(0.0);

    Ok(PlayerUtilityStats {
        steam_id: steam_id.to_owned(),
        average_blind_time: avg_blind,
        average_enemies_flashed: avg_flashed,
        average_he_grenade_damage: avg_he,
        average_smokes_thrown_per_match: avg_smokes,
    })
}

/// Builds global + rounds map stats queries (`fetch-player-maps-stats.ts`).
pub fn build_player_maps_stats_queries(steam_id: &str, filters: Option<&MatchFilters>) -> (SqlQuery, SqlQuery) {
    let mut global = QueryBuilder::new(
        "SELECT players.steam_id AS \"steamId\", demos.map_name AS \"mapName\", \
         COUNT(matches.checksum) FILTER (WHERE matches.winner_name = players.team_name) AS \"winCount\", \
         COUNT(matches.checksum) FILTER (WHERE matches.winner_name IS NOT NULL AND matches.winner_name != players.team_name) AS \"lostCount\", \
         COUNT(matches.checksum) FILTER (WHERE matches.winner_name IS NULL) AS \"tiedCount\", \
         COUNT(matches.checksum) AS \"matchCount\", \
         SUM(players.kill_count)::NUMERIC / NULLIF(SUM(players.death_count), 0)::NUMERIC AS \"killDeathRatio\", \
         AVG(players.average_damage_per_round) AS \"averageDamagesPerRound\", \
         AVG(players.kast) AS kast, \
         AVG(players.headshot_percentage) AS \"headshotPercentage\" \
         FROM matches",
    );
    global.add_join("INNER JOIN players ON players.match_checksum = matches.checksum");
    global.add_join("INNER JOIN demos ON demos.checksum = matches.checksum");
    global.where_in_strings("players.steam_id", &[steam_id.to_owned()]);
    if let Some(filters) = filters {
        apply_match_filters(&mut global, filters);
    }
    global.add_group_by("\"mapName\"");
    global.add_group_by("\"steamId\"");
    global.add_order_by("\"steamId\"");
    global.add_order_by("\"mapName\"");

    let mut rounds = QueryBuilder::new(
        "SELECT players.steam_id AS \"steamId\", demos.map_name AS \"mapName\", \
         COUNT(rounds.id) FILTER (WHERE rounds.winner_name = players.team_name) AS \"roundWinCount\", \
         COUNT(rounds.id) FILTER (WHERE rounds.winner_name IS NOT NULL AND rounds.winner_name != players.team_name) AS \"roundLostCount\", \
         COUNT(rounds.id) FILTER (WHERE rounds.winner_name = players.team_name AND rounds.winner_side = 3) AS \"roundWinCountAsCt\", \
         COUNT(rounds.id) FILTER (WHERE rounds.winner_name = players.team_name AND rounds.winner_side = 2) AS \"roundWinCountAsT\", \
         COUNT(rounds.id) FILTER (WHERE rounds.winner_side = 2) AS \"roundCountAsT\", \
         COUNT(rounds.id) FILTER (WHERE rounds.winner_side = 3) AS \"roundCountAsCt\", \
         COUNT(rounds.id) AS \"roundCount\" \
         FROM rounds",
    );
    rounds.add_join("INNER JOIN matches ON rounds.match_checksum = matches.checksum");
    rounds.add_join("INNER JOIN demos ON demos.checksum = matches.checksum");
    rounds.add_join("INNER JOIN players ON players.match_checksum = matches.checksum");
    rounds.where_in_strings("players.steam_id", &[steam_id.to_owned()]);
    if let Some(filters) = filters {
        apply_match_filters(&mut rounds, filters);
    }
    rounds.add_group_by("\"mapName\"");
    rounds.add_group_by("\"steamId\"");
    rounds.add_order_by("\"steamId\"");
    rounds.add_order_by("\"mapName\"");

    (global.build(), rounds.build())
}

pub fn merge_player_maps_stats(global_rows: &[DbRow], round_rows: &[DbRow]) -> Result<Vec<MapStats>, DbError> {
    let mut stats = Vec::new();
    for g in global_rows {
        let steam_id = g.get_string("steamId")?;
        let map_name = g.get_string("mapName")?;
        if let Some(r) = round_rows.iter().find(|r| {
            r.get_string("steamId").ok().as_deref() == Some(steam_id.as_str())
                && r.get_string("mapName").ok().as_deref() == Some(map_name.as_str())
        }) {
            stats.push(MapStats {
                map_name,
                match_count: g.get_i64("matchCount")?,
                win_count: g.get_i64("winCount")?,
                lost_count: g.get_i64("lostCount")?,
                tied_count: g.get_i64("tiedCount")?,
                round_count: r.get_i64("roundCount")?,
                round_count_as_t: r.get_i64("roundCountAsT")?,
                round_count_as_ct: r.get_i64("roundCountAsCt")?,
                round_win_count: r.get_i64("roundWinCount")?,
                round_lost_count: r.get_i64("roundLostCount")?,
                round_win_count_as_ct: r.get_i64("roundWinCountAsCt")?,
                round_win_count_as_t: r.get_i64("roundWinCountAsT")?,
                kill_death_ratio: g.get_f64("killDeathRatio")?,
                average_damages_per_round: g.get_f64("averageDamagesPerRound")?,
                kast: g.get_f64("kast")?,
                headshot_percentage: g.get_f64("headshotPercentage")?,
            });
        }
    }
    Ok(stats)
}

pub fn fetch_player_maps_stats<E: SqlExecutor>(
    executor: &E,
    steam_id: &str,
    filters: Option<&MatchFilters>,
) -> Result<Vec<MapStats>, DbError> {
    let (global_q, rounds_q) = build_player_maps_stats_queries(steam_id, filters);
    let global_rows = executor.query_all(&global_q)?;
    let round_rows = executor.query_all(&rounds_q)?;
    merge_player_maps_stats(&global_rows, &round_rows)
}

/// Spray shot row DTO (`fetch-player-sprays.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SprayShot {
    pub tick: i32,
    pub round_number: i32,
    pub weapon_name: WeaponName,
    pub weapon_id: String,
    pub player_name: String,
    pub player_steam_id: String,
    pub player_yaw: f64,
    pub player_pitch: f64,
    pub recoil_index: f64,
    pub fire_mode: i16,
}

/// Spray kill row DTO (`fetch-player-sprays.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SprayKill {
    pub killer_steam_id: String,
    pub tick: i32,
}

/// Per-match grouped spray analysis input (`SprayAnalysisMatch`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SprayAnalysisMatch {
    pub game: Game,
    pub tickrate: f64,
    pub shots: Vec<SprayShot>,
    pub kills: Vec<SprayKill>,
}

/// Builds shots + kills queries for spray rebuilding (`fetch-player-sprays.ts`).
pub fn build_fetch_player_sprays_queries(steam_id: &str, filters: &MatchFilters) -> (SqlQuery, SqlQuery) {
    let mut checksums = QueryBuilder::new("SELECT matches.checksum FROM matches");
    checksums.add_join("INNER JOIN demos ON demos.checksum = matches.checksum");
    checksums.where_gt("demos.tickrate", 0);
    apply_match_filters(&mut checksums, filters);
    let checksums_built = checksums.build();

    let weapon_names: Vec<String> = WeaponName::spray_weapon_names()
        .iter()
        .map(|w| (*w).to_owned())
        .collect();

    let mut shots = QueryBuilder::new(
        "SELECT shots.match_checksum, demos.game, demos.tickrate, shots.tick, shots.round_number, \
         shots.weapon_name, shots.weapon_id, shots.player_name, shots.player_steam_id, \
         shots.player_yaw, shots.player_pitch, shots.recoil_index, shots.fire_mode FROM shots",
    );
    shots.add_join("INNER JOIN demos ON demos.checksum = shots.match_checksum");
    shots.where_eq("shots.player_steam_id", steam_id);
    shots.where_eq("shots.is_player_controlling_bot", false);
    shots.where_ge("shots.fire_mode", 0);
    shots.where_in_strings("shots.weapon_name", &weapon_names);
    let mut shots_built = shots.build();
    let sub_offset = shots_built.params.len();
    shots_built.sql.push_str(&format!(
        " AND shots.match_checksum IN ({})",
        shift_placeholders(&checksums_built.sql, sub_offset)
    ));
    shots_built.params.extend(checksums_built.params.clone());

    let mut kills = QueryBuilder::new("SELECT match_checksum, tick, killer_steam_id FROM kills");
    kills.where_eq("killer_steam_id", steam_id);
    let mut kills_built = kills.build();
    let k_offset = kills_built.params.len();
    kills_built.sql.push_str(&format!(
        " AND match_checksum IN ({})",
        shift_placeholders(&checksums_built.sql, k_offset)
    ));
    kills_built.params.extend(checksums_built.params);

    (shots_built, kills_built)
}

/// Groups shot and kill rows by `match_checksum` ready for spray reconstruction.
pub fn group_spray_rows_by_match(
    shot_rows: &[DbRow],
    kill_rows: &[DbRow],
) -> Result<BTreeMap<String, SprayAnalysisMatch>, DbError> {
    let mut matches: BTreeMap<String, SprayAnalysisMatch> = BTreeMap::new();
    for row in shot_rows {
        let checksum = row.get_string("match_checksum")?;
        let raw_game = row.get_string("game")?;
        let game = Game::from_db_str(&raw_game).ok_or(DbError::InvalidEnumValue {
            column: "game".to_owned(),
            value: raw_game,
        })?;
        let tickrate = row.get_f64("tickrate")?;
        let entry = matches.entry(checksum).or_insert_with(|| SprayAnalysisMatch {
            game,
            tickrate,
            shots: Vec::new(),
            kills: Vec::new(),
        });
        entry.shots.push(SprayShot {
            tick: row.get_i32("tick")?,
            round_number: row.get_i32("round_number")?,
            weapon_name: WeaponName::new(row.get_string("weapon_name")?),
            weapon_id: row.get_string("weapon_id")?,
            player_name: row.get_string("player_name")?,
            player_steam_id: row.get_string("player_steam_id")?,
            player_yaw: row.get_f64("player_yaw")?,
            player_pitch: row.get_f64("player_pitch")?,
            recoil_index: row.get_f64("recoil_index")?,
            fire_mode: row.get_i32("fire_mode")? as i16,
        });
    }

    for row in kill_rows {
        let checksum = row.get_string("match_checksum")?;
        if let Some(entry) = matches.get_mut(&checksum) {
            entry.kills.push(SprayKill {
                killer_steam_id: row.get_string("killer_steam_id")?,
                tick: row.get_i32("tick")?,
            });
        }
    }

    Ok(matches)
}

pub fn fetch_player_sprays_input<E: SqlExecutor>(
    executor: &E,
    steam_id: &str,
    filters: &MatchFilters,
) -> Result<BTreeMap<String, SprayAnalysisMatch>, DbError> {
    let (shots_q, kills_q) = build_fetch_player_sprays_queries(steam_id, filters);
    let shot_rows = executor.query_all(&shots_q)?;
    let kill_rows = executor.query_all(&kills_q)?;
    group_spray_rows_by_match(&shot_rows, &kill_rows)
}

/// Builds aggregate player row query (`fetch-player.ts`).
pub fn build_fetch_player_row_query(steam_id: &str, filters: Option<&MatchFilters>) -> SqlQuery {
    let mut wallbangs = QueryBuilder::new("SELECT COUNT(kills.id) AS \"wallbangKillCount\" FROM kills");
    wallbangs.add_join("INNER JOIN matches ON matches.checksum = kills.match_checksum");
    wallbangs.add_join("INNER JOIN demos ON demos.checksum = matches.checksum");
    wallbangs.where_eq("killer_steam_id", steam_id);
    wallbangs.where_gt("penetrated_objects", 0);
    if let Some(filters) = filters {
        apply_match_filters(&mut wallbangs, filters);
    }
    let wb_built = wallbangs.build();

    let mut inspecting =
        QueryBuilder::new("SELECT COUNT(kills.id) AS \"deathWhileInspectingWeaponCount\" FROM kills");
    inspecting.add_join("INNER JOIN matches ON matches.checksum = kills.match_checksum");
    inspecting.add_join("INNER JOIN demos ON demos.checksum = matches.checksum");
    inspecting.where_eq("victim_steam_id", steam_id);
    inspecting.where_eq("is_victim_inspecting_weapon", true);
    if let Some(filters) = filters {
        apply_match_filters(&mut inspecting, filters);
    }
    let insp_built = inspecting.build();

    let mut main_q = QueryBuilder::new(format!(
        "SELECT players.steam_id AS \"steamId\", COUNT(players.match_checksum) AS \"matchCount\", \
         SUM(players.kill_count) AS \"killCount\", SUM(players.death_count) AS \"deathCount\", \
         SUM(players.assist_count) AS \"assistCount\", SUM(players.headshot_count) AS \"headshotCount\", \
         SUM(one_kill_count) AS \"oneKillCount\", SUM(two_kill_count) AS \"twoKillCount\", \
         SUM(three_kill_count) AS \"threeKillCount\", SUM(four_kill_count) AS \"fourKillCount\", \
         SUM(five_kill_count) AS \"fiveKillCount\", SUM(bomb_planted_count) AS \"bombPlantedCount\", \
         SUM(bomb_defused_count) AS \"bombDefusedCount\", SUM(mvp_count) AS \"mvpCount\", \
         SUM(first_kill_count) AS \"firstKillCount\", SUM(first_death_count) AS \"firstDeathCount\", \
         SUM(first_trade_kill_count) AS \"firstTradeKillCount\", SUM(first_trade_death_count) AS \"firstTradeDeathCount\", \
         SUM(trade_kill_count) AS \"tradeKillCount\", SUM(trade_death_count) AS \"tradeDeathCount\", \
         SUM(damage_health) AS \"damageHealth\", SUM(damage_armor) AS \"damageArmor\", \
         SUM(utility_damage) AS \"utilityDamage\", AVG(headshot_percentage) AS \"headshotPercentage\", \
         ROUND(AVG(utility_damage_per_round)::numeric, 1) AS \"averageUtilityDamagePerRound\", \
         AVG(kast) AS kast, \
         SUM(players.kill_count)::NUMERIC / NULLIF(SUM(players.death_count), 0)::NUMERIC AS \"killDeathRatio\", \
         AVG(hltv_rating) AS \"hltvRating\", AVG(hltv_rating_2) AS \"hltvRating2\", \
         AVG(average_damage_per_round) AS \"averageDamagePerRound\", \
         AVG(average_kill_per_round) AS \"averageKillsPerRound\", \
         AVG(average_death_per_round) AS \"averageDeathsPerRound\", \
         SUM(hostage_rescued_count) AS \"hostageRescuedCount\", \
         SUM(inspect_weapon_count) AS \"inspectWeaponCount\", \
         ({}) AS \"wallbangKillCount\", \
         ({}) AS \"deathWhileInspectingWeaponCount\", \
         vac_ban_count AS \"vacBanCount\", game_ban_count AS \"gameBanCount\", \
         last_ban_date AS \"lastBanDate\", economy_ban AS \"economyBan\", \
         has_private_profile AS \"hasPrivateProfile\", is_community_banned AS \"isCommunityBanned\" \
         FROM players",
        wb_built.sql,
        shift_placeholders(&insp_built.sql, wb_built.params.len())
    ));
    let sub_param_count = wb_built.params.len() + insp_built.params.len();
    main_q.add_join("INNER JOIN matches ON matches.checksum = players.match_checksum");
    main_q.add_join("INNER JOIN demos ON demos.checksum = matches.checksum");
    main_q.add_join("LEFT JOIN steam_accounts ON steam_accounts.steam_id = players.steam_id");
    main_q.where_eq("players.steam_id", steam_id);
    if let Some(filters) = filters {
        apply_match_filters(&mut main_q, filters);
    }
    for col in [
        "players.steam_id",
        "\"vacBanCount\"",
        "\"gameBanCount\"",
        "\"lastBanDate\"",
        "\"economyBan\"",
        "\"hasPrivateProfile\"",
        "\"isCommunityBanned\"",
    ] {
        main_q.add_group_by(col);
    }
    let mut main_built = main_q.build();
    main_built.sql = {
        // Shift only the trailing main_q placeholders after the subquery SELECT list.
        let marker = "FROM players";
        if let Some(pos) = main_built.sql.find(marker) {
            let (head, tail) = main_built.sql.split_at(pos);
            format!("{head}{}", shift_placeholders(tail, sub_param_count))
        } else {
            main_built.sql
        }
    };
    let mut params = wb_built.params;
    params.extend(insp_built.params);
    params.extend(main_built.params);
    SqlQuery::new(main_built.sql, params)
}

/// Fetches a full aggregated `Player` DTO (`fetch-player.ts`).
pub fn fetch_player<E: SqlExecutor>(
    executor: &E,
    steam_id: &str,
    filters: Option<&MatchFilters>,
) -> Result<Player, DbError> {
    let row_q = build_fetch_player_row_query(steam_id, filters);
    let row = executor.query_one_opt(&row_q)?.ok_or(DbError::PlayerNotFound)?;
    let last_data = fetch_last_player_data(executor, steam_id, filters)?;
    let match_counts = fetch_player_match_count_stats(executor, steam_id, filters)?;
    let round_counts = fetch_player_round_count_stats(executor, steam_id, filters)?;
    let collateral_kill_count = fetch_player_collateral_kill_count(executor, steam_id, filters)?;
    let utility = fetch_player_utility_stats(executor, steam_id, filters)?;
    let opening_duels = fetch_player_opening_duels_stats(executor, steam_id, filters)?;
    let avg_times = fetch_players_average_times_to_damage(
        executor,
        &AverageTimesToDamageOptions {
            steam_ids: vec![steam_id.to_owned()],
            filters: filters.cloned(),
            checksums: None,
        },
    )?;
    let times = avg_times.get(steam_id);

    Ok(Player {
        steam_id: row.get_string("steamId")?,
        name: last_data.name,
        avatar: if last_data.avatar.is_empty() {
            None
        } else {
            Some(last_data.avatar)
        },
        match_count: row.get_i64("matchCount")?,
        premier_rank: last_data.premier_rank,
        competitive_rank: last_data.competitive_rank,
        comment: last_data.comment,
        lost_match_count: match_counts.lost_match_count,
        tied_match_count: match_counts.tied_match_count,
        won_match_count: match_counts.won_match_count,
        round_count: round_counts.total_count,
        round_count_as_ct: round_counts.round_count_as_ct,
        round_count_as_t: round_counts.round_count_as_t,
        kill_count: row.get_i64("killCount")?,
        death_count: row.get_i64("deathCount")?,
        assist_count: row.get_i64("assistCount")?,
        damage_health: row.get_i64("damageHealth")?,
        damage_armor: row.get_i64("damageArmor")?,
        average_damage_per_round: row.get_f64("averageDamagePerRound")?,
        average_kills_per_round: row.get_f64("averageKillsPerRound")?,
        average_deaths_per_round: row.get_f64("averageDeathsPerRound")?,
        average_utility_damage_per_round: row.get_f64("averageUtilityDamagePerRound")?,
        headshot_count: row.get_i64("headshotCount")?,
        headshot_percentage: row.get_f64("headshotPercentage")?,
        mvp_count: row.get_i64("mvpCount")?,
        first_kill_count: row.get_i64("firstKillCount")?,
        first_death_count: row.get_i64("firstDeathCount")?,
        bomb_planted_count: row.get_i64("bombPlantedCount")?,
        bomb_defused_count: row.get_i64("bombDefusedCount")?,
        kill_death_ratio: row.get_f64("killDeathRatio")?,
        kast: row.get_f64("kast")?,
        utility_damage: row.get_i64("utilityDamage")?,
        trade_kill_count: row.get_i64("tradeKillCount")?,
        trade_death_count: row.get_i64("tradeDeathCount")?,
        first_trade_kill_count: row.get_i64("firstTradeKillCount")?,
        first_trade_death_count: row.get_i64("firstTradeDeathCount")?,
        one_kill_count: row.get_i64("oneKillCount")?,
        two_kill_count: row.get_i64("twoKillCount")?,
        three_kill_count: row.get_i64("threeKillCount")?,
        four_kill_count: row.get_i64("fourKillCount")?,
        five_kill_count: row.get_i64("fiveKillCount")?,
        collateral_kill_count,
        wallbang_kill_count: row.get_opt_i64("wallbangKillCount")?.unwrap_or(0),
        hostage_rescued_count: row.get_i64("hostageRescuedCount")?,
        hltv_rating: row.get_f64("hltvRating")?,
        hltv_rating_2: row.get_f64("hltvRating2")?,
        wins_count: last_data.wins_count,
        last_ban_date: row.get_opt_string("lastBanDate")?,
        vac_ban_count: row.get_opt_i64("vacBanCount")?.unwrap_or(0) as i32,
        game_ban_count: row.get_opt_i64("gameBanCount")?.unwrap_or(0) as i32,
        is_community_banned: row.get_opt_bool("isCommunityBanned")?.unwrap_or(false),
        economy_ban: row
            .get_opt_string("economyBan")?
            .map(|s| EconomyBan::from_db_str(&s))
            .unwrap_or_default(),
        has_private_profile: row.get_opt_bool("hasPrivateProfile")?.unwrap_or(false),
        inspect_weapon_count: row.get_opt_i64("inspectWeaponCount")?.unwrap_or(0),
        average_time_to_damage: times.and_then(|t| t.average_time_to_damage),
        average_time_to_kill: times.and_then(|t| t.average_time_to_kill),
        death_while_inspecting_weapon_count: row
            .get_opt_i64("deathWhileInspectingWeaponCount")?
            .unwrap_or(0),
        opening_duels_stats: opening_duels.all,
        average_blind_time: utility.average_blind_time,
        average_enemies_flashed: utility.average_enemies_flashed,
        average_he_grenade_damage: utility.average_he_grenade_damage,
        average_smokes_thrown_per_match: utility.average_smokes_thrown_per_match,
    })
}

/// Assembles a complete `PlayerProfile` (`fetch-player-profile.ts`).
/// Sibling match-table and tag loaders (outside shard `db_part_3`) are supplied via arguments.
pub fn fetch_player_profile<E: SqlExecutor>(
    executor: &E,
    steam_id: &str,
    filters: &MatchFilters,
    matches: Vec<MatchTable>,
    tag_ids: Vec<String>,
) -> Result<PlayerProfile, DbError> {
    let player = fetch_player(executor, steam_id, Some(filters))?;
    let competitive_rank_history = fetch_player_competitive_rank_history(executor, steam_id, filters)?;
    let premier_rank_history = fetch_player_premier_rank_history(executor, steam_id, filters)?;
    let charts_data = fetch_player_charts_data(executor, steam_id, filters)?;
    let enemy_count_per_rank = fetch_player_enemy_count_per_rank(executor, steam_id, filters)?;
    let last_matches = fetch_player_last_matches(executor, steam_id)?;
    let maps_stats = fetch_player_maps_stats(executor, steam_id, Some(filters))?;
    let clutches = fetch_player_clutches(executor, steam_id, Some(filters))?;

    Ok(PlayerProfile {
        player,
        clutches,
        enemy_count_per_rank,
        competitive_rank_history,
        premier_rank_history,
        maps_stats,
        last_matches,
        matches,
        charts_data,
        tag_ids,
    })
}
