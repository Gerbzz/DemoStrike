use super::{
    backup_v2, bans, bombs, cameras, chat_messages, chicken, clutches, comments, core, damages,
    decoy_started, demos, download_history, embedded, faceit_account, faceit_matches,
    five_eplay_account, positions, types, PORTED_SOURCE_FILES,
};
use chrono::{TimeZone, Utc};
use std::collections::HashSet;
use std::path::Path;

#[test]
fn manifest_has_109_unique_paths() {
    assert_eq!(PORTED_SOURCE_FILES.len(), 109);
    let unique: HashSet<&str> = PORTED_SOURCE_FILES.iter().copied().collect();
    assert_eq!(unique.len(), 109);
}

#[test]
fn five_eplay_account_mappers_and_queries() {
    let dto = five_eplay_account::FiveEPlayAccountDto {
        id: "5e-1".into(),
        username: "S1mple".into(),
        avatar_url: "https://example.test/a.png".into(),
    };
    let first = five_eplay_account::build_5eplay_account_from_dto("dom-1", &dto, 0);
    assert!(first.is_current);
    let second = five_eplay_account::build_5eplay_account_from_dto("dom-2", &dto, 1);
    assert!(!second.is_current);

    let row = five_eplay_account::FiveEPlayAccountRow {
        id: "5e-1".into(),
        domain_id: "dom-1".into(),
        nickname: "S1mple".into(),
        avatar_url: "https://example.test/a.png".into(),
        is_current: true,
    };
    let mapped = five_eplay_account::five_eplay_account_row_to_5eplay_account(&row);
    let json = serde_json::to_string(&mapped).unwrap();
    assert!(json.contains("\"domainId\":\"dom-1\""));
    let roundtrip: five_eplay_account::FiveEPlayAccount = serde_json::from_str(&json).unwrap();
    assert_eq!(roundtrip, mapped);

    let insert = five_eplay_account::build_insert_5eplay_account_query(&mapped);
    assert!(insert.sql.starts_with("INSERT INTO \"5eplay_accounts\""));
    assert_eq!(insert.params.len(), 5);

    let [unset, set_cur] = five_eplay_account::build_update_current_5eplay_account_queries("5e-1");
    assert!(unset.sql.contains("\"id\" <> $2"));
    assert!(set_cur.sql.contains("\"id\" = $2"));
    assert_eq!(
        five_eplay_account::next_current_5eplay_account_after_delete(&[mapped]),
        Some("5e-1")
    );
    assert_eq!(
        five_eplay_account::build_fetch_5eplay_accounts_query().sql,
        "SELECT * FROM \"5eplay_accounts\" ORDER BY \"nickname\""
    );
    assert_eq!(
        five_eplay_account::build_fetch_current_5eplay_account_query().params,
        vec![types::SqlValue::Bool(true)]
    );
    assert!(five_eplay_account::build_delete_5eplay_account_query("5e-1")
        .sql
        .contains("DELETE FROM \"5eplay_accounts\""));
}

#[test]
fn ban_stats_computes_rounding_and_zero_guards() {
    let empty = bans::compute_ban_stats(
        vec![],
        0,
        0,
        bans::BannedAccountAgeStats {
            average: None,
            median: None,
        },
    );
    assert_eq!(empty.banned_account_percentage, 0.0);
    assert_eq!(empty.average_banned_account_per_match, 0.0);

    let banned = vec![bans::BannedSteamAccount {
        steam_id: "76561198000000001".into(),
        name: "Cheater".into(),
        avatar: String::new(),
        last_ban_date: "2026-01-01T00:00:00.000Z".into(),
        rank: serde_json::json!(15),
    }];
    let stats = bans::compute_ban_stats(
        banned,
        3,
        4,
        bans::BannedAccountAgeStats {
            average: Some("12".into()),
            median: Some("10".into()),
        },
    );
    assert_eq!(stats.banned_account_count, 1);
    assert_eq!(stats.banned_account_percentage, 33.0);
    assert_eq!(stats.average_banned_account_per_match, 0.3);
    assert!(bans::build_fetch_non_ignored_account_count_query()
        .sql
        .contains("ignored_steam_accounts"));
}

