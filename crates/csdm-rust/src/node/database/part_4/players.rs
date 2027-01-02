// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/players/fetch-players-maps-stats.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/players/fetch-players-round-count-stats.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/players/fetch-players-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/players/fetch-players-utility-stats.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/players/fetch-players-weapon-inspections-stats.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/players/players-table-filter.ts

use std::collections::HashMap;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use super::sql_builder::{BuiltQuery, MatchFilters, SelectQueryBuilder, apply_match_filters};
use super::tags::SteamAccountTagRow;
use super::types::{
    BanFilter, Game, GameMode, Rank, TEAM_CT, TEAM_T, format_iso_millis, weapon_names,
};

/// Filter for `fetchPlayersTable` (`players-table-filter.ts`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayersTableFilter {
    pub bans: Vec<BanFilter>,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub tag_ids: Vec<String>,
}

/// Global match stats row per `(steam_id, map_name)` (`fetch-players-maps-stats.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerGlobalMapStats {
    pub steam_id: String,
    pub map_name: String,
    pub match_count: i64,
    pub win_count: i64,
    pub lost_count: i64,
    pub tied_count: i64,
    pub kill_death_ratio: f64,
    pub average_damages_per_round: f64,
    pub kast: f64,
    pub headshot_percentage: f64,
}

/// Round stats row per `(steam_id, map_name)` (`fetch-players-maps-stats.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerRoundMapStats {
    pub steam_id: String,
    pub map_name: String,
    pub round_count: i64,
    pub round_count_as_ct: i64,
    pub round_count_as_t: i64,
    pub round_win_count: i64,
    pub round_lost_count: i64,
    pub round_win_count_as_ct: i64,
    pub round_win_count_as_t: i64,
}

/// Combined player map stats DTO (`common/types/map-stats.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerMapsStats {
    pub steam_id: String,
    pub map_name: String,
    pub match_count: i64,
    pub win_count: i64,
    pub lost_count: i64,
    pub tied_count: i64,
    pub round_count: i64,
    pub round_count_as_t: i64,
    pub round_count_as_ct: i64,
    pub round_win_count: i64,
    pub round_lost_count: i64,
    pub round_win_count_as_ct: i64,
    pub round_win_count_as_t: i64,
    pub kill_death_ratio: f64,
    pub average_damages_per_round: f64,
    pub kast: f64,
    pub headshot_percentage: f64,
}

/// Round count breakdown per player (`fetch-players-round-count-stats.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerRoundCountStats {
    pub steam_id: String,
    pub total_count: i64,
    pub round_count_as_ct: i64,
    pub round_count_as_t: i64,
}

/// Aggregated player utility stats (`fetch-players-utility-stats.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerUtilityStats {
    pub steam_id: String,
    pub average_blind_time: f64,
    pub average_enemies_flashed: f64,
    pub average_he_grenade_damage: f64,
    pub average_smokes_thrown_per_match: f64,
}

/// Death count while inspecting weapon (`fetch-players-weapon-inspections-stats.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerWeaponInspectionsStats {
    pub steam_id: String,
    pub death_while_inspecting_weapon_count: i64,
}

/// Intermediate aggregated stats row in `fetchPlayersTable`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayersStatsResult {
    pub steam_id: String,
    pub kill_count: i64,
    pub assist_count: i64,
    pub death_count: i64,
    pub headshot_count: i64,
    pub mvp_count: i64,
    pub headshot_percentage: f64,
    pub utility_damage: i64,
    pub average_damage_per_round: f64,
    pub utility_damage_per_round: f64,
    pub kill_death_ratio: f64,
    pub kast: f64,
    pub match_count: i64,
    pub three_kill_count: i64,
    pub four_kill_count: i64,
    pub five_kill_count: i64,
    pub hltv_rating: f64,
    pub hltv_rating_2: f64,
    pub comment: Option<String>,
}

