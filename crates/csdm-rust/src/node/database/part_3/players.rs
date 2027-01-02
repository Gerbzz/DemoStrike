// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/players/fetch-last-players-data.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/players/fetch-player-steam-ids-in-match.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/players/fetch-players-average-times-to-damage.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/players/fetch-players-clutch-stats.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/players/fetch-players-economy-stats.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/players/fetch-players-enemies-flashed-count.ts
//! Multi-player batch query builders, DTOs, and row mappers.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use super::sql::{DbError, DbRow, MatchFilters, QueryBuilder, SqlExecutor, SqlQuery, apply_match_filters};
use super::types::{EconomyType, Game, Rank};

/// Latest known metadata per player across matches (`fetch-last-players-data.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LastPlayersData {
    pub steam_id: String,
    pub rank: Rank,
    pub game: Game,
    pub name: String,
    pub wins_count: i32,
    pub last_known_name: Option<String>,
    pub avatar: Option<String>,
    pub last_ban_date: Option<String>,
    pub last_match_date: String,
    pub vac_ban_count: Option<i32>,
    pub game_ban_count: Option<i32>,
    pub is_community_banned: Option<bool>,
}

pub fn build_fetch_last_players_data_query(steam_ids: &[String]) -> Option<SqlQuery> {
    if steam_ids.is_empty() {
        return None;
    }
    let mut qb = QueryBuilder::new(
        "SELECT players.steam_id AS \"steamId\", players.name AS name, players.rank AS rank, \
         players.wins_count AS \"winsCount\", \
         COALESCE(steam_account_overrides.name, steam_accounts.name) AS \"lastKnownName\", \
         avatar, last_ban_date AS \"lastBanDate\", is_community_banned AS \"isCommunityBanned\", \
         vac_ban_count AS \"vacBanCount\", game_ban_count AS \"gameBanCount\", \
         economy_ban AS \"economyBan\", demos.date AS \"lastMatchDate\", demos.game AS game \
         FROM players",
    );
    qb.add_join("LEFT JOIN steam_accounts ON steam_accounts.steam_id = players.steam_id");
    qb.add_join("LEFT JOIN steam_account_overrides ON players.steam_id = steam_account_overrides.steam_id");
    qb.add_join("INNER JOIN demos ON demos.checksum = players.match_checksum");
    qb.where_any_strings("players.steam_id", steam_ids);
    for col in [
        "demos.checksum",
        "players.steam_id",
        "players.name",
        "players.rank",
        "players.wins_count",
        "\"lastKnownName\"",
        "steam_accounts.avatar",
        "\"lastBanDate\"",
        "\"isCommunityBanned\"",
        "\"vacBanCount\"",
        "\"gameBanCount\"",
        "\"economyBan\"",
    ] {
        qb.add_group_by(col);
    }
    qb.add_order_by("demos.date DESC");
    Some(qb.build())
}

pub fn row_to_last_players_data(row: &DbRow) -> Result<LastPlayersData, DbError> {
    let raw_game = row.get_string("game")?;
    let game = Game::from_db_str(&raw_game).ok_or(DbError::InvalidEnumValue {
        column: "game".to_owned(),
        value: raw_game,
    })?;
    Ok(LastPlayersData {
        steam_id: row.get_string("steamId")?,
        rank: row.get_i32("rank")?,
        game,
        name: row.get_string("name")?,
        wins_count: row.get_i32("winsCount")?,
        last_known_name: row.get_opt_string("lastKnownName")?,
        avatar: row.get_opt_string("avatar")?,
        last_ban_date: row.get_opt_string("lastBanDate")?,
        last_match_date: row.get_string("lastMatchDate")?,
        vac_ban_count: row.get_opt_i64("vacBanCount")?.map(|v| v as i32),
        game_ban_count: row.get_opt_i64("gameBanCount")?.map(|v| v as i32),
        is_community_banned: row.get_opt_bool("isCommunityBanned")?,
    })
}

pub fn fetch_last_players_data<E: SqlExecutor>(
    executor: &E,
    steam_ids: &[String],
) -> Result<Vec<LastPlayersData>, DbError> {
    let Some(query) = build_fetch_last_players_data_query(steam_ids) else {
        return Ok(Vec::new());
    };
    executor
        .query_all(&query)?
        .iter()
        .map(row_to_last_players_data)
        .collect()
}

/// Builds `SELECT steam_id FROM players WHERE match_checksum = $1` (`fetch-player-steam-ids-in-match.ts`).
pub fn build_fetch_player_steam_ids_in_match_query(checksum: &str) -> SqlQuery {
    let mut qb = QueryBuilder::new("SELECT steam_id FROM players");
    qb.where_eq("match_checksum", checksum);
    qb.build()
}