#[test]
fn bomb_event_mappers_and_queries_roundtrip() {
    let defuse_start_row = bombs::BombDefuseStartRow {
        id: types::ColumnId::Number(1),
        match_checksum: "abc".into(),
        round_number: 4,
        tick: 1200,
        defuser_steam_id: "s1".into(),
        defuser_name: "Bob".into(),
        is_defuser_controlling_bot: false,
        x: 1.5,
        y: 2.5,
        z: 3.5,
    };
    let ds = bombs::bomb_defuse_start_row_to_bomb_defuse_start(&defuse_start_row);
    let ds_json = serde_json::to_string(&ds).unwrap();
    let ds_back: bombs::BombDefuseStart = serde_json::from_str(&ds_json).unwrap();
    assert_eq!(ds_back, ds);
    assert!(bombs::build_fetch_bombs_defuse_start_query("abc", 4)
        .sql
        .contains("bombs_defuse_start"));

    let defused_row = bombs::BombDefusedRow {
        id: types::ColumnId::Text("9007199254740993".into()),
        match_checksum: "abc".into(),
        round_number: 4,
        tick: 1500,
        site: "A".into(),
        defuser_steam_id: "s1".into(),
        defuser_name: "Bob".into(),
        is_defuser_controlling_bot: true,
        x: 1.0,
        y: 2.0,
        z: 3.0,
        ct_alive_count: 2,
        t_alive_count: 0,
    };
    let bd = bombs::bomb_defused_row_to_bomb_defused(&defused_row);
    assert_eq!(bd.ct_alive_count, 2);
    assert!(bombs::build_fetch_bomb_defused_query("abc", 4)
        .sql
        .contains("COALESCE(\"steam_account_overrides\".\"name\""));
    assert_eq!(bombs::build_fetch_bombs_defused_query("abc").params.len(), 1);

    let exploded_row = bombs::BombExplodedRow {
        id: types::ColumnId::Number(2),
        match_checksum: "abc".into(),
        round_number: 5,
        tick: 2000,
        site: "B".into(),
        planter_steam_id: "s2".into(),
        planter_name: "Alice".into(),
        is_planter_controlling_bot: false,
        x: 4.0,
        y: 5.0,
        z: 6.0,
    };
    assert_eq!(
        bombs::bomb_exploded_row_to_bomb_exploded(&exploded_row).site,
        "B"
    );
    assert!(bombs::build_fetch_bomb_exploded_query("abc", 5)
        .sql
        .contains("ORDER BY \"tick\""));
    assert!(bombs::build_fetch_bombs_exploded_query("abc")
        .sql
        .contains("bombs_exploded"));

    let plant_start_row = bombs::BombPlantStartRow {
        id: types::ColumnId::Number(3),
        match_checksum: "abc".into(),
        round_number: 5,
        tick: 900,
        site: "B".into(),
        planter_steam_id: "s2".into(),
        planter_name: "Alice".into(),
        is_planter_controlling_bot: false,
        x: 4.0,
        y: 5.0,
        z: 6.0,
    };
    assert_eq!(
        bombs::bomb_plant_start_row_to_bomb_plant_start(&plant_start_row).tick,
        900
    );
    assert!(bombs::build_fetch_bombs_plant_start_query("abc", 5)
        .sql
        .contains("bombs_plant_start"));

    let planted_row = bombs::BombPlantedRow {
        id: types::ColumnId::Number(4),
        match_checksum: "abc".into(),
        round_number: 5,
        tick: 1100,
        site: "B".into(),
        planter_steam_id: "s2".into(),
        planter_name: "Alice".into(),
        is_planter_controlling_bot: false,
        x: 4.0,
        y: 5.0,
        z: 6.0,
    };
    assert_eq!(
        bombs::bomb_planted_row_to_bomb_planted(&planted_row).planter_name,
        "Alice"
    );
    assert!(bombs::build_fetch_bomb_planted_query("abc", 5)
        .sql
        .contains("steam_account_overrides"));
    assert!(bombs::build_fetch_bombs_planted_query("abc")
        .sql
        .contains("bombs_planted"));
}