/// Latest player metadata row joined in `fetchPlayersTable` and `xlsx/fetch-players-rows.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LastPlayersData {
    pub steam_id: String,
    pub name: String,
    pub last_known_name: Option<String>,
    pub avatar: Option<String>,
    pub rank: Rank,
    pub game: Game,
    pub wins_count: i32,
    pub vac_ban_count: Option<i32>,
    pub game_ban_count: Option<i32>,
    pub is_community_banned: Option<bool>,
    pub last_ban_date: Option<DateTime<Utc>>,
    pub last_match_date: Option<DateTime<Utc>>,
}

/// Average reaction times per player (`fetch-players-average-times-to-damage.ts`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerAverageTimesToDamage {
    pub average_time_to_damage: Option<f64>,
    pub average_time_to_kill: Option<f64>,
}

/// Final player table row DTO (`common/types/player-table.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerTableRow {
    pub steam_id: String,
    pub name: String,
    pub game: Game,
    pub avatar: Option<String>,
    pub match_count: i64,
    pub kill_count: i64,
    pub assist_count: i64,
    pub death_count: i64,
    pub headshot_count: i64,
    pub mvp_count: i64,
    pub headshot_percentage: f64,
    pub utility_damage: i64,
    pub average_damage_per_round: f64,
    pub utility_damage_per_round: f64,
    pub rank: Rank,
    pub kill_death_ratio: f64,
    pub kast: f64,
    pub three_kill_count: i64,
    pub four_kill_count: i64,
    pub five_kill_count: i64,
    pub last_match_date: String,
    pub last_ban_date: Option<String>,
    pub is_community_banned: bool,
    pub is_vac_banned: bool,
    pub is_game_banned: bool,
    pub hltv_rating: f64,
    pub hltv_rating_2: f64,
    pub average_time_to_damage: Option<f64>,
    pub average_time_to_kill: Option<f64>,
    pub comment: String,
    pub tag_ids: Vec<String>,
}

/// Builds global map stats SQL query (`fetch-players-maps-stats.ts`).
pub fn build_players_maps_global_stats_query(
    steam_ids: &[String],
    filters: Option<&MatchFilters>,
) -> BuiltQuery {
    let mut query = SelectQueryBuilder::new("matches")
        .inner_join("players", "players.match_checksum = matches.checksum")
        .inner_join("demos", "demos.checksum = matches.checksum")
        .select_many(&[
            "players.steam_id AS steamId",
            "demos.map_name AS mapName",
            "COUNT(matches.checksum) FILTER (WHERE matches.winner_name = players.team_name) AS winCount",
            "COUNT(matches.checksum) FILTER (WHERE matches.winner_name IS NOT NULL AND matches.winner_name != players.team_name) AS lostCount",
            "COUNT(matches.checksum) FILTER (WHERE matches.winner_name IS NULL) AS tiedCount",
            "COUNT(matches.checksum) AS matchCount",
            "SUM(players.kill_count)::NUMERIC / NULLIF(SUM(players.death_count), 0)::NUMERIC AS killDeathRatio",
            "AVG(players.average_damage_per_round) AS averageDamagesPerRound",
            "AVG(players.kast) AS kast",
            "AVG(players.headshot_percentage) AS headshotPercentage",
        ])
        .where_in_strings("players.steam_id", steam_ids)
        .group_by_many(&["mapName", "steamId"])
        .order_by("steamId")
        .order_by("mapName");

    if let Some(f) = filters {
        query = apply_match_filters(query, f);
    }

    query.build()
}

