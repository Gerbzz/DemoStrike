//! Unit tests covering migrations, SQL query builders, DTO round-trips, row mappers, and binary decoders.

use chrono::{TimeZone, Utc};
use std::collections::{BTreeMap, HashSet};

use super::PORTED_SOURCE_FILES;
use super::migrations::v2_to_v18::{V12_DROPPED_MATCH_COLUMNS, V15_TABLES_WITH_FRAME, run_v3};
use super::migrations::{LATEST_SCHEMA_VERSION, MigrationTableRow, all_migrations, pending_migrations, v1_migrations};
use super::pack_values::{pack_bool, pack_float32, pack_int32, unaligned};
use super::player::{
    build_collateral_kill_count_per_steam_id_query, build_fetch_player_charts_data_query,
    build_fetch_player_clutches_query, build_fetch_player_collateral_kill_count_query,
    build_fetch_player_competitive_rank_history_query, build_fetch_player_last_competitive_rank_query,
    build_fetch_player_last_matches_query, build_fetch_player_last_premier_rank_query,
    build_fetch_player_match_count_queries, build_fetch_player_opening_duels_stats_query,
    build_fetch_player_premier_rank_history_query, build_fetch_player_row_query,
    build_fetch_player_sprays_queries, build_player_maps_stats_queries, build_player_round_count_stats_query,
    build_player_utility_stats_queries, fetch_last_player_data, fetch_player, fetch_player_profile,
    group_spray_rows_by_match, map_collateral_kill_count_per_steam_id, map_competitive_rank_history,
    map_opening_duels_stats, merge_player_maps_stats, row_to_clutch, row_to_last_match,
    tally_enemy_count_per_rank,
};
use super::player_blinds::{
    PlayerBlindRow, build_fetch_player_blinds_query, fetch_player_blinds, player_blind_row_to_player_blind,
};
use super::player_buy::{build_fetch_grenade_buys_query, fetch_grenade_buys};
use super::player_economies::{
    PlayerEconomyRow, build_fetch_players_economies_query, fetch_players_economies,
    player_economy_row_to_player_economy,
};
use super::player_position::{
    PackedPlayerPositions, build_fetch_players_timelines_query, decode_player_positions, fetch_players_timelines,
    sample_player_movements,
};
use super::player_position_samples::{
    PackedPositionSamples, PositionSampleOptions, read_position_sample_points,
};
use super::players::{
    AverageTimesToDamageOptions, EnemiesFlashedFilters, build_fetch_last_players_data_query,
    build_fetch_player_steam_ids_in_match_query, build_fetch_players_average_times_to_damage_queries,
    build_fetch_players_clutch_stats_query, build_fetch_players_economy_stats_query,
    build_fetch_players_enemies_flashed_count_query, merge_average_times_to_damage, row_to_last_players_data,
    row_to_player_clutch_stats, row_to_player_economy_stats, row_to_player_enemies_flashed_count,
};
use super::sql::{DbError, DbRow, MatchFilters, RowValue, SqlExecutor, SqlParam, SqlQuery};
use super::types::{
    ColumnId, DemoSource, DemoType, EconomyType, Game, GameMode, PlayerMovement, PlayerState, Point, RadarLevel,
    RankingFilter, TeamNumber, WeaponName,
};

#[derive(Default)]
struct MockExecutor {
    responses: Vec<(&'static str, Vec<DbRow>)>,
    executed: Vec<SqlQuery>,
    existing_columns: HashSet<(String, String)>,
}

impl MockExecutor {
    fn on(&mut self, needle: &'static str, rows: Vec<DbRow>) {
        self.responses.push((needle, rows));
    }
}

impl SqlExecutor for MockExecutor {
    fn query_all(&self, query: &SqlQuery) -> Result<Vec<DbRow>, DbError> {
        for (needle, rows) in &self.responses {
            if query.sql.contains(needle) {
                return Ok(rows.clone());
            }
        }
        Ok(Vec::new())
    }

    fn execute(&mut self, query: &SqlQuery) -> Result<u64, DbError> {
        self.executed.push(query.clone());
        Ok(1)
    }