#[test]
fn cameras_defaults_errors_and_queries() {
    let defaults = cameras::default_cameras();
    assert_eq!(defaults.len(), 19);
    assert_eq!(defaults[0].name, "Tunnels");
    assert_eq!(defaults[0].game, types::Game::Cs2);
    assert_eq!(defaults[18].name, "B window");

    let default_q = cameras::build_insert_default_cameras_query();
    assert_eq!(default_q.params.len(), 19 * 11);
    assert!(default_q.sql.contains("ON CONFLICT (\"id\") DO NOTHING"));

    let err = cameras::map_insert_camera_error(Some("23505"), "duplicate key");
    assert_eq!(err, types::DatabaseError::CameraAlreadyExists);
    assert_eq!(err.error_code(), types::ErrorCode::CameraAlreadyExists);

    let row = cameras::CameraRow {
        id: types::ColumnId::Number(42),
        name: "Mid".into(),
        game: types::Game::Cs2,
        map_name: "de_dust2".into(),
        x: 1.0,
        y: 2.0,
        z: 3.0,
        yaw: 4.0,
        pitch: 5.0,
        color: "#FFFFFF".into(),
        comment: "note".into(),
    };
    let cam = cameras::camera_row_to_camera(&row, "/img/42.png".into());
    assert_eq!(cam.id, "42");
    assert_eq!(cam.image_path, "/img/42.png");

    assert_eq!(
        cameras::build_fetch_cameras_query(None).sql,
        "SELECT * FROM \"cameras\" ORDER BY \"name\""
    );
    assert_eq!(
        cameras::build_fetch_cameras_query(Some(types::Game::Csgo)).params.len(),
        1
    );
    assert!(cameras::build_fetch_map_cameras_query(types::Game::Cs2, "de_mirage")
        .sql
        .contains("WHERE \"game\" = $1 AND \"map_name\" = $2"));
    assert!(cameras::build_delete_camera_query("42")
        .sql
        .contains("DELETE FROM \"cameras\""));

    let insert_no_id = cameras::InsertableCamera {
        id: None,
        name: "A".into(),
        game: types::Game::Cs2,
        map_name: "de_dust2".into(),
        x: 0.0,
        y: 0.0,
        z: 0.0,
        yaw: 0.0,
        pitch: 0.0,
        color: "#000000".into(),
        comment: String::new(),
    };
    assert_eq!(cameras::build_insert_camera_query(&insert_no_id).params.len(), 10);

    let upd = cameras::UpdatableCamera {
        id: types::ColumnId::Text("u1".into()),
        name: "A".into(),
        game: types::Game::Cs2,
        map_name: "de_dust2".into(),
        x: 0.0,
        y: 0.0,
        z: 0.0,
        yaw: 0.0,
        pitch: 0.0,
        color: "#000000".into(),
        comment: String::new(),
    };
    assert_eq!(cameras::build_update_camera_query(&upd).params.len(), 12);
}

