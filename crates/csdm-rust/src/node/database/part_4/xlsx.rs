// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/xlsx/fetch-clutches-rows.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/xlsx/fetch-kills-rows.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/xlsx/fetch-matches-rows.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/xlsx/fetch-players-rows.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/xlsx/fetch-rounds-rows.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/xlsx/fetch-weapons-rows.ts

use std::collections::HashMap;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use super::players::{LastPlayersData, PlayerAverageTimesToDamage, PlayerWeaponInspectionsStats};
use super::sql_builder::{BuiltQuery, SelectQueryBuilder};
use super::types::{Rank, TeamLetter, TeamNumber, format_iso_millis};

/// XLSX clutch row DTO (`xlsx/fetch-clutches-rows.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct XlsxClutchRow {
    pub match_checksum: String,
    pub round_number: i32,
    pub tick: i32,
    pub player_name: String,
    pub player_steam_id: String,
    pub player_side: TeamNumber,
    pub has_won: bool,
    pub opponent_count: i32,
    pub kill_count: i32,
}

/// XLSX kill row DTO (`xlsx/fetch-kills-rows.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct XlsxKillRow {
    pub match_checksum: String,
    pub round_number: i32,
    pub tick: i32,
    pub killer_steam_id: String,
    pub killer_name: String,
    pub killer_side: TeamNumber,
    pub victim_steam_id: String,
    pub victim_name: String,
    pub victim_side: TeamNumber,
    pub assister_steam_id: String,
    pub assister_name: Option<String>,
    pub assister_side: TeamNumber,
    pub weapon_name: String,
    pub is_headshot: bool,
    pub is_assisted_flash: bool,
    pub is_trade_kill: bool,
    pub is_trade_death: bool,
    pub is_through_smoke: bool,
    pub is_killer_airborne: bool,
    pub is_victim_airborne: bool,
    pub is_killer_blinded: bool,
    pub is_victim_blinded: bool,
    pub is_no_scope: bool,
    pub distance: f64,
    pub time_to_kill: Option<i32>,
    pub penetrated_objects: i32,
    pub killer_x: f64,
    pub killer_y: f64,
    pub killer_z: f64,
    pub victim_x: f64,
    pub victim_y: f64,
    pub victim_z: f64,
    pub assister_x: f64,
    pub assister_y: f64,
    pub assister_z: f64,
    pub is_killer_controlling_bot: bool,
    pub is_victim_controlling_bot: bool,
    pub is_assister_controlling_bot: bool,
}

/// XLSX match row DTO (`xlsx/fetch-matches-rows.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct XlsxMatchRow {
    pub checksum: String,
    pub name: String,
    pub demo_path: String,
    pub date: DateTime<Utc>,
    pub source: String,
    pub map_name: String,
    pub server_name: String,
    pub client_name: String,
    pub duration: f64,
    pub tickrate: f64,
    pub tick_count: i32,
    pub frame_rate: f64,
    pub name_team_a: String,
    pub name_team_b: String,
    pub score_team_a: i32,
    pub score_team_b: i32,
    pub kill_count: i32,
    pub assist_count: i32,
    pub death_count: i32,
    pub bomb_planted_count: i64,
    pub bomb_defused_count: i64,
    pub clutch_count: i64,
}

/// Filters for `fetchPlayersRows` (`xlsx/fetch-players-rows.ts`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct XlsxPlayersFilters {
    pub checksums: Option<Vec<String>>,
    pub steam_ids: Option<Vec<String>>,
}

/// Clutch summary stats joined into `XlsxPlayerRow`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerClutchStats {
    pub clutcher_steam_id: String,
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

/// Enemies flashed count joined into `XlsxPlayerRow`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerEnemiesFlashedCount {
    pub steam_id: String,
    pub enemies_flashed_count: i64,
}