/// Builds per-map round stats SQL query (`fetch-players-maps-stats.ts`).
pub fn build_players_maps_rounds_query(
    steam_ids: &[String],
    filters: Option<&MatchFilters>,
) -> BuiltQuery {
    let mut query = SelectQueryBuilder::new("rounds")
        .inner_join("matches", "rounds.match_checksum = matches.checksum")
        .inner_join("demos", "demos.checksum = matches.checksum")
        .inner_join("players", "players.match_checksum = matches.checksum")
        .select_many(&[
            "players.steam_id AS steamId",
            "demos.map_name AS mapName",
            "COUNT(rounds.id) FILTER (WHERE rounds.winner_name = players.team_name) AS roundWinCount",
            "COUNT(rounds.id) FILTER (WHERE rounds.winner_name IS NOT NULL AND rounds.winner_name != players.team_name) AS roundLostCount",
            "COUNT(rounds.id) FILTER (WHERE rounds.winner_name = players.team_name AND rounds.winner_side = 3) AS roundWinCountAsCt",
            "COUNT(rounds.id) FILTER (WHERE rounds.winner_name = players.team_name AND rounds.winner_side = 2) AS roundWinCountAsT",
            "COUNT(rounds.id) FILTER (WHERE rounds.winner_side = 2) AS roundCountAsT",
            "COUNT(rounds.id) FILTER (WHERE rounds.winner_side = 3) AS roundCountAsCt",
            "COUNT(rounds.id) AS roundCount",
        ])
        .where_in_strings("players.steam_id", steam_ids)
        .group_by_many(&["mapName", "steamId"])
        .order_by("steamId")
        .order_by("mapName");

    if let Some(f) = filters {
        query = apply_match_filters(query, f);
    }

    query.build()
}

/// Merges global and round stats per `(steam_id, map_name)` (`fetch-players-maps-stats.ts`).
pub fn merge_player_maps_stats(
    global_stats: &[PlayerGlobalMapStats],
    round_stats: &[PlayerRoundMapStats],
) -> Vec<PlayerMapsStats> {
    let mut out = Vec::new();
    for g in global_stats {
        if let Some(r) = round_stats
            .iter()
            .find(|r| r.map_name == g.map_name && r.steam_id == g.steam_id)
        {
            out.push(PlayerMapsStats {
                steam_id: g.steam_id.clone(),
                map_name: g.map_name.clone(),
                match_count: g.match_count,
                win_count: g.win_count,
                lost_count: g.lost_count,
                tied_count: g.tied_count,
                round_count: r.round_count,
                round_count_as_t: r.round_count_as_t,
                round_count_as_ct: r.round_count_as_ct,
                round_win_count: r.round_win_count,
                round_lost_count: r.round_lost_count,
                round_win_count_as_ct: r.round_win_count_as_ct,
                round_win_count_as_t: r.round_win_count_as_t,
                kill_death_ratio: g.kill_death_ratio,
                average_damages_per_round: g.average_damages_per_round,
                kast: g.kast,
                headshot_percentage: g.headshot_percentage,
            });
        }
    }
    out
}

/// Builds SQL query matching `fetchPlayersRoundCountStats` (`fetch-players-round-count-stats.ts`).
pub fn build_fetch_players_round_count_stats_query(
    steam_ids: &[String],
    filters: Option<&MatchFilters>,
) -> BuiltQuery {
    let ct_filter = format!(
        "COUNT(rounds.id) FILTER (WHERE rounds.team_a_name = players.team_name AND rounds.team_a_side = {TEAM_CT} OR (rounds.team_b_name = players.team_name AND rounds.team_b_side = {TEAM_CT})) AS roundCountAsCt"
    );
    let t_filter = format!(
        "COUNT(rounds.id) FILTER (WHERE rounds.team_a_name = players.team_name AND rounds.team_a_side = {TEAM_T} OR (rounds.team_b_name = players.team_name AND rounds.team_b_side = {TEAM_T})) AS roundCountAsT"
    );

    let mut query = SelectQueryBuilder::new("rounds")
        .select("COUNT(rounds.id) AS totalCount")
        .select(ct_filter)
        .select(t_filter)
        .select("players.steam_id AS steamId")
        .inner_join("matches", "matches.checksum = rounds.match_checksum")
        .inner_join("demos", "demos.checksum = matches.checksum")
        .inner_join("players", "players.match_checksum = rounds.match_checksum")
        .where_in_strings("players.steam_id", steam_ids)
        .group_by("players.steam_id")
        .order_by("players.steam_id");

    if let Some(f) = filters {
        query = apply_match_filters(query, f);
    }

    query.build()
}

