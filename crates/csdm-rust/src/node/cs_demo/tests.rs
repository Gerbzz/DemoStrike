// Comprehensive pure-Rust unit tests for `node::cs_demo`.

use super::*;
use crate::node::cs_demo::app_info::{format_log_line, get_app_information, LogLevel, Logger};
use crate::node::cs_demo::boiler::{
    build_boiler_command, extract_steam_id_from_boiler_stdout, map_boiler_exit_code,
    parse_matches_info_bytes, BoilerError,
};
use crate::node::cs_demo::chat_messages::{
    export_match_chat_messages, export_matches_chat_messages, format_chat_message,
    format_chat_messages, parse_chat_message_line, parse_chat_messages_text,
    write_chat_messages_to_file, ParsedChatLine,
};
use crate::node::cs_demo::counter_strike::{
    assert_demo_path_is_valid, assert_players_slots_are_defined, begin_game_launch,
    build_counter_strike_launch_args, build_cs2_vulkan_layer_manifest, build_player_highlights_json,
    build_player_lowlights_json, build_player_rounds_json, classify_counter_strike_exit,
    detect_demo_game_from_bytes, find_steam_app_folder_path_from_vdf,
    generate_player_voices_values, get_cs2_bundled_binary_name, get_game_steam_app,
    is_current_game_launch, parse_reg_query_steam_path, patch_cs2_gameinfo_content,
    patch_cs2_video_vdf, patch_csgo_video_vdf, plan_counter_strike_hlae_launch,
    plan_counter_strike_launch, sanitize_path_from_registry, CounterStrikeError, HlaeLaunchOptions,
    LaunchMode, PlayerFocusId, PlayerHighlightsParams, PlayerPlaybackRound, PlayerRoundsParams,
    StartCounterStrikeOptions, STEAM_LINUX_RUNTIME_SNIPER_APP,
};
use crate::node::cs_demo::crypto_hash::{crc64_ecma_hex, sha256_hex};
use crate::node::cs_demo::demo::{
    build_archive_search_patterns, build_demo_from_header_and_metadata,
    create_decompress_stream_spec, extract_demos_from_archive_with,
    get_demo_checksum_from_file_stats, get_demo_header, get_demo_map_name_from_header,
    get_demo_source, get_demo_type, get_demos_to_extract_from_archive, parse_demo_header_bytes,
    DemoHeader, DemoHeaderSource1, DemoHeaderSource2, MagicValidatingDecompressor,
};
use crate::node::cs_demo::demo_analyzer::{
    build_demo_analyzer_args, build_demo_analyzer_command_string,
    check_analyzer_stderr_for_corruption, player_color_to_string, DemoAnalyzerError,
    DemoAnalyzerOptions,
};
use crate::node::cs_demo::map_geometry::{
    default_map_radar_metas, get_scaled_coordinate_x, get_scaled_coordinate_y,
    is_valid_map_name_for_geometry, lookup_map_geometry_entry, parse_map_geometry_manifest,
    prepare_map_geometry, radar_to_world_xy, world_to_radar, FileChecksumCache, MapGeometryError,
    MapGeometryFetcher, MapRadarMeta, RadarLevel, RadarViewportTransform, WorldPoint,
};
use crate::node::cs_demo::protobuf::{
    CDemoFileHeader, MatchInfoProtobuf, MatchListProtobuf, MatchmakingGc2ServerReserve,
    MatchmakingServerRoundStats, ProtoWriter, TournamentTeam, WatchableMatchInfo,
};
use crate::node::cs_demo::sharecode::{
    decode_match_share_code, encode_match_share_code, is_valid_share_code, MatchShareCodeInfo,
};
use crate::node::cs_demo::types::{
    ArchiveFormat, ChatMessage, Cs2PluginVersion, DemoPlaybackAction, DemoSource, DemoType,
    DisplayMode, ErrorCode, Game, HlaeSettings, Perspective, Platform, PlaybackSettings,
    PlayerColor, SingleStreamArchiveFormat, TeamNumber, ValveMatchResult,
};
use crate::node::cs_demo::valve_match::{
    build_match_name, get_map_name, get_valve_match_from_match_info_protobuf_message,
    parse_valve_match_from_info_bytes, steam_id3_to_steam_id64, update_valve_players_from_steam,
    SteamAccountRecord, SteamAccountResolver, ValveMatchError,
};
use crate::node::cs_demo::vdf::{parse_vdf, stringify_vdf};
use chrono::TimeZone;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

fn temp_test_dir(tag: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("csdm_rust_{tag}_{nanos}"));
    fs::create_dir_all(&dir).unwrap();
    dir
}

// ============================================================================
// 1. Manifest completeness test
// ============================================================================

#[test]
fn ported_source_files_list_is_unique_and_complete() {
    assert_eq!(PORTED_SOURCE_FILES.len(), 106);
    let unique: HashSet<&str> = PORTED_SOURCE_FILES.iter().copied().collect();
    assert_eq!(unique.len(), 106);
    for path in PORTED_SOURCE_FILES {
        assert!(path.ends_with(".ts"), "unexpected path: {path}");
        assert!(
            path.starts_with("rust-candidate/upstream/cs-demo-manager/src/node/"),
            "unexpected prefix: {path}"
        );
    }
}

// ============================================================================
// 2. CS2 / CS:GO launch arguments, VDF/Steam paths, plugins & JSON actions
// ============================================================================