/// Aggregate SQL row produced by `build_fetch_xlsx_players_query`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct XlsxPlayerAggregateRow {
    pub steam_id: String,
    pub team_name: Option<String>,
    pub match_count: i64,
    pub kill_count: i64,
    pub assist_count: i64,
    pub death_count: i64,
    pub kill_death_ratio: f64,
    pub headshot_count: i64,
    pub headshot_percentage: f64,
    pub hltv_rating: f64,
    pub hltv_rating_2: f64,
    pub kast: f64,
    pub damage_health: i64,
    pub damage_armor: i64,
    pub first_kill_count: i64,
    pub first_death_count: i64,
    pub average_damage_per_round: f64,
    pub average_kills_per_round: f64,
    pub average_deaths_per_round: f64,
    pub one_kill_count: i64,
    pub two_kill_count: i64,
    pub three_kill_count: i64,
    pub four_kill_count: i64,
    pub five_kill_count: i64,
    pub bomb_planted_count: i64,
    pub bomb_defused_count: i64,
    pub hostage_rescued_count: i64,
    pub utility_damage: i64,
    pub average_utility_damage_per_round: f64,
    pub score: i64,
    pub mvp_count: i64,
    pub inspect_weapon_count: Option<i64>,
}

/// Complete XLSX player row DTO (`PlayerRow` in `xlsx/fetch-players-rows.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct XlsxPlayerRow {
    pub steam_id: String,
    pub name: String,
    pub rank: Rank,
    pub wins_count: i32,
    pub team_name: String,
    pub match_count: i64,
    pub kill_count: i64,
    pub assist_count: i64,
    pub death_count: i64,
    pub kill_death_ratio: f64,
    pub headshot_count: i64,
    pub headshot_percentage: f64,
    pub hltv_rating: f64,
    pub hltv_rating_2: f64,
    pub kast: f64,
    pub damage_health: i64,
    pub damage_armor: i64,
    pub first_kill_count: i64,
    pub first_death_count: i64,
    pub average_damage_per_round: f64,
    pub average_kills_per_round: f64,
    pub average_deaths_per_round: f64,
    pub one_kill_count: i64,
    pub two_kill_count: i64,
    pub three_kill_count: i64,
    pub four_kill_count: i64,
    pub five_kill_count: i64,
    pub vs_one_count: i64,
    pub vs_two_count: i64,
    pub vs_three_count: i64,
    pub vs_four_count: i64,
    pub vs_five_count: i64,
    pub vs_one_won_count: i64,
    pub vs_two_won_count: i64,
    pub vs_three_won_count: i64,
    pub vs_four_won_count: i64,
    pub vs_five_won_count: i64,
    pub vs_one_lost_count: i64,
    pub vs_two_lost_count: i64,
    pub vs_three_lost_count: i64,
    pub vs_four_lost_count: i64,
    pub vs_five_lost_count: i64,
    pub bomb_planted_count: i64,
    pub bomb_defused_count: i64,
    pub hostage_rescued_count: i64,
    pub utility_damage: i64,
    pub average_utility_damage_per_round: f64,
    pub enemies_flashed_count: i64,
    pub average_time_to_damage: Option<f64>,
    pub average_time_to_kill: Option<f64>,
    pub score: i64,
    pub mvp_count: i64,
    pub game_ban_count: i32,
    pub is_community_banned: bool,
    pub vac_ban_count: i32,
    pub last_ban_date: Option<String>,
    pub inspect_weapon_count: i64,
    pub death_while_inspecting_weapon_count: i64,
}

/// XLSX round row DTO (`xlsx/fetch-rounds-rows.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct XlsxRoundRow {
    pub match_checksum: String,
    pub number: i32,
    pub start_tick: i32,
    pub freeze_time_end_tick: i32,
    pub end_tick: i32,
    pub score_team_a: i32,
    pub score_team_b: i32,
    pub side_team_a: i32,
    pub side_team_b: i32,
    pub start_money_team_a: i32,
    pub start_money_team_b: i32,
    pub duration: f64,
    pub end_reason: i32,
    pub winner_name: String,
    pub winner_side: i32,
}