/// Builds SQL query matching `fetchPlayersStats` in `fetch-players-table.ts`.
pub fn build_fetch_players_stats_query(filter: &PlayersTableFilter) -> BuiltQuery {
    let mut query = SelectQueryBuilder::new("players")
        .select_many(&[
            "players.steam_id AS steamId",
            "SUM(players.kill_count) AS killCount",
            "SUM(players.death_count) AS deathCount",
            "SUM(players.kill_count)::NUMERIC / NULLIF(SUM(players.death_count), 0)::NUMERIC AS killDeathRatio",
            "SUM(players.assist_count) AS assistCount",
            "SUM(headshot_count) AS headshotCount",
            "SUM(three_kill_count) AS threeKillCount",
            "SUM(four_kill_count) AS fourKillCount",
            "SUM(five_kill_count) AS fiveKillCount",
            "SUM(mvp_count) AS mvpCount",
            "SUM(utility_damage) AS utilityDamage",
            "AVG(headshot_percentage) AS headshotPercentage",
            "AVG(utility_damage_per_round) AS utilityDamagePerRound",
            "AVG(kast) AS kast",
            "AVG(hltv_rating) AS hltvRating",
            "AVG(hltv_rating_2) AS hltvRating2",
            "AVG(average_damage_per_round) AS averageDamagePerRound",
            "COUNT(match_checksum) AS matchCount",
            "player_comments.comment",
        ])
        .left_join("player_comments", "player_comments.steam_id = players.steam_id")
        .left_join("demos", "demos.checksum = players.match_checksum")
        .group_by_many(&["players.steam_id", "player_comments.comment"]);

    if let (Some(start), Some(end)) = (&filter.start_date, &filter.end_date)
        && !start.is_empty()
        && !end.is_empty()
    {
        query = query.where_between_dates("demos.date", start, end);
    }

    if !filter.tag_ids.is_empty() {
        query = query
            .left_join("steam_account_tags", "steam_account_tags.steam_id = players.steam_id")
            .where_in_strings("steam_account_tags.tag_id", &filter.tag_ids);
    }

    if !filter.bans.is_empty() {
        let mut ban_clauses = Vec::new();
        for ban in &filter.bans {
            match ban {
                BanFilter::None => ban_clauses.push(
                    "(vac_ban_count = 0 AND game_ban_count = 0 AND is_community_banned = false)",
                ),
                BanFilter::VacBanned => ban_clauses.push("vac_ban_count > 0"),
                BanFilter::GameBanned => ban_clauses.push("game_ban_count > 0"),
                BanFilter::CommunityBanned => ban_clauses.push("is_community_banned = true"),
            }
        }
        query = query
            .inner_join("steam_accounts", "steam_accounts.steam_id = players.steam_id")
            .where_raw(format!("({})", ban_clauses.join(" OR ")));
    }

    query.build()
}