#[test]
fn chat_clutches_damages_decoys_comments_download_history() {
    let chat_row = chat_messages::ChatMessageRow {
        id: types::ColumnId::Number(1),
        match_checksum: "m1".into(),
        round_number: 1,
        tick: 100,
        message: "glhf".into(),
        sender_is_alive: true,
        sender_name: "P1".into(),
        sender_steam_id: "s1".into(),
        sender_side: types::TeamNumber::Ct,
    };
    let chat = chat_messages::chat_message_row_to_chat_message(&chat_row);
    assert_eq!(chat.sender_side, types::TeamNumber::Ct);
    let chat_q = chat_messages::build_fetch_chat_messages_query("m1", Some(&["s1".into(), "s2".into()]));
    assert!(chat_q.sql.contains("IN ($2, $3)"));
    assert_eq!(chat_q.params.len(), 3);

    let clutch_row = clutches::ClutchRow {
        id: types::ColumnId::Number(9),
        match_checksum: "m1".into(),
        round_number: 12,
        tick: 5000,
        opponent_count: 3,
        side: types::TeamNumber::T,
        won: true,
        clutcher_steam_id: "s9".into(),
        clutcher_name: "Hero".into(),
        has_clutcher_survived: true,
        clutcher_kill_count: 3,
    };
    let clutch = clutches::clutch_row_to_clutch(&clutch_row);
    assert!(clutch.won);
    assert!(clutches::build_fetch_clutches_query("m1")
        .sql
        .contains("clutches"));

    let dmg_row_missing_ttd = damages::DamageRow {
        id: types::ColumnId::Number(1),
        match_checksum: "m1".into(),
        round_number: 1,
        tick: 200,
        health_damage: 27,
        armor_damage: 4,
        victim_damage: 31,
        victim_health: 100,
        victim_new_health: 73,
        victim_armor: 100,
        victim_new_armor: 96,
        is_victim_controlling_bot: false,
        attacker_steam_id: "a".into(),
        attacker_side: types::TeamNumber::T,
        attacker_team_name: "Team T".into(),
        is_attacker_controlling_bot: false,
        victim_steam_id: "v".into(),
        victim_side: types::TeamNumber::Ct,
        victim_team_name: "Team CT".into(),
        hitgroup: 2,
        weapon_name: types::WeaponName::from("AK-47"),
        weapon_type: types::WeaponType::Rifle,
        weapon_unique_id: "w1".into(),
        time_to_damage: -1,
    };
    let mut dmg_row_with_ttd = dmg_row_missing_ttd.clone();
    dmg_row_with_ttd.time_to_damage = 240;
    assert_eq!(damages::damage_row_to_damage(&dmg_row_missing_ttd).time_to_damage, None);
    assert_eq!(damages::damage_row_to_damage(&dmg_row_with_ttd).time_to_damage, Some(240));
    assert!(damages::build_fetch_damages_query("m1").sql.contains("damages"));

    let decoy_row = decoy_started::DecoyStartRow {
        id: types::ColumnId::Number(5),
        tick: 50,
        round_number: 2,
        grenade_id: "g1".into(),
        projectile_id: "p1".into(),
        x: 1.0,
        y: 2.0,
        z: 3.0,
        thrower_steam_id: "s1".into(),
        thrower_name: "T1".into(),
        thrower_side: types::TeamNumber::T,
        thrower_team_name: "Alpha".into(),
        thrower_velocity_x: 10.0,
        thrower_velocity_y: 20.0,
        thrower_velocity_z: 30.0,
        thrower_yaw: 90.0,
        thrower_pitch: -15.0,
        match_checksum: "m1".into(),
    };
    let decoy = decoy_started::decoy_start_row_to_decoy_start(&decoy_row);
    assert_eq!(decoy.grenade_id, "g1");
    assert!(decoy_started::build_fetch_decoys_start_query("m1", 2)
        .sql
        .contains("decoys_start"));

    assert_eq!(
        comments::build_fetch_comments_query().sql,
        "SELECT * FROM \"comments\""
    );
    assert!(comments::build_fetch_rounds_comment_query("m1")
        .sql
        .contains("ORDER BY \"number\""));
    assert!(comments::build_upsert_comment_query("m1", "hi")
        .sql
        .contains("ON CONFLICT (\"checksum\")"));
    assert!(comments::build_upsert_player_comment_query("s1", "nice")
        .sql
        .contains("ON CONFLICT (\"steam_id\")"));
    assert!(comments::build_upsert_round_comment_query("m1", 3, "eco")
        .sql
        .contains("ON CONFLICT (\"match_checksum\", \"number\")"));

    assert!(download_history::build_delete_old_download_histories_query()
        .sql
        .contains("interval '1 month'"));
    assert_eq!(
        download_history::build_fetch_download_histories_query().sql,
        "SELECT * FROM \"download_history\""
    );
    assert!(download_history::build_insert_download_history_query("match-1")
        .sql
        .contains("ON CONFLICT (\"match_id\")"));
}

#[test]
fn packed_positions_and_chicken_decode_roundtrip() {
    let original = vec![
        types::TimelinePosition {
            tick: 100,
            x: 450.0,
            y: -120.5,
            z: 64.25,
        },
        types::TimelinePosition {
            tick: 160,
            x: 452.0,
            y: -119.0,
            z: 64.0,
        },
    ];
    let (ticks, x, y, z) = positions::encode_packed_positions(&original);
    let row = chicken::ChickenPositionRow {
        match_checksum: "m1".into(),
        round_number: 1,
        ticks,
        x,
        y,
        z,
    };
    let timeline = chicken::decode_chicken_timeline(&row).unwrap();
    assert_eq!(timeline.positions, original);

    let bad = positions::PackedPositions {
        ticks: &[0, 1, 2],
        x: &[],
        y: &[],
        z: &[],
    };
    assert!(matches!(
        positions::decode_packed_positions(&bad),
        Err(types::DatabaseError::InvalidPackedPositions { .. })
    ));

    let death_row = chicken::ChickenDeathRow {
        id: types::ColumnId::Number(7),
        match_checksum: "m1".into(),
        tick: 160,
        round_number: 1,
        weapon_name: "USP-S".into(),
        killer_steam_id: "s1".into(),
    };
    assert_eq!(
        chicken::chicken_death_row_to_chicken_death(&death_row).weapon_name,
        "USP-S"
    );
    assert!(chicken::build_fetch_chicken_deaths_query("m1")
        .sql
        .contains("chicken_deaths"));
    assert!(chicken::build_fetch_chicken_timelines_query("m1", 1)
        .sql
        .contains("chicken_positions"));
}