/// XLSX weapon row DTO (`xlsx/fetch-weapons-rows.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct XlsxWeaponRow {
    pub weapon_name: String,
    pub kill_count: i64,
    pub shot_count: i64,
    pub hit_count: i64,
    pub health_damage: i64,
    pub armor_damage: i64,
}

/// Builds SQL query matching `fetchClutchesRows` (`xlsx/fetch-clutches-rows.ts`).
pub fn build_fetch_clutches_rows_query(checksums: &[String]) -> BuiltQuery {
    SelectQueryBuilder::new("clutches")
        .select_many(&[
            "match_checksum AS matchChecksum",
            "round_number AS roundNumber",
            "tick",
            "clutcher_name AS playerName",
            "clutcher_steam_id AS playerSteamId",
            "side AS playerSide",
            "won AS hasWon",
            "opponent_count AS opponentCount",
            "clutcher_kill_count AS killCount",
        ])
        .where_in_strings("match_checksum", checksums)
        .build()
}

/// Builds SQL query matching `fetchKillsRows` (`xlsx/fetch-kills-rows.ts`).
pub fn build_fetch_kills_rows_query(checksums: &[String]) -> BuiltQuery {
    SelectQueryBuilder::new("kills")
        .select_many(&[
            "match_checksum AS matchChecksum",
            "round_number AS roundNumber",
            "tick",
            "killer_steam_id AS killerSteamId",
            "killer_name AS killerName",
            "killer_side AS killerSide",
            "victim_steam_id AS victimSteamId",
            "victim_name AS victimName",
            "victim_side AS victimSide",
            "assister_steam_id AS assisterSteamId",
            "assister_name AS assisterName",
            "assister_side AS assisterSide",
            "weapon_name AS weaponName",
            "is_headshot AS isHeadshot",
            "is_assisted_flash AS isAssistedFlash",
            "is_trade_kill AS isTradeKill",
            "is_trade_death AS isTradeDeath",
            "is_no_scope AS isNoScope",
            "is_through_smoke AS isThroughSmoke",
            "is_killer_airborne AS isKillerAirborne",
            "is_victim_airborne AS isVictimAirborne",
            "is_killer_blinded AS isKillerBlinded",
            "is_victim_blinded AS isVictimBlinded",
            "distance",
            "NULLIF(time_to_kill, -1) AS timeToKill",
            "penetrated_objects AS penetratedObjects",
            "killer_x AS killerX",
            "killer_y AS killerY",
            "killer_z AS killerZ",
            "victim_x AS victimX",
            "victim_y AS victimY",
            "victim_z AS victimZ",
            "assister_x AS assisterX",
            "assister_y AS assisterY",
            "assister_z AS assisterZ",
            "is_killer_controlling_bot AS isKillerControllingBot",
            "is_victim_controlling_bot AS isVictimControllingBot",
            "is_assister_controlling_bot AS isAssisterControllingBot",
        ])
        .where_in_strings("match_checksum", checksums)
        .build()
}