/// Builds final `PlayerTableRow` entries (`buildPlayersTable` in `fetch-players-table.ts`).
pub fn build_players_table(
    players_stats: Vec<PlayersStatsResult>,
    last_players_data: &[LastPlayersData],
    tags: &[SteamAccountTagRow],
    average_times_to_damage: &HashMap<String, PlayerAverageTimesToDamage>,
) -> Vec<PlayerTableRow> {
    let mut players = Vec::new();
    for stats in players_stats {
        let Some(last) = last_players_data.iter().find(|r| r.steam_id == stats.steam_id) else {
            continue;
        };
        let averages = average_times_to_damage.get(&stats.steam_id);
        let tag_ids: Vec<String> = tags
            .iter()
            .filter(|t| t.steam_id == stats.steam_id)
            .map(|t| t.tag_id.as_string())
            .collect();

        players.push(PlayerTableRow {
            steam_id: stats.steam_id,
            name: last.last_known_name.clone().unwrap_or_else(|| last.name.clone()),
            game: last.game,
            avatar: last.avatar.clone(),
            match_count: stats.match_count,
            kill_count: stats.kill_count,
            assist_count: stats.assist_count,
            death_count: stats.death_count,
            headshot_count: stats.headshot_count,
            mvp_count: stats.mvp_count,
            headshot_percentage: stats.headshot_percentage,
            utility_damage: stats.utility_damage,
            average_damage_per_round: stats.average_damage_per_round,
            utility_damage_per_round: stats.utility_damage_per_round,
            rank: last.rank,
            kill_death_ratio: stats.kill_death_ratio,
            kast: stats.kast,
            three_kill_count: stats.three_kill_count,
            four_kill_count: stats.four_kill_count,
            five_kill_count: stats.five_kill_count,
            last_match_date: last
                .last_match_date
                .as_ref()
                .map(format_iso_millis)
                .unwrap_or_default(),
            last_ban_date: last.last_ban_date.as_ref().map(format_iso_millis),
            is_community_banned: last.is_community_banned.unwrap_or(false),
            is_vac_banned: last.vac_ban_count.unwrap_or(0) > 0,
            is_game_banned: last.game_ban_count.unwrap_or(0) > 0,
            hltv_rating: stats.hltv_rating,
            hltv_rating_2: stats.hltv_rating_2,
            average_time_to_damage: averages.and_then(|a| a.average_time_to_damage),
            average_time_to_kill: averages.and_then(|a| a.average_time_to_kill),
            comment: stats.comment.unwrap_or_default(),
            tag_ids,
        });
    }
    players
}

/// Builds the 4 SQL queries executed by `fetchPlayersUtilityStats` (`fetch-players-utility-stats.ts`).
pub fn build_players_average_blind_time_query(
    steam_ids: &[String],
    filters: Option<&MatchFilters>,
) -> BuiltQuery {
    let max_durations = SelectQueryBuilder::new("player_blinds")
        .select_many(&[
            "match_checksum",
            "tick",
            "flasher_steam_id",
            "MAX(duration) AS max_duration",
        ])
        .group_by_many(&["match_checksum", "tick", "flasher_steam_id"])
        .build();

    let blinds = SelectQueryBuilder::new("player_blinds")
        .distinct()
        .select_many(&[
            "player_blinds.match_checksum",
            "player_blinds.duration",
            "player_blinds.flasher_steam_id",
        ])
        .where_any_strings("player_blinds.flasher_steam_id", steam_ids)
        .where_raw("player_blinds.flasher_side != player_blinds.flashed_side")
        .where_eq("player_blinds.is_flasher_controlling_bot", false)
        .inner_join(
            "max_durations",
            "max_durations.match_checksum = player_blinds.match_checksum AND max_durations.tick = player_blinds.tick AND max_durations.flasher_steam_id = player_blinds.flasher_steam_id AND max_durations.max_duration = player_blinds.duration",
        )
        .build();

    let mut query = SelectQueryBuilder::new("blinds")
        .with_cte("max_durations", max_durations)
        .with_cte("blinds", blinds)
        .select_many(&[
            "blinds.flasher_steam_id AS steamId",
            "ROUND(AVG(blinds.duration)::numeric, 1) AS average_duration",
        ])
        .inner_join("matches", "matches.checksum = blinds.match_checksum")
        .inner_join("demos", "demos.checksum = matches.checksum")
        .group_by("blinds.flasher_steam_id")
        .order_by("steamId");

    if let Some(f) = filters {
        query = apply_match_filters(query, f);
    }

    query.build()
}

