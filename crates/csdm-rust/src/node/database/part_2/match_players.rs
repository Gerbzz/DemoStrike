use std::collections::HashMap;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::sql::{ParamCollector, SqlQuery, format_iso_millis};
use super::types::PlayerColor;

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/match-players/match-player-table.ts
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MatchPlayerTableRow {
    pub id: String,
    pub match_checksum: String,
    pub steam_id: String,
    /// Player slot for CS2 `spec_player` camera focus (column kept named `index` to avoid migration).
    pub index: i32,
    pub name: String,
    pub kill_count: i32,
    pub death_count: i32,
    pub assist_count: i32,
    pub kill_death_ratio: f64,
    pub damage_health: i32,
    pub damage_armor: i32,
    pub average_damage_per_round: f64,
    pub average_kill_per_round: f64,
    pub average_death_per_round: f64,
    pub utility_damage_per_round: f64,
    pub headshot_count: i32,
    pub headshot_percentage: f64,
    pub first_kill_count: i32,
    pub first_death_count: i32,
    pub mvp_count: i32,
    pub rank_type: i32,
    pub rank: i32,
    pub old_rank: i32,
    pub wins_count: i32,
    pub bomb_planted_count: i32,
    pub bomb_defused_count: i32,
    pub hostage_rescued_count: i32,
    pub score: i32,
    pub team_name: String,
    pub kast: f64,
    pub utility_damage: i32,
    pub trade_kill_count: i32,
    pub trade_death_count: i32,
    pub first_trade_kill_count: i32,
    pub first_trade_death_count: i32,
    pub one_kill_count: i32,
    pub two_kill_count: i32,
    pub three_kill_count: i32,
    pub four_kill_count: i32,
    pub five_kill_count: i32,
    pub hltv_rating: f64,
    pub hltv_rating_2: f64,
    pub crosshair_share_code: String,
    pub color: PlayerColor,
    pub inspect_weapon_count: i32,
    /// Milliseconds, `-1` when not available.
    pub average_time_to_damage: f64,
    /// Milliseconds, `-1` when not available.
    pub average_time_to_kill: f64,
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/match-players/fetch-match-players.ts
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchPlayerQueryRow {
    pub steam_id: String,
    pub name: String,
    pub team_name: String,
    pub avatar: Option<String>,
    #[serde(rename = "last_ban_date")]
    pub last_ban_date: Option<DateTime<Utc>>,
    pub kill_count: i32,
    pub assist_count: i32,
    pub death_count: i32,
    pub kill_death_ratio: f64,
    pub bomb_planted_count: i32,
    pub bomb_defused_count: i32,
    pub hostage_rescued_count: i32,
    pub mvp_count: i32,
    pub headshot_count: i32,
    pub headshot_percentage: f64,
    pub one_kill_count: i32,
    pub two_kill_count: i32,
    pub three_kill_count: i32,
    pub four_kill_count: i32,
    pub five_kill_count: i32,
    pub first_kill_count: i32,
    pub first_death_count: i32,
    pub first_trade_kill_count: i32,
    pub first_trade_death_count: i32,
    pub trade_kill_count: i32,
    pub trade_death_count: i32,
    pub damage_health: i32,
    pub damage_armor: i32,
    pub utility_damage: i32,
    pub average_utility_damage_per_round: f64,
    pub kast: f64,
    pub hltv_rating: f64,
    pub hltv_rating_2: f64,
    pub average_damage_per_round: f64,
    pub average_kills_per_round: f64,
    pub average_deaths_per_round: f64,
    pub rank_type: i32,
    pub old_rank: i32,
    pub rank: i32,
    pub wins_count: i32,
    pub score: i32,
    pub color: PlayerColor,
    pub crosshair_share_code: String,
    pub inspect_weapon_count: i32,
    pub average_time_to_damage: Option<f64>,
    pub average_time_to_kill: Option<f64>,
    pub wallbang_kill_count: i32,
    pub no_scope_kill_count: i32,
    pub death_while_inspecting_weapon_count: i32,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerClutchStats {
    pub clutcher_steam_id: String,
    pub vs_one_count: i32,
    pub vs_one_won_count: i32,
    pub vs_one_lost_count: i32,
    pub vs_two_count: i32,
    pub vs_two_won_count: i32,
    pub vs_two_lost_count: i32,
    pub vs_three_count: i32,
    pub vs_three_won_count: i32,
    pub vs_three_lost_count: i32,
    pub vs_four_count: i32,
    pub vs_four_won_count: i32,
    pub vs_four_lost_count: i32,
    pub vs_five_count: i32,
    pub vs_five_won_count: i32,
    pub vs_five_lost_count: i32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchPlayer {
    pub steam_id: String,
    pub name: String,
    pub team_name: String,
    pub avatar: Option<String>,
    pub last_ban_date: Option<String>,
    pub kill_count: i32,
    pub assist_count: i32,
    pub death_count: i32,
    pub kill_death_ratio: f64,
    pub bomb_planted_count: i32,
    pub bomb_defused_count: i32,
    pub hostage_rescued_count: i32,
    pub mvp_count: i32,
    pub headshot_count: i32,
    pub headshot_percentage: f64,
    pub one_kill_count: i32,
    pub two_kill_count: i32,
    pub three_kill_count: i32,
    pub four_kill_count: i32,
    pub five_kill_count: i32,
    pub first_kill_count: i32,
    pub first_death_count: i32,
    pub first_trade_kill_count: i32,
    pub first_trade_death_count: i32,
    pub trade_kill_count: i32,
    pub trade_death_count: i32,
    pub damage_health: i32,
    pub damage_armor: i32,
    pub utility_damage: i32,
    pub average_utility_damage_per_round: f64,
    pub kast: f64,
    pub hltv_rating: f64,
    pub hltv_rating_2: f64,
    pub average_damage_per_round: f64,
    pub average_kills_per_round: f64,
    pub average_deaths_per_round: f64,
    pub rank_type: i32,
    pub old_rank: i32,
    pub rank: i32,
    pub wins_count: i32,
    pub score: i32,
    pub color: PlayerColor,
    pub crosshair_share_code: String,
    pub inspect_weapon_count: i32,
    pub average_time_to_damage: Option<f64>,
    pub average_time_to_kill: Option<f64>,
    pub wallbang_kill_count: i32,
    pub no_scope_kill_count: i32,
    pub death_while_inspecting_weapon_count: i32,
    pub collateral_kill_count: i32,
    pub vs_one_count: i32,
    pub vs_one_won_count: i32,
    pub vs_one_lost_count: i32,
    pub vs_two_count: i32,
    pub vs_two_won_count: i32,
    pub vs_two_lost_count: i32,
    pub vs_three_count: i32,
    pub vs_three_won_count: i32,
    pub vs_three_lost_count: i32,
    pub vs_four_count: i32,
    pub vs_four_won_count: i32,
    pub vs_four_lost_count: i32,
    pub vs_five_count: i32,
    pub vs_five_won_count: i32,
    pub vs_five_lost_count: i32,
    pub tag_ids: Vec<String>,
}

pub fn build_fetch_match_players_query(checksum: &str) -> SqlQuery {
    let mut p = ParamCollector::new();
    let checksum_p = p.bind(checksum);
    p.finish(format!(
        "SELECT \"players\".\"steam_id\" AS \"steamId\", \"players\".\"team_name\" AS \"teamName\", \"players\".\"kill_count\" AS \"killCount\", \"players\".\"assist_count\" AS \"assistCount\", \"players\".\"death_count\" AS \"deathCount\", \"players\".\"kill_death_ratio\" AS \"killDeathRatio\", \"players\".\"bomb_planted_count\" AS \"bombPlantedCount\", \"players\".\"bomb_defused_count\" AS \"bombDefusedCount\", \"players\".\"hostage_rescued_count\" AS \"hostageRescuedCount\", \"players\".\"mvp_count\" AS \"mvpCount\", \"players\".\"headshot_count\" AS \"headshotCount\", \"players\".\"headshot_percentage\" AS \"headshotPercentage\", \"players\".\"one_kill_count\" AS \"oneKillCount\", \"players\".\"two_kill_count\" AS \"twoKillCount\", \"players\".\"three_kill_count\" AS \"threeKillCount\", \"players\".\"four_kill_count\" AS \"fourKillCount\", \"players\".\"five_kill_count\" AS \"fiveKillCount\", \"players\".\"first_kill_count\" AS \"firstKillCount\", \"players\".\"first_death_count\" AS \"firstDeathCount\", \"players\".\"first_trade_kill_count\" AS \"firstTradeKillCount\", \"players\".\"first_trade_death_count\" AS \"firstTradeDeathCount\", \"players\".\"trade_kill_count\" AS \"tradeKillCount\", \"players\".\"trade_death_count\" AS \"tradeDeathCount\", \"players\".\"damage_health\" AS \"damageHealth\", \"players\".\"damage_armor\" AS \"damageArmor\", \"players\".\"utility_damage\" AS \"utilityDamage\", \"players\".\"utility_damage_per_round\" AS \"averageUtilityDamagePerRound\", \"players\".\"kast\", \"players\".\"hltv_rating\" AS \"hltvRating\", \"players\".\"hltv_rating_2\" AS \"hltvRating2\", \"players\".\"average_damage_per_round\" AS \"averageDamagePerRound\", \"players\".\"average_kill_per_round\" AS \"averageKillsPerRound\", \"players\".\"average_death_per_round\" AS \"averageDeathsPerRound\", \"players\".\"rank_type\" AS \"rankType\", \"players\".\"old_rank\" AS \"oldRank\", \"players\".\"rank\", \"players\".\"wins_count\" AS \"winsCount\", \"players\".\"score\", \"players\".\"color\", \"players\".\"crosshair_share_code\" AS \"crosshairShareCode\", \"players\".\"inspect_weapon_count\" AS \"inspectWeaponCount\", NULLIF(players.average_time_to_damage, -1) AS \"averageTimeToDamage\", NULLIF(players.average_time_to_kill, -1) AS \"averageTimeToKill\", \"steam_accounts\".\"avatar\", CASE WHEN steam_accounts.last_ban_date > demos.date AND ignored_steam_accounts.steam_id IS NULL THEN steam_accounts.last_ban_date END AS \"last_ban_date\", COALESCE(\"steam_account_overrides\".\"name\", \"players\".\"name\") AS \"name\", COUNT(kills.id) FILTER (WHERE kills.penetrated_objects > 0 AND kills.killer_steam_id = players.steam_id) AS \"wallbangKillCount\", COUNT(kills.id) FILTER (WHERE kills.is_no_scope = true AND kills.killer_steam_id = players.steam_id) AS \"noScopeKillCount\", COUNT(kills.id) FILTER (WHERE kills.is_victim_inspecting_weapon = true AND kills.victim_steam_id = players.steam_id) AS \"deathWhileInspectingWeaponCount\" FROM \"players\" INNER JOIN \"demos\" ON \"demos\".\"checksum\" = \"players\".\"match_checksum\" LEFT JOIN \"steam_accounts\" ON \"steam_accounts\".\"steam_id\" = \"players\".\"steam_id\" LEFT JOIN \"ignored_steam_accounts\" ON \"ignored_steam_accounts\".\"steam_id\" = \"steam_accounts\".\"steam_id\" LEFT JOIN \"steam_account_overrides\" ON \"players\".\"steam_id\" = \"steam_account_overrides\".\"steam_id\" LEFT JOIN \"kills\" ON ((\"kills\".\"killer_steam_id\" = \"players\".\"steam_id\" OR \"kills\".\"victim_steam_id\" = \"players\".\"steam_id\") AND \"kills\".\"match_checksum\" = \"demos\".\"checksum\") WHERE \"players\".\"match_checksum\" = {checksum_p} GROUP BY \"players\".\"id\", \"demos\".\"date\", \"steam_accounts\".\"avatar\", \"last_ban_date\", \"ignored_steam_accounts\".\"steam_id\", \"steam_account_overrides\".\"name\" ORDER BY \"players\".\"name\" ASC"
    ))
}

pub fn assemble_match_players(
    rows: Vec<MatchPlayerQueryRow>,
    collateral_kill_count_per_steam_id: &HashMap<String, i32>,
    players_clutch_stats: &[PlayerClutchStats],
    tag_ids_per_steam_id: &HashMap<String, Vec<String>>,
) -> Vec<MatchPlayer> {
    rows.into_iter()
        .map(|row| {
            let clutch = players_clutch_stats
                .iter()
                .find(|stats| stats.clutcher_steam_id == row.steam_id);
            let collateral_kill_count = collateral_kill_count_per_steam_id
                .get(&row.steam_id)
                .copied()
                .unwrap_or(0);
            let tag_ids = tag_ids_per_steam_id
                .get(&row.steam_id)
                .cloned()
                .unwrap_or_default();
            MatchPlayer {
                last_ban_date: row.last_ban_date.as_ref().map(format_iso_millis),
                steam_id: row.steam_id,
                name: row.name,
                team_name: row.team_name,
                avatar: row.avatar,
                kill_count: row.kill_count,
                assist_count: row.assist_count,
                death_count: row.death_count,
                kill_death_ratio: row.kill_death_ratio,
                bomb_planted_count: row.bomb_planted_count,
                bomb_defused_count: row.bomb_defused_count,
                hostage_rescued_count: row.hostage_rescued_count,
                mvp_count: row.mvp_count,
                headshot_count: row.headshot_count,
                headshot_percentage: row.headshot_percentage,
                one_kill_count: row.one_kill_count,
                two_kill_count: row.two_kill_count,
                three_kill_count: row.three_kill_count,
                four_kill_count: row.four_kill_count,
                five_kill_count: row.five_kill_count,
                first_kill_count: row.first_kill_count,
                first_death_count: row.first_death_count,
                first_trade_kill_count: row.first_trade_kill_count,
                first_trade_death_count: row.first_trade_death_count,
                trade_kill_count: row.trade_kill_count,
                trade_death_count: row.trade_death_count,
                damage_health: row.damage_health,
                damage_armor: row.damage_armor,
                utility_damage: row.utility_damage,
                average_utility_damage_per_round: row.average_utility_damage_per_round,
                kast: row.kast,
                hltv_rating: row.hltv_rating,
                hltv_rating_2: row.hltv_rating_2,
                average_damage_per_round: row.average_damage_per_round,
                average_kills_per_round: row.average_kills_per_round,
                average_deaths_per_round: row.average_deaths_per_round,
                rank_type: row.rank_type,
                old_rank: row.old_rank,
                rank: row.rank,
                wins_count: row.wins_count,
                score: row.score,
                color: row.color,
                crosshair_share_code: row.crosshair_share_code,
                inspect_weapon_count: row.inspect_weapon_count,
                average_time_to_damage: row.average_time_to_damage,
                average_time_to_kill: row.average_time_to_kill,
                wallbang_kill_count: row.wallbang_kill_count,
                no_scope_kill_count: row.no_scope_kill_count,
                death_while_inspecting_weapon_count: row.death_while_inspecting_weapon_count,
                collateral_kill_count,
                vs_one_count: clutch.map_or(0, |c| c.vs_one_count),
                vs_one_won_count: clutch.map_or(0, |c| c.vs_one_won_count),
                vs_one_lost_count: clutch.map_or(0, |c| c.vs_one_lost_count),
                vs_two_count: clutch.map_or(0, |c| c.vs_two_count),
                vs_two_won_count: clutch.map_or(0, |c| c.vs_two_won_count),
                vs_two_lost_count: clutch.map_or(0, |c| c.vs_two_lost_count),
                vs_three_count: clutch.map_or(0, |c| c.vs_three_count),
                vs_three_won_count: clutch.map_or(0, |c| c.vs_three_won_count),
                vs_three_lost_count: clutch.map_or(0, |c| c.vs_three_lost_count),
                vs_four_count: clutch.map_or(0, |c| c.vs_four_count),
                vs_four_won_count: clutch.map_or(0, |c| c.vs_four_won_count),
                vs_four_lost_count: clutch.map_or(0, |c| c.vs_four_lost_count),
                vs_five_count: clutch.map_or(0, |c| c.vs_five_count),
                vs_five_won_count: clutch.map_or(0, |c| c.vs_five_won_count),
                vs_five_lost_count: clutch.map_or(0, |c| c.vs_five_lost_count),
                tag_ids,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn match_players_query_and_assembler() {
        let q = build_fetch_match_players_query("abc");
        assert!(q.sql.contains("NULLIF(players.average_time_to_damage, -1)"));
        assert!(q.sql.contains("deathWhileInspectingWeaponCount"));
        let row = MatchPlayerQueryRow {
            steam_id: "7656".to_owned(),
            name: "Player".to_owned(),
            team_name: "Alpha".to_owned(),
            avatar: None,
            last_ban_date: None,
            kill_count: 10,
            assist_count: 2,
            death_count: 5,
            kill_death_ratio: 2.0,
            bomb_planted_count: 1,
            bomb_defused_count: 0,
            hostage_rescued_count: 0,
            mvp_count: 2,
            headshot_count: 5,
            headshot_percentage: 50.0,
            one_kill_count: 4,
            two_kill_count: 3,
            three_kill_count: 0,
            four_kill_count: 0,
            five_kill_count: 0,
            first_kill_count: 2,
            first_death_count: 1,
            first_trade_kill_count: 0,
            first_trade_death_count: 0,
            trade_kill_count: 1,
            trade_death_count: 1,
            damage_health: 900,
            damage_armor: 100,
            utility_damage: 50,
            average_utility_damage_per_round: 5.0,
            kast: 80.0,
            hltv_rating: 1.2,
            hltv_rating_2: 1.3,
            average_damage_per_round: 90.0,
            average_kills_per_round: 1.0,
            average_deaths_per_round: 0.5,
            rank_type: 11,
            old_rank: 15000,
            rank: 15500,
            wins_count: 10,
            score: 25,
            color: PlayerColor::Blue,
            crosshair_share_code: "CSGO-abc".to_owned(),
            inspect_weapon_count: 3,
            average_time_to_damage: Some(250.0),
            average_time_to_kill: None,
            wallbang_kill_count: 1,
            no_scope_kill_count: 0,
            death_while_inspecting_weapon_count: 0,
        };
        let mut collat = HashMap::new();
        collat.insert("7656".to_owned(), 2);
        let mut tags = HashMap::new();
        tags.insert("7656".to_owned(), vec!["t1".to_owned()]);
        let players = assemble_match_players(
            vec![row],
            &collat,
            &[PlayerClutchStats {
                clutcher_steam_id: "7656".to_owned(),
                vs_one_count: 2,
                vs_one_won_count: 1,
                vs_one_lost_count: 1,
                ..PlayerClutchStats::default()
            }],
            &tags,
        );
        assert_eq!(players[0].collateral_kill_count, 2);
        assert_eq!(players[0].vs_one_won_count, 1);
        assert_eq!(players[0].tag_ids, vec!["t1"]);
    }
}