/// Builds SQL query matching `fetchMatchesRows` (`xlsx/fetch-matches-rows.ts`).
pub fn build_fetch_matches_rows_query(checksums: &[String]) -> BuiltQuery {
    SelectQueryBuilder::new("matches")
        .inner_join("demos", "demos.checksum = matches.checksum")
        .inner_join(
            "teams AS teamA",
            format!(
                "teamA.match_checksum = matches.checksum AND teamA.letter = '{}'",
                TeamLetter::A.as_str()
            ),
        )
        .inner_join(
            "teams AS teamB",
            format!(
                "teamB.match_checksum = matches.checksum AND teamB.letter = '{}'",
                TeamLetter::B.as_str()
            ),
        )
        .left_join("bombs_planted", "bombs_planted.match_checksum = matches.checksum")
        .left_join("bombs_defused", "bombs_defused.match_checksum = matches.checksum")
        .left_join("clutches", "clutches.match_checksum = matches.checksum")
        .where_in_strings("matches.checksum", checksums)
        .select_many(&[
            "matches.checksum",
            "matches.demo_path AS demoPath",
            "matches.kill_count AS killCount",
            "matches.death_count AS deathCount",
            "matches.assist_count AS assistCount",
            "demos.name",
            "demos.source",
            "demos.date",
            "demos.map_name AS mapName",
            "demos.tick_count AS tickCount",
            "demos.tickrate",
            "demos.framerate AS frameRate",
            "demos.duration",
            "demos.server_name AS serverName",
            "demos.client_name AS clientName",
            "teamA.name AS nameTeamA",
            "teamA.score AS scoreTeamA",
            "teamB.name AS nameTeamB",
            "teamB.score AS scoreTeamB",
            "COUNT(DISTINCT bombs_planted.id) AS bombPlantedCount",
            "COUNT(DISTINCT bombs_defused.id) AS bombDefusedCount",
            "COUNT(DISTINCT clutches.id) AS clutchCount",
        ])
        .group_by_many(&[
            "matches.checksum",
            "nameTeamA",
            "nameTeamB",
            "scoreTeamA",
            "scoreTeamB",
            "demos.name",
            "demos.source",
            "demos.date",
            "demos.map_name",
            "demos.tick_count",
            "demos.tickrate",
            "demos.framerate",
            "demos.duration",
            "demos.server_name",
            "demos.client_name",
        ])
        .build()
}

/// Builds SQL query matching `fetchPlayersRows` (`xlsx/fetch-players-rows.ts`).
pub fn build_fetch_xlsx_players_query(filters: &XlsxPlayersFilters) -> BuiltQuery {
    let mut query = SelectQueryBuilder::new("players")
        .select_many(&[
            "steam_id AS steamId",
            "COUNT(match_checksum) AS matchCount",
            "SUM(players.kill_count) AS killCount",
            "SUM(players.death_count) AS deathCount",
            "SUM(players.assist_count) AS assistCount",
            "SUM(players.headshot_count) AS headshotCount",
            "SUM(players.first_kill_count) AS firstKillCount",
            "SUM(players.first_death_count) AS firstDeathCount",
            "SUM(damage_health) AS damageHealth",
            "SUM(damage_armor) AS damageArmor",
            "SUM(utility_damage) AS utilityDamage",
            "SUM(one_kill_count) AS oneKillCount",
            "SUM(two_kill_count) AS twoKillCount",
            "SUM(three_kill_count) AS threeKillCount",
            "SUM(four_kill_count) AS fourKillCount",
            "SUM(five_kill_count) AS fiveKillCount",
            "SUM(inspect_weapon_count) AS inspectWeaponCount",
            "SUM(bomb_planted_count) AS bombPlantedCount",
            "SUM(bomb_defused_count) AS bombDefusedCount",
            "SUM(hostage_rescued_count) AS hostageRescuedCount",
            "SUM(mvp_count) AS mvpCount",
            "SUM(score) AS score",
            "AVG(headshot_percentage) AS headshotPercentage",
            "AVG(kast) AS kast",
            "AVG(hltv_rating) AS hltvRating",
            "AVG(hltv_rating_2) AS hltvRating2",
            "AVG(average_damage_per_round) AS averageDamagePerRound",
            "AVG(average_kill_per_round) AS averageKillsPerRound",
            "AVG(average_death_per_round) AS averageDeathsPerRound",
            "ROUND(AVG(utility_damage_per_round)::numeric, 1) AS averageUtilityDamagePerRound",
            "ROUND(SUM(\"players\".\"kill_count\") / GREATEST(SUM(\"players\".\"death_count\"), 1)::NUMERIC, 1) AS killDeathRatio",
        ])
        .left_join("matches", "matches.checksum = players.match_checksum")
        .group_by("steam_id");

    if let Some(ref checksums) = filters.checksums
        && !checksums.is_empty()
    {
        query = query
            .select("team_name AS teamName")
            .where_in_strings("matches.checksum", checksums)
            .group_by("team_name");
    }

    if let Some(ref steam_ids) = filters.steam_ids
        && !steam_ids.is_empty()
    {
        query = query.where_in_strings("players.steam_id", steam_ids);
    }

    query.build()
}