    fn has_column(&self, table: &str, column: &str) -> Result<bool, DbError> {
        Ok(self
            .existing_columns
            .contains(&(table.to_owned(), column.to_owned())))
    }
}

fn sample_filters() -> MatchFilters {
    MatchFilters {
        start_date: Some("2025-01-01T00:00:00Z".to_owned()),
        end_date: Some("2025-12-31T23:59:59Z".to_owned()),
        demo_sources: vec![DemoSource::Valve, DemoSource::FaceIt],
        demo_types: vec![DemoType::Gotv],
        games: vec![Game::Cs2],
        ranking: Some(RankingFilter::Ranked),
        game_modes: vec![GameMode::Premier],
        tag_ids: vec!["42".to_owned()],
        max_rounds: vec![24],
    }
}

#[test]
fn manifest_contains_109_unique_source_files() {
    assert_eq!(PORTED_SOURCE_FILES.len(), 109);
    let unique: HashSet<&str> = PORTED_SOURCE_FILES.iter().copied().collect();
    assert_eq!(unique.len(), 109);
}

#[test]
fn migrations_cover_v1_through_v18_and_ddl_details() {
    let v1 = v1_migrations();
    assert_eq!(v1.len(), 47);
    let all = all_migrations();
    assert_eq!(all.len(), 64); // 47 v1 + v2 + v3..v18 (16) = 64 migration entries across 66 files
    assert_eq!(all.last().map(|m| m.schema_version), Some(LATEST_SCHEMA_VERSION));

    let players_ddl = v1
        .iter()
        .find(|m| m.name == "create_players_table")
        .expect("players migration")
        .statements[0]
        .sql
        .clone();
    assert!(players_ddl.contains("GENERATED ALWAYS AS"));
    assert!(players_ddl.contains("kill_death_ratio"));
    assert!(players_ddl.contains("headshot_percentage"));
    assert!(players_ddl.contains("players_steam_id_match_checksum_unique"));

    let pending_after_15 = pending_migrations(15);
    let versions: Vec<i32> = pending_after_15.iter().map(|m| m.schema_version).collect();
    assert_eq!(versions, vec![16, 17, 18]);

    let v15 = all.iter().find(|m| m.schema_version == 15).expect("v15");
    let joined: String = v15
        .statements
        .iter()
        .map(|s| s.sql.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(joined.contains("CREATE OR REPLACE FUNCTION float32_be"));
    assert!(joined.contains("CREATE OR REPLACE FUNCTION float32_be_array"));
    assert!(joined.contains("CREATE OR REPLACE FUNCTION int32_be_array"));
    assert!(joined.contains("CREATE OR REPLACE FUNCTION bool_array"));
    assert!(joined.contains("CREATE TABLE \"player_position_samples\""));
    assert_eq!(V15_TABLES_WITH_FRAME.len(), 22);
    assert_eq!(V12_DROPPED_MATCH_COLUMNS.len(), 15);

    let v17 = all.iter().find(|m| m.schema_version == 17).expect("v17");
    let v17_sql: String = v17
        .statements
        .iter()
        .map(|s| s.sql.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(v17_sql.contains("is_flashed_facing_flashbang"));
    assert!(v17_sql.contains("WHERE time_to_damage >= 0"));
    assert!(v17_sql.contains("WHERE time_to_kill >= 0"));

    // Conditional v3 runner skips when column already exists.
    let mut mock = MockExecutor::default();
    assert_eq!(run_v3(&mut mock).expect("v3 runs"), true);
    assert_eq!(mock.executed.len(), 7); // 1 ALTER TABLE + 6 threshold_z UPDATEs
    mock.executed.clear();
    mock.existing_columns
        .insert(("maps".to_owned(), "threshold_z".to_owned()));
    assert_eq!(run_v3(&mut mock).expect("v3 skips"), false);
    assert!(mock.executed.is_empty());

    // MigrationTableRow serde round-trip.
    let row = MigrationTableRow {
        schema_version: 18,
        run_at: Utc.with_ymd_and_hms(2026, 4, 1, 12, 0, 0).unwrap(),
    };
    let json = serde_json::to_string(&row).expect("serialize");
    let decoded: MigrationTableRow = serde_json::from_str(&json).expect("deserialize");
    assert_eq!(decoded, row);
}

#[test]
fn player_blinds_buys_and_economies_round_trip_and_queries() {
    let blind_q = build_fetch_player_blinds_query("abc");
    assert_eq!(blind_q.sql, "SELECT * FROM player_blinds WHERE match_checksum = $1");
    assert_eq!(blind_q.params, vec![SqlParam::Text("abc".to_owned())]);

    let blind_row = DbRow::new()
        .with("id", RowValue::Int(7))
        .with("match_checksum", RowValue::Text("abc".to_owned()))
        .with("round_number", RowValue::Int(3))
        .with("tick", RowValue::Int(1200))
        .with("duration", RowValue::Float(2.5))
        .with("flasher_steam_id", RowValue::Text("111".to_owned()))
        .with("flasher_name", RowValue::Text("Flasher".to_owned()))
        .with("flasher_side", RowValue::Int(3))
        .with("is_flasher_controlling_bot", RowValue::Bool(false))
        .with("flashed_steam_id", RowValue::Text("222".to_owned()))
        .with("flashed_name", RowValue::Text("Flashed".to_owned()))
        .with("flashed_side", RowValue::Int(2))
        .with("is_flashed_controlling_bot", RowValue::Bool(false))
        .with("is_flashed_facing_flashbang", RowValue::Bool(true));

    let parsed_blind = PlayerBlindRow::from_db_row(&blind_row).expect("blind row");
    let dto = player_blind_row_to_player_blind(parsed_blind);
    assert_eq!(dto.id, ColumnId::Number(7));
    assert_eq!(dto.flasher_side, TeamNumber::Ct);
    assert_eq!(dto.flashed_side, TeamNumber::T);
    let json = serde_json::to_string(&dto).expect("json");
    assert!(json.contains("\"matchChecksum\":\"abc\""));
    let back = serde_json::from_str(&json).expect("back");
    assert_eq!(dto, back);

    let mut mock = MockExecutor::default();
    mock.on("FROM player_blinds", vec![blind_row]);
    let fetched = fetch_player_blinds(&mock, "abc").expect("fetch");
    assert_eq!(fetched.len(), 1);

    // Grenade buys query + fetch.
    let buy_q = build_fetch_grenade_buys_query("abc");
    assert!(buy_q.sql.contains("weapon_type = $2"));
    assert!(buy_q.sql.contains("has_refunded = $3"));
    assert_eq!(
        buy_q.params,
        vec![
            SqlParam::Text("abc".to_owned()),
            SqlParam::Text("grenade".to_owned()),
            SqlParam::Bool(false)
        ]
    );
    mock.on(
        "FROM player_buys",
        vec![
            DbRow::new()
                .with("player_steam_id", RowValue::Text("111".to_owned()))
                .with("weapon_name", RowValue::Text("Smoke Grenade".to_owned()))
                .with("weapon_unique_id", RowValue::Text("u1".to_owned())),
        ],
    );
    let buys = fetch_grenade_buys(&mock, "abc").expect("buys");
    assert_eq!(buys[0].weapon_name, WeaponName::new("Smoke Grenade"));

    // Economies query + mapper + serde round-trip.
    let econ_q = build_fetch_players_economies_query("abc");
    assert_eq!(
        econ_q.sql,
        "SELECT * FROM player_economies WHERE match_checksum = $1 ORDER BY round_number ASC"
    );
    let econ_row = DbRow::new()
        .with("id", RowValue::Text("9007199254740993".to_owned()))
        .with("match_checksum", RowValue::Text("abc".to_owned()))
        .with("round_number", RowValue::Int(12))
        .with("player_steam_id", RowValue::Text("111".to_owned()))
        .with("player_name", RowValue::Text("Alice".to_owned()))
        .with("player_side", RowValue::Int(2))
        .with("start_money", RowValue::Int(4700))
        .with("money_spent", RowValue::Int(3900))
        .with("equipment_value", RowValue::Int(4500))
        .with("type", RowValue::Text("force-buy".to_owned()));
    let econ_dto = player_economy_row_to_player_economy(PlayerEconomyRow::from_db_row(&econ_row).expect("econ"));
    assert_eq!(econ_dto.economy_type, EconomyType::ForceBuy);
    assert_eq!(econ_dto.id, ColumnId::Text("9007199254740993".to_owned()));
    let econ_json = serde_json::to_string(&econ_dto).expect("econ json");
    assert!(econ_json.contains("\"type\":\"force-buy\""));
    mock.on("FROM player_economies", vec![econ_row]);
    assert_eq!(fetch_players_economies(&mock, "abc").expect("econs").len(), 1);
}

#[test]
fn read_position_sample_points_filters_window_and_radar_level() {
    let ticks = pack_int32(&[10, 20, 30, 40, 50]);
    let x = pack_float32(&[100.0, 200.0, 300.0, 400.0, 500.0]);
    let y = pack_float32(&[-10.0, -20.0, -30.0, -40.0, -50.0]);
    let z = pack_float32(&[-100.0, 50.0, 200.0, 0.0, 10.0]);
    let packed = PackedPositionSamples {
        ticks: &ticks,
        x: &x,
        y: &y,
        z: &z,
    };

    let windowed = read_position_sample_points(
        packed,
        PositionSampleOptions {
            start_tick: 20,
            end_tick: Some(40),
            threshold_z: None,
            radar_level: RadarLevel::Upper,
        },
    );
    assert_eq!(
        windowed,
        vec![
            Point { x: 200.0, y: -20.0 },
            Point { x: 300.0, y: -30.0 },
            Point { x: 400.0, y: -40.0 },
        ]
    );

    let unbounded = read_position_sample_points(
        packed,
        PositionSampleOptions {
            start_tick: 40,
            end_tick: None,
            threshold_z: None,
            radar_level: RadarLevel::Upper,
        },
    );
    assert_eq!(
        unbounded,
        vec![Point { x: 400.0, y: -40.0 }, Point { x: 500.0, y: -50.0 }]
    );

    let lower = read_position_sample_points(
        packed,
        PositionSampleOptions {
            start_tick: 0,
            end_tick: None,
            threshold_z: Some(0.0),
            radar_level: RadarLevel::Lower,
        },
    );
    assert_eq!(lower, vec![Point { x: 100.0, y: -10.0 }]);

    let upper = read_position_sample_points(
        packed,
        PositionSampleOptions {
            start_tick: 0,
            end_tick: Some(30),
            threshold_z: Some(0.0),
            radar_level: RadarLevel::Upper,
        },
    );
    assert_eq!(
        upper,
        vec![Point { x: 200.0, y: -20.0 }, Point { x: 300.0, y: -30.0 }]
    );
}

#[test]
fn decode_player_positions_handles_movements_states_and_unaligned_buffers() {
    let packed = PackedPlayerPositions {
        player_steam_id: "76561198000000000".to_owned(),
        player_name: "Player".to_owned(),
        ticks: unaligned(&pack_int32(&[100, 101])),
        x: unaligned(&pack_float32(&[-1916.0, 1456.5])),
        y: unaligned(&pack_float32(&[10.25, -20.0])),
        z: unaligned(&pack_float32(&[-171.5, 0.0])),
        yaw: unaligned(&pack_float32(&[-90.0, 179.5])),
        flash_duration_remaining: unaligned(&pack_float32(&[0.0, 3.25])),
        is_ducking: pack_bool(&[true, false]),
        is_airborne: pack_bool(&[false, true]),
        state_ticks: unaligned(&pack_int32(&[100, 150])),
        is_alive: pack_bool(&[true, false]),
        side: unaligned(&pack_int32(&[2, 3])),
        money: unaligned(&pack_int32(&[800, 16000])),
        health: unaligned(&pack_int32(&[100, 0])),
        armor: unaligned(&pack_int32(&[0, 100])),
        has_helmet: pack_bool(&[false, true]),
        has_bomb: pack_bool(&[true, false]),
        has_defuse_kit: pack_bool(&[false, true]),
        is_scoping: pack_bool(&[true, false]),
        is_defusing: pack_bool(&[false, true]),
        is_planting: pack_bool(&[true, false]),
        is_grabbing_hostage: pack_bool(&[false, true]),
        active_weapon_name: vec!["Glock-18".to_owned(), String::new()],
        equipments: vec![String::new(), "Kevlar Vest".to_owned()],
        grenades: vec!["Flashbang,Smoke Grenade".to_owned(), String::new()],
        pistols: vec!["Glock-18".to_owned(), "Desert Eagle".to_owned()],
        smgs: vec![String::new(), "MP9".to_owned()],
        rifles: vec![String::new(), "AK-47".to_owned()],
        heavy: vec![String::new(), "Nova".to_owned()],
    };

    let timeline = decode_player_positions(&packed);
    assert_eq!(timeline.movements.len(), 2);
    assert_eq!(timeline.movements[0].tick, 100);
    assert_eq!(timeline.movements[0].x, -1916.0);
    assert!(timeline.movements[0].is_ducking);
    assert_eq!(timeline.movements[1].flash_duration_remaining, 3.25);
    assert!(timeline.movements[1].is_airborne);

    assert_eq!(timeline.states.len(), 2);
    assert_eq!(timeline.states[0].side, TeamNumber::T);
    assert_eq!(timeline.states[0].money, 800);
    assert!(timeline.states[0].has_bomb);
    assert_eq!(timeline.states[1].side, TeamNumber::Ct);
    assert_eq!(timeline.states[1].armor, 100);
    assert_eq!(timeline.states[1].rifles, "AK-47");

    let q = build_fetch_players_timelines_query("chk", 5);
    assert!(q.sql.contains("LEFT JOIN steam_account_overrides"));
    assert_eq!(q.params, vec![SqlParam::Text("chk".to_owned()), SqlParam::I32(5)]);

    let mut mock = MockExecutor::default();
    mock.on(
        "FROM player_positions AS p",
        vec![
            DbRow::new()
                .with("player_steam_id", RowValue::Text(packed.player_steam_id.clone()))
                .with("player_name", RowValue::Text(packed.player_name.clone()))
                .with("ticks", RowValue::Bytes(packed.ticks.clone()))
                .with("x", RowValue::Bytes(packed.x.clone()))
                .with("y", RowValue::Bytes(packed.y.clone()))
                .with("z", RowValue::Bytes(packed.z.clone()))
                .with("yaw", RowValue::Bytes(packed.yaw.clone()))
                .with(
                    "flash_duration_remaining",
                    RowValue::Bytes(packed.flash_duration_remaining.clone()),
                )
                .with("is_ducking", RowValue::Bytes(packed.is_ducking.clone()))
                .with("is_airborne", RowValue::Bytes(packed.is_airborne.clone()))
                .with("state_ticks", RowValue::Bytes(packed.state_ticks.clone()))
                .with("is_alive", RowValue::Bytes(packed.is_alive.clone()))
                .with("side", RowValue::Bytes(packed.side.clone()))
                .with("money", RowValue::Bytes(packed.money.clone()))
                .with("health", RowValue::Bytes(packed.health.clone()))
                .with("armor", RowValue::Bytes(packed.armor.clone()))
                .with("has_helmet", RowValue::Bytes(packed.has_helmet.clone()))
                .with("has_bomb", RowValue::Bytes(packed.has_bomb.clone()))
                .with("has_defuse_kit", RowValue::Bytes(packed.has_defuse_kit.clone()))
                .with("is_scoping", RowValue::Bytes(packed.is_scoping.clone()))
                .with("is_defusing", RowValue::Bytes(packed.is_defusing.clone()))
                .with("is_planting", RowValue::Bytes(packed.is_planting.clone()))
                .with(
                    "is_grabbing_hostage",
                    RowValue::Bytes(packed.is_grabbing_hostage.clone()),
                )
                .with(
                    "active_weapon_name",
                    RowValue::TextArray(packed.active_weapon_name.clone()),
                )
                .with("equipments", RowValue::TextArray(packed.equipments.clone()))
                .with("grenades", RowValue::TextArray(packed.grenades.clone()))
                .with("pistols", RowValue::TextArray(packed.pistols.clone()))
                .with("smgs", RowValue::TextArray(packed.smgs.clone()))
                .with("rifles", RowValue::TextArray(packed.rifles.clone()))
                .with("heavy", RowValue::TextArray(packed.heavy.clone())),
        ],
    );
    let timelines = fetch_players_timelines(&mock, "chk", 5, 64.0).expect("timelines");
    assert_eq!(timelines.len(), 1);
    assert_eq!(timelines[0].movements.len(), 2);
}

#[test]
fn sample_player_movements_matches_upstream_cases() {
    let mk_mov = |tick: i32, flash: f32| PlayerMovement {
        tick,
        player_steam_id: "1".to_owned(),
        player_name: "Player 1".to_owned(),
        x: 0.0,
        y: 0.0,
        z: 0.0,
        yaw: 0.0,
        flash_duration_remaining: flash,
        is_ducking: false,
        is_airborne: false,
    };
    let mk_range = |from: i32, to: i32| -> Vec<PlayerMovement> {
        (from..=to).map(|t| mk_mov(t, 0.0)).collect()
    };
    let mk_state = |tick: i32| PlayerState {
        tick,
        player_steam_id: "1".to_owned(),
        player_name: "Player 1".to_owned(),
        is_alive: true,
        side: TeamNumber::T,
        money: 800,
        health: 100,
        armor: 0,
        has_helmet: false,
        has_bomb: false,
        has_defuse_kit: false,
        is_scoping: false,
        is_defusing: false,
        is_planting: false,
        is_grabbing_hostage: false,
        active_weapon_name: WeaponName::new("Glock-18"),
        equipments: String::new(),
        grenades: String::new(),
        pistols: String::new(),
        smgs: String::new(),
        rifles: String::new(),
        heavy: String::new(),
    };
    let ticks = |v: Vec<PlayerMovement>| v.into_iter().map(|m| m.tick).collect::<Vec<_>>();

    assert_eq!(ticks(sample_player_movements(mk_range(0, 10), &[], 64.0)), vec![0, 4, 8, 10]);
    assert_eq!(
        ticks(sample_player_movements(mk_range(0, 10), &[mk_state(0), mk_state(6)], 64.0)),
        vec![0, 4, 5, 6, 8, 10]
    );
    assert_eq!(
        ticks(sample_player_movements(
            vec![mk_mov(0, 0.0), mk_mov(1, 0.0), mk_mov(3, 0.0)],
            &[mk_state(2)],
            64.0
        )),
        vec![0, 1, 3]
    );
    assert_eq!(
        ticks(sample_player_movements(
            vec![
                mk_mov(0, 0.0),
                mk_mov(1, 0.0),
                mk_mov(2, 3.0),
                mk_mov(3, 2.9),
                mk_mov(4, 2.8),
                mk_mov(5, 2.7),
            ],
            &[],
            64.0
        )),
        vec![0, 1, 2, 4, 5]
    );
    assert!(sample_player_movements(Vec::new(), &[], 64.0).is_empty());
    assert_eq!(
        ticks(sample_player_movements(mk_range(0, 16), &[], 128.0)),
        vec![0, 8, 16]
    );
    assert_eq!(sample_player_movements(mk_range(0, 16), &[], 16.0).len(), 17);
}

#[test]
fn player_and_players_sql_builders_and_mappers_work() {
    let filters = sample_filters();

    let col_q = build_collateral_kill_count_per_steam_id_query("chk");
    assert!(col_q.sql.contains("weapon_type NOT IN"));
    assert!(col_q.sql.contains("HAVING COUNT(tick) > 1"));

    let pcol_q = build_fetch_player_collateral_kill_count_query("765", Some(&filters));
    assert!(pcol_q.sql.contains("checksum_tags"));
    assert!(pcol_q.sql.contains("weapon_type NOT IN"));

    let charts_q = build_fetch_player_charts_data_query("765", &filters);
    assert!(charts_q.sql.contains("clutchWonPercentage"));
    assert!(charts_q.sql.contains("LEFT JOIN checksum_tags"));

    let clutches_q = build_fetch_player_clutches_query("765", Some(&filters));
    assert!(clutches_q.sql.contains("clutches.clutcher_steam_id = $1"));

    let rank_hist_q = build_fetch_player_competitive_rank_history_query("765", &filters);
    assert!(rank_hist_q.sql.contains("BETWEEN"));
    let hist = map_competitive_rank_history(&[
        DbRow::new()
            .with("date", RowValue::Text("2025-01-01".to_owned()))
            .with("rank", RowValue::Int(10))
            .with("oldRank", RowValue::Int(9))
            .with("winCount", RowValue::Int(50)),
        DbRow::new()
            .with("date", RowValue::Text("2025-01-02".to_owned()))
            .with("rank", RowValue::Int(10))
            .with("oldRank", RowValue::Int(10))
            .with("winCount", RowValue::Int(51)),
        DbRow::new()
            .with("date", RowValue::Text("2025-01-03".to_owned()))
            .with("rank", RowValue::Int(11))
            .with("oldRank", RowValue::Int(10))
            .with("winCount", RowValue::Int(52)),
    ])
    .expect("rank history");
    assert_eq!(hist.len(), 2);
    assert_eq!(hist[1].old_rank, 10);
    assert_eq!(hist[1].rank, 11);

    let last_comp = build_fetch_player_last_competitive_rank_query("765", Some(&filters));
    assert!(last_comp.sql.contains("demos.source = $2"));
    let last_prem = build_fetch_player_last_premier_rank_query("765", Some(&filters));
    assert!(last_prem.sql.contains("demos.game != $3"));
    let prem_hist = build_fetch_player_premier_rank_history_query("765", &filters);
    assert!(prem_hist.sql.contains("rank > $2"));
    let last_matches_q = build_fetch_player_last_matches_query("765");
    assert!(last_matches_q.sql.ends_with("LIMIT 8"));

    let (won_q, lost_q, tied_q) = build_fetch_player_match_count_queries("765", Some(&filters));
    assert!(won_q.sql.contains("matches.winner_name = players.team_name"));
    assert!(lost_q.sql.contains("matches.winner_name IS NOT NULL"));
    assert!(tied_q.sql.contains("matches.winner_name IS NULL"));

    let opening_q = build_fetch_player_opening_duels_stats_query("765", Some(&filters));
    assert!(opening_q.sql.contains("WITH first_kill_per_round AS"));
    assert!(opening_q.sql.contains("UNION ALL"));
    let opening = map_opening_duels_stats(&[
        DbRow::new()
            .with("player_side", RowValue::Int(0))
            .with("success_percentage", RowValue::Float(55.0))
            .with("trade_percentage", RowValue::Float(25.0))
            .with("best_weapon", RowValue::Text("AK-47".to_owned())),
    ])
    .expect("opening");
    assert_eq!(opening.all.best_weapon, WeaponName::new("AK-47"));
    assert_eq!(opening.ct.best_weapon, WeaponName::unknown());

    let util_qs = build_player_utility_stats_queries(&["765".to_owned()], Some(&filters));
    assert_eq!(util_qs.len(), 4);
    assert!(util_qs[0].sql.contains("max_durations"));
    assert!(util_qs[3].sql.contains("smokes_thrown"));

    let round_q = build_player_round_count_stats_query(&["765".to_owned()], Some(&filters));
    assert!(round_q.sql.contains("roundCountAsCt"));

    let (global_map_q, round_map_q) = build_player_maps_stats_queries("765", Some(&filters));
    assert!(global_map_q.sql.contains("killDeathRatio"));
    assert!(round_map_q.sql.contains("roundWinCountAsCt"));
    let map_stats = merge_player_maps_stats(
        &[DbRow::new()
            .with("steamId", RowValue::Text("765".to_owned()))
            .with("mapName", RowValue::Text("de_mirage".to_owned()))
            .with("matchCount", RowValue::Int(3))
            .with("winCount", RowValue::Int(2))
            .with("lostCount", RowValue::Int(1))
            .with("tiedCount", RowValue::Int(0))
            .with("killDeathRatio", RowValue::Float(1.3))
            .with("averageDamagesPerRound", RowValue::Float(88.5))
            .with("kast", RowValue::Float(74.0))
            .with("headshotPercentage", RowValue::Float(52.0))],
        &[DbRow::new()
            .with("steamId", RowValue::Text("765".to_owned()))
            .with("mapName", RowValue::Text("de_mirage".to_owned()))
            .with("roundCount", RowValue::Int(72))
            .with("roundCountAsT", RowValue::Int(36))
            .with("roundCountAsCt", RowValue::Int(36))
            .with("roundWinCount", RowValue::Int(40))
            .with("roundLostCount", RowValue::Int(32))
            .with("roundWinCountAsCt", RowValue::Int(22))
            .with("roundWinCountAsT", RowValue::Int(18))],
    )
    .expect("map stats");
    assert_eq!(map_stats.len(), 1);
    assert_eq!(map_stats[0].round_win_count_as_ct, 22);

    let (shots_q, kills_q) = build_fetch_player_sprays_queries("765", &filters);
    assert!(shots_q.sql.contains("shots.fire_mode >= $3"));
    assert!(shots_q.sql.contains("shots.match_checksum IN ("));
    assert!(kills_q.sql.contains("match_checksum IN ("));
    let grouped = group_spray_rows_by_match(
        &[DbRow::new()
            .with("match_checksum", RowValue::Text("m1".to_owned()))
            .with("game", RowValue::Text("CS2".to_owned()))
            .with("tickrate", RowValue::Float(64.0))
            .with("tick", RowValue::Int(500))
            .with("round_number", RowValue::Int(2))
            .with("weapon_name", RowValue::Text("AK-47".to_owned()))
            .with("weapon_id", RowValue::Text("w1".to_owned()))
            .with("player_name", RowValue::Text("Neo".to_owned()))
            .with("player_steam_id", RowValue::Text("765".to_owned()))
            .with("player_yaw", RowValue::Float(10.0))
            .with("player_pitch", RowValue::Float(-2.5))
            .with("recoil_index", RowValue::Float(3.0))
            .with("fire_mode", RowValue::Int(0))],
        &[DbRow::new()
            .with("match_checksum", RowValue::Text("m1".to_owned()))
            .with("killer_steam_id", RowValue::Text("765".to_owned()))
            .with("tick", RowValue::Int(506))],
    )
    .expect("sprays");
    assert_eq!(grouped["m1"].shots.len(), 1);
    assert_eq!(grouped["m1"].kills.len(), 1);

    let player_row_q = build_fetch_player_row_query("765", Some(&filters));
    assert!(player_row_q.sql.contains("wallbangKillCount"));
    assert!(player_row_q.sql.contains("deathWhileInspectingWeaponCount"));
    // Subqueries + main query must bind every placeholder cleanly.
    assert!(player_row_q.param_count() >= 3);

    // Check players/ batch queries and mappers.
    assert!(build_fetch_last_players_data_query(&[]).is_none());
    let lpd_q = build_fetch_last_players_data_query(&["765".to_owned()]).expect("lpd");
    assert!(lpd_q.sql.contains("= ANY($1)"));
    let lpd = row_to_last_players_data(
        &DbRow::new()
            .with("steamId", RowValue::Text("765".to_owned()))
            .with("rank", RowValue::Int(14))
            .with("game", RowValue::Text("CS2".to_owned()))
            .with("name", RowValue::Text("Neo".to_owned()))
            .with("winsCount", RowValue::Int(25))
            .with("lastMatchDate", RowValue::Text("2025-02-01".to_owned())),
    )
    .expect("lpd row");
    assert_eq!(lpd.game, Game::Cs2);

    let ids_q = build_fetch_player_steam_ids_in_match_query("m1");
    assert_eq!(ids_q.sql, "SELECT steam_id FROM players WHERE match_checksum = $1");

    let avg_opts = AverageTimesToDamageOptions {
        steam_ids: vec!["765".to_owned()],
        filters: Some(filters.clone()),
        checksums: Some(vec!["m1".to_owned()]),
    };
    let (dmg_q, kill_q) = build_fetch_players_average_times_to_damage_queries(&avg_opts).expect("avg queries");
    assert!(dmg_q.sql.contains("damages.time_to_damage >= $1"));
    assert!(kill_q.sql.contains("kills.time_to_kill >= $1"));
    let merged_times = merge_average_times_to_damage(
        &[DbRow::new()
            .with("steamId", RowValue::Text("765".to_owned()))
            .with("average", RowValue::Float(240.5))],
        &[DbRow::new()
            .with("steamId", RowValue::Text("765".to_owned()))
            .with("average", RowValue::Float(410.0))],
    )
    .expect("merge times");
    assert_eq!(merged_times["765"].average_time_to_damage, Some(240.5));
    assert_eq!(merged_times["765"].average_time_to_kill, Some(410.0));

    let clutch_q = build_fetch_players_clutch_stats_query(&["m1".to_owned()], &["765".to_owned()]);
    assert!(clutch_q.sql.contains("vsFiveLostCount"));
    let clutch_stats = row_to_player_clutch_stats(
        &DbRow::new()
            .with("clutcherSteamId", RowValue::Text("765".to_owned()))
            .with("totalCount", RowValue::Int(5))
            .with("vsOneCount", RowValue::Int(2))
            .with("vsOneWonCount", RowValue::Int(1))
            .with("vsOneLostCount", RowValue::Int(1))
            .with("vsTwoCount", RowValue::Int(1))
            .with("vsTwoWonCount", RowValue::Int(1))
            .with("vsTwoLostCount", RowValue::Int(0))
            .with("vsThreeCount", RowValue::Int(1))
            .with("vsThreeWonCount", RowValue::Int(0))
            .with("vsThreeLostCount", RowValue::Int(1))
            .with("vsFourCount", RowValue::Int(1))
            .with("vsFourWonCount", RowValue::Int(0))
            .with("vsFourLostCount", RowValue::Int(1))
            .with("vsFiveCount", RowValue::Int(0))
            .with("vsFiveWonCount", RowValue::Int(0))
            .with("vsFiveLostCount", RowValue::Int(0)),
    )
    .expect("clutch stats");
    assert_eq!(clutch_stats.total_count, 5);

    let econ_stats_q = build_fetch_players_economy_stats_query(&["765".to_owned()], Some(&filters));
    assert!(econ_stats_q.sql.contains("force-buy"));
    let econ_stats = row_to_player_economy_stats(
        &DbRow::new()
            .with("steamId", RowValue::Text("765".to_owned()))
            .with("averageMoneySpentPerRound", RowValue::Float(3200.0))
            .with("ecoCount", RowValue::Int(4))
            .with("semiEcoCount", RowValue::Int(3))
            .with("forceBuyCount", RowValue::Int(5))
            .with("fullBuyCount", RowValue::Int(12)),
    )
    .expect("econ stats");
    assert_eq!(econ_stats.full_buy_count, 12);

    let flashed_q = build_fetch_players_enemies_flashed_count_query(&EnemiesFlashedFilters {
        checksums: vec!["m1".to_owned()],
        steam_ids: vec!["765".to_owned()],
    });
    assert!(flashed_q.sql.contains("is_flashed_facing_flashbang = $2"));
    let flashed = row_to_player_enemies_flashed_count(
        &DbRow::new()
            .with("steamId", RowValue::Text("765".to_owned()))
            .with("enemiesFlashedCount", RowValue::Int(19)),
    )
    .expect("flashed");
    assert_eq!(flashed.enemies_flashed_count, 19);

    let ranks = tally_enemy_count_per_rank(&[
        DbRow::new().with("rank", RowValue::Int(12)),
        DbRow::new().with("rank", RowValue::Int(12)),
        DbRow::new().with("rank", RowValue::Int(15)),
    ])
    .expect("ranks");
    assert_eq!(ranks, BTreeMap::from([(12, 2), (15, 1)]));

    let mapped_cols = map_collateral_kill_count_per_steam_id(&[DbRow::new()
        .with("steamId", RowValue::Text("765".to_owned()))
        .with("collateralKillCount", RowValue::Int(2))])
    .expect("cols");
    assert_eq!(mapped_cols["765"], 2);

    let clutch = row_to_clutch(
        &DbRow::new()
            .with("id", RowValue::Int(1))
            .with("match_checksum", RowValue::Text("m1".to_owned()))
            .with("round_number", RowValue::Int(8))
            .with("tick", RowValue::Int(4200))
            .with("opponent_count", RowValue::Int(2))
            .with("side", RowValue::Int(3))
            .with("won", RowValue::Bool(true))
            .with("clutcher_steam_id", RowValue::Text("765".to_owned()))
            .with("clutcher_name", RowValue::Text("Neo".to_owned()))
            .with("has_clutcher_survived", RowValue::Bool(true))
            .with("clutcher_kill_count", RowValue::Int(2)),
    )
    .expect("clutch");
    assert!(clutch.won);

    let lm = row_to_last_match(
        &DbRow::new()
            .with("checksum", RowValue::Text("m1".to_owned()))
            .with("game", RowValue::Text("CS2".to_owned()))
            .with("date", RowValue::Text("2025-05-01T10:00:00.000Z".to_owned()))
            .with("scoreTeamA", RowValue::Int(13))
            .with("scoreTeamB", RowValue::Int(11))
            .with("mapName", RowValue::Text("de_dust2".to_owned()))
            .with("winnerName", RowValue::Text("Team A".to_owned()))
            .with("focusTeamName", RowValue::Text("Team A".to_owned())),
    )
    .expect("last match");
    assert_eq!(lm.score_team_a, 13);
}

#[test]
fn composite_player_and_profile_assembly_round_trips() {
    let mut mock = MockExecutor::default();
    mock.on(
        "wallbangKillCount",
        vec![
            DbRow::new()
                .with("steamId", RowValue::Text("765".to_owned()))
                .with("matchCount", RowValue::Int(4))
                .with("killCount", RowValue::Int(80))
                .with("deathCount", RowValue::Int(60))
                .with("assistCount", RowValue::Int(20))
                .with("headshotCount", RowValue::Int(40))
                .with("oneKillCount", RowValue::Int(30))
                .with("twoKillCount", RowValue::Int(15))
                .with("threeKillCount", RowValue::Int(5))
                .with("fourKillCount", RowValue::Int(1))
                .with("fiveKillCount", RowValue::Int(0))
                .with("bombPlantedCount", RowValue::Int(6))
                .with("bombDefusedCount", RowValue::Int(3))
                .with("mvpCount", RowValue::Int(12))
                .with("firstKillCount", RowValue::Int(10))
                .with("firstDeathCount", RowValue::Int(8))
                .with("firstTradeKillCount", RowValue::Int(2))
                .with("firstTradeDeathCount", RowValue::Int(1))
                .with("tradeKillCount", RowValue::Int(9))
                .with("tradeDeathCount", RowValue::Int(7))
                .with("damageHealth", RowValue::Int(8400))
                .with("damageArmor", RowValue::Int(2100))
                .with("utilityDamage", RowValue::Int(450))
                .with("headshotPercentage", RowValue::Float(50.0))
                .with("averageUtilityDamagePerRound", RowValue::Float(4.7))
                .with("kast", RowValue::Float(73.2))
                .with("killDeathRatio", RowValue::Float(1.33))
                .with("hltvRating", RowValue::Float(1.18))
                .with("hltvRating2", RowValue::Float(1.21))
                .with("averageDamagePerRound", RowValue::Float(87.5))
                .with("averageKillsPerRound", RowValue::Float(0.83))
                .with("averageDeathsPerRound", RowValue::Float(0.62))
                .with("hostageRescuedCount", RowValue::Int(0))
                .with("inspectWeaponCount", RowValue::Int(14))
                .with("wallbangKillCount", RowValue::Int(4))
                .with("deathWhileInspectingWeaponCount", RowValue::Int(1))
                .with("vacBanCount", RowValue::Int(0))
                .with("gameBanCount", RowValue::Int(0))
                .with("lastBanDate", RowValue::Null)
                .with("economyBan", RowValue::Text("none".to_owned()))
                .with("hasPrivateProfile", RowValue::Bool(false))
                .with("isCommunityBanned", RowValue::Bool(false)),
        ],
    );
    mock.on(
        "wins_count AS \"winsCount\"",
        vec![
            DbRow::new()
                .with("name", RowValue::Text("OldName".to_owned()))
                .with("winsCount", RowValue::Int(42)),
        ],
    );
    mock.on(
        "FROM steam_accounts",
        vec![
            DbRow::new()
                .with("name", RowValue::Text("OverrideName".to_owned()))
                .with("avatar", RowValue::Text("https://avatar.example/a.png".to_owned())),
        ],
    );
    mock.on(
        "FROM player_comments",
        vec![DbRow::new().with("comment", RowValue::Text("IGL".to_owned()))],
    );
    mock.on(
        "roundCountAsCt",
        vec![
            DbRow::new()
                .with("steamId", RowValue::Text("765".to_owned()))
                .with("totalCount", RowValue::Int(96))
                .with("roundCountAsCt", RowValue::Int(48))
                .with("roundCountAsT", RowValue::Int(48)),
        ],
    );

    let last = fetch_last_player_data(&mock, "765", None).expect("last");
    assert_eq!(last.name, "OverrideName");
    assert_eq!(last.comment, "IGL");

    let player = fetch_player(&mock, "765", None).expect("player");
    assert_eq!(player.round_count, 96);
    assert_eq!(player.avatar.as_deref(), Some("https://avatar.example/a.png"));

    let profile = fetch_player_profile(&mock, "765", &sample_filters(), Vec::new(), vec!["7".to_owned()])
        .expect("profile");
    let json = serde_json::to_string(&profile).expect("profile json");
    let round_trip: super::types::PlayerProfile = serde_json::from_str(&json).expect("profile back");
    assert_eq!(round_trip, profile);

    // Missing player produces DbError::PlayerNotFound.
    let empty = MockExecutor::default();
    assert_eq!(fetch_player(&empty, "missing", None), Err(DbError::PlayerNotFound));
}