#[test]
fn core_sql_pool_lifecycle_and_backup_v2() {
    let copy_sql = core::build_copy_csv_sql("kills", &["match_checksum", "tick"]);
    assert_eq!(
        copy_sql,
        "COPY \"kills\"(\"match_checksum\",\"tick\") FROM STDIN WITH (FORMAT csv, DELIMITER ',', ENCODING 'UTF8')"
    );
    assert_eq!(
        core::build_create_database_sql("my\"db"),
        "CREATE DATABASE \"my\"\"db\" WITH ENCODING 'UTF8'"
    );
    assert!(core::is_duplicate_database_error(Some("42P04")));
    assert!(!core::is_duplicate_database_error(Some("23505")));
    assert_eq!(core::build_delete_positions_queries().len(), 5);
    assert_eq!(
        core::database_schema_version_mismatch_error(17, 18).error_code(),
        types::ErrorCode::DatabaseSchemaVersionMismatch
    );

    let legacy_settings = types::DatabaseSettings {
        mode: None,
        hostname: "localhost".into(),
        port: 5432,
        username: "u".into(),
        password: "p".into(),
        database: "csdm".into(),
    };
    assert!(matches!(
        core::resolve_connect_database_plan(&legacy_settings),
        core::ConnectDatabasePlan::ConnectExternal(_)
    ));

    let mut pool = core::DatabasePoolState::new();
    assert!(!pool.is_connected());
    assert!(matches!(pool.begin_acquisition(), Err(types::DatabaseError::NotConnected)));

    pool.create_connection(legacy_settings.as_connection_settings(), false);
    assert!(pool.is_connected());
    let (acq1, gen1) = pool.begin_acquisition().unwrap();
    let client1 = pool.complete_acquisition(acq1, gen1).unwrap();
    let (acq2, gen2) = pool.begin_acquisition().unwrap();
    pool.discard_ingestion_pool();
    assert_eq!(pool.aborted_clients(), &[client1]);
    assert_eq!(pool.rejected_acquisitions(), &[acq2]);
    assert!(matches!(
        pool.complete_acquisition(acq2, gen2),
        Err(types::DatabaseError::ConnectionClosed)
    ));
    assert_eq!(types::ColumnId::parse_pg_int8("42"), types::ColumnId::Number(42));
    assert_eq!(
        types::ColumnId::parse_pg_int8("9007199254740992"),
        types::ColumnId::Text("9007199254740992".into())
    );

    let header = backup_v2::DemoHeaderSource1 {
        filestamp: "HL2DEMO".into(),
        map_name: "workshop/de_dust2".into(),
        signon_length: 100,
        playback_ticks: 200,
        playback_frames: 300,
    };
    assert_eq!(
        backup_v2::get_demo_id_v2(&header, 1_700_000_000_000, -60, 4096),
        "workshopde_dust2_10020030017000036004096"
    );
    let parsed = backup_v2::parse_v2_backup_json(
        r#"{"Demos":[{"Id":"1","Comment":"clutch","status":"None"},{"Id":"2","Comment":"","status":"watched"},{"Id":"3","Comment":"","status":"None"}]}"#,
        true,
        true,
    )
    .unwrap();
    assert_eq!(parsed.len(), 2);
    assert_eq!(backup_v2::resolve_v2_backup_tag_name("watched"), "Watched");
    assert_eq!(backup_v2::resolve_v2_backup_tag_name("toWatch"), "To watch");
    assert!(matches!(
        backup_v2::parse_v2_backup_json("not json", true, true),
        Err(types::DatabaseError::InvalidBackupFile)
    ));
}

