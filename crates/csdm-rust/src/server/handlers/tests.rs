use serde_json::{json, Value};
use std::collections::HashSet;

use super::cli_handlers::{
    add_demo_paths_to_analyses_handler, dispatch_cli_message, dispatch_probe_message,
    shutdown_daemon_handler, watch_demo_from_cli_handler, AddDemoPathsToAnalysesPayload,
    CliClientMessageName, UnsupportedDemoReason, SHUTDOWN_EXIT_DELAY_MS,
};
use super::error::{
    handle_error, throw_error_code_or_message, throw_error_message, ErrorCode, ErrorReplyPayload,
    HandlerError, RuntimeError,
};
use super::game_handlers::{dispatch_game_message, FocusedPlayer, GameVideoSequencePayload};
use super::main_handlers::{
    dispatch_main_message, start_counter_strike_from_main_handler, start_minimized_mode_handler,
    MainClientMessageName,
};
use super::renderer_app_and_accounts::navigate_to_demo_or_match_handler;
use super::renderer_cameras_and_maps::{
    add_camera_handler, add_map_handler, update_camera_handler, update_map_handler, CameraPayload,
    MapPayload, UpdateCameraPayload,
};
use super::renderer_counter_strike::WatchDemoPayload;
use super::renderer_database_and_migrations::{
    connect_database_handler, disconnect_database_connection_handler, optimize_database_handler,
    OptimizeDatabasePayload,
};
use super::renderer_demos_and_downloads::{
    add_demos_to_analyses_handler, export_demo_players_voice_handler,
    ExportDemoPlayersVoicePayload,
};
use super::renderer_handlers::{dispatch_renderer_message, RendererClientMessageName};
use super::renderer_matches_and_rounds::{
    export_matches_to_xlsx_handler, fetch_map_bomb_damage_handler,
    fetch_match_by_checksum_handler, fetch_match_grenades_throw_handler,
    fetch_match_heatmap_points_handler, update_match_demo_location_handler,
    ExportMatchXlsxEntry, ExportMatchesToXlsxPayload, FetchMapBombDamagePayload,
    MatchSheetsVisibility, UpdateMatchDemoLocationPayload,
};
use super::renderer_players_teams_search_tags::{
    export_players_to_xlsx_handler, fetch_player_heatmap_points_handler,
    fetch_team_heatmap_points_handler, search_handler, ExportPlayersToXlsxPayload,
    PlayerSheetsVisibility, SearchPayload,
};
use super::renderer_settings_and_video::{
    disable_ffmpeg_custom_location_handler, enable_ffmpeg_custom_location_handler,
    initialize_video_handler, InitializeVideoPayload,
};
use super::runtime::InMemoryHandlerRuntime;
use super::types::{
    CapturePlayerViewPayload, Coordinates, DatabaseMode, DatabaseSettings, Demo, DemoSource,
    DemoType, ExportVoiceMode, FfmpegSettings, Game, GrenadeBounceRecord, GrenadeName,
    GrenadeProjectileDestroyRecord, HandlerContext, HeatmapEvent, HeatmapTimeRange,
    IdentifiableClientMessage, ImageFormat, MapBombDamage, MapBombDamageGrid, MatchHeatmapFilter,
    PlayerHeatmapFilter, RadarLevel, RecordingOutput, RecordingSystem, SearchEvent, Sequence,
    ServerPushMessageName, ServerReplyEnvelope, ShotRecord, TeamHeatmapFilter, TriStateFilter,
    VideoContainer,
};
use super::{dispatch_envelope, ClientChannel, PORTED_SOURCE_FILES};

fn sample_demo(checksum: &str, path: &str, game: Game, source: DemoSource, demo_type: DemoType) -> Demo {
    Demo {
        checksum: checksum.to_string(),
        game,
        file_path: path.to_string(),
        name: "demo.dem".to_string(),
        source,
        demo_type,
        date: "2026-01-01T12:00:00.000Z".to_string(),
        network_protocol: 14000,
        build_number: 1000,
        server_name: "Valve".to_string(),
        client_name: "GOTV".to_string(),
        tick_count: 100_000,
        tickrate: 64.0,
        frame_rate: 64.0,
        duration: 1562.5,
        map_name: "de_mirage".to_string(),
        comment: String::new(),
        share_code: String::new(),
        tag_ids: Vec::new(),
        valve_match: None,
        analyze_date: None,
    }
}

fn sample_add_video_json() -> Value {
    json!({
        "checksum": "abc123",
        "demoPath": "/demos/test.dem",
        "mapName": "de_mirage",
        "game": "CS2",
        "tickrate": 64.0,
        "recordingSystem": "HLAE",
        "recordingOutput": "video",
        "encoderSoftware": "FFmpeg",
        "framerate": 60,
        "width": 1920,
        "height": 1080,
        "closeGameAfterRecording": true,
        "keepRawFilesOnGameError": false,
        "concatenateSequences": true,
        "outputFileName": "clip",
        "ffmpegSettings": FfmpegSettings {
            audio_bitrate: 320,
            constant_rate_factor: 18,
            custom_location_enabled: false,
            custom_executable_location: String::new(),
            video_container: VideoContainer::Mp4,
            video_codec: "libx264".to_string(),
            audio_codec: "aac".to_string(),
            input_parameters: String::new(),
            output_parameters: String::new(),
        },
        "outputFolderPath": "/videos",
        "sequences": [Sequence {
            number: 1,
            start_tick: 1000,
            end_tick: 2000,
            show_x_ray: true,
            show_assists: true,
            show_only_death_notices: false,
            players_options: Vec::new(),
            player_cameras: Vec::new(),
            cameras: Vec::new(),
            player_voices_enabled: false,
            record_audio: true,
            death_notices_duration: 5.0,
            cfg: None,
        }],
        "trueView": false
    })
}

#[test]
fn ported_source_files_manifest_is_exact_135_unique_paths() {
    assert_eq!(PORTED_SOURCE_FILES.len(), 135);
    let unique: HashSet<&str> = PORTED_SOURCE_FILES.iter().copied().collect();
    assert_eq!(unique.len(), 135);
    for path in PORTED_SOURCE_FILES {
        assert!(
            path.starts_with("rust-candidate/upstream/cs-demo-manager/src/server/handlers/")
                && path.ends_with(".ts"),
            "unexpected manifest path: {path}"
        );
    }
}

#[test]
fn error_code_serde_and_normalization_contracts() {
    let encoded = serde_json::to_string(&ErrorCode::ChecksumsMismatch).unwrap();
    assert_eq!(encoded, "506");
    let decoded: ErrorCode = serde_json::from_str("506").unwrap();
    assert_eq!(decoded, ErrorCode::ChecksumsMismatch);

    let coded = RuntimeError::coded(ErrorCode::MatchNotFound, "Match not found");
    let unexpected = RuntimeError::unexpected("boom");

    assert_eq!(
        handle_error(&coded, "ctx"),
        HandlerError::Code(ErrorCode::MatchNotFound)
    );
    assert_eq!(
        handle_error(&unexpected, "ctx"),
        HandlerError::Code(ErrorCode::UnknownError)
    );

    assert_eq!(
        throw_error_message(&coded, "ctx"),
        HandlerError::Message("Match not found".to_string())
    );
    assert_eq!(
        throw_error_message(&RuntimeError::unexpected(""), "ctx"),
        HandlerError::Message("Unknown error".to_string())
    );

    assert_eq!(
        throw_error_code_or_message(&coded, "ctx"),
        HandlerError::Code(ErrorCode::MatchNotFound)
    );
    assert_eq!(
        throw_error_code_or_message(&unexpected, "ctx"),
        HandlerError::Message("boom".to_string())
    );
}