pub fn fetch_player_steam_ids_in_match<E: SqlExecutor>(
    executor: &E,
    checksum: &str,
) -> Result<Vec<String>, DbError> {
    let query = build_fetch_player_steam_ids_in_match_query(checksum);
    executor
        .query_all(&query)?
        .iter()
        .map(|row| row.get_string("steam_id"))
        .collect()
}

/// Average reaction times in milliseconds (`fetch-players-average-times-to-damage.ts`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerAverageTimesToDamage {
    pub average_time_to_damage: Option<f64>,
    pub average_time_to_kill: Option<f64>,
}

/// Filter options for `fetch_players_average_times_to_damage`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AverageTimesToDamageOptions {
    pub steam_ids: Vec<String>,
    pub filters: Option<MatchFilters>,
    pub checksums: Option<Vec<String>>,
}

pub fn build_fetch_players_average_times_to_damage_queries(
    options: &AverageTimesToDamageOptions,
) -> Option<(SqlQuery, SqlQuery)> {
    if options.steam_ids.is_empty() {
        return None;
    }

    let mut damages = QueryBuilder::new(
        "SELECT damages.attacker_steam_id AS \"steamId\", AVG(damages.time_to_damage) AS average FROM damages",
    );
    damages.add_join("INNER JOIN matches ON matches.checksum = damages.match_checksum");
    damages.add_join("INNER JOIN demos ON demos.checksum = matches.checksum");
    damages.where_ge("damages.time_to_damage", 0);
    damages.where_eq("damages.is_attacker_controlling_bot", false);
    damages.where_any_strings("damages.attacker_steam_id", &options.steam_ids);
    damages.add_group_by("damages.attacker_steam_id");

    let mut kills = QueryBuilder::new(
        "SELECT kills.killer_steam_id AS \"steamId\", AVG(kills.time_to_kill) AS average FROM kills",
    );
    kills.add_join("INNER JOIN matches ON matches.checksum = kills.match_checksum");
    kills.add_join("INNER JOIN demos ON demos.checksum = matches.checksum");
    kills.where_ge("kills.time_to_kill", 0);
    kills.where_eq("kills.is_killer_controlling_bot", false);
    kills.where_any_strings("kills.killer_steam_id", &options.steam_ids);
    kills.add_group_by("kills.killer_steam_id");

    if let Some(ref filters) = options.filters {
        apply_match_filters(&mut damages, filters);
        apply_match_filters(&mut kills, filters);
    }

    if let Some(ref checksums) = options.checksums
        && !checksums.is_empty()
    {
        damages.where_any_strings("damages.match_checksum", checksums);
        kills.where_any_strings("kills.match_checksum", checksums);
    }

    Some((damages.build(), kills.build()))
}

pub fn merge_average_times_to_damage(
    damage_rows: &[DbRow],
    kill_rows: &[DbRow],
) -> Result<BTreeMap<String, PlayerAverageTimesToDamage>, DbError> {
    let mut map: BTreeMap<String, PlayerAverageTimesToDamage> = BTreeMap::new();
    for row in damage_rows {
        let steam_id = row.get_string("steamId")?;
        let avg = row.get_opt_f64("average")?;
        map.entry(steam_id).or_default().average_time_to_damage = avg;
    }
    for row in kill_rows {
        let steam_id = row.get_string("steamId")?;
        let avg = row.get_opt_f64("average")?;
        map.entry(steam_id).or_default().average_time_to_kill = avg;
    }
    Ok(map)
}

pub fn fetch_players_average_times_to_damage<E: SqlExecutor>(
    executor: &E,
    options: &AverageTimesToDamageOptions,
) -> Result<BTreeMap<String, PlayerAverageTimesToDamage>, DbError> {
    let Some((damages_query, kills_query)) = build_fetch_players_average_times_to_damage_queries(options) else {
        return Ok(BTreeMap::new());
    };
    let damage_rows = executor.query_all(&damages_query)?;
    let kill_rows = executor.query_all(&kills_query)?;
    merge_average_times_to_damage(&damage_rows, &kill_rows)
}

/// 1v1..1v5 clutch breakdown per player (`fetch-players-clutch-stats.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerClutchStats {
    pub clutcher_steam_id: String,
    pub total_count: i64,
    pub vs_one_count: i64,
    pub vs_one_won_count: i64,
    pub vs_one_lost_count: i64,
    pub vs_two_count: i64,
    pub vs_two_won_count: i64,
    pub vs_two_lost_count: i64,
    pub vs_three_count: i64,
    pub vs_three_won_count: i64,
    pub vs_three_lost_count: i64,
    pub vs_four_count: i64,
    pub vs_four_won_count: i64,
    pub vs_four_lost_count: i64,
    pub vs_five_count: i64,
    pub vs_five_won_count: i64,
    pub vs_five_lost_count: i64,
}