#[test]
fn demos_mappers_filters_and_batches() {
    let dt = Utc.with_ymd_and_hms(2026, 6, 15, 12, 0, 0).unwrap();
    let row = demos::DemoRow {
        checksum: "chk1".into(),
        name: "match1".into(),
        game: types::Game::Cs2,
        source: types::DemoSource::FaceIt,
        demo_type: types::DemoType::Gotv,
        date: dt,
        network_protocol: 13980,
        build_number: 100,
        server_name: "srv".into(),
        client_name: "cli".into(),
        tick_count: 10_000,
        tickrate: 64.0,
        framerate: 64.0,
        duration: 156.25,
        map_name: "de_mirage".into(),
        share_code: None,
    };
    let demo = demos::demo_row_to_demo(
        &row,
        Some(dt),
        "/demos/match1.dem",
        &[types::ColumnId::Number(3)],
        Some("gg"),
    );
    assert_eq!(demo.share_code, "");
    assert_eq!(demo.tag_ids, vec!["3".to_owned()]);
    let round_row = demos::demo_to_demo_row(&demo).unwrap();
    assert_eq!(round_row.checksum, "chk1");

    let filter = demos::DemosTableFilter {
        sources: vec![types::DemoSource::Valve],
        types: vec![types::DemoType::Gotv],
        games: vec![types::Game::Cs2],
        tag_ids: vec!["3".into()],
        start_date: Some("2026-06-01T00:00:00.000Z".into()),
        end_date: Some("2026-06-30T00:00:00.000Z".into()),
        analysis_status: types::AnalysisStatusFilter::All,
    };
    // Both source and type must match independently (fixes upstream sourceMatch overwrite bug).
    assert!(demos::apply_demos_table_filters(&filter, &[demo.clone()]).is_empty());

    let batches = demos::build_insert_demos_batches(&[demo]).unwrap();
    assert_eq!(batches.len(), 1);
    assert_eq!(batches[0][0].params.len(), 16);
    assert_eq!(batches[0][1].params.len(), 2);

    assert!(matches!(
        demos::build_rename_demo_query("chk1", "   "),
        Err(types::DatabaseError::InvalidDemoName)
    ));
    assert!(demos::build_rename_demo_query("chk1", "final").is_ok());
    assert!(demos::build_fetch_demos_by_file_paths_query(&[]).is_none());
    assert!(demos::build_fetch_demo_by_checksum_query("chk1")
        .sql
        .contains("INNER JOIN \"demo_paths\""));
    assert_eq!(demos::build_delete_demos_queries().len(), 2);
    assert_eq!(
        demos::find_orphan_demo_paths(
            &[
                demos::DemoPathRow {
                    checksum: "a".into(),
                    file_path: "/keep.dem".into(),
                },
                demos::DemoPathRow {
                    checksum: "b".into(),
                    file_path: "/gone.dem".into(),
                },
            ],
            |p| p == Path::new("/keep.dem"),
        ),
        vec!["/gone.dem".to_owned()]
    );
    assert!(demos::build_update_demos_source_query(&["c1".into()], types::DemoSource::FiveEPlay)
        .sql
        .contains("UPDATE \"demos\" SET \"source\" = $1"));
    assert!(demos::build_update_demos_type_query(&["c1".into()], types::DemoType::Pov)
        .sql
        .contains("UPDATE \"demos\" SET \"type\" = $1"));
    assert!(demos::build_is_demo_by_path_in_database_query("/a.dem")
        .sql
        .contains("demo_path"));
}