#[test]
fn message_name_enums_round_trip_exact_wire_strings() {
    assert_eq!(CliClientMessageName::ALL.len(), 13);
    for msg in CliClientMessageName::ALL {
        let wire = msg.as_wire_name();
        assert_eq!(CliClientMessageName::from_wire_name(wire), Some(*msg));
        let json_str = serde_json::to_string(msg).unwrap();
        assert_eq!(json_str, format!("\"{wire}\""));
    }

    assert_eq!(MainClientMessageName::ALL.len(), 2);
    for msg in MainClientMessageName::ALL {
        let wire = msg.as_wire_name();
        assert_eq!(MainClientMessageName::from_wire_name(wire), Some(*msg));
    }

    assert_eq!(RendererClientMessageName::ALL.len(), 113);
    let mut seen = HashSet::new();
    for msg in RendererClientMessageName::ALL {
        let wire = msg.as_wire_name();
        assert!(seen.insert(wire), "duplicate renderer wire name: {wire}");
        assert_eq!(RendererClientMessageName::from_wire_name(wire), Some(*msg));
        let rt: RendererClientMessageName =
            serde_json::from_str(&serde_json::to_string(msg).unwrap()).unwrap();
        assert_eq!(rt, *msg);
    }

    // Preserve exact upstream wire spelling quirks.
    assert_eq!(
        RendererClientMessageName::ExportMatchesToXlsx.as_wire_name(),
        "export-matches-to-xslx"
    );
    assert_eq!(
        RendererClientMessageName::ExportPlayersToXlsx.as_wire_name(),
        "export-players-to-xslx"
    );
    assert_eq!(
        RendererClientMessageName::InitializeApplication.as_wire_name(),
        "init-application"
    );
}

#[test]
fn xlsx_and_capture_view_discriminated_union_round_trips() {
    let match_sheets = MatchSheetsVisibility {
        general: true,
        players: true,
        rounds: false,
        kills: true,
        weapons: false,
        clutches: true,
        players_flashbang_matrix: true,
    };
    let single_match = ExportMatchesToXlsxPayload::SingleFilePerMatch {
        output_folder_path: "/out".to_string(),
        sheets: match_sheets.clone(),
        matches: vec![ExportMatchXlsxEntry {
            checksum: "cs1".to_string(),
            name: "mirage".to_string(),
        }],
    };
    let v = serde_json::to_value(&single_match).unwrap();
    assert_eq!(v["exportEachMatchToSingleFile"], json!(true));
    assert_eq!(v["sheets"]["players-flashbang-matrix"], json!(true));
    let back: ExportMatchesToXlsxPayload = serde_json::from_value(v).unwrap();
    assert_eq!(back, single_match);

    let combined_match = ExportMatchesToXlsxPayload::CombinedFile {
        output_file_path: "/out/all.xlsx".to_string(),
        sheets: match_sheets,
        checksums: vec!["cs1".to_string(), "cs2".to_string()],
    };
    let v2 = serde_json::to_value(&combined_match).unwrap();
    assert_eq!(v2["exportEachMatchToSingleFile"], json!(false));
    let back2: ExportMatchesToXlsxPayload = serde_json::from_value(v2).unwrap();
    assert_eq!(back2, combined_match);

    let player_sheets = PlayerSheetsVisibility {
        general: true,
        players: true,
        maps: true,
        rounds: true,
        clutch: false,
        utility: true,
        economy: false,
    };
    let single_player = ExportPlayersToXlsxPayload::SingleFilePerPlayer {
        output_folder_path: "/pout".to_string(),
        sheets: player_sheets,
        steam_ids: vec!["76561198000000001".to_string()],
        filters: None,
    };
    let pv = serde_json::to_value(&single_player).unwrap();
    assert_eq!(pv["exportEachPlayerToSingleFile"], json!(true));
    let pback: ExportPlayersToXlsxPayload = serde_json::from_value(pv).unwrap();
    assert_eq!(pback, single_player);

    let csgo_view = CapturePlayerViewPayload::Csgo {
        screenshot_path: "/img.jpg".to_string(),
        x: 1.5,
        y: 2.5,
        z: 3.5,
        pitch: 10.0,
        yaw: 45.0,
    };
    let cv = serde_json::to_value(&csgo_view).unwrap();
    assert_eq!(cv["game"], json!("CSGO"));
    let cback: CapturePlayerViewPayload = serde_json::from_value(cv).unwrap();
    assert_eq!(cback, csgo_view);
}

#[test]
fn cli_add_demo_paths_validation_dedup_and_disconnect_rules() {
    let mut rt = InMemoryHandlerRuntime::new();
    rt.connected_cli_clients.insert("cli-1".to_string());
    rt.match_checksums.push("existing-cs".to_string());

    rt.demos_by_path.insert(
        "/demos/bad_source.dem".to_string(),
        sample_demo("cs-bad", "/demos/bad_source.dem", Game::Cs2, DemoSource::Esea, DemoType::Gotv),
    );
    rt.demos_by_path.insert(
        "/demos/cs2_pov.dem".to_string(),
        sample_demo("cs-pov", "/demos/cs2_pov.dem", Game::Cs2, DemoSource::Valve, DemoType::Pov),
    );
    rt.demos_by_path.insert(
        "/demos/csgo_pov.dem".to_string(),
        sample_demo("cs-go-pov", "/demos/csgo_pov.dem", Game::Csgo, DemoSource::Valve, DemoType::Pov),
    );
    rt.demos_by_path.insert(
        "/demos/existing.dem".to_string(),
        sample_demo("existing-cs", "/demos/existing.dem", Game::Cs2, DemoSource::Valve, DemoType::Gotv),
    );
    rt.demos_by_path.insert(
        "/demos/dup1.dem".to_string(),
        sample_demo("dup-cs", "/demos/dup1.dem", Game::Cs2, DemoSource::FaceIt, DemoType::Gotv),
    );
    rt.demos_by_path.insert(
        "/demos/dup2.dem".to_string(),
        sample_demo("dup-cs", "/demos/dup2.dem", Game::Cs2, DemoSource::FaceIt, DemoType::Gotv),
    );

    let res = add_demo_paths_to_analyses_handler(
        &mut rt,
        AddDemoPathsToAnalysesPayload {
            demo_paths: vec![
                "/demos/bad_source.dem".to_string(),
                "/demos/cs2_pov.dem".to_string(),
                "/demos/csgo_pov.dem".to_string(),
                "/demos/existing.dem".to_string(),
                "/demos/dup1.dem".to_string(),
                "/demos/dup2.dem".to_string(),
            ],
            force: false,
            analyze_positions: true,
            source: None,
        },
        Some(&HandlerContext {
            client_id: Some("cli-1".to_string()),
        }),
    )
    .unwrap();

    assert_eq!(res.added_demos.len(), 2);
    assert_eq!(res.added_demos[0].checksum, "cs-go-pov");
    assert_eq!(res.added_demos[1].checksum, "dup-cs");
    assert_eq!(res.skipped_demo_paths, vec!["/demos/existing.dem"]);
    assert_eq!(res.unsupported_demos.len(), 2);
    assert_eq!(res.unsupported_demos[0].reason, UnsupportedDemoReason::Source);
    assert_eq!(res.unsupported_demos[1].reason, UnsupportedDemoReason::Pov);
    assert_eq!(rt.queued_analysis_demos.len(), 2);

    // Disconnected CLI client should NOT enqueue demos and should return empty added_demos.
    rt.queued_analysis_demos.clear();
    let res_disconnected = add_demo_paths_to_analyses_handler(
        &mut rt,
        AddDemoPathsToAnalysesPayload {
            demo_paths: vec!["/demos/dup1.dem".to_string()],
            force: true,
            analyze_positions: false,
            source: None,
        },
        Some(&HandlerContext {
            client_id: Some("gone-client".to_string()),
        }),
    )
    .unwrap();
    assert!(res_disconnected.added_demos.is_empty());
    assert!(rt.queued_analysis_demos.is_empty());
}