/// Joins auxiliary player stats into `XlsxPlayerRow` entries (`xlsx/fetch-players-rows.ts`).
pub fn assemble_xlsx_player_rows(
    players: Vec<XlsxPlayerAggregateRow>,
    last_players_data: &[LastPlayersData],
    clutch_stats: &[PlayerClutchStats],
    weapon_inspections: &[PlayerWeaponInspectionsStats],
    enemies_flashed: &[PlayerEnemiesFlashedCount],
    average_times_to_damage: &HashMap<String, PlayerAverageTimesToDamage>,
) -> Result<Vec<XlsxPlayerRow>, String> {
    let mut rows = Vec::with_capacity(players.len());
    for player in players {
        let last_data = last_players_data
            .iter()
            .find(|d| d.steam_id == player.steam_id)
            .ok_or_else(|| format!("Last player data not found for steamId: {}", player.steam_id))?;
        let clutch = clutch_stats
            .iter()
            .find(|c| c.clutcher_steam_id == player.steam_id);
        let inspections = weapon_inspections
            .iter()
            .find(|w| w.steam_id == player.steam_id);
        let flashed = enemies_flashed
            .iter()
            .find(|e| e.steam_id == player.steam_id);
        let averages = average_times_to_damage.get(&player.steam_id);

        rows.push(XlsxPlayerRow {
            steam_id: player.steam_id,
            name: last_data.name.clone(),
            rank: last_data.rank,
            wins_count: last_data.wins_count,
            team_name: player.team_name.unwrap_or_default(),
            match_count: player.match_count,
            kill_count: player.kill_count,
            assist_count: player.assist_count,
            death_count: player.death_count,
            kill_death_ratio: player.kill_death_ratio,
            headshot_count: player.headshot_count,
            headshot_percentage: player.headshot_percentage,
            hltv_rating: player.hltv_rating,
            hltv_rating_2: player.hltv_rating_2,
            kast: player.kast,
            damage_health: player.damage_health,
            damage_armor: player.damage_armor,
            first_kill_count: player.first_kill_count,
            first_death_count: player.first_death_count,
            average_damage_per_round: player.average_damage_per_round,
            average_kills_per_round: player.average_kills_per_round,
            average_deaths_per_round: player.average_deaths_per_round,
            one_kill_count: player.one_kill_count,
            two_kill_count: player.two_kill_count,
            three_kill_count: player.three_kill_count,
            four_kill_count: player.four_kill_count,
            five_kill_count: player.five_kill_count,
            vs_one_count: clutch.map_or(0, |c| c.vs_one_count),
            vs_two_count: clutch.map_or(0, |c| c.vs_two_count),
            vs_three_count: clutch.map_or(0, |c| c.vs_three_count),
            vs_four_count: clutch.map_or(0, |c| c.vs_four_count),
            vs_five_count: clutch.map_or(0, |c| c.vs_five_count),
            vs_one_won_count: clutch.map_or(0, |c| c.vs_one_won_count),
            vs_two_won_count: clutch.map_or(0, |c| c.vs_two_won_count),
            vs_three_won_count: clutch.map_or(0, |c| c.vs_three_won_count),
            vs_four_won_count: clutch.map_or(0, |c| c.vs_four_won_count),
            vs_five_won_count: clutch.map_or(0, |c| c.vs_five_won_count),
            vs_one_lost_count: clutch.map_or(0, |c| c.vs_one_lost_count),
            vs_two_lost_count: clutch.map_or(0, |c| c.vs_two_lost_count),
            vs_three_lost_count: clutch.map_or(0, |c| c.vs_three_lost_count),
            vs_four_lost_count: clutch.map_or(0, |c| c.vs_four_lost_count),
            vs_five_lost_count: clutch.map_or(0, |c| c.vs_five_lost_count),
            bomb_planted_count: player.bomb_planted_count,
            bomb_defused_count: player.bomb_defused_count,
            hostage_rescued_count: player.hostage_rescued_count,
            utility_damage: player.utility_damage,
            average_utility_damage_per_round: player.average_utility_damage_per_round,
            enemies_flashed_count: flashed.map_or(0, |f| f.enemies_flashed_count),
            average_time_to_damage: averages.and_then(|a| a.average_time_to_damage),
            average_time_to_kill: averages.and_then(|a| a.average_time_to_kill),
            score: player.score,
            mvp_count: player.mvp_count,
            game_ban_count: last_data.game_ban_count.unwrap_or(0),
            is_community_banned: last_data.is_community_banned.unwrap_or(false),
            vac_ban_count: last_data.vac_ban_count.unwrap_or(0),
            last_ban_date: last_data.last_ban_date.as_ref().map(format_iso_millis),
            inspect_weapon_count: player.inspect_weapon_count.unwrap_or(0),
            death_while_inspecting_weapon_count: inspections
                .map_or(0, |w| w.death_while_inspecting_weapon_count),
        });
    }
    Ok(rows)
}