#[test]
fn embedded_postgres_and_faceit_modules() {
    assert!(embedded::assert_embedded_postgresql_version("18\n").is_ok());
    assert!(matches!(
        embedded::assert_embedded_postgresql_version("16"),
        Err(types::DatabaseError::EmbeddedDatabaseVersionMismatch {
            data_folder_version: 16,
            binaries_version: 18,
        })
    ));
    assert!(matches!(
        embedded::assert_embedded_postgresql_version("corrupt"),
        Err(types::DatabaseError::EmbeddedDatabaseStartFailed { .. })
    ));

    let conf = embedded::build_embedded_postgresql_config(&embedded::EmbeddedPostgreSqlListenMode::Tcp {
        port: 25432,
    });
    assert!(conf.contains("listen_addresses = '127.0.0.1'"));
    assert!(conf.contains("port = 25432"));
    assert!(conf.contains("jit = off"));

    let sock_mode = embedded::resolve_listen_mode(Path::new("/tmp/csdm"), false);
    assert!(matches!(sock_mode, embedded::EmbeddedPostgreSqlListenMode::Socket { .. }));
    let win_mode = embedded::resolve_listen_mode(Path::new("C:\\csdm"), true);
    assert_eq!(
        win_mode,
        embedded::EmbeddedPostgreSqlListenMode::Tcp { port: 25432 }
    );
    assert!(embedded::is_port_in_use_failure("FATAL: could not create any TCP/IP sockets"));
    assert_eq!(
        embedded::previous_log_file_path(Path::new("/var/log/postgresql.log")),
        Path::new("/var/log/postgresql.previous.log")
    );
    assert!(embedded::ensure_config_include_line("max_connections = 50").is_some());
    assert!(embedded::ensure_config_include_line("include 'csdm.conf'").is_none());

    let mut env = types::EnvMap::new();
    env.insert("PGPORT".into(), "9999".into());
    env.insert("pghost".into(), "bad".into());
    env.insert("PATH".into(), "/usr/bin".into());
    let clean = embedded::build_sanitized_pg_env(&env);
    assert_eq!(clean.len(), 1);
    assert_eq!(clean.get("PATH").map(String::as_str), Some("/usr/bin"));

    assert!(embedded::get_embedded_postgresql_executable_path(
        Path::new("/static"),
        embedded::ExecutableName::PgCtl,
        true
    )
    .to_string_lossy()
    .ends_with("pg_ctl.exe"));

    let dto = faceit_account::FaceitAccountDto {
        player_id: "p1".into(),
        nickname: "NiKo".into(),
        avatar: "https://faceit.test/a.png".into(),
    };
    let acc = faceit_account::build_faceit_account_from_dto(&dto, 0);
    assert!(acc.is_current);
    assert!(faceit_account::build_insert_faceit_account_query(&acc)
        .sql
        .contains("faceit_accounts"));
    assert_eq!(
        faceit_account::build_update_current_faceit_account_queries("p1").len(),
        2
    );

    let dt = Utc.with_ymd_and_hms(2026, 7, 1, 18, 30, 0).unwrap();
    let match_row = faceit_matches::FaceitMatchRow {
        id: "fm-1".into(),
        game: types::Game::Cs2,
        map_name: "de_inferno".into(),
        date: dt,
        duration_in_seconds: 2400,
        demo_url: "https://example.test/fm-1.dem.gz".into(),
        url: "https://faceit.test/room/fm-1".into(),
        game_mode: "5v5".into(),
        winner_id: "t1".into(),
        winner_name: "Team 1".into(),
    };
    let player_row = faceit_matches::FaceitMatchPlayerRow {
        id: types::ColumnId::Number(1),
        faceit_id: "fp-1".into(),
        name: "Player 1".into(),
        avatar_url: String::new(),
        team_id: "t1".into(),
        team_name: "Team 1".into(),
        kill_count: 25,
        assist_count: 5,
        death_count: 15,
        headshot_count: 14,
        headshot_percentage: 56.0,
        kill_death_ratio: 1.67,
        kill_per_round: 1.04,
        mvp_count: 4,
        three_kill_count: 2,
        four_kill_count: 1,
        five_kill_count: 0,
        faceit_match_id: "fm-1".into(),
    };
    let team_row = faceit_matches::FaceitMatchTeamRow {
        id: types::ColumnId::Number(1),
        faceit_id: "t1".into(),
        name: "Team 1".into(),
        score: 13,
        first_half_score: 8,
        second_half_score: 5,
        overtime_score: 0,
        faceit_match_id: "fm-1".into(),
    };
    let fm = faceit_matches::faceit_match_row_to_faceit_match(
        &match_row,
        &[player_row],
        &[team_row],
        types::DownloadStatus::Downloaded,
    );
    assert_eq!(fm.download_status, types::DownloadStatus::Downloaded);
    assert_eq!(fm.players.len(), 1);
    assert_eq!(fm.teams.len(), 1);
    let fm_json = serde_json::to_string(&fm).unwrap();
    let fm_back: faceit_matches::FaceitMatch = serde_json::from_str(&fm_json).unwrap();
    assert_eq!(fm_back, fm);
}