#[test]
fn cli_shutdown_and_probe_and_watch_demo_rules() {
    let mut rt = InMemoryHandlerRuntime::new();
    rt.connected_client_count = 1;
    assert!(!shutdown_daemon_handler(&mut rt).unwrap());
    assert!(!rt.daemon_info_deleted);

    rt.connected_client_count = 0;
    rt.busy = true;
    assert!(!shutdown_daemon_handler(&mut rt).unwrap());

    rt.busy = false;
    assert!(shutdown_daemon_handler(&mut rt).unwrap());
    assert!(rt.daemon_info_deleted);
    assert_eq!(rt.scheduled_exit_delay_ms, Some(SHUTDOWN_EXIT_DELAY_MS));

    // Probe channel allows status/shutdown and rejects other CLI messages.
    let status = dispatch_probe_message(&mut rt, "get-daemon-status", None).unwrap();
    assert_eq!(status.unwrap()["version"], json!("3.15.0"));
    assert!(matches!(
        dispatch_probe_message(&mut rt, "cli-get-video-queue", None),
        Err(HandlerError::UnknownMessage(_))
    ));

    // WatchDemo from CLI ignores DB failure when focusSteamId is absent, fails when present.
    rt.fail_ensure_db = Some(RuntimeError::coded(
        ErrorCode::EmbeddedDatabaseStartFailed,
        "pg down",
    ));
    let ok = watch_demo_from_cli_handler(
        &mut rt,
        WatchDemoPayload {
            demo_path: "/demos/a.dem".to_string(),
            focus_steam_id: None,
            start_tick: Some(500),
            additional_arguments: None,
            commands: None,
        },
    )
    .unwrap();
    assert!(ok.has_started_game);

    let err = watch_demo_from_cli_handler(
        &mut rt,
        WatchDemoPayload {
            demo_path: "/demos/a.dem".to_string(),
            focus_steam_id: Some("76561198000000001".to_string()),
            start_tick: None,
            additional_arguments: None,
            commands: None,
        },
    )
    .unwrap_err();
    assert_eq!(
        err,
        HandlerError::Code(ErrorCode::EmbeddedDatabaseStartFailed)
    );
}

#[test]
fn main_and_game_handlers_dispatch_and_push_messages() {
    let mut rt = InMemoryHandlerRuntime::new();
    rt.cs_running = true;
    let err_payload = start_counter_strike_from_main_handler(&mut rt, Game::Cs2)
        .unwrap()
        .expect("should return CounterStrikeErrorPayload");
    assert_eq!(err_payload.error_code, ErrorCode::CounterStrikeAlreadyRunning);
    assert_eq!(err_payload.game, Some(Game::Cs2));
    assert_eq!(
        rt.push_messages.last().unwrap().name,
        ServerPushMessageName::CounterStrikeError
    );

    assert!(start_minimized_mode_handler(&mut rt, 2).unwrap());
    assert!(rt.background_tasks_running);

    let seq_payload = GameVideoSequencePayload {
        demo_path: "/demos/x.dem".to_string(),
        checksum: Some("abc".to_string()),
        start_tick: 1200,
        end_tick: 2400,
        focused_player: Some(FocusedPlayer {
            steam_id: "76561198000000001".to_string(),
            name: "s1mple".to_string(),
        }),
    };
    dispatch_game_message(
        &mut rt,
        "add-video-sequence",
        Some(serde_json::to_value(&seq_payload).unwrap()),
    )
    .unwrap();
    assert_eq!(
        rt.push_messages.last().unwrap().name,
        ServerPushMessageName::AddVideoSequence
    );
}

#[test]
fn database_connect_disconnect_and_optimize_contracts() {
    let mut rt = InMemoryHandlerRuntime::new();
    rt.embedded_pg_running = true;
    let external = DatabaseSettings {
        mode: DatabaseMode::External,
        hostname: "db.local".to_string(),
        port: 5432,
        username: "u".to_string(),
        password: "p".to_string(),
        database: "csdm".to_string(),
    };
    assert!(connect_database_handler(&mut rt, Some(external)).unwrap().is_none());
    assert!(!rt.embedded_pg_running);
    assert!(rt.db_connected);

    // Disconnect runs both teardown steps even when destroy_database_connection fails.
    rt.embedded_pg_running = true;
    rt.fail_destroy_db = Some(RuntimeError::unexpected("pool close failed"));
    let err = disconnect_database_connection_handler(&mut rt).unwrap_err();
    assert_eq!(err, HandlerError::Message("pool close failed".to_string()));
    assert!(!rt.embedded_pg_running);
    assert!(!rt.background_tasks_running);

    // Optimize database precedence: clear_demos wins over clear_orphan_demos; clear_positions runs VACUUM FULL.
    rt.fail_destroy_db = None;
    optimize_database_handler(
        &mut rt,
        OptimizeDatabasePayload {
            clear_positions: true,
            clear_orphan_demos: true,
            clear_demos: true,
        },
    )
    .unwrap();
    assert!(rt.all_demos_cleared);
    assert!(!rt.orphan_demos_cleared);
    assert!(rt.positions_cleared);
    assert!(rt.vacuum_called);
    assert_eq!(
        rt.push_messages.last().unwrap().name,
        ServerPushMessageName::OptimizeDatabaseSuccess
    );
}