pub fn build_players_average_enemies_flashed_query(
    steam_ids: &[String],
    filters: Option<&MatchFilters>,
) -> BuiltQuery {
    let mut enemies_q = SelectQueryBuilder::new("player_blinds")
        .inner_join("matches", "matches.checksum = player_blinds.match_checksum")
        .inner_join("demos", "demos.checksum = matches.checksum")
        .select_many(&[
            "flasher_steam_id",
            "COUNT(player_blinds.id) AS flashed_count",
        ])
        .where_any_strings("flasher_steam_id", steam_ids)
        .where_raw("player_blinds.flasher_side != player_blinds.flashed_side")
        .where_eq("player_blinds.is_flasher_controlling_bot", false)
        .where_gt("player_blinds.duration", 1)
        .where_ne("matches.game_mode_str", GameMode::Scrimmage2V2.as_str())
        .group_by("flasher_steam_id");
    if let Some(f) = filters {
        enemies_q = apply_match_filters(enemies_q, f);
    }

    let mut thrown_q = SelectQueryBuilder::new("shots")
        .select_many(&["player_steam_id", "COUNT(id) AS total_count"])
        .inner_join("matches", "matches.checksum = shots.match_checksum")
        .inner_join("demos", "demos.checksum = matches.checksum")
        .where_in_strings("player_steam_id", steam_ids)
        .where_eq("shots.weapon_name", weapon_names::FLASHBANG)
        .where_eq("shots.is_player_controlling_bot", false)
        .where_ne("matches.game_mode_str", GameMode::Scrimmage2V2.as_str())
        .group_by("player_steam_id");
    if let Some(f) = filters {
        thrown_q = apply_match_filters(thrown_q, f);
    }

    SelectQueryBuilder::new("enemies_flashed")
        .with_cte("enemies_flashed", enemies_q.build())
        .with_cte("flashbangs_thrown", thrown_q.build())
        .select_many(&[
            "enemies_flashed.flasher_steam_id AS steamId",
            "ROUND((flashed_count::NUMERIC / NULLIF(total_count, 0)::NUMERIC), 1) AS average_enemies_flashed",
        ])
        .left_join(
            "flashbangs_thrown",
            "flashbangs_thrown.player_steam_id = enemies_flashed.flasher_steam_id",
        )
        .order_by("steamId")
        .build()
}

pub fn build_players_average_he_grenade_damage_query(
    steam_ids: &[String],
    filters: Option<&MatchFilters>,
) -> BuiltQuery {
    let mut dmg_q = SelectQueryBuilder::new("damages")
        .select_many(&[
            "attacker_steam_id",
            "SUM(health_damage) AS total_health_damage",
        ])
        .where_any_strings("attacker_steam_id", steam_ids)
        .where_eq("weapon_name", weapon_names::HE_GRENADE)
        .where_raw("attacker_side != victim_side")
        .where_eq("is_attacker_controlling_bot", false)
        .inner_join("matches", "matches.checksum = damages.match_checksum")
        .inner_join("demos", "demos.checksum = matches.checksum")
        .group_by("attacker_steam_id");
    if let Some(f) = filters {
        dmg_q = apply_match_filters(dmg_q, f);
    }

    let mut thrown_q = SelectQueryBuilder::new("shots")
        .select_many(&["player_steam_id", "COUNT(id) AS total_count"])
        .where_any_strings("player_steam_id", steam_ids)
        .where_eq("shots.weapon_name", weapon_names::HE_GRENADE)
        .where_eq("shots.is_player_controlling_bot", false)
        .inner_join("matches", "matches.checksum = shots.match_checksum")
        .inner_join("demos", "demos.checksum = matches.checksum")
        .group_by("player_steam_id");
    if let Some(f) = filters {
        thrown_q = apply_match_filters(thrown_q, f);
    }

    SelectQueryBuilder::new("he_grenades_damages_done")
        .with_cte("he_grenades_damages_done", dmg_q.build())
        .with_cte("he_grenades_thrown", thrown_q.build())
        .select_many(&[
            "he_grenades_damages_done.attacker_steam_id AS steamId",
            "ROUND((total_health_damage::NUMERIC / NULLIF(total_count, 0)::NUMERIC), 1) AS average_damage",
        ])
        .left_join(
            "he_grenades_thrown",
            "he_grenades_thrown.player_steam_id = he_grenades_damages_done.attacker_steam_id",
        )
        .order_by("steamId")
        .build()
}