pub fn build_fetch_players_clutch_stats_query(checksums: &[String], steam_ids: &[String]) -> SqlQuery {
    let mut qb = QueryBuilder::new(
        "SELECT clutcher_steam_id AS \"clutcherSteamId\", COUNT(id) AS \"totalCount\", \
         COUNT(CASE WHEN opponent_count = 1 THEN 1 END) AS \"vsOneCount\", \
         COUNT(CASE WHEN opponent_count = 1 AND won = TRUE THEN 1 END) AS \"vsOneWonCount\", \
         COUNT(CASE WHEN opponent_count = 1 AND won = FALSE THEN 1 END) AS \"vsOneLostCount\", \
         COUNT(CASE WHEN opponent_count = 2 THEN 1 END) AS \"vsTwoCount\", \
         COUNT(CASE WHEN opponent_count = 2 AND won = TRUE THEN 1 END) AS \"vsTwoWonCount\", \
         COUNT(CASE WHEN opponent_count = 2 AND won = FALSE THEN 1 END) AS \"vsTwoLostCount\", \
         COUNT(CASE WHEN opponent_count = 3 THEN 1 END) AS \"vsThreeCount\", \
         COUNT(CASE WHEN opponent_count = 3 AND won = TRUE THEN 1 END) AS \"vsThreeWonCount\", \
         COUNT(CASE WHEN opponent_count = 3 AND won = FALSE THEN 1 END) AS \"vsThreeLostCount\", \
         COUNT(CASE WHEN opponent_count = 4 THEN 1 END) AS \"vsFourCount\", \
         COUNT(CASE WHEN opponent_count = 4 AND won = TRUE THEN 1 END) AS \"vsFourWonCount\", \
         COUNT(CASE WHEN opponent_count = 4 AND won = FALSE THEN 1 END) AS \"vsFourLostCount\", \
         COUNT(CASE WHEN opponent_count = 5 THEN 1 END) AS \"vsFiveCount\", \
         COUNT(CASE WHEN opponent_count = 5 AND won = TRUE THEN 1 END) AS \"vsFiveWonCount\", \
         COUNT(CASE WHEN opponent_count = 5 AND won = FALSE THEN 1 END) AS \"vsFiveLostCount\" \
         FROM clutches",
    );
    if !steam_ids.is_empty() {
        qb.where_in_strings("clutches.clutcher_steam_id", steam_ids);
    }
    if !checksums.is_empty() {
        qb.where_in_strings("clutches.match_checksum", checksums);
    }
    qb.add_group_by("clutches.clutcher_steam_id");
    qb.add_order_by("clutcher_steam_id");
    qb.build()
}

pub fn row_to_player_clutch_stats(row: &DbRow) -> Result<PlayerClutchStats, DbError> {
    Ok(PlayerClutchStats {
        clutcher_steam_id: row.get_string("clutcherSteamId")?,
        total_count: row.get_i64("totalCount")?,
        vs_one_count: row.get_i64("vsOneCount")?,
        vs_one_won_count: row.get_i64("vsOneWonCount")?,
        vs_one_lost_count: row.get_i64("vsOneLostCount")?,
        vs_two_count: row.get_i64("vsTwoCount")?,
        vs_two_won_count: row.get_i64("vsTwoWonCount")?,
        vs_two_lost_count: row.get_i64("vsTwoLostCount")?,
        vs_three_count: row.get_i64("vsThreeCount")?,
        vs_three_won_count: row.get_i64("vsThreeWonCount")?,
        vs_three_lost_count: row.get_i64("vsThreeLostCount")?,
        vs_four_count: row.get_i64("vsFourCount")?,
        vs_four_won_count: row.get_i64("vsFourWonCount")?,
        vs_four_lost_count: row.get_i64("vsFourLostCount")?,
        vs_five_count: row.get_i64("vsFiveCount")?,
        vs_five_won_count: row.get_i64("vsFiveWonCount")?,
        vs_five_lost_count: row.get_i64("vsFiveLostCount")?,
    })
}

pub fn fetch_players_clutch_stats<E: SqlExecutor>(
    executor: &E,
    checksums: &[String],
    steam_ids: &[String],
) -> Result<Vec<PlayerClutchStats>, DbError> {
    let query = build_fetch_players_clutch_stats_query(checksums, steam_ids);
    executor
        .query_all(&query)?
        .iter()
        .map(row_to_player_clutch_stats)
        .collect()
}