#[test]
fn demo_checksum_refresh_voice_export_and_navigation_rules() {
    let mut rt = InMemoryHandlerRuntime::new();
    rt.checksums_by_path
        .insert("/demos/live.dem".to_string(), "fresh-checksum".to_string());
    let stale_demo = sample_demo(
        "stale-checksum",
        "/demos/live.dem",
        Game::Cs2,
        DemoSource::Valve,
        DemoType::Gotv,
    );
    add_demos_to_analyses_handler(&mut rt, vec![stale_demo]).unwrap();
    assert_eq!(rt.queued_analysis_demos[0].checksum, "fresh-checksum");

    // NavigateToDemoOrMatch pushes NavigateToMatch when in DB, NavigateToDemo when absent.
    rt.demos_by_path.insert(
        "/demos/live.dem".to_string(),
        sample_demo(
            "fresh-checksum",
            "/demos/live.dem",
            Game::Cs2,
            DemoSource::Valve,
            DemoType::Gotv,
        ),
    );
    navigate_to_demo_or_match_handler(&mut rt, "/demos/live.dem".to_string()).unwrap();
    assert_eq!(
        rt.push_messages.last().unwrap().name,
        ServerPushMessageName::NavigateToMatch
    );
    navigate_to_demo_or_match_handler(&mut rt, "/demos/unindexed.dem".to_string()).unwrap();
    assert_eq!(
        rt.push_messages.last().unwrap().name,
        ServerPushMessageName::NavigateToDemo
    );

    // Export voice: non-fatal error continues, fatal error aborts remaining demos.
    rt.push_messages.clear();
    rt.voice_extractor_errors.insert(
        "/d1.dem".to_string(),
        RuntimeError::coded(ErrorCode::CsVoiceExtractorNoVoiceDataFound, "no voice"),
    );
    rt.voice_extractor_errors.insert(
        "/d2.dem".to_string(),
        RuntimeError::coded(ErrorCode::CounterStrikeExecutableNotFound, "no cs"),
    );
    export_demo_players_voice_handler(
        &mut rt,
        ExportDemoPlayersVoicePayload {
            demo_paths: vec![
                "/d1.dem".to_string(),
                "/d2.dem".to_string(),
                "/d3.dem".to_string(),
            ],
            output_path: "/voice".to_string(),
            mode: ExportVoiceMode::SplitCompact,
            steam_ids: Vec::new(),
        },
    )
    .unwrap();
    let names: Vec<ServerPushMessageName> = rt.push_messages.iter().map(|m| m.name).collect();
    assert_eq!(
        names,
        vec![
            ServerPushMessageName::ExportDemoPlayersVoiceProgress,
            ServerPushMessageName::ExportDemoPlayersVoiceError,
            ServerPushMessageName::ExportDemoPlayersVoiceProgress,
            ServerPushMessageName::ExportDemoPlayersVoiceError,
            ServerPushMessageName::ExportDemoPlayersVoiceDone,
        ]
    );
    assert!(rt.voice_extracted_paths.is_empty());
}

#[test]
fn match_bomb_damage_grenades_checksum_and_cameras_maps_rules() {
    let mut rt = InMemoryHandlerRuntime::new();
    let bomb_data = MapBombDamage {
        version: 1,
        source_sha256: "deadbeef".to_string(),
        min_network_protocol: 14050,
        grid: MapBombDamageGrid {
            origin_x: -1000.0,
            origin_y: 1000.0,
            cell_size: 16.0,
            columns: 10,
            rows: 10,
        },
        sites: Vec::new(),
        layers: Vec::new(),
    };
    rt.bomb_damage_by_map
        .insert(("de_mirage".to_string(), Game::Cs2), bomb_data.clone());

    assert!(fetch_map_bomb_damage_handler(
        &rt,
        FetchMapBombDamagePayload {
            map_name: "de_mirage".to_string(),
            game: Game::Csgo,
            network_protocol: 15000,
        },
    )
    .unwrap()
    .is_none());
    assert!(fetch_map_bomb_damage_handler(
        &rt,
        FetchMapBombDamagePayload {
            map_name: "cs_office".to_string(),
            game: Game::Cs2,
            network_protocol: 15000,
        },
    )
    .unwrap()
    .is_none());
    assert!(fetch_map_bomb_damage_handler(
        &rt,
        FetchMapBombDamagePayload {
            map_name: "de_mirage".to_string(),
            game: Game::Cs2,
            network_protocol: 14049,
        },
    )
    .unwrap()
    .is_none());
    assert_eq!(
        fetch_map_bomb_damage_handler(
            &rt,
            FetchMapBombDamagePayload {
                map_name: "de_mirage".to_string(),
                game: Game::Cs2,
                network_protocol: 14050,
            },
        )
        .unwrap(),
        Some(bomb_data)
    );

    // Match not found -> ErrorCode::MatchNotFound
    assert_eq!(
        fetch_match_by_checksum_handler(&rt, "missing".to_string()),
        Err(HandlerError::Code(ErrorCode::MatchNotFound))
    );

    // Grenades throw assembly: shot + matching bounces + matching destroy
    rt.shots_by_checksum.insert(
        "m1".to_string(),
        vec![ShotRecord {
            id: "1".to_string(),
            tick: 500,
            round_number: 3,
            projectile_id: "p1".to_string(),
            weapon_name: "Smoke Grenade".to_string(),
            x: 1.0,
            y: 2.0,
            z: 3.0,
            player_steam_id: "76561198000000001".to_string(),
            player_name: "Alice".to_string(),
            player_side: 3,
            player_velocity_x: 0.0,
            player_velocity_y: 0.0,
            player_velocity_z: 0.0,
            player_yaw: 90.0,
            player_pitch: -15.0,
        }],
    );
    rt.bounces_by_checksum.insert(
        "m1".to_string(),
        vec![GrenadeBounceRecord {
            projectile_id: "p1".to_string(),
            round_number: 3,
            x: 10.0,
            y: 20.0,
            z: 30.0,
        }],
    );
    rt.destroys_by_checksum.insert(
        "m1".to_string(),
        vec![GrenadeProjectileDestroyRecord {
            projectile_id: "p1".to_string(),
            round_number: 3,
            x: 100.0,
            y: 200.0,
            z: 300.0,
        }],
    );
    let throws = fetch_match_grenades_throw_handler(&rt, "m1".to_string()).unwrap();
    assert_eq!(throws.len(), 1);
    assert_eq!(throws[0].grenade_name, GrenadeName::Smoke);
    assert_eq!(
        throws[0].positions,
        vec![
            Coordinates { x: 1.0, y: 2.0, z: 3.0 },
            Coordinates { x: 10.0, y: 20.0, z: 30.0 },
            Coordinates { x: 100.0, y: 200.0, z: 300.0 },
        ]
    );

    // Update match demo location checksum mismatch -> ErrorCode::ChecksumsMismatch
    rt.checksums_by_path
        .insert("/demos/other.dem".to_string(), "different-cs".to_string());
    assert_eq!(
        update_match_demo_location_handler(
            &mut rt,
            UpdateMatchDemoLocationPayload {
                checksum: "expected-cs".to_string(),
                demo_file_path: "/demos/other.dem".to_string(),
            },
        ),
        Err(HandlerError::Code(ErrorCode::ChecksumsMismatch))
    );

    // Camera & map base64 image writing + skip unchanged previews
    let cam = add_camera_handler(
        &mut rt,
        CameraPayload {
            id: None,
            name: "A Site".to_string(),
            game: Game::Cs2,
            map_name: "de_mirage".to_string(),
            x: 1.0,
            y: 2.0,
            z: 3.0,
            pitch: 0.0,
            yaw: 0.0,
            comment: String::new(),
            color: "#ffffff".to_string(),
            preview_base64: "data:image/jpeg;base64,AAAA".to_string(),
        },
    )
    .unwrap();
    assert_eq!(rt.written_camera_previews, vec![(cam.id.clone(), ImageFormat::Jpeg)]);

    update_camera_handler(
        &mut rt,
        UpdateCameraPayload {
            id: cam.id.clone(),
            name: "A Site".to_string(),
            game: Game::Cs2,
            map_name: "de_mirage".to_string(),
            x: 1.0,
            y: 2.0,
            z: 3.0,
            pitch: 0.0,
            yaw: 0.0,
            comment: "updated".to_string(),
            color: "#ffffff".to_string(),
            preview_base64: "data:image/jpeg;base64,AAAA".to_string(),
        },
    )
    .unwrap();
    // Unchanged preview should not rewrite.
    assert_eq!(rt.written_camera_previews.len(), 1);

    let map = add_map_handler(
        &mut rt,
        MapPayload {
            id: None,
            name: "de_custom".to_string(),
            game: Game::Cs2,
            pos_x: -2000.0,
            pos_y: 2000.0,
            threshold_z: 0.0,
            scale: 4.5,
            thumbnail_base64: "data:image/png;base64,PNG1".to_string(),
            radar_base64: "not-png".to_string(),
            lower_radar_base64: "data:image/png;base64,PNG2".to_string(),
        },
    )
    .unwrap();
    assert_eq!(map.name, "de_custom");
    assert_eq!(
        rt.written_map_assets,
        vec!["thumb:de_custom".to_string(), "lower:de_custom".to_string()]
    );
    update_map_handler(
        &mut rt,
        MapPayload {
            id: Some(map.id),
            name: "de_custom".to_string(),
            game: Game::Cs2,
            pos_x: -2000.0,
            pos_y: 2000.0,
            threshold_z: 0.0,
            scale: 4.5,
            thumbnail_base64: "data:image/png;base64,PNG1".to_string(),
            radar_base64: "data:image/png;base64,RADAR".to_string(),
            lower_radar_base64: "data:image/png;base64,PNG2".to_string(),
        },
    )
    .unwrap();
    assert_eq!(
        rt.written_map_assets,
        vec![
            "thumb:de_custom".to_string(),
            "lower:de_custom".to_string(),
            "radar:de_custom".to_string(),
        ]
    );
}