pub fn build_players_average_smokes_thrown_per_match_query(
    steam_ids: &[String],
    filters: Option<&MatchFilters>,
) -> BuiltQuery {
    let mut smokes_q = SelectQueryBuilder::new("shots")
        .select_many(&["shots.player_steam_id", "COUNT(id) AS total_count"])
        .where_any_strings("player_steam_id", steam_ids)
        .where_eq("shots.weapon_name", weapon_names::SMOKE_GRENADE)
        .where_eq("shots.is_player_controlling_bot", false)
        .inner_join("matches", "matches.checksum = shots.match_checksum")
        .inner_join("demos", "demos.checksum = matches.checksum")
        .where_ne("matches.game_mode_str", GameMode::Scrimmage2V2.as_str())
        .group_by_many(&["match_checksum", "shots.player_steam_id"]);
    if let Some(f) = filters {
        smokes_q = apply_match_filters(smokes_q, f);
    }

    SelectQueryBuilder::new("smokes_thrown")
        .with_cte("smokes_thrown", smokes_q.build())
        .select_many(&[
            "smokes_thrown.player_steam_id AS steamId",
            "AVG(total_count)::numeric(10,1) AS average_smokes_thrown_per_match",
        ])
        .group_by("steamId")
        .order_by("steamId")
        .build()
}

/// Combines the 4 utility stat maps per Steam ID (`fetch-players-utility-stats.ts`).
pub fn merge_player_utility_stats(
    steam_ids: &[String],
    average_blind_time: &HashMap<String, f64>,
    average_enemies_flashed: &HashMap<String, f64>,
    average_he_grenade_damage: &HashMap<String, f64>,
    average_smokes_thrown_per_match: &HashMap<String, f64>,
) -> Vec<PlayerUtilityStats> {
    steam_ids
        .iter()
        .map(|steam_id| PlayerUtilityStats {
            steam_id: steam_id.clone(),
            average_blind_time: average_blind_time.get(steam_id).copied().unwrap_or(0.0),
            average_enemies_flashed: average_enemies_flashed
                .get(steam_id)
                .copied()
                .unwrap_or(0.0),
            average_he_grenade_damage: average_he_grenade_damage
                .get(steam_id)
                .copied()
                .unwrap_or(0.0),
            average_smokes_thrown_per_match: average_smokes_thrown_per_match
                .get(steam_id)
                .copied()
                .unwrap_or(0.0),
        })
        .collect()
}

/// Builds SQL query matching `fetchPlayersWeaponInspectionsStats` (`fetch-players-weapon-inspections-stats.ts`).
pub fn build_fetch_players_weapon_inspections_stats_query(
    checksums: &[String],
    steam_ids: &[String],
) -> BuiltQuery {
    let mut query = SelectQueryBuilder::new("kills")
        .select_many(&[
            "victim_steam_id AS steamId",
            "COUNT(id) AS deathWhileInspectingWeaponCount",
        ])
        .where_eq("kills.is_victim_inspecting_weapon", true)
        .group_by("victim_steam_id");

    if !checksums.is_empty() {
        query = query.where_in_strings("kills.match_checksum", checksums);
    }
    if !steam_ids.is_empty() {
        query = query.where_in_strings("kills.victim_steam_id", steam_ids);
    }

    query.build()
}