/// Builds SQL query matching `fetchRoundsRows` (`xlsx/fetch-rounds-rows.ts`).
pub fn build_fetch_rounds_rows_query(checksums: &[String]) -> BuiltQuery {
    SelectQueryBuilder::new("rounds")
        .select_many(&[
            "match_checksum AS matchChecksum",
            "number",
            "start_tick AS startTick",
            "freeze_time_end_tick AS freezeTimeEndTick",
            "end_tick AS endTick",
            "duration",
            "team_a_score AS scoreTeamA",
            "team_b_score AS scoreTeamB",
            "team_a_side AS sideTeamA",
            "team_b_side AS sideTeamB",
            "winner_side AS winnerSide",
            "winner_name AS winnerName",
            "end_reason AS endReason",
            "team_a_start_money AS startMoneyTeamA",
            "team_b_start_money AS startMoneyTeamB",
        ])
        .where_in_strings("match_checksum", checksums)
        .build()
}

/// Builds SQL query matching `fetchWeaponsRows` (`xlsx/fetch-weapons-rows.ts`).
pub fn build_fetch_weapons_rows_query(checksums: &[String]) -> BuiltQuery {
    let s_cte = SelectQueryBuilder::new("shots")
        .select_many(&["weapon_name", "COUNT(shots.id) AS shot_count"])
        .where_in_strings("match_checksum", checksums)
        .group_by("weapon_name")
        .build();

    let d_cte = SelectQueryBuilder::new("damages")
        .select_many(&[
            "weapon_name",
            "COUNT(DISTINCT (damages.match_checksum, damages.attacker_steam_id, damages.tick)) AS hit_count",
            "SUM(damages.health_damage) AS health_damage",
            "SUM(damages.armor_damage) AS armor_damage",
        ])
        .where_in_strings("match_checksum", checksums)
        .group_by("weapon_name")
        .build();

    let k_cte = SelectQueryBuilder::new("kills")
        .select_many(&["weapon_name", "COUNT(kills.id) AS kill_count"])
        .where_in_strings("match_checksum", checksums)
        .group_by("weapon_name")
        .build();

    SelectQueryBuilder::new("s")
        .with_cte("s", s_cte)
        .with_cte("d", d_cte)
        .with_cte("k", k_cte)
        .select_many(&[
            "s.weapon_name AS weaponName",
            "COALESCE(s.shot_count, 0) AS shotCount",
            "COALESCE(d.hit_count, 0) AS hitCount",
            "COALESCE(d.health_damage, 0) AS healthDamage",
            "COALESCE(d.armor_damage, 0) AS armorDamage",
            "COALESCE(k.kill_count, 0) AS killCount",
        ])
        .left_join("d", "s.weapon_name = d.weapon_name")
        .left_join("k", "s.weapon_name = k.weapon_name")
        .build()
}