#[test]
fn cs2_launch_args_windows_linux_and_macos() {
    let mut settings = PlaybackSettings::default();
    settings.width = 1920;
    settings.height = 1080;
    settings.display_mode = DisplayMode::Fullscreen;
    settings.launch_parameters = "-console -high".to_string();

    let opts = StartCounterStrikeOptions::for_demo(Game::Cs2, r"C:\demos\match.dem");

    // Windows Fullscreen: includes +exec csdm.cfg, -width, -height, -fullscreen
    let win_plan = plan_counter_strike_launch(
        &opts,
        &settings,
        r"C:\Steam\steamapps\common\Counter-Strike Global Offensive\game\bin\win64\cs2.exe",
        Path::new(r"C:\Users\me\.csdm"),
        4574,
        Platform::Windows,
        true,
        None,
    )
    .unwrap();

    assert_eq!(
        win_plan.launch_parameters,
        vec![
            "-insecure",
            "-novid",
            "+exec",
            "csdm.cfg",
            "+playdemo",
            r#""C:\demos\match.dem""#,
            "-console -high",
            "-width",
            "1920",
            "-height",
            "1080",
            "-fullscreen",
        ]
    );
    assert!(!win_plan.needs_fullscreen_windowed_vdf);
    assert!(win_plan.command.starts_with(r#""C:\Steam\steamapps\common\Counter-Strike Global Offensive\game\bin\win64\cs2.exe" -insecure -novid"#));
    assert_eq!(win_plan.env.get("CSDM_WS_PORT").map(String::as_str), Some("4574"));
    assert_eq!(win_plan.env.get("USRLOCALcsgo"), win_plan.env.get("USRLOCALCSGO"));

    // Windows FullscreenWindowed: omits -width/-height and requests VDF editing
    let mut fsw_opts = opts.clone();
    fsw_opts.display_mode = Some(DisplayMode::FullscreenWindowed);
    let (fsw_args, needs_vdf, _, _) =
        build_counter_strike_launch_args(&fsw_opts, &settings, Platform::Windows, false);
    assert!(needs_vdf);
    assert!(!fsw_args.contains(&"-width".to_string()));
    assert!(!fsw_args.contains(&"-fullscreen".to_string()));
    assert!(!fsw_args.contains(&"+exec".to_string()));

    // Linux Fullscreen: uses SteamLinuxRuntime_sniper --verb=waitforexitandrun, keeps -width/-height, triggers VDF fallback
    let linux_plan = plan_counter_strike_launch(
        &opts,
        &settings,
        "/home/me/.steam/steam/steamapps/common/Counter-Strike Global Offensive/game/cs2.sh",
        Path::new("/home/me/.csdm"),
        4574,
        Platform::Linux,
        false,
        Some("/home/me/.steam/steam/steamapps/common/SteamLinuxRuntime_sniper/_v2-entry-point"),
    )
    .unwrap();
    assert!(linux_plan.needs_fullscreen_windowed_vdf);
    assert!(!linux_plan.launch_parameters.contains(&"-fullscreen".to_string()));
    assert!(linux_plan.launch_parameters.contains(&"-width".to_string()));
    assert!(linux_plan
        .command
        .contains("--verb=waitforexitandrun -- \"/home/me/.steam/steam/steamapps/common/Counter-Strike Global Offensive/game/cs2.sh\""));

    // macOS rejects CS2 with UnsupportedGame
    let mac_err = plan_counter_strike_launch(
        &opts,
        &settings,
        "/Users/me/cs2.sh",
        Path::new("/Users/me/.csdm"),
        4574,
        Platform::MacOs,
        false,
        None,
    )
    .unwrap_err();
    assert_eq!(mac_err.error_code(), ErrorCode::UnsupportedGame);
    assert_eq!(mac_err.game(), Some(Game::Cs2));

    // Spectate mode on CS2 injects +game_alias custom and server cfg
    let mut spec_opts = StartCounterStrikeOptions {
        demo_path: None,
        map: Some("de_mirage".to_string()),
        game: Game::Cs2,
        width: Some(1280),
        height: Some(720),
        display_mode: Some(DisplayMode::Windowed),
        additional_launch_parameters: vec![],
        uninstall_plugin_on_exit: true,
        mode: LaunchMode::Spectate,
        exec_user_cfg: false,
    };
    let spec_plan = plan_counter_strike_launch(
        &spec_opts,
        &PlaybackSettings::default(),
        r"C:\cs2\cs2.exe",
        Path::new(r"C:\csdm"),
        4574,
        Platform::Windows,
        false,
        None,
    )
    .unwrap();
    assert!(spec_plan.launch_parameters.contains(&"+map".to_string()));
    assert!(spec_plan.launch_parameters.contains(&"de_mirage".to_string()));
    assert!(spec_plan.launch_parameters.contains(&"-sw".to_string()));
    assert!(spec_plan.launch_parameters.contains(&"+game_alias custom".to_string()));
    assert!(spec_plan
        .spectate_cfg_content
        .as_deref()
        .unwrap()
        .contains("sv_human_autojoin_team 1"));

    // Spectate mode on CS:GO injects +game_type 3, +game_mode 0, forcespec
    spec_opts.game = Game::Csgo;
    let csgo_spec = plan_counter_strike_launch(
        &spec_opts,
        &PlaybackSettings::default(),
        r"C:\csgo\csgo.exe",
        Path::new(r"C:\csdm"),
        4574,
        Platform::Windows,
        false,
        None,
    )
    .unwrap();
    assert!(csgo_spec.launch_parameters.contains(&"+game_type 3".to_string()));
    assert!(csgo_spec.launch_parameters.contains(&"forcespec".to_string()));
}

#[test]
fn hlae_launch_plan_cs2_and_csgo() {
    let playback = PlaybackSettings::default();
    let hlae_cfg = HlaeSettings {
        config_folder_enabled: true,
        config_folder_path: r"C:\hlae-cfg".to_string(),
        parameters: "-customParam".to_string(),
    };
    let opts = HlaeLaunchOptions {
        game: Game::Cs2,
        demo_path: Some(r"C:\demos\test.dem".to_string()),
        display_mode: Some(DisplayMode::Windowed),
        width: Some(1920),
        height: Some(1080),
        additional_launch_parameters: vec!["-dev".to_string()],
        hlae_parameters: None,
        uninstall_plugin_on_exit: true,
        register_ffmpeg_location: false,
    };

    let plan = plan_counter_strike_hlae_launch(
        &opts,
        &playback,
        &hlae_cfg,
        Path::new(r"C:\Tools\HLAE\HLAE.exe"),
        r"C:\CS2\game\bin\win64\cs2.exe",
        Path::new(r"C:\csdm"),
        4574,
        Platform::Windows,
    )
    .unwrap();

    assert!(plan.command.contains("-customLoader"));
    assert!(plan.command.contains("AfxHookSource2.dll"));
    assert!(plan.command.contains("-programPath \"C:\\CS2\\game\\bin\\win64\\cs2.exe\""));
    assert!(plan.command.contains("-customParam"));
    assert_eq!(plan.env.get("USRLOCALCSGO").map(String::as_str), Some(r"C:\hlae-cfg"));

    // Non-Windows rejects HLAE
    let err = plan_counter_strike_hlae_launch(
        &opts,
        &playback,
        &hlae_cfg,
        Path::new("/opt/hlae"),
        "/opt/cs2.sh",
        Path::new("/home/me/.csdm"),
        4574,
        Platform::Linux,
    )
    .unwrap_err();
    assert!(matches!(err, CounterStrikeError::HlaeWindowsOnly));
}

#[test]
fn vdf_parsing_steam_library_resolution_and_video_config_patching() {
    assert_eq!(
        sanitize_path_from_registry("c:/program files (x86)/steam"),
        r"C:\program files (x86)\steam"
    );

    let reg_output = "\r\nHKEY_CURRENT_USER\\Software\\Valve\\Steam\r\n    SteamPath    REG_SZ    c:/program files (x86)/steam\r\n";
    assert_eq!(
        parse_reg_query_steam_path(reg_output).as_deref(),
        Some(r"C:\program files (x86)\steam")
    );

    let library_vdf = r#"
// Steam libraries
"libraryfolders"
{
    "0"
    {
        "path"      "C:\\Program Files (x86)\\Steam"
        "apps"
        {
            "228980"    "12345"
            "4465480"   "99999"
        }
    }
    "1"
    {
        "path"      "D:\\SteamLibrary"
        "apps"
        {
            "730"       "50000000"
            "1628350"   "400000"
        }
    }
}
"#;

    let cs2_folder =
        find_steam_app_folder_path_from_vdf(library_vdf, get_game_steam_app(Game::Cs2), false)
            .unwrap();
    assert_eq!(
        cs2_folder,
        PathBuf::from(r"D:\SteamLibrary")
            .join("steamapps")
            .join("common")
            .join("Counter-Strike Global Offensive")
    );

    let csgo_folder =
        find_steam_app_folder_path_from_vdf(library_vdf, get_game_steam_app(Game::Csgo), false)
            .unwrap();
    assert_eq!(
        csgo_folder,
        PathBuf::from(r"C:\Program Files (x86)\Steam")
            .join("steamapps")
            .join("common")
            .join("csgo legacy")
    );

    let sniper =
        find_steam_app_folder_path_from_vdf(library_vdf, STEAM_LINUX_RUNTIME_SNIPER_APP, false)
            .unwrap();
    assert!(sniper.ends_with("SteamLinuxRuntime_sniper"));

    // CS2 video config VDF patching preserves unrelated settings & updates resolution/mode
    let base_cs2_vdf = "\"video.cfg\"\n{\n\t\"setting.cpu_level\"\t\t\"2\"\n\t\"setting.fullscreen\"\t\t\"1\"\n}\n";
    let patched_cs2 = patch_cs2_video_vdf(base_cs2_vdf, 2560, 1440).unwrap();
    let reparsed = parse_vdf(&patched_cs2).unwrap();
    let cfg = reparsed.get_object("video.cfg").unwrap();
    assert_eq!(cfg.get_str("setting.cpu_level"), Some("2"));
    assert_eq!(cfg.get_str("setting.fullscreen"), Some("0"));
    assert_eq!(cfg.get_str("setting.nowindowborder"), Some("1"));
    assert_eq!(cfg.get_str("setting.coop_fullscreen"), Some("1"));
    assert_eq!(cfg.get_str("setting.defaultres"), Some("2560"));
    assert_eq!(cfg.get_str("setting.defaultresheight"), Some("1440"));

    // CS:GO video config differs between Windows (fullscreen=0) and Linux (fullscreen=1)
    let csgo_win = parse_vdf(&patch_csgo_video_vdf(None, Platform::Windows).unwrap()).unwrap();
    assert_eq!(
        csgo_win.get_object("VideoConfig").unwrap().get_str("setting.fullscreen"),
        Some("0")
    );
    let csgo_lin = parse_vdf(&patch_csgo_video_vdf(None, Platform::Linux).unwrap()).unwrap();
    assert_eq!(
        csgo_lin.get_object("config").unwrap().get_str("setting.fullscreen"),
        Some("1")
    );
    assert!(!stringify_vdf(&csgo_lin, "\t").is_empty());
}

#[test]
fn demo_path_validation_voices_bitmask_launch_ids_and_plugins() {
    assert!(assert_demo_path_is_valid(r"C:\demos\match_01.dem", Game::Csgo).is_ok());
    assert_eq!(
        assert_demo_path_is_valid(r"C:\demos\a&b.dem", Game::Csgo)
            .unwrap_err()
            .error_code(),
        ErrorCode::InvalidDemoPath
    );
    // CS2 allows &;@^ as long as basic Latin
    assert!(assert_demo_path_is_valid(r"C:\demos\a&b.dem", Game::Cs2).is_ok());
    // Non-ASCII rejected on both
    assert_eq!(
        assert_demo_path_is_valid(r"C:\demos\démo.dem", Game::Cs2)
            .unwrap_err()
            .error_code(),
        ErrorCode::InvalidDemoPath
    );

    let voices = generate_player_voices_values(&[0, 2, 6, 32, 35]);
    assert_eq!(voices.value_low, (1 << 0) | (1 << 2) | (1 << 6));
    assert_eq!(voices.value_high, (1 << 0) | (1 << 3));

    let id1 = begin_game_launch();
    assert!(is_current_game_launch(id1));
    let id2 = begin_game_launch();
    assert!(!is_current_game_launch(id1));
    assert!(is_current_game_launch(id2));

    assert_eq!(
        get_cs2_bundled_binary_name(&Cs2PluginVersion::Latest, Platform::Windows),
        "server.dll"
    );
    assert_eq!(
        get_cs2_bundled_binary_name(&Cs2PluginVersion::V14152, Platform::Linux),
        "libserver_14152.so"
    );

    let manifest = build_cs2_vulkan_layer_manifest(Path::new("/opt/cs2/libcsdm_vulkan_layer.so"));
    assert_eq!(manifest.layer.name, "VK_LAYER_csdm_overlay");
    assert_eq!(
        manifest.layer.enable_environment.get("ENABLE_CSDM_OVERLAY").map(String::as_str),
        Some("1")
    );

    let gi = "SearchPaths\n{\n\t\t\tGame\tcsgo\n}";
    let patched = patch_cs2_gameinfo_content(gi).unwrap();
    assert!(patched.contains("Game\tcsgo/csdm\n\t\t\tGame\tcsgo"));
    assert!(patch_cs2_gameinfo_content(&patched).is_none());

    assert_eq!(
        classify_counter_strike_exit(1, false, 500, "Access is denied", false)
            .unwrap_err()
            .error_code(),
        ErrorCode::AccessDenied
    );
    assert_eq!(
        classify_counter_strike_exit(1, false, 5000, "", false)
            .unwrap_err()
            .error_code(),
        ErrorCode::GameError
    );

    assert_eq!(
        assert_players_slots_are_defined(&[DemoPlaybackAction {
            tick: 100,
            round_number: 1,
            player_slot: Some(0),
            player_steam_id: None,
            opponent_slot: Some(4),
            opponent_steam_id: None,
        }])
        .unwrap_err()
        .error_code(),
        ErrorCode::MissingPlayerSlot
    );
}

#[test]
fn json_actions_highlights_lowlights_and_rounds_match_upstream_snapshots() {
    let cs2_actions = vec![
        DemoPlaybackAction {
            round_number: 1,
            tick: 1000,
            opponent_steam_id: None,
            player_steam_id: None,
            player_slot: Some(4),
            opponent_slot: Some(8),
        },
        DemoPlaybackAction {
            round_number: 1,
            tick: 1400,
            opponent_steam_id: None,
            player_steam_id: None,
            player_slot: Some(4),
            opponent_slot: Some(8),
        },
        DemoPlaybackAction {
            round_number: 1,
            tick: 2000,
            opponent_steam_id: None,
            player_steam_id: None,
            player_slot: Some(4),
            opponent_slot: Some(8),
        },
        DemoPlaybackAction {
            round_number: 2,
            tick: 5000,
            opponent_steam_id: None,
            player_steam_id: None,
            player_slot: Some(4),
            opponent_slot: Some(8),
        },
    ];

    let hl = build_player_highlights_json(&PlayerHighlightsParams {
        demo_path: "cs2-player-highlights.dem",
        game: Game::Cs2,
        tickrate: 64.0,
        tick_count: 32000,
        actions: &cs2_actions,
        perspective: Perspective::Player,
        before_delay_seconds: 2.0,
        next_delay_seconds: 4.0,
        player_voices_enabled: true,
    });
    let seqs = hl.build_sequences();
    assert_eq!(seqs.len(), 1);
    let acts = &seqs[0].actions;
    assert_eq!(acts.len(), 13);
    assert_eq!(acts[0].cmd, "tv_listen_voice_indices -1");
    assert_eq!(acts[0].tick, 96);
    assert_eq!(acts[2].cmd, "demo_gototick 872");
    assert_eq!(acts[2].tick, 96);
    assert_eq!(acts[4].cmd, "spec_player 4");
    assert_eq!(acts[4].tick, 872);
    assert_eq!(acts[6].tick, 1200);
    assert_eq!(acts[8].tick, 1700);
    assert_eq!(acts[9].cmd, "demo_gototick 4872");
    assert_eq!(acts[9].tick, 2256);
    assert_eq!(acts[12].cmd, "disconnect");
    assert_eq!(acts[12].tick, 5256);

    // CS:GO lowlights focuses opponentSteamId when perspective is Player
    let csgo_actions = vec![DemoPlaybackAction {
        round_number: 1,
        tick: 1000,
        opponent_steam_id: Some("fakeOpponentSteamId".to_string()),
        player_steam_id: Some("fakePlayerSteamId".to_string()),
        player_slot: None,
        opponent_slot: None,
    }];
    let ll = build_player_lowlights_json(&PlayerHighlightsParams {
        demo_path: "csgo-low.dem",
        game: Game::Csgo,
        tickrate: 64.0,
        tick_count: 32000,
        actions: &csgo_actions,
        perspective: Perspective::Player,
        before_delay_seconds: 2.0,
        next_delay_seconds: 4.0,
        player_voices_enabled: true,
    });
    let ll_acts = &ll.build_sequences()[0].actions;
    assert_eq!(ll_acts[0].cmd, "voice_enable 1");
    assert_eq!(ll_acts[2].cmd, "spec_lock_to_accountid fakeOpponentSteamId");
    assert_eq!(ll_acts[3].cmd, "spec_player_by_accountid fakeOpponentSteamId");

    // Rounds generator matches upstream snapshot ticks exactly
    let rounds = vec![
        PlayerPlaybackRound {
            number: 1,
            freeze_time_end_tick: 1000,
            tick_end: 5480,
            death_tick: None,
            killer_steam_id: None,
        },
        PlayerPlaybackRound {
            number: 2,
            freeze_time_end_tick: 10880,
            tick_end: 14680,
            death_tick: Some(12800),
            killer_steam_id: None,
        },
        PlayerPlaybackRound {
            number: 3,
            freeze_time_end_tick: 16280,
            tick_end: 19880,
            death_tick: Some(18600),
            killer_steam_id: None,
        },
        PlayerPlaybackRound {
            number: 4,
            freeze_time_end_tick: 21480,
            tick_end: 24680,
            death_tick: None,
            killer_steam_id: None,
        },
    ];
    let rd = build_player_rounds_json(&PlayerRoundsParams {
        tickrate: 64.0,
        demo_path: "cs2-rounds.dem",
        game: Game::Cs2,
        rounds: &rounds,
        player_id: PlayerFocusId::Slot(4),
        before_delay_seconds: 2.0,
        after_delay_seconds: 6.0,
        wait_for_round_end: false,
        player_voices_enabled: true,
    });
    let rd_acts = &rd.build_sequences()[0].actions;
    assert_eq!(rd_acts.len(), 15);
    assert_eq!(rd_acts[2].cmd, "demo_gototick 872");
    assert_eq!(rd_acts[5].cmd, "demo_gototick 10752");
    assert_eq!(rd_acts[5].tick, 5864);
    assert_eq!(rd_acts[8].cmd, "demo_gototick 16152");
    assert_eq!(rd_acts[8].tick, 13184);
    assert_eq!(rd_acts[11].cmd, "demo_gototick 21352");
    assert_eq!(rd_acts[11].tick, 18984);
    assert_eq!(rd_acts[14].cmd, "disconnect");
    assert_eq!(rd_acts[14].tick, 25448);
}

// ============================================================================
// 3. Map radar coordinate projection & map geometry manifest
// ============================================================================

#[test]
fn map_radar_coordinate_projection_roundtrip_and_multilevel_nuke() {
    let metas = default_map_radar_metas();
    let dust2 = metas.iter().find(|m| m.name == "de_dust2").unwrap();
    let nuke = metas.iter().find(|m| m.name == "de_nuke").unwrap();

    // Standard 1024px radar projection on de_dust2
    let world_pt = WorldPoint {
        x: -276.0,
        y: 1039.0,
        z: 64.0,
    };
    let radar = world_to_radar(dust2, 1024.0, world_pt);
    assert!((radar.x - 500.0).abs() < 1e-9);
    assert!((radar.y - 500.0).abs() < 1e-9);
    assert_eq!(radar.level, RadarLevel::Upper);

    // Exact inverse projection roundtrip
    let (rx, ry) = radar_to_world_xy(dust2, 1024.0, radar.x, radar.y);
    assert!((rx - world_pt.x).abs() < 1e-9);
    assert!((ry - world_pt.y).abs() < 1e-9);

    // Scaled thumbnail rendering (e.g. 512px canvas for 1024px radar, or 1024px canvas for 2048px CS2 radar)
    let high_res_mirage =
        MapRadarMeta::new("de_mirage", Game::Cs2, -3230.0, 1713.0, 5.0, 0.0, 2048.0, false);
    let sx = get_scaled_coordinate_x(&high_res_mirage, 1024.0, -730.0);
    let sy = get_scaled_coordinate_y(&high_res_mirage, 1024.0, -787.0);
    assert!((sx - 250.0).abs() < 1e-9);
    assert!((sy - 250.0).abs() < 1e-9);

    // Multi-level de_nuke: A site (z = -300 >= -495) is Upper, B site (z = -700 < -495) is Lower
    let upper_a = world_to_radar(
        nuke,
        1024.0,
        WorldPoint {
            x: 47.0,
            y: -613.0,
            z: -300.0,
        },
    );
    let lower_b = world_to_radar(
        nuke,
        1024.0,
        WorldPoint {
            x: 47.0,
            y: -613.0,
            z: -700.0,
        },
    );
    assert_eq!(upper_a.level, RadarLevel::Upper);
    assert_eq!(lower_b.level, RadarLevel::Lower);

    // Interactive viewport stacks lower radar vertically below upper radar (+radar_size)
    let vp = RadarViewportTransform {
        zoom_scale: 1.0,
        lower_radar_offset_x: 10.0,
        lower_radar_offset_y: 20.0,
        ..Default::default()
    };
    let (ux, uy) = vp.world_to_canvas(
        nuke,
        WorldPoint {
            x: 47.0,
            y: -613.0,
            z: -300.0,
        },
    );
    let (lx, ly) = vp.world_to_canvas(
        nuke,
        WorldPoint {
            x: 47.0,
            y: -613.0,
            z: -700.0,
        },
    );
    assert!((lx - (ux + 10.0)).abs() < 1e-6);
    assert!((ly - (uy + 1024.0 + 20.0)).abs() < 1e-6);
}

#[test]
fn sha256_and_map_geometry_manifest_preparation() {
    // FIPS 180-4 SHA-256 golden test vectors
    assert_eq!(
        sha256_hex(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        sha256_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );

    assert!(is_valid_map_name_for_geometry("de_dust2"));
    assert!(is_valid_map_name_for_geometry("cs_office-v2"));
    assert!(!is_valid_map_name_for_geometry("../evil"));
    assert!(!is_valid_map_name_for_geometry("workshop/1234/de_dust2"));

    let payload = b"FAKE_CS2_TRIANGLE_MESH_DATA";
    let expected_sha = sha256_hex(payload);
    let manifest_json = format!(
        r#"{{"formatVersion":1,"maps":{{"de_dust2":{{"file":"maps/de_dust2.tri","size":{},"sha256":"{}"}}}}}}"#,
        payload.len(),
        expected_sha
    );
    let parsed = parse_map_geometry_manifest(&manifest_json).unwrap();
    assert_eq!(
        lookup_map_geometry_entry(&parsed, "de_dust2").unwrap().sha256,
        expected_sha
    );

    struct MockFetcher {
        manifest: String,
        bytes: Vec<u8>,
    }
    impl MapGeometryFetcher for MockFetcher {
        fn fetch_manifest_json(&self, _url: &str) -> Result<String, MapGeometryError> {
            Ok(self.manifest.clone())
        }
        fn fetch_geometry_bytes(&self, _url: &str) -> Result<Vec<u8>, MapGeometryError> {
            Ok(self.bytes.clone())
        }
    }

    let tmp = temp_test_dir("map_geom");
    let fetcher = MockFetcher {
        manifest: manifest_json,
        bytes: payload.to_vec(),
    };
    let mut cache = FileChecksumCache::new();
    let folder = prepare_map_geometry(&tmp, "de_dust2", Some(&fetcher), &mut cache, SystemTime::now())
        .expect("should download and verify geometry");
    assert!(folder.join("de_dust2.tri").exists());
    assert!(folder.join("manifest.json").exists());
    let _ = fs::remove_dir_all(&tmp);
}

// ============================================================================
// 4. ShareCode, Valve Match protobuf, Demo Header, Checksum, Boiler & Analyzer
// ============================================================================

#[test]
fn valve_sharecode_encode_and_decode_exact_golden_vectors() {
    // Real Valve match snapshot vectors from `get-valve-match-from-match-info-protobuf-message.test.ts.snap`
    let vectors: &[(u64, u64, u32, &str)] = &[
        (
            3_668_142_292_599_833_094,
            3_668_148_000_611_369_297,
            1_331_187_857,
            "CSGO-3MD4K-ShNFS-p3t6a-dxQJH-f9hWA",
        ),
        (
            3_668_529_891_923_460_401,
            3_668_537_425_296_097_309,
            2_104_686_856,
            "CSGO-98ykZ-EJ952-QzetT-kWNp6-Oe2ED",
        ),
        (
            3_189_266_349_767_524_357,
            3_189_280_594_026_561_777,
            1_796_106_830,
            "CSGO-9NCRf-oJYL5-BKKeO-rptnD-My6SA",
        ),
        (
            3_189_864_986_604_208_129,
            3_189_870_870_709_403_769,
            1_988_138_084,
            "CSGO-7AJey-YsQmH-vireS-w7mOm-OijDA",
        ),
    ];

    for &(match_id, reservation_id, tv_port, expected_code) in vectors {
        assert!(is_valid_share_code(expected_code));
        let encoded = encode_match_share_code(match_id, reservation_id, tv_port);
        assert_eq!(encoded, expected_code);

        let decoded = decode_match_share_code(expected_code).unwrap();
        assert_eq!(
            decoded,
            MatchShareCodeInfo {
                match_id,
                reservation_id,
                tv_port: (tv_port & 0xffff) as u16,
            }
        );
    }

    assert!(!is_valid_share_code("INVALID-CODE"));
    assert_eq!(
        decode_match_share_code("CSGO-00000-00000-00000-00000-00000")
            .unwrap_err()
            .error_code(),
        ErrorCode::InvalidShareCode
    );
}

#[test]
fn demo_header_source1_source2_checksum_source_and_map_cleaning() {
    // 1) Synthetic Source 1 (`HL2DEMO`) header
    let mut s1 = vec![0u8; 1072];
    s1[0..7].copy_from_slice(b"HL2DEMO");
    s1[12..16].copy_from_slice(&13839u32.to_le_bytes());
    s1[16..16 + 24].copy_from_slice(b"FACEIT.com EU Match #123");
    s1[276..276 + 9].copy_from_slice(b"GOTV Demo");
    s1[536..536 + 29].copy_from_slice(b"workshop/123456789/de_mirage\0");
    s1[1056..1060].copy_from_slice(&1800.0f32.to_le_bytes());
    s1[1060..1064].copy_from_slice(&115200u32.to_le_bytes());
    s1[1064..1068].copy_from_slice(&57600u32.to_le_bytes());
    s1[1068..1072].copy_from_slice(&400000u32.to_le_bytes());

    assert_eq!(detect_demo_game_from_bytes(&s1).unwrap(), Game::Csgo);
    let h1 = parse_demo_header_bytes(&s1).unwrap();
    assert_eq!(get_demo_map_name_from_header(&h1), "de_mirage");
    assert_eq!(get_demo_source(&h1, "match.dem"), DemoSource::FaceIt);
    assert_eq!(get_demo_type(&h1), DemoType::Gotv);
    let d1 = build_demo_from_header_and_metadata(r"C:\demos\match.dem", &h1, 50_000_000, 1700000000);
    assert_eq!(d1.game, Game::Csgo);
    assert_eq!(d1.file_path, "C:/demos/match.dem");
    assert!((d1.tickrate - 64.0).abs() < 1e-6);
    assert_eq!(d1.checksum, get_demo_checksum_from_file_stats(&h1, 50_000_000));

    // 2) Synthetic Source 2 (`PBDEMS2`) header with `CDemoFileHeader` protobuf
    let proto = CDemoFileHeader {
        demo_file_stamp: "PBDEMS2".to_string(),
        patch_version: 14103,
        server_name: "Valve Counter-Strike 2 eu_west Server".to_string(),
        client_name: "SourceTV Demo".to_string(),
        map_name: "de_mirage_scrimmagemap".to_string(),
        demo_version_name: "valve_demo_2".to_string(),
        demo_version_guid: "8e9d71ab-04a1-4c01-bb61-acfede27c046".to_string(),
        build_num: 10200,
        game: String::new(),
        ..Default::default()
    };
    let proto_bytes = proto.encode();
    let mut s2 = Vec::new();
    s2.extend_from_slice(b"PBDEMS2\0");
    s2.extend_from_slice(&[0u8; 8]); // 8 bytes metadata
    let mut pw = ProtoWriter::new();
    pw.write_varint(1); // DEM_FileHeader
    pw.write_varint(0); // tick
    pw.write_varint(proto_bytes.len() as u64);
    s2.extend_from_slice(&pw.buf);
    s2.extend_from_slice(&proto_bytes);

    assert_eq!(detect_demo_game_from_bytes(&s2).unwrap(), Game::Cs2);
    let h2 = parse_demo_header_bytes(&s2).unwrap();
    assert_eq!(get_demo_map_name_from_header(&h2), "de_mirage");
    assert_eq!(get_demo_source(&h2, "valve_match"), DemoSource::Valve);
    let d2 = build_demo_from_header_and_metadata("/demos/valve.dem", &h2, 123_456, 1710000000);
    assert_eq!(d2.game, Game::Cs2);
    assert_eq!(d2.build_number, 10200);

    // 3) Demo source detection matrix (MatchZy, PerfectWorld, 5EPlay, Esportligaen, POV)
    let mk_s2 = |server: &str| {
        DemoHeader::Source2(DemoHeaderSource2 {
            filestamp: "PBDEMS2".to_string(),
            server_name: server.to_string(),
            client_name: "Player".to_string(),
            map_name: "de_ancient".to_string(),
            network_protocol: 14103,
            build_number: 10000,
            demo_version_guid: "guid".to_string(),
            demo_version_name: "valve_demo_2".to_string(),
            game: "csgo".to_string(),
        })
    };
    assert_eq!(
        get_demo_source(&mk_s2("完美世界 CS2 Server"), "pw_match"),
        DemoSource::PerfectWorld
    );
    assert_eq!(
        get_demo_source(
            &mk_s2("Custom Server"),
            "2024-03-01_21-15-00_42_de_inferno_TeamA_vs_TeamB"
        ),
        DemoSource::MatchZy
    );
    assert_eq!(
        get_demo_source(&mk_s2("China Server"), "g123456-match_de_dust2"),
        DemoSource::FiveEPlay
    );
    assert_eq!(
        get_demo_source(
            &mk_s2("[37980] de_mirage: Trelleborg Marine Systems DK vs. ForeFeit B"),
            "match"
        ),
        DemoSource::Esportligaen
    );
    assert_eq!(get_demo_type(&mk_s2("=[A:1:1887247373:22970]")), DemoType::Pov);
    assert_eq!(get_demo_type(&mk_s2("127.0.0.1:27015")), DemoType::Pov);

    // CRC64 determinism check
    assert_eq!(crc64_ecma_hex("test"), crc64_ecma_hex("test"));
    assert_ne!(crc64_ecma_hex("test"), crc64_ecma_hex("test2"));

    // Verify against real upstream binary fixtures if present on the local machine
    let fixture_s2 = Path::new(
        r"C:\Dev\DemoStrike\rust-candidate\upstream\cs-demo-manager\src\node\demo\fixtures\source_2_2.dem.data",
    );
    if fixture_s2.exists() {
        let header = get_demo_header(fixture_s2).unwrap();
        assert_eq!(header.filestamp(), "PBDEMS2");
        assert_eq!(header.map_name(), "de_dust2");
        assert_eq!(header.client_name(), "SourceTV Demo");
        assert_eq!(header.network_protocol(), 13860);
    }

    let fixture_s1 = Path::new(
        r"C:\Dev\DemoStrike\rust-candidate\upstream\cs-demo-manager\src\node\demo\fixtures\source_1_2.dem.data",
    );
    if fixture_s1.exists() {
        let header = get_demo_header(fixture_s1).unwrap();
        assert_eq!(header.filestamp(), "HL2DEMO");
        assert_eq!(header.map_name(), "de_dust2");
        assert_eq!(header.network_protocol(), 13826);
    }
}

#[test]
fn valve_match_protobuf_decoding_map_bitmask_and_boiler_contract() {
    // Map bitmask Competitive vs Wingman split on 1 << 7
    assert_eq!(get_map_name((1 << 7) << 8 | 8), "de_mirage");
    assert_eq!(get_map_name((1 << 7) << 8 | 10), "de_debris");
    assert_eq!(get_map_name((1 << 1) << 8 | 8), "de_dust2");
    assert_eq!(get_map_name((1 << 15) << 8 | 8), "de_anubis");
    assert_eq!(get_map_name(0), "Unknown");

    assert_eq!(steam_id3_to_steam_id64(1), "76561197960265729");
    assert_eq!(
        build_match_name(3_668_148_000_611_369_297, 1_331_187_857, 273),
        "match730_003668148000611369297_1331187857_273"
    );

    // Build a synthetic CS2 MatchInfo protobuf, encode -> decode -> convert to ValveMatch
    let reserve = MatchmakingGc2ServerReserve {
        account_ids: vec![100, 101, 102, 103, 104, 200, 201, 202, 203, 204],
        game_type: ((1 << 4) << 8) | 8, // de_inferno competitive
        match_id: 3_668_142_292_599_833_094,
        server_version: 1,
        tournament_teams: vec![
            TournamentTeam {
                team_id: 1,
                team_tag: "NAVI".to_string(),
                team_flag: "UA".to_string(),
                team_name: "Natus Vincere".to_string(),
            },
            TournamentTeam {
                team_id: 2,
                team_tag: "FAZE".to_string(),
                team_flag: "EU".to_string(),
                team_name: "FaZe Clan".to_string(),
            },
        ],
    };
    let round1 = MatchmakingServerRoundStats {
        reservationid: 3_668_148_000_611_369_297,
        reservation: Some(reserve),
        map: "http://replay273.valve.net/730/003668148000611369297_1331187857.dem.bz2".to_string(),
        round: 1,
        kills: vec![2, 1, 1, 1, 0, 1, 0, 0, 0, 0],
        assists: vec![0, 1, 0, 0, 0, 0, 0, 0, 0, 0],
        deaths: vec![0, 0, 1, 0, 0, 1, 1, 1, 1, 1],
        scores: vec![4, 3, 2, 2, 0, 2, 0, 0, 0, 0],
        enemy_headshots: vec![1, 1, 0, 0, 0, 1, 0, 0, 0, 0],
        mvps: vec![1, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        team_scores: vec![1, 0],
        match_result: Some(2),
        match_duration: 2601,
        b_switched_teams: false,
        max_rounds: 24,
        ..Default::default()
    };
    let info = MatchInfoProtobuf {
        matchid: 3_668_142_292_599_833_094,
        matchtime: 1_708_111_862,
        watchablematchinfo: Some(WatchableMatchInfo {
            server_ip: 273,
            tv_port: 1_331_187_857,
            ..Default::default()
        }),
        roundstats_legacy: None,
        roundstatsall: vec![round1],
    };

    let bytes = info.encode();
    let mut vm = parse_valve_match_from_info_bytes(&bytes).unwrap();
    assert_eq!(vm.game, Game::Cs2);
    assert_eq!(vm.map_name, "de_inferno");
    assert_eq!(vm.sharecode, "CSGO-3MD4K-ShNFS-p3t6a-dxQJH-f9hWA");
    assert_eq!(vm.team_name_started_ct, "Natus Vincere");
    assert_eq!(vm.team_name_started_t, "FaZe Clan");
    assert_eq!(vm.result, ValveMatchResult::CtWon);
    assert_eq!(vm.players.len(), 10);
    assert_eq!(vm.players[0].start_match_team_number, TeamNumber::Ct);
    assert_eq!(vm.players[5].start_match_team_number, TeamNumber::T);
    assert!(vm.players[0].rounds[0].has_won);
    assert!(!vm.players[5].rounds[0].has_won);

    // Steam player lookup enrichment + Deleted account fallback
    struct MockResolver;
    impl SteamAccountResolver for MockResolver {
        fn fetch_cached_accounts(&self, _ids: &[String]) -> Vec<SteamAccountRecord> {
            vec![]
        }
        fn fetch_remote_accounts(
            &self,
            ids: &[String],
        ) -> Result<Vec<SteamAccountRecord>, ValveMatchError> {
            Ok(vec![SteamAccountRecord {
                steam_id: ids[0].clone(),
                name: "s1mple".to_string(),
                avatar: "https://avatar/1.jpg".to_string(),
            }])
        }
        fn save_accounts(&self, _accounts: &[SteamAccountRecord]) {}
    }
    update_valve_players_from_steam(&mut vm.players, &MockResolver).unwrap();
    assert_eq!(vm.players[0].name, "s1mple");
    assert_eq!(vm.players[1].name, "Deleted account");

    // Verify against real upstream `.dem.info` binary fixture if present
    let real_info = Path::new(
        r"C:\Dev\DemoStrike\rust-candidate\upstream\cs-demo-manager\src\node\valve-match\fixtures\match730_003668313874395824202_1729175012_271.dem.info",
    );
    if real_info.exists() {
        let raw = fs::read(real_info).unwrap();
        let decoded = parse_valve_match_from_info_bytes(&raw).unwrap();
        assert_eq!(decoded.id, "3668142292599833094");
        assert_eq!(decoded.map_name, "de_inferno");
        assert_eq!(decoded.sharecode, "CSGO-3MD4K-ShNFS-p3t6a-dxQJH-f9hWA");
        assert_eq!(decoded.score_team_started_ct, 13);
        assert_eq!(decoded.score_team_started_t, 10);
        assert_eq!(decoded.kill_count, 169);
        assert_eq!(decoded.assist_count, 51);
        assert_eq!(decoded.death_count, 171);
        assert_eq!(decoded.players.len(), 10);
    }

    // Boiler exit codes, stdout STEAMID parsing, and MatchList protobuf roundtrip
    assert!(map_boiler_exit_code(0).is_ok());
    assert_eq!(
        map_boiler_exit_code(2).unwrap_err().error_code(),
        ErrorCode::BoilerInvalidArgs
    );
    assert_eq!(
        map_boiler_exit_code(4).unwrap_err().error_code(),
        ErrorCode::BoilerAlreadyConnected
    );
    assert_eq!(
        map_boiler_exit_code(8).unwrap_err().error_code(),
        ErrorCode::BoilerNoMatchesFound
    );
    assert_eq!(
        map_boiler_exit_code(99).unwrap_err().error_code(),
        ErrorCode::BoilerUnknownError
    );
    assert_eq!(
        extract_steam_id_from_boiler_stdout("Connecting...\nSTEAMID:76561198000000001 \nDone"),
        Some("76561198000000001".to_string())
    );
    let bcmd = build_boiler_command(
        Path::new("/static"),
        Path::new("/app"),
        &["sharecode".to_string()],
        Platform::Windows,
    );
    assert!(bcmd.executable_path.ends_with("boiler-writter.exe"));
    assert_eq!(bcmd.args.len(), 2);

    let list_bytes = MatchListProtobuf {
        msgrequestid: 1,
        accountid: 100,
        servertime: 1_708_111_862,
        matches: vec![info],
    }
    .encode();
    let list_decoded = parse_matches_info_bytes(&list_bytes).unwrap();
    assert_eq!(list_decoded.matches.len(), 1);
    assert_eq!(
        BoilerError::MatchesInfoFileNotFound.error_code(),
        ErrorCode::BoilerMatchesFileNotFound
    );
}

#[test]
fn demo_analyzer_contract_and_archive_extraction() {
    assert_eq!(player_color_to_string(PlayerColor::Yellow), "Yellow");
    assert_eq!(player_color_to_string(PlayerColor::Orange), "Orange");
    assert_eq!(player_color_to_string(PlayerColor::Grey), "Grey");

    let mut opts = DemoAnalyzerOptions::csdm(
        PathBuf::from("/demos/m.dem"),
        PathBuf::from("/out"),
        Path::new("/static"),
        Platform::Linux,
    );
    opts.source = Some(DemoSource::FaceIt);
    opts.analyze_positions = true;
    opts.minify = true;
    opts.map_geometry_folder_path = Some(PathBuf::from("/geom"));

    let args = build_demo_analyzer_args(&opts);
    assert_eq!(
        args,
        vec![
            "-demo-path=/demos/m.dem",
            "-output=/out",
            "-format=csdm",
            "-source=faceit",
            "-positions=true",
            "-minify",
            "-map-geometry-dir=/geom",
        ]
    );
    let cmd = build_demo_analyzer_command_string(&opts);
    assert!(cmd.contains("-map-geometry-dir=\"/geom\""));

    assert!(check_analyzer_stderr_for_corruption("ok").is_ok());
    let corrupt = check_analyzer_stderr_for_corruption("panic: ErrUnexpectedEndOfDemo").unwrap_err();
    assert!(matches!(corrupt, DemoAnalyzerError::CorruptedDemo));
    assert_eq!(corrupt.error_code(), ErrorCode::AnalyzeCorruptedDemo);

    // Archive extraction patterns & corrupted archive leaves no `.tmp`
    assert_eq!(
        build_archive_search_patterns(&[ArchiveFormat::Zip, ArchiveFormat::Zst], true),
        vec!["**/*.zip", "**/*.zst"]
    );
    assert_eq!(
        create_decompress_stream_spec(SingleStreamArchiveFormat::Gz).magic_bytes,
        &[0x1f, 0x8b]
    );

    let tmp = temp_test_dir("archive_corrupt");
    let archive_path = tmp.join("match.dem.zst");
    fs::write(&archive_path, b"not a zstd archive").unwrap();
    let mut queued = HashSet::new();
    let planned = get_demos_to_extract_from_archive(&archive_path, &mut queued).unwrap();
    assert_eq!(planned.len(), 1);
    assert_eq!(
        planned[0].destination_path,
        tmp.join("match.dem").to_string_lossy()
    );
    assert!(extract_demos_from_archive_with(
        &archive_path,
        &planned,
        &MagicValidatingDecompressor,
        None,
    )
    .is_err());
    // Ensure no temp files remain
    let remaining: Vec<String> = fs::read_dir(&tmp)
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(remaining, vec!["match.dem.zst"]);
    let _ = fs::remove_dir_all(&tmp);
}

// ============================================================================
// 5. Chat message parsing & exporting + App info & Logger
// ============================================================================

#[test]
fn chat_message_formatting_parsing_and_file_export() {
    let msgs = vec![
        ChatMessage {
            id: "1".to_string(),
            match_checksum: "abc123".to_string(),
            tick: 1200,
            round_number: 1,
            message: "gl hf!".to_string(),
            sender_is_alive: true,
            sender_side: TeamNumber::Ct,
            sender_steam_id: "76561198000000001".to_string(),
            sender_name: "Alice".to_string(),
        },
        ChatMessage {
            id: "2".to_string(),
            match_checksum: "abc123".to_string(),
            tick: 3400,
            round_number: 1,
            message: "nice shot :D".to_string(),
            sender_is_alive: false,
            sender_side: TeamNumber::T,
            sender_steam_id: "76561198000000002".to_string(),
            sender_name: "Bob".to_string(),
        },
    ];

    assert_eq!(format_chat_message(&msgs[0]), "Alice : gl hf!");
    assert_eq!(format_chat_message(&msgs[1]), "*DEAD* Bob : nice shot :D");

    let transcript = format_chat_messages(&msgs);
    let parsed = parse_chat_messages_text(&transcript);
    assert_eq!(parsed.len(), 2);
    assert_eq!(
        parsed[0],
        ParsedChatLine {
            sender_name: "Alice".to_string(),
            message: "gl hf!".to_string(),
            sender_is_alive: true,
            is_team_chat: false,
            sender_side: TeamNumber::Unassigned,
        }
    );
    assert_eq!(
        parsed[1],
        ParsedChatLine {
            sender_name: "Bob".to_string(),
            message: "nice shot :D".to_string(),
            sender_is_alive: false,
            is_team_chat: false,
            sender_side: TeamNumber::Unassigned,
        }
    );

    // CS2/CS:GO console chat prefixes
    let ct_dead = parse_chat_message_line("*DEAD* [CT] ZywOo : eco next").unwrap();
    assert!(!ct_dead.sender_is_alive);
    assert!(ct_dead.is_team_chat);
    assert_eq!(ct_dead.sender_side, TeamNumber::Ct);
    assert_eq!(ct_dead.sender_name, "ZywOo");
    assert_eq!(ct_dead.message, "eco next");

    let t_team = parse_chat_message_line("(Terrorist) ropz : rush B").unwrap();
    assert!(t_team.sender_is_alive);
    assert!(t_team.is_team_chat);
    assert_eq!(t_team.sender_side, TeamNumber::T);
    assert_eq!(t_team.sender_name, "ropz");
    assert_eq!(t_team.message, "rush B");

    let spec = parse_chat_message_line("*SPEC* Coach : pause").unwrap();
    assert!(!spec.sender_is_alive);
    assert_eq!(spec.sender_side, TeamNumber::Spectator);

    // File export + steamId filtering
    let tmp = temp_test_dir("chat_export");
    let out_file = tmp.join("chat.txt");
    assert!(!write_chat_messages_to_file(&[], &out_file).unwrap());
    assert!(!out_file.exists());

    let filter = vec!["76561198000000002".to_string()];
    let wrote = export_match_chat_messages(
        "abc123",
        &out_file,
        Some(&msgs),
        Some(&filter),
        |_, _| unreachable!(),
    )
    .unwrap();
    assert!(wrote);
    assert_eq!(fs::read_to_string(&out_file).unwrap(), "*DEAD* Bob : nice shot :D");

    let batch_ok = export_matches_chat_messages(
        &["m1".to_string(), "m2".to_string()],
        &tmp,
        None,
        |cs, _| if cs == "m1" { msgs.clone() } else { vec![] },
    )
    .unwrap();
    assert!(batch_ok);
    assert!(tmp.join("messages-m1.txt").exists());
    assert!(!tmp.join("messages-m2.txt").exists());
    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn app_info_and_logger_rotation() {
    let info = get_app_information();
    assert!(!info.platform.is_empty());
    assert!(!info.arch.is_empty());

    let ts = chrono::Utc.with_ymd_and_hms(2025, 5, 1, 12, 30, 0).unwrap();
    assert_eq!(
        format_log_line(ts, LogLevel::Warn, "server", "disk low"),
        "2025-05-01T12:30:00.000Z | WARN | server | disk low\n"
    );

    let tmp = temp_test_dir("logger");
    let logger = Logger::new(&tmp, "cli", false).with_max_size_bytes(64);
    logger.debug("ignored when non-verbose").unwrap();
    assert!(!logger.get_log_file_path().exists());

    logger.log("first entry that is reasonably long").unwrap();
    let content1 = fs::read_to_string(logger.get_log_file_path()).unwrap();
    assert!(content1.contains("| LOG | cli | first entry"));

    // Writing more than 64 bytes triggers automatic clear-before-append on the next write
    logger.warn("second entry pushing over threshold").unwrap();
    logger.error("third entry after rotation").unwrap();
    let content2 = fs::read_to_string(logger.get_log_file_path()).unwrap();
    assert!(content2.contains("third entry after rotation"));
    assert!(!content2.contains("first entry"));

    logger.clear().unwrap();
    assert_eq!(fs::read_to_string(logger.get_log_file_path()).unwrap(), "");
    let _ = fs::remove_dir_all(&tmp);
}