#[test]
fn search_heatmap_ffmpeg_and_video_init_rules() {
    let mut rt = InMemoryHandlerRuntime::new();

    for (event, expected_key, expected_val) in [
        (SearchEvent::FiveKill, "killCount", json!(5)),
        (SearchEvent::FourKill, "killCount", json!(4)),
        (SearchEvent::OneVsFive, "opponentCount", json!(5)),
        (SearchEvent::OneVsFour, "opponentCount", json!(4)),
        (SearchEvent::OneVsThree, "opponentCount", json!(3)),
        (SearchEvent::NinjaDefuse, "kind", json!("ninja-defuse")),
        (SearchEvent::RoundStart, "kind", json!("round-start")),
        (SearchEvent::Kills, "kind", json!("kills")),
    ] {
        let rows = search_handler(
            &rt,
            SearchPayload {
                event,
                steam_ids: Vec::new(),
                victim_steam_ids: Vec::new(),
                map_names: Vec::new(),
                start_date: None,
                end_date: None,
                demo_sources: Vec::new(),
                weapon_names: Vec::new(),
                round_tag_ids: Vec::new(),
                match_tag_ids: Vec::new(),
                headshot: TriStateFilter::All,
                no_scope: TriStateFilter::All,
                wallbang: TriStateFilter::All,
                jump: TriStateFilter::All,
                through_smoke: TriStateFilter::All,
                team_kill: TriStateFilter::All,
                collateral_kill: TriStateFilter::All,
            },
        )
        .unwrap();
        assert_eq!(rows[0][expected_key], expected_val);
    }

    // Heatmap routing across all 9 events for match/player/team
    for (event, expected_x) in [
        (HeatmapEvent::Kills, 1.0),
        (HeatmapEvent::Deaths, 1.0),
        (HeatmapEvent::Shots, 2.0),
        (HeatmapEvent::Positions, 3.0),
        (HeatmapEvent::HeGrenade, 4.0),
        (HeatmapEvent::Flashbang, 4.0),
        (HeatmapEvent::Smoke, 4.0),
        (HeatmapEvent::Molotov, 4.0),
        (HeatmapEvent::Decoy, 4.0),
    ] {
        let m_pts = fetch_match_heatmap_points_handler(
            &rt,
            MatchHeatmapFilter {
                checksum: "c1".to_string(),
                event,
                rounds: Vec::new(),
                sides: Vec::new(),
                steam_ids: Vec::new(),
                team_names: Vec::new(),
                radar_level: RadarLevel::Upper,
                threshold_z: None,
                time_range: HeatmapTimeRange {
                    start_seconds: 0.0,
                    end_seconds: None,
                },
                plant_phase: None,
            },
        )
        .unwrap();
        assert_eq!(m_pts[0].x, expected_x);

        let p_pts = fetch_player_heatmap_points_handler(
            &rt,
            PlayerHeatmapFilter {
                steam_id: "s1".to_string(),
                event,
                games: Vec::new(),
                map_name: "de_mirage".to_string(),
                demo_types: Vec::new(),
                start_date: None,
                end_date: None,
                game_modes: Vec::new(),
                max_rounds: Vec::new(),
                sides: Vec::new(),
                sources: Vec::new(),
                radar_level: RadarLevel::Upper,
                threshold_z: None,
                tag_ids: Vec::new(),
            },
        )
        .unwrap();
        assert_eq!(p_pts[0].x, expected_x * 10.0);

        let t_pts = fetch_team_heatmap_points_handler(
            &rt,
            TeamHeatmapFilter {
                demo_types: Vec::new(),
                end_date: None,
                event,
                game_modes: Vec::new(),
                games: Vec::new(),
                map_name: "de_mirage".to_string(),
                max_rounds: Vec::new(),
                sides: Vec::new(),
                sources: Vec::new(),
                start_date: None,
                tag_ids: Vec::new(),
                team_name: "Astralis".to_string(),
                radar_level: RadarLevel::Upper,
                threshold_z: None,
                players: Vec::new(),
            },
        )
        .unwrap();
        assert_eq!(t_pts[0].x, expected_x * 100.0);
    }

    // FFmpeg custom location validation
    assert_eq!(
        enable_ffmpeg_custom_location_handler(&mut rt, "/missing/ffmpeg".to_string()),
        Err(HandlerError::Code(ErrorCode::FileNotFound))
    );
    rt.existing_paths.insert("/bad/ffmpeg".to_string());
    rt.ffmpeg_versions
        .insert("/bad/ffmpeg".to_string(), "?".to_string());
    assert_eq!(
        enable_ffmpeg_custom_location_handler(&mut rt, "/bad/ffmpeg".to_string()),
        Err(HandlerError::Code(ErrorCode::InvalidFfmpegExecutable))
    );
    let disabled = disable_ffmpeg_custom_location_handler(&mut rt, Some(true)).unwrap();
    assert_eq!(disabled.version, "?");
    assert_eq!(disabled.error_code, None);

    // Initialize video Windows vs Linux behavior
    rt.windows_platform = true;
    let win_init = initialize_video_handler(
        &rt,
        InitializeVideoPayload {
            demo_file_path: "/demos/a.dem".to_string(),
        },
    )
    .unwrap();
    assert!(win_init.hlae_version.is_some());
    assert!(win_init.virtual_dub_version.is_some());

    rt.windows_platform = false;
    let lin_init = initialize_video_handler(
        &rt,
        InitializeVideoPayload {
            demo_file_path: "/demos/a.dem".to_string(),
        },
    )
    .unwrap();
    assert!(lin_init.hlae_version.is_none());
    assert!(lin_init.virtual_dub_version.is_none());
}

