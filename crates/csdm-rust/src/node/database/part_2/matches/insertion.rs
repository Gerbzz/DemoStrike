use chrono::DateTime;
use serde::{Deserialize, Serialize};

use super::super::sql::{CopyCsvPlan, ParamCollector, SqlQuery, format_iso_millis};
use super::super::types::{DatabasePart2Error, DemoSource, DemoType, Game};
use super::errors::{DuplicatedMatchChecksum, InsertRoundsError, InvalidMatchDate};
use super::table::{InsertOptions, get_csv_file_path, get_demo_name_from_path};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/matches/insert-match-positions.ts
pub fn build_insert_match_positions_copy_plans(options: &InsertOptions) -> Vec<CopyCsvPlan> {
    let csv = |suffix: &str| {
        get_csv_file_path(&options.output_folder_path, &options.demo_name, suffix)
            .to_string_lossy()
            .into_owned()
    };
    vec![
        CopyCsvPlan::new(
            "player_positions",
            csv("_positions.csv"),
            &[
                "round_number", "player_steam_id", "player_name", "ticks", "x", "y", "z", "yaw",
                "flash_duration_remaining", "is_ducking", "is_airborne", "state_ticks", "is_alive",
                "side", "money", "health", "armor", "has_helmet", "has_bomb", "has_defuse_kit",
                "is_scoping", "is_defusing", "is_planting", "is_grabbing_hostage",
                "active_weapon_name", "equipments", "grenades", "pistols", "smgs", "rifles",
                "heavy", "match_checksum",
            ],
        ),
        CopyCsvPlan::new(
            "grenade_positions",
            csv("_grenade_positions.csv"),
            &[
                "round_number", "grenade_id", "projectile_id", "grenade_name", "thrower_steam_id",
                "thrower_name", "thrower_side", "thrower_team_name", "thrower_velocity_x",
                "thrower_velocity_y", "thrower_velocity_z", "thrower_yaw", "thrower_pitch",
                "ticks", "x", "y", "z", "match_checksum",
            ],
        ),
        CopyCsvPlan::new(
            "inferno_positions",
            csv("_inferno_positions.csv"),
            &[
                "round_number", "unique_id", "thrower_steam_id", "thrower_name", "x", "y", "z",
                "ticks", "convex_hulls_2d", "match_checksum",
            ],
        ),
        CopyCsvPlan::new(
            "hostage_positions",
            csv("_hostage_positions.csv"),
            &["round_number", "ticks", "x", "y", "z", "state_ticks", "states", "match_checksum"],
        ),
        CopyCsvPlan::new(
            "chicken_positions",
            csv("_chicken_positions.csv"),
            &["round_number", "ticks", "x", "y", "z", "match_checksum"],
        ),
    ]
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/matches/insert-match.ts
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InsertMatchParameters {
    pub checksum: String,
    pub demo_path: String,
    pub output_folder_path: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DemoCsvRow {
    pub checksum: String,
    pub game: Game,
    pub name: String,
    pub date: String,
    pub source: DemoSource,
    pub demo_type: DemoType,
    pub share_code: String,
    pub map_name: String,
    pub server_name: String,
    pub client_name: String,
    pub tick_count: i32,
    pub tickrate: i32,
    pub framerate: f64,
    pub duration: f64,
    pub network_protocol: i32,
    pub build_number: i32,
}

pub fn build_insert_demo_upsert_query(row: &DemoCsvRow) -> Result<SqlQuery, DatabasePart2Error> {
    let parsed_date = DateTime::parse_from_rfc3339(&row.date)
        .map(|dt| dt.with_timezone(&chrono::Utc))
        .map_err(|_| InvalidMatchDate::new(format!("Invalid match date: {}", row.date)).into_error())?;

    let mut p = ParamCollector::new();
    let vals = [
        p.bind(row.checksum.as_str()),
        p.bind(row.game.as_str()),
        p.bind(row.name.as_str()),
        p.bind(format_iso_millis(&parsed_date)),
        p.bind(row.source.as_str()),
        p.bind(row.demo_type.as_str()),
        p.bind(row.share_code.as_str()),
        p.bind(row.map_name.as_str()),
        p.bind(row.server_name.as_str()),
        p.bind(row.client_name.as_str()),
        p.bind(row.tick_count),
        p.bind(row.tickrate),
        p.bind(row.framerate),
        p.bind(row.duration),
        p.bind(row.network_protocol),
        p.bind(row.build_number),
    ];
    Ok(p.finish(format!(
        "INSERT INTO \"demos\" (\"checksum\", \"game\", \"name\", \"date\", \"source\", \"type\", \"share_code\", \"map_name\", \"server_name\", \"client_name\", \"tick_count\", \"tickrate\", \"framerate\", \"duration\", \"network_protocol\", \"build_number\") VALUES ({}) ON CONFLICT (\"checksum\") DO UPDATE SET \"map_name\" = EXCLUDED.\"map_name\", \"tick_count\" = EXCLUDED.\"tick_count\", \"tickrate\" = EXCLUDED.\"tickrate\", \"framerate\" = EXCLUDED.\"framerate\", \"duration\" = EXCLUDED.\"duration\", \"share_code\" = EXCLUDED.\"share_code\"",
        vals.join(", ")
    )))
}

pub fn build_insert_match_copy_plans(params: &InsertMatchParameters) -> Vec<CopyCsvPlan> {
    let demo_name = get_demo_name_from_path(&params.demo_path);
    let options = InsertOptions {
        output_folder_path: params.output_folder_path.clone(),
        demo_name,
    };
    let csv = |suffix: &str| {
        get_csv_file_path(&options.output_folder_path, &options.demo_name, suffix)
            .to_string_lossy()
            .into_owned()
    };

    let mut plans = vec![
        CopyCsvPlan::new(
            "matches",
            csv("_match.csv"),
            &[
                "checksum", "demo_path", "game_type", "game_mode", "game_mode_str", "is_ranked",
                "kill_count", "assist_count", "death_count", "shot_count", "winner_name",
                "winner_side", "overtime_count", "max_rounds", "has_vac_live_ban",
                "map_geometry_checksum",
            ],
        ),
        CopyCsvPlan::new(
            "teams",
            csv("_teams.csv"),
            &["name", "letter", "score", "score_first_half", "score_second_half", "current_side", "match_checksum"],
        ),
        CopyCsvPlan::new(
            "rounds",
            csv("_rounds.csv"),
            &[
                "number", "start_tick", "freeze_time_end_tick", "end_tick", "end_officially_tick",
                "team_a_name", "team_b_name", "team_a_score", "team_b_score", "team_a_side",
                "team_b_side", "team_a_start_money", "team_b_start_money", "team_a_equipment_value",
                "team_b_equipment_value", "team_a_money_spent", "team_b_money_spent",
                "team_a_economy_type", "team_b_economy_type", "duration", "end_reason",
                "winner_name", "winner_side", "overtime_number", "match_checksum",
            ],
        ),
        CopyCsvPlan::new(
            "players",
            csv("_players.csv"),
            &[
                "name", "steam_id", "index", "score", "team_name", "kill_count", "assist_count",
                "death_count", "headshot_count", "kast", "average_damage_per_round",
                "average_kill_per_round", "average_death_per_round", "utility_damage_per_round",
                "mvp_count", "rank_type", "rank", "old_rank", "wins_count", "bomb_planted_count",
                "bomb_defused_count", "hostage_rescued_count", "damage_health", "damage_armor",
                "utility_damage", "first_kill_count", "first_death_count", "trade_kill_count",
                "trade_death_count", "first_trade_kill_count", "first_trade_death_count",
                "one_kill_count", "two_kill_count", "three_kill_count", "four_kill_count",
                "five_kill_count", "hltv_rating_2", "hltv_rating", "crosshair_share_code", "color",
                "inspect_weapon_count", "average_time_to_damage", "average_time_to_kill",
                "match_checksum",
            ],
        ),
        CopyCsvPlan::new(
            "kills",
            csv("_kills.csv"),
            &[
                "tick", "round_number", "killer_name", "killer_steam_id", "killer_side",
                "killer_team_name", "victim_name", "victim_steam_id", "victim_side",
                "victim_team_name", "assister_name", "assister_steam_id", "assister_side",
                "assister_team_name", "weapon_name", "weapon_type", "is_headshot",
                "penetrated_objects", "is_assisted_flash", "is_killer_controlling_bot",
                "is_victim_controlling_bot", "is_assister_controlling_bot", "killer_x", "killer_y",
                "killer_z", "is_killer_airborne", "is_killer_blinded", "victim_x", "victim_y",
                "victim_z", "is_victim_airborne", "is_victim_blinded",
                "is_victim_inspecting_weapon", "assister_x", "assister_y", "assister_z",
                "is_trade_kill", "is_trade_death", "is_through_smoke", "is_no_scope", "distance",
                "time_to_kill", "match_checksum",
            ],
        ),
        CopyCsvPlan::new(
            "bombs_planted",
            csv("_bombs_planted.csv"),
            &["tick", "round_number", "site", "planter_steam_id", "planter_name", "is_planter_controlling_bot", "x", "y", "z", "match_checksum"],
        ),
        CopyCsvPlan::new(
            "bombs_defused",
            csv("_bombs_defused.csv"),
            &["tick", "round_number", "site", "defuser_steam_id", "defuser_name", "is_defuser_controlling_bot", "x", "y", "z", "ct_alive_count", "t_alive_count", "match_checksum"],
        ),
        CopyCsvPlan::new(
            "bombs_exploded",
            csv("_bombs_exploded.csv"),
            &["tick", "round_number", "site", "planter_steam_id", "planter_name", "is_planter_controlling_bot", "x", "y", "z", "match_checksum"],
        ),
        CopyCsvPlan::new(
            "bombs_defuse_start",
            csv("_bombs_defuse_start.csv"),
            &["tick", "round_number", "defuser_steam_id", "defuser_name", "is_defuser_controlling_bot", "x", "y", "z", "match_checksum"],
        ),
        CopyCsvPlan::new(
            "bombs_plant_start",
            csv("_bombs_plant_start.csv"),
            &["tick", "round_number", "site", "planter_steam_id", "planter_name", "is_planter_controlling_bot", "x", "y", "z", "match_checksum"],
        ),
        CopyCsvPlan::new(
            "clutches",
            csv("_clutches.csv"),
            &["tick", "round_number", "opponent_count", "side", "won", "clutcher_steam_id", "clutcher_name", "has_clutcher_survived", "clutcher_kill_count", "match_checksum"],
        ),
        CopyCsvPlan::new(
            "player_blinds",
            csv("_players_flashed.csv"),
            &["tick", "round_number", "duration", "flashed_steam_id", "flashed_name", "flashed_side", "is_flashed_controlling_bot", "flasher_steam_id", "flasher_name", "flasher_side", "is_flasher_controlling_bot", "is_flashed_facing_flashbang", "match_checksum"],
        ),
        CopyCsvPlan::new(
            "player_economies",
            csv("_players_economy.csv"),
            &["player_steam_id", "player_name", "player_side", "start_money", "money_spent", "equipment_value", "type", "round_number", "match_checksum"],
        ),
        CopyCsvPlan::new(
            "shots",
            csv("_shots.csv"),
            &[
                "tick", "round_number", "weapon_name", "weapon_id", "projectile_id", "x", "y", "z",
                "player_name", "player_steam_id", "player_team_name", "player_side",
                "is_player_controlling_bot", "player_yaw", "player_pitch", "player_velocity_x",
                "player_velocity_y", "player_velocity_z", "recoil_index", "fire_mode",
                "aim_punch_angle_x", "aim_punch_angle_y", "view_punch_angle_x",
                "view_punch_angle_y", "match_checksum",
            ],
        ),
        CopyCsvPlan::new(
            "damages",
            csv("_damages.csv"),
            &[
                "tick", "round_number", "health_damage", "armor_damage", "victim_health",
                "victim_new_health", "victim_armor", "victim_new_armor", "attacker_steam_id",
                "attacker_side", "attacker_team_name", "is_attacker_controlling_bot",
                "victim_steam_id", "victim_side", "victim_team_name", "is_victim_controlling_bot",
                "weapon_name", "weapon_type", "hitgroup", "weapon_unique_id", "time_to_damage",
                "match_checksum",
            ],
        ),
        CopyCsvPlan::new(
            "player_buys",
            csv("_players_buy.csv"),
            &["tick", "round_number", "player_steam_id", "player_side", "player_name", "weapon_name", "weapon_type", "weapon_unique_id", "has_refunded", "match_checksum"],
        ),
        CopyCsvPlan::new(
            "hostage_rescued",
            csv("_hostage_rescued.csv"),
            &["tick", "round_number", "player_steam_id", "is_player_controlling_bot", "hostage_entity_id", "x", "y", "z", "match_checksum"],
        ),
        CopyCsvPlan::new(
            "hostage_pick_up_start",
            csv("_hostage_pick_up_start.csv"),
            &["tick", "round_number", "player_steam_id", "is_player_controlling_bot", "hostage_entity_id", "x", "y", "z", "match_checksum"],
        ),
        CopyCsvPlan::new(
            "hostage_picked_up",
            csv("_hostage_picked_up.csv"),
            &["tick", "round_number", "player_steam_id", "is_player_controlling_bot", "hostage_entity_id", "x", "y", "z", "match_checksum"],
        ),
        CopyCsvPlan::new(
            "chicken_deaths",
            csv("_chicken_deaths.csv"),
            &["tick", "round_number", "killer_steam_id", "weapon_name", "match_checksum"],
        ),
        CopyCsvPlan::new(
            "he_grenades_explode",
            csv("_he_grenades_explode.csv"),
            &[
                "tick", "round_number", "grenade_id", "projectile_id", "x", "y", "z",
                "thrower_steam_id", "thrower_name", "thrower_side", "thrower_team_name",
                "thrower_velocity_x", "thrower_velocity_y", "thrower_velocity_z",
                "thrower_yaw", "thrower_pitch", "match_checksum",
            ],
        ),
        CopyCsvPlan::new(
            "smokes_start",
            csv("_smokes_start.csv"),
            &[
                "tick", "round_number", "grenade_id", "projectile_id", "x", "y", "z",
                "thrower_steam_id", "thrower_name", "thrower_side", "thrower_team_name",
                "thrower_velocity_x", "thrower_velocity_y", "thrower_velocity_z",
                "thrower_yaw", "thrower_pitch", "match_checksum",
            ],
        ),
        CopyCsvPlan::new(
            "decoys_start",
            csv("_decoys_start.csv"),
            &[
                "tick", "round_number", "grenade_id", "projectile_id", "x", "y", "z",
                "thrower_steam_id", "thrower_name", "thrower_side", "thrower_team_name",
                "thrower_velocity_x", "thrower_velocity_y", "thrower_velocity_z",
                "thrower_yaw", "thrower_pitch", "match_checksum",
            ],
        ),
        CopyCsvPlan::new(
            "flashbangs_explode",
            csv("_flashbangs_explode.csv"),
            &[
                "tick", "round_number", "grenade_id", "projectile_id", "x", "y", "z",
                "thrower_steam_id", "thrower_name", "thrower_side", "thrower_team_name",
                "thrower_velocity_x", "thrower_velocity_y", "thrower_velocity_z",
                "thrower_yaw", "thrower_pitch", "match_checksum",
            ],
        ),
        CopyCsvPlan::new(
            "grenade_bounces",
            csv("_grenade_bounces.csv"),
            &[
                "tick", "round_number", "grenade_id", "projectile_id", "grenade_name", "x", "y",
                "z", "thrower_steam_id", "thrower_name", "thrower_side", "thrower_team_name",
                "thrower_velocity_x", "thrower_velocity_y", "thrower_velocity_z",
                "thrower_yaw", "thrower_pitch", "match_checksum",
            ],
        ),
        CopyCsvPlan::new(
            "grenade_projectiles_destroy",
            csv("_grenade_projectiles_destroy.csv"),
            &[
                "tick", "round_number", "grenade_id", "projectile_id", "grenade_name", "x", "y",
                "z", "thrower_steam_id", "thrower_name", "thrower_side", "thrower_team_name",
                "thrower_velocity_x", "thrower_velocity_y", "thrower_velocity_z",
                "thrower_yaw", "thrower_pitch", "match_checksum",
            ],
        ),
        CopyCsvPlan::new(
            "chat_messages",
            csv("_chat_messages.csv"),
            &["tick", "round_number", "sender_steam_id", "sender_name", "message", "sender_is_alive", "sender_side", "match_checksum"],
        ),
        CopyCsvPlan::new(
            "player_position_samples",
            csv("_player_position_samples.csv"),
            &["round_number", "player_steam_id", "side", "ticks", "x", "y", "z", "match_checksum"],
        ),
    ];
    plans.extend(build_insert_match_positions_copy_plans(&options));
    plans
}

pub fn map_insert_match_error(message: &str) -> DatabasePart2Error {
    if message.contains("matches_pkey") {
        DuplicatedMatchChecksum::new(message).into_error()
    } else {
        DatabasePart2Error::Database {
            code: None,
            message: message.to_owned(),
        }
    }
}

pub fn wrap_insert_rounds_error(message: &str) -> DatabasePart2Error {
    InsertRoundsError::new(message).into_error()
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/matches/generate-match-positions.ts
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GenerateMatchPositionsParams {
    pub checksum: String,
    pub demo_path: String,
    pub source: DemoSource,
}

/// Decides whether `generateMatchPositions` proceeds to insert positions after demo analysis completes.
pub fn should_insert_positions_after_analysis(is_corrupted_demo_error: bool, succeeded: bool) -> bool {
    succeeded || is_corrupted_demo_error
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/matches/process-match-insertion.ts
/// Matches upstream `processMatchInsertion` Steam API enrichment tolerance policy.
pub fn is_non_fatal_steam_enrichment_error(is_steam_api_error: bool, is_network_error: bool) -> bool {
    is_steam_api_error || is_network_error
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn insert_match_copy_plans_cover_all_33_csv_tables() {
        let plans = build_insert_match_copy_plans(&InsertMatchParameters {
            checksum: "abc".to_owned(),
            demo_path: "/demos/my_match.dem".to_owned(),
            output_folder_path: "/tmp/out".to_owned(),
        });
        assert_eq!(plans.len(), 33);
        assert!(plans.iter().any(|p| p.table_name == "matches"));
        assert!(plans.iter().any(|p| p.table_name == "player_positions"));
        assert!(plans.iter().any(|p| p.table_name == "chicken_positions"));
        assert!(plans[0].to_sql().starts_with("COPY \"matches\""));
    }

    #[test]
    fn demo_upsert_validates_date_and_errors_classify_correctly() {
        let bad = DemoCsvRow {
            checksum: "c".to_owned(),
            game: Game::Cs2,
            name: "n".to_owned(),
            date: "invalid".to_owned(),
            source: DemoSource::Valve,
            demo_type: DemoType::Gotv,
            share_code: String::new(),
            map_name: "de_mirage".to_owned(),
            server_name: "s".to_owned(),
            client_name: "c".to_owned(),
            tick_count: 100,
            tickrate: 64,
            framerate: 64.0,
            duration: 60.0,
            network_protocol: 1,
            build_number: 1,
        };
        assert!(matches!(
            build_insert_demo_upsert_query(&bad),
            Err(DatabasePart2Error::InvalidMatchDate { .. })
        ));
        let mut ok = bad;
        ok.date = "2026-03-01T10:00:00Z".to_owned();
        let q = build_insert_demo_upsert_query(&ok).unwrap();
        assert!(q.sql.contains("ON CONFLICT (\"checksum\") DO UPDATE SET"));
        assert!(matches!(
            map_insert_match_error("duplicate key value violates unique constraint \"matches_pkey\""),
            DatabasePart2Error::DuplicatedMatchChecksum { .. }
        ));
        assert!(matches!(
            wrap_insert_rounds_error("bad column"),
            DatabasePart2Error::InsertRoundsError { .. }
        ));
        assert!(should_insert_positions_after_analysis(true, false));
        assert!(!should_insert_positions_after_analysis(false, false));
        assert!(is_non_fatal_steam_enrichment_error(false, true));
        assert!(!is_non_fatal_steam_enrichment_error(false, false));
    }
}