/// Economy buy breakdown per player (`fetch-players-economy-stats.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerEconomyStats {
    pub steam_id: String,
    pub average_money_spent_per_round: f64,
    pub eco_count: i64,
    pub semi_eco_count: i64,
    pub force_buy_count: i64,
    pub full_buy_count: i64,
}

pub fn build_fetch_players_economy_stats_query(
    steam_ids: &[String],
    filters: Option<&MatchFilters>,
) -> SqlQuery {
    let mut qb = QueryBuilder::new(
        format!(
            "SELECT player_steam_id AS \"steamId\", AVG(money_spent) AS \"averageMoneySpentPerRound\", \
             COUNT(CASE WHEN player_economies.type = '{}' THEN 1 END) AS \"ecoCount\", \
             COUNT(CASE WHEN player_economies.type = '{}' THEN 1 END) AS \"semiEcoCount\", \
             COUNT(CASE WHEN player_economies.type = '{}' THEN 1 END) AS \"forceBuyCount\", \
             COUNT(CASE WHEN player_economies.type = '{}' THEN 1 END) AS \"fullBuyCount\" \
             FROM player_economies",
            EconomyType::Eco.as_str(),
            EconomyType::Semi.as_str(),
            EconomyType::ForceBuy.as_str(),
            EconomyType::Full.as_str(),
        ),
    );
    qb.add_join("INNER JOIN matches ON matches.checksum = player_economies.match_checksum");
    qb.add_join("INNER JOIN demos ON demos.checksum = matches.checksum");
    qb.where_in_strings("player_steam_id", steam_ids);
    if let Some(filters) = filters {
        apply_match_filters(&mut qb, filters);
    }
    qb.add_group_by("player_steam_id");
    qb.add_order_by("player_steam_id");
    qb.build()
}

pub fn row_to_player_economy_stats(row: &DbRow) -> Result<PlayerEconomyStats, DbError> {
    Ok(PlayerEconomyStats {
        steam_id: row.get_string("steamId")?,
        average_money_spent_per_round: row.get_f64("averageMoneySpentPerRound")?,
        eco_count: row.get_i64("ecoCount")?,
        semi_eco_count: row.get_i64("semiEcoCount")?,
        force_buy_count: row.get_i64("forceBuyCount")?,
        full_buy_count: row.get_i64("fullBuyCount")?,
    })
}

pub fn fetch_players_economy_stats<E: SqlExecutor>(
    executor: &E,
    steam_ids: &[String],
    filters: Option<&MatchFilters>,
) -> Result<Vec<PlayerEconomyStats>, DbError> {
    let query = build_fetch_players_economy_stats_query(steam_ids, filters);
    executor
        .query_all(&query)?
        .iter()
        .map(row_to_player_economy_stats)
        .collect()
}

/// Filter options for `fetch_players_enemies_flashed_count`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EnemiesFlashedFilters {
    pub checksums: Vec<String>,
    pub steam_ids: Vec<String>,
}

/// Enemy flash count summary per player (`fetch-players-enemies-flashed-count.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerEnemiesFlashedCount {
    pub steam_id: String,
    pub enemies_flashed_count: i64,
}

pub fn build_fetch_players_enemies_flashed_count_query(filters: &EnemiesFlashedFilters) -> SqlQuery {
    let mut qb = QueryBuilder::new(
        "SELECT flasher_steam_id AS \"steamId\", COUNT(player_blinds.id) AS \"enemiesFlashedCount\" \
         FROM player_blinds",
    );
    qb.add_where("player_blinds.flasher_side != player_blinds.flashed_side");
    qb.where_eq("player_blinds.is_flasher_controlling_bot", false);
    qb.where_eq("player_blinds.is_flashed_facing_flashbang", true);
    if !filters.checksums.is_empty() {
        qb.where_in_strings("player_blinds.match_checksum", &filters.checksums);
    }
    if !filters.steam_ids.is_empty() {
        qb.where_in_strings("player_blinds.flasher_steam_id", &filters.steam_ids);
    }
    qb.add_group_by("flasher_steam_id");
    qb.build()
}

pub fn row_to_player_enemies_flashed_count(row: &DbRow) -> Result<PlayerEnemiesFlashedCount, DbError> {
    Ok(PlayerEnemiesFlashedCount {
        steam_id: row.get_string("steamId")?,
        enemies_flashed_count: row.get_i64("enemiesFlashedCount")?,
    })
}

pub fn fetch_players_enemies_flashed_count<E: SqlExecutor>(
    executor: &E,
    filters: &EnemiesFlashedFilters,
) -> Result<Vec<PlayerEnemiesFlashedCount>, DbError> {
    let query = build_fetch_players_enemies_flashed_count_query(filters);
    executor
        .query_all(&query)?
        .iter()
        .map(row_to_player_enemies_flashed_count)
        .collect()
}