#[test]
fn envelope_and_all_channels_dispatch_end_to_end() {
    let mut rt = InMemoryHandlerRuntime::new();

    // Renderer envelope success
    let reply = dispatch_envelope(
        &mut rt,
        ClientChannel::Renderer,
        IdentifiableClientMessage {
            name: "init-application".to_string(),
            payload: None,
            uuid: "u-1".to_string(),
        },
        None,
    )
    .unwrap();
    match reply {
        ServerReplyEnvelope::Reply { payload, uuid } => {
            assert_eq!(uuid, "u-1");
            assert_eq!(payload.unwrap()["isVideoQueuePaused"], json!(false));
        }
        other => panic!("expected Reply, got {other:?}"),
    }

    // Renderer envelope ReplyError with numeric ErrorCode
    let err_reply = dispatch_envelope(
        &mut rt,
        ClientChannel::Renderer,
        IdentifiableClientMessage {
            name: "fetch-match-by-checksum".to_string(),
            payload: Some(json!("nope")),
            uuid: "u-2".to_string(),
        },
        None,
    )
    .unwrap();
    match err_reply {
        ServerReplyEnvelope::ReplyError { payload, uuid } => {
            assert_eq!(uuid, "u-2");
            assert_eq!(payload, ErrorReplyPayload::Code(ErrorCode::MatchNotFound));
        }
        other => panic!("expected ReplyError, got {other:?}"),
    }

    // CLI add video to queue through dispatch_cli_message
    let video_res = dispatch_cli_message(
        &mut rt,
        "cli-add-video-to-queue",
        Some(sample_add_video_json()),
        Some(&HandlerContext {
            client_id: Some("cli-99".to_string()),
        }),
    )
    .unwrap()
    .unwrap();
    assert_eq!(video_res["status"], json!("pending"));
    assert_eq!(video_res["checksum"], json!("abc123"));

    // Main channel dispatch
    assert!(dispatch_main_message(&mut rt, "start-minimized-mode", None)
        .unwrap()
        .is_none());

    // XLSX export push sequences for both match and player handlers
    export_matches_to_xlsx_handler(
        &mut rt,
        ExportMatchesToXlsxPayload::CombinedFile {
            output_file_path: "/out/matches.xlsx".to_string(),
            sheets: MatchSheetsVisibility {
                general: true,
                players: true,
                rounds: true,
                kills: true,
                weapons: true,
                clutches: true,
                players_flashbang_matrix: true,
            },
            checksums: vec!["m1".to_string()],
        },
    )
    .unwrap();
    assert_eq!(
        rt.push_messages.last().unwrap().name,
        ServerPushMessageName::ExportToXlsxSuccess
    );

    export_players_to_xlsx_handler(
        &mut rt,
        ExportPlayersToXlsxPayload::SingleFilePerPlayer {
            output_folder_path: "/out".to_string(),
            sheets: PlayerSheetsVisibility {
                general: true,
                players: true,
                maps: true,
                rounds: true,
                clutch: true,
                utility: true,
                economy: true,
            },
            steam_ids: vec!["76561198000000001".to_string()],
            filters: None,
        },
    )
    .unwrap();
    assert_eq!(
        rt.push_messages.last().unwrap().name,
        ServerPushMessageName::ExportToXlsxSuccess
    );

    // Unknown message returns None from dispatch_envelope (matching server.ts)
    assert!(dispatch_envelope(
        &mut rt,
        ClientChannel::Renderer,
        IdentifiableClientMessage {
            name: "nonexistent-message".to_string(),
            payload: None,
            uuid: "u-3".to_string(),
        },
        None,
    )
    .is_none());

    // Verify renderer dispatch handles tag CRUD round-trip
    let tag_val = dispatch_renderer_message(
        &mut rt,
        "insert-tag",
        Some(json!({ "name": "Clutch", "color": "#ff0000" })),
    )
    .unwrap()
    .unwrap();
    assert_eq!(tag_val["name"], json!("Clutch"));
    let tag_id = tag_val["id"].as_str().unwrap().to_string();
    dispatch_renderer_message(&mut rt, "delete-tag", Some(json!(tag_id))).unwrap();
    assert!(rt.tags.is_empty());
}

#[test]
fn all_13_cli_and_all_113_renderer_routes_dispatch_without_schema_errors() {
    let mut rt = InMemoryHandlerRuntime::new();
    let demo = sample_demo(
        "cs-1",
        "/demos/cs1.dem",
        Game::Cs2,
        DemoSource::Valve,
        DemoType::Gotv,
    );
    rt.demos_by_path.insert("/demos/cs1.dem".to_string(), demo.clone());
    rt.checksums_by_path
        .insert("/demos/cs1.dem".to_string(), "cs-1".to_string());
    rt.matches_by_checksum
        .insert("cs-1".to_string(), json!({ "checksum": "cs-1" }));
    rt.match_checksums.push("cs-1".to_string());
    rt.existing_paths.insert("/bin/ffmpeg".to_string());
    rt.existing_paths.insert("/bin/hlae.exe".to_string());
    rt.tags.push(super::types::Tag {
        id: "t1".to_string(),
        name: "Eco".to_string(),
        color: "#00ff00".to_string(),
    });

    let demo_json = serde_json::to_value(&demo).unwrap();
    let video_json = sample_add_video_json();
    let watch_seq_json = json!({
        "checksum": "cs-1",
        "demoPath": "/demos/cs1.dem",
        "mapName": "de_mirage",
        "game": "CS2",
        "tickrate": 64.0,
        "recordingSystem": "HLAE",
        "recordingOutput": "video",
        "encoderSoftware": "FFmpeg",
        "framerate": 60,
        "width": 1920,
        "height": 1080,
        "closeGameAfterRecording": true,
        "keepRawFilesOnGameError": false,
        "concatenateSequences": true,
        "outputFileName": "clip",
        "ffmpegSettings": video_json["ffmpegSettings"],
        "outputFolderPath": "/videos",
        "sequences": video_json["sequences"],
        "trueView": false
    });
    let download_json = json!({
        "source": "valve",
        "game": "CS2",
        "matchId": "m-1",
        "fileName": "m-1.dem",
        "demoUrl": "https://example.invalid/m-1.dem.bz2",
        "match": {}
    });
    let match_filters_json = json!({
        "demoSources": [],
        "demoTypes": [],
        "games": [],
        "gameModes": [],
        "tagIds": [],
        "maxRounds": []
    });
    let map_payload_json = json!({
        "id": "m1",
        "name": "de_mirage",
        "game": "CS2",
        "posX": -3230.0,
        "posY": 1713.0,
        "thresholdZ": 0.0,
        "scale": 5.0,
        "thumbnailBase64": "",
        "radarBase64": "",
        "lowerRadarBase64": ""
    });
    let map_json = json!({
        "id": "m1",
        "name": "de_mirage",
        "game": "CS2",
        "posX": -3230.0,
        "posY": 1713.0,
        "thresholdZ": 0.0,
        "scale": 5.0,
        "radarSize": 1024
    });
    let cam_payload_json = json!({
        "id": "c1",
        "name": "Mid",
        "game": "CS2",
        "mapName": "de_mirage",
        "x": 0.0,
        "y": 0.0,
        "z": 0.0,
        "pitch": 0.0,
        "yaw": 0.0,
        "comment": "",
        "color": "#ffffff",
        "previewBase64": ""
    });

    // Exercise all 13 CLI routes
    let cli_cases: Vec<(&str, Option<Value>)> = vec![
        ("get-daemon-status", None),
        ("cli-ensure-database-connection", None),
        ("cli-get-database-connection-settings", None),
        (
            "cli-add-demo-paths-to-analyses",
            Some(json!({ "demoPaths": ["/demos/cs1.dem"], "force": true, "analyzePositions": false })),
        ),
        ("cli-add-video-to-queue", Some(video_json.clone())),
        ("cli-pause-video-queue", None),
        ("cli-resume-video-queue", None),
        ("cli-get-video-queue", None),
        ("cli-install-hlae", None),
        ("cli-install-virtual-dub", None),
        ("cli-install-ffmpeg", None),
        ("cli-watch-demo", Some(json!({ "demoPath": "/demos/cs1.dem" }))),
        ("shutdown-daemon", None),
    ];
    assert_eq!(cli_cases.len(), CliClientMessageName::ALL.len());
    for (name, payload) in cli_cases {
        dispatch_cli_message(&mut rt, name, payload, None)
            .unwrap_or_else(|e| panic!("CLI route `{name}` failed: {e}"));
    }

    // Exercise all 113 Renderer routes
    let renderer_cases: Vec<(&str, Option<Value>)> = vec![
        ("init-application", None),
        ("is-cs2-connected-to-server", None),
        ("abort-current-task", None),
        ("get-database-size", None),
        ("optimize-database", Some(json!({ "clearPositions": false, "clearOrphanDemos": false, "clearDemos": false }))),
        ("fetch-matches-table", Some(match_filters_json.clone())),
        ("fetch-match-by-checksum", Some(json!("cs-1"))),
        ("fetch-match-grenades-throw", Some(json!("cs-1"))),
        ("fetch-match-flashbang-matrix-rows", Some(json!("cs-1"))),
        ("fetch-match-duels-matrix-rows", Some(json!("cs-1"))),
        (
            "fetch-match-heatmap-points",
            Some(json!({
                "checksum": "cs-1",
                "event": "kills",
                "rounds": [],
                "sides": [],
                "steamIds": [],
                "teamNames": [],
                "radarLevel": "upper",
                "thresholdZ": null,
                "timeRange": { "startSeconds": 0, "endSeconds": null },
                "plantPhase": null
            })),
        ),
        (
            "fetch-2d-viewer-data",
            Some(json!({ "checksum": "cs-1", "roundNumber": 1, "demoFilePath": "/demos/cs1.dem", "tickrate": 64.0 })),
        ),
        (
            "fetch-map-bomb-damage",
            Some(json!({ "mapName": "de_mirage", "game": "CS2", "networkProtocol": 14000 })),
        ),
        ("update-match-comment", Some(json!({ "checksum": "cs-1", "comment": "gg" }))),
        ("update-player-comment", Some(json!({ "steamId": "76561198000000001", "comment": "wp" }))),
        ("update-round-comment", Some(json!({ "checksum": "cs-1", "number": 1, "comment": "pistol" }))),
        ("update-match-demo-location", Some(json!({ "checksum": "cs-1", "demoFilePath": "/demos/cs1.dem" }))),
        ("initialize-video", Some(json!({ "demoFilePath": "/demos/cs1.dem" }))),
        ("export-match-chat-messages", Some(json!({ "checksum": "cs-1", "filePath": "/tmp/chat.txt" }))),
        ("export-matches-chat-messages", Some(json!({ "outputFolderPath": "/tmp", "checksums": ["cs-1"] }))),
        (
            "fetch-demos-table",
            Some(json!({
                "sources": [],
                "types": [],
                "games": [],
                "tagIds": [],
                "analysisStatus": "all"
            })),
        ),
        ("load-demo-by-path", Some(json!("/demos/cs1.dem"))),
        ("navigate-to-demo-or-match", Some(json!("/demos/cs1.dem"))),
        ("fetch-players-table", Some(json!({ "bans": [], "tagIds": [] }))),
        ("fetch-player-stats", Some(json!({ "steamId": "76561198000000001" }))),
        ("fetch-teams-table", Some(json!({}))),
        ("fetch-team", Some(json!({ "name": "Team A" }))),
        (
            "fetch-team-heatmap-points",
            Some(json!({
                "demoTypes": [],
                "event": "kills",
                "gameModes": [],
                "games": [],
                "mapName": "de_mirage",
                "maxRounds": [],
                "sides": [],
                "sources": [],
                "tagIds": [],
                "teamName": "Team A",
                "radarLevel": "upper",
                "thresholdZ": null,
                "players": []
            })),
        ),
        (
            "fetch-player-heatmap-points",
            Some(json!({
                "steamId": "76561198000000001",
                "event": "shots",
                "games": [],
                "mapName": "de_mirage",
                "demoTypes": [],
                "gameModes": [],
                "maxRounds": [],
                "sides": [],
                "sources": [],
                "radarLevel": "upper",
                "thresholdZ": null,
                "tagIds": []
            })),
        ),
        ("fetch-player-sprays", Some(json!({ "steamId": "76561198000000001" }))),
        ("add-demos-to-analyses", Some(json!([demo_json]))),
        ("remove-demos-from-analyses", Some(json!(["cs-1"]))),
        ("generate-match-positions", Some(json!({ "checksum": "cs-1", "demoPath": "/demos/cs1.dem", "source": "valve" }))),
        ("rename-demo", Some(json!({ "checksum": "cs-1", "name": "renamed.dem" }))),
        ("fetch-ban-stats", None),
        ("add-ignored-steam-account", Some(json!("76561198000000001"))),
        ("delete-ignored-steam-account", Some(json!("76561198000000001"))),
        ("fetch-last-valve-matches", None),
        ("add-download", Some(download_json.clone())),
        ("add-downloads", Some(json!([download_json]))),
        ("abort-download", Some(json!("m-1"))),
        ("abort-downloads", None),
        ("add-download-from-share-code", Some(json!("CSGO-abcde-fghij-klmno-pqrst-uvwxy"))),
        ("update-demos-source", Some(json!({ "checksums": ["cs-1"], "source": "faceit" }))),
        ("update-demos-type", Some(json!({ "checksums": ["cs-1"], "type": "GOTV" }))),
        (
            "export-demo-players-voice",
            Some(json!({ "demoPaths": ["/demos/cs1.dem"], "outputPath": "/tmp", "mode": "split-compact", "steamIds": [] })),
        ),
        ("update-matches-type", Some(json!({ "checksums": ["cs-1"], "type": "GOTV" }))),
        ("update-matches-team-names", Some(json!({ "checksums": ["cs-1"], "teamNameA": "A", "teamNameB": "B" }))),
        ("update-steam-account-name", Some(json!({ "steamId": "76561198000000001", "name": "Hero" }))),
        (
            "export-matches-to-xslx",
            Some(json!({
                "exportEachMatchToSingleFile": false,
                "outputFilePath": "/tmp/m.xlsx",
                "sheets": {
                    "general": true,
                    "players": true,
                    "rounds": true,
                    "kills": true,
                    "weapons": true,
                    "clutches": true,
                    "players-flashbang-matrix": true
                },
                "checksums": ["cs-1"]
            })),
        ),
        ("export-matches-to-json", Some(json!({ "outputFolderPath": "/tmp", "checksums": ["cs-1"], "minify": true }))),
        (
            "export-players-to-xslx",
            Some(json!({
                "exportEachPlayerToSingleFile": false,
                "outputFilePath": "/tmp/p.xlsx",
                "sheets": {
                    "general": true,
                    "players": true,
                    "maps": true,
                    "rounds": true,
                    "clutch": true,
                    "utility": true,
                    "economy": true
                },
                "steamIds": ["76561198000000001"]
            })),
        ),
        ("add-map", Some(map_payload_json.clone())),
        ("update-map", Some(map_payload_json)),
        ("delete-map", Some(map_json)),
        ("reset-maps", Some(json!("CS2"))),
        ("add-camera", Some(cam_payload_json.clone())),
        ("update-camera", Some(cam_payload_json)),
        ("delete-camera", Some(json!("c1"))),
        ("watch-demo", Some(json!({ "demoPath": "/demos/cs1.dem" }))),
        ("start-counter-strike", Some(json!({ "game": "CS2" }))),
        ("watch-player-rounds", Some(json!({ "demoPath": "/demos/cs1.dem", "steamId": "76561198000000001" }))),
        ("watch-player-highlights", Some(json!({ "demoPath": "/demos/cs1.dem", "steamId": "76561198000000001", "perspective": "player" }))),
        ("watch-player-lowlights", Some(json!({ "demoPath": "/demos/cs1.dem", "steamId": "76561198000000001", "perspective": "enemy" }))),
        ("watch-player-as-suspect", Some(json!({ "demoPath": "/demos/cs1.dem", "steamId": "76561198000000001" }))),
        ("add-video-to-queue", Some(video_json)),
        ("resume-video-queue", None),
        ("pause-video-queue", None),
        ("watch-video-sequences", Some(watch_seq_json)),
        ("install-hlae", None),
        ("update-hlae", None),
        ("enable-hlae-custom-location", Some(json!("/bin/hlae.exe"))),
        ("disable-hlae-custom-location", Some(json!(false))),
        ("install-virtual-dub", None),
        ("install-ffmpeg", None),
        ("update-ffmpeg", None),
        ("enable-ffmpeg-custom-location", Some(json!("/bin/ffmpeg"))),
        ("disable-ffmpeg-custom-location", Some(json!(true))),
        ("remove-videos-from-queue", Some(json!(["video-1"]))),
        ("write-base64-file", Some(json!({ "filePath": "/tmp/a.png", "data": "AAAA" }))),
        ("insert-tag", Some(json!({ "name": "Ace", "color": "#ff00ff" }))),
        ("update-tag", Some(json!({ "id": "t1", "name": "Eco2", "color": "#00ff00" }))),
        ("update-checksums-tags", Some(json!({ "checksums": ["cs-1"], "tagIds": ["t1"] }))),
        ("update-players-tags", Some(json!({ "steamIds": ["76561198000000001"], "tagIds": ["t1"] }))),
        ("update-round-tags", Some(json!({ "checksum": "cs-1", "roundNumber": 1, "tagIds": ["t1"] }))),
        ("delete-tag", Some(json!("t1"))),
        ("is-cs-running", None),
        ("reset-tables-state", None),
        ("add-faceit-account", Some(json!("s1mple"))),
        ("fetch-last-faceit-matches", Some(json!("faceit-s1mple"))),
        ("update-current-faceit-account", Some(json!("faceit-s1mple"))),
        ("delete-faceit-account", Some(json!("faceit-s1mple"))),
        ("add-5eplay-account", Some(json!("5edomain"))),
        ("fetch-last-5eplay-matches", Some(json!("5e-5edomain"))),
        ("update-current-5eplay-account", Some(json!("5e-5edomain"))),
        ("delete-5eplay-account", Some(json!("5e-5edomain"))),
        ("add-renown-account", Some(json!("76561198000000001"))),
        ("fetch-last-renown-matches", Some(json!("76561198000000001"))),
        ("update-current-renown-account", Some(json!("76561198000000001"))),
        ("delete-renown-account", Some(json!("76561198000000001"))),
        ("search-event", Some(json!({ "event": "five-kill" }))),
        ("search-players", Some(json!({ "steamIdOrName": "s1mple", "ignoredSteamIds": [] }))),
        ("search-maps", Some(json!({ "name": "de_mirage", "ignoredNames": [] }))),
        ("fetch-last-migrations", None),
        ("fetch-postgresql-version", None),
        ("import-data-from-v2-backup", Some(json!({ "backupFilePath": "/tmp/v2.json", "importComments": true, "importStatuses": true }))),
        ("capture-player-view", Some(json!("CS2"))),
        ("delete-demos", Some(json!([]))),
        ("delete-matches", Some(json!(["cs-1"]))),
        ("connect-database", None),
        ("disconnect-database", None),
        ("delete-embedded-database-data", None),
        ("reset-database", None),
    ];

    assert_eq!(renderer_cases.len(), RendererClientMessageName::ALL.len());
    let mut covered = HashSet::new();
    for (name, payload) in renderer_cases {
        assert!(covered.insert(name), "duplicate test route: {name}");
        dispatch_renderer_message(&mut rt, name, payload)
            .unwrap_or_else(|e| panic!("Renderer route `{name}` failed: {e}"));
    }
    assert_eq!(covered.len(), 113);
}
