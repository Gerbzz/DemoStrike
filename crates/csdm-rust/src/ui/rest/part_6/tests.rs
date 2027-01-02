//! Unit tests covering `ui_rest_part_6` (`ui/hooks`, `ui/left-bar`, `ui/shared`).

use super::*;
use chrono::{TimeZone, Utc};
use serde_json::json;
use std::collections::{BTreeMap, HashSet};

struct MockWsClient {
    sent: Vec<WebSocketMessage>,
    responses: Vec<Result<serde_json::Value, Part6Error>>,
}

impl MockWsClient {
    fn new(responses: Vec<Result<serde_json::Value, Part6Error>>) -> Self {
        Self {
            sent: Vec::new(),
            responses,
        }
    }
}

impl WebSocketClient for MockWsClient {
    fn send(&mut self, message: WebSocketMessage) -> Result<serde_json::Value, Part6Error> {
        self.sent.push(message);
        if self.responses.is_empty() {
            Ok(serde_json::Value::Null)
        } else {
            self.responses.remove(0)
        }
    }
}

fn sample_map(radar_size: f64, lower_radar_file_path: Option<String>) -> MapInfo {
    MapInfo {
        id: "map-1".to_string(),
        name: "de_nuke".to_string(),
        game: Game::Cs2,
        pos_x: -3453.0,
        pos_y: 2887.0,
        threshold_z: -495.0,
        scale: 7.0,
        radar_size,
        radar_file_path: Some("/radars/de_nuke.png".to_string()),
        lower_radar_file_path,
        thumbnail_file_path: None,
    }
}

fn sample_css_store() -> CssVariableStore {
    let mut store = CssVariableStore::new("light");
    store.set_variable("--gray-800", " #1f2937 ");
    store.set_variable("--gray-300", "#d1d5db");
    store.set_variable("--gray-75", "#f9fafb");
    store.set_variable("--red-700", "#b91c1c");
    store.set_variable("--green-700", "#15803d");
    store.set_variable("--color-green-500", "#22c55e");
    store.set_variable("--color-red-500", "#ef4444");
    store.set_variable("--color-orange-500", "#f97316");
    store.set_variable("--color-ct", "#378ef0");
    store.set_variable("--color-terro", "#f29423");
    store
}

#[test]
fn manifest_contains_exact_69_unique_paths() {
    assert_eq!(ported_source_count(), 69);
    let unique: HashSet<&str> = PORTED_SOURCE_FILES.iter().copied().collect();
    assert_eq!(unique.len(), 69);
}

#[test]
fn player_initials_match_upstream_test_suite() {
    assert_eq!(get_player_initials("jujukeukeu"), "JU");
    assert_eq!(get_player_initials("Nz0s"), "NZ");
    assert_eq!(get_player_initials("Tapz_Silver"), "TS");
    assert_eq!(get_player_initials("bb aost"), "BA");
    assert_eq!(get_player_initials("the.big.boss"), "TB");
    assert_eq!(get_player_initials("-_Elo_-"), "EL");
    assert_eq!(get_player_initials("★ Groen ★"), "GR");
    assert_eq!(get_player_initials("x"), "X");
    assert_eq!(get_player_initials("Šimon"), "ŠI");
    assert_eq!(get_player_initials("王者归来"), "王者");
    assert_eq!(get_player_initials("e\u{0301}lan"), "E\u{0301}L");
    assert_eq!(get_player_initials(""), "");
    assert_eq!(get_player_initials("-_-"), "");
    assert_eq!(get_player_initials("★★★"), "");
}

#[test]
fn shared_colors_timer_urls_ids_and_ranks() {
    assert_eq!(hex_to_rgb("#378ef0").unwrap(), [55, 142, 240]);
    assert!(hex_to_rgb("378ef0").is_err());
    assert_eq!(hex_to_rgba("#ff0080", 0.5).unwrap(), "rgba(255, 0, 128, 0.5)");
    assert_eq!(
        get_color_at_percentage([0, 0, 0], [100, 200, 50], 50.0),
        "rgb(50,100,25)"
    );
    assert_eq!(format_milliseconds_to_timer(-5), "00:00");
    assert_eq!(format_milliseconds_to_timer(80_837), "01:20");
    assert_eq!(format_milliseconds_to_timer(46_500), "00:46");
    assert_eq!(format_milliseconds_to_timer(3_661_000), "01:01");
    assert_eq!(
        build_player_steam_profile_url("76561198000000001"),
        "https://steamcommunity.com/profiles/76561198000000001"
    );
    assert_eq!(ROOT_ELEMENT_ID, "root");
    assert_eq!(APP_ELEMENT_ID, "app");
    assert_eq!(SETTINGS_ELEMENT_ID, "settings");
    assert_eq!(CAMERA_FORM_ELEMENT_ID, "camera-form");
    assert_eq!(get_game_name(Game::Csgo), "CS:GO");
    assert_eq!(get_game_name(Game::Cs2), "CS2");
    assert_eq!(get_game_name(Game::Cs2Lt), "CS2 Limited Test");
    assert_eq!(get_premier_rank_tier(-1000), 0);
    assert_eq!(get_premier_rank_tier(4_999), 0);
    assert_eq!(get_premier_rank_tier(5_000), 1);
    assert_eq!(get_premier_rank_tier(29_999), 5);
    assert_eq!(get_premier_rank_tier(35_000), 6);
}

#[test]
fn playback_error_messages_include_platform_and_game_hints() {
    let linux_msg = get_playback_error_message_from_error_code(
        ErrorCode::CounterStrikeExecutableNotFound,
        Some(Game::Csgo),
        PlatformInfo::linux(),
    );
    assert!(linux_msg.paragraphs.iter().any(|p| p.contains("Flatpak")));
    assert!(linux_msg.paragraphs.iter().any(|p| p.contains("CS:GO")));
    assert_eq!(linux_msg.links.len(), 2);

    let win_raw = get_playback_error_message_from_error_code(
        ErrorCode::RawFilesNotFound,
        Some(Game::Cs2),
        PlatformInfo::windows(),
    );
    assert!(
        win_raw
            .paragraphs
            .iter()
            .any(|p| p.contains("Controlled folder access"))
    );

    let hlae = get_playback_error_message_from_error_code(
        ErrorCode::HlaeError,
        None,
        PlatformInfo::windows(),
    );
    assert!(hlae.is_hlae_error_component);
}

#[test]
fn heatmap_renderer_and_inert_registry_and_image_helpers() {
    let mut renderer = HeatmapRenderer::new(64, 64);
    let mut grad = BTreeMap::new();
    grad.insert("0.0".to_string(), "#0000ff".to_string());
    grad.insert("1.0".to_string(), "#ff0000".to_string());
    renderer
        .set_gradient(&grad)
        .set_radius(6, 4)
        .set_alpha(0.8)
        .set_points(vec![(32.0, 32.0, 1.0)])
        .draw();
    let center_idx = (32 * 64 + 32) * 4;
    assert_eq!(renderer.pixels()[center_idx], 255);
    assert_eq!(renderer.pixels()[center_idx + 2], 0);
    assert!(renderer.pixels()[center_idx + 3] > 0);
    assert_eq!(renderer.pixels()[0 + 3], 0);

    let mut inert = InertRegistry::new();
    inert.make_element_inert(APP_ELEMENT_ID, "settings");
    inert.make_element_inert(APP_ELEMENT_ID, "dialog");
    assert!(inert.is_inert(APP_ELEMENT_ID));
    assert_eq!(inert.owner_count(APP_ELEMENT_ID), 2);
    inert.make_element_non_inert(APP_ELEMENT_ID, "settings");
    assert!(inert.is_inert(APP_ELEMENT_ID));
    inert.make_element_non_inert(APP_ELEMENT_ID, "dialog");
    assert!(!inert.is_inert(APP_ELEMENT_ID));
    inert.make_element_inert(APP_ELEMENT_ID, "fullscreen");
    inert.reset_element_inert(APP_ELEMENT_ID);
    assert!(!inert.is_inert(APP_ELEMENT_ID));

    let img = load_image_from_file_path("/tmp/radar.png", 1234).unwrap();
    assert_eq!(img.src, "file:///tmp/radar.png?timestamp=1234");
    let resized = resize_image_from_file_path("/tmp/a.png", 800, 400, 200, |_| Ok(b"PNG".to_vec())).unwrap();
    assert_eq!((resized.width, resized.height), (200, 100));
    assert_eq!(resized.data_url, "data:image/png;base64,UE5H");
}

#[test]
fn chart_hooks_lifecycle_colors_and_pie_sorting() {
    let store = sample_css_store();
    let colors = use_chart_colors(&store);
    assert_eq!(colors.label_text_color, "#1f2937");
    assert_eq!(colors.team_a, "#dfbf00");
    assert_eq!(colors.team_b, "#6767ec");

    let mut match_pie = use_match_result_pie(
        &store,
        MatchResultPieOptions {
            won: 12.0,
            lost: 5.0,
            tie: 2.0,
        },
    );
    assert!(match_pie.get_chart_instance().is_err());
    match_pie.mount();
    let data = &match_pie.get_chart_instance().unwrap().series[0].data;
    assert_eq!(data[0].name, "tie");
    assert_eq!(data[1].name, "lost");
    assert_eq!(data[2].name, "won");
    assert!(format_match_result_tooltip(MatchResultKind::Won, 12.0, 63.0).contains("Won"));
    assert_eq!(format_match_result_label(MatchResultKind::Tie, 11.0), "Tie\n11%");

    let mut zoom_chart = ChartHookState::new(ChartOption {
        zoom_enabled: true,
        zoom_lock: true,
        ..ChartOption::default()
    });
    zoom_chart.mount();
    zoom_chart.handle_resize();
    zoom_chart.handle_key_down(true);
    assert!(!zoom_chart.option.zoom_lock);
    zoom_chart.handle_key_up();
    assert!(zoom_chart.option.zoom_lock);
    assert_eq!(zoom_chart.resize_count, 1);
    zoom_chart.dispose();
    assert!(zoom_chart.get_chart_instance().is_err());

    let team_pie = use_team_side_pie(
        &store,
        &TeamSidePieOptions {
            value_ct: 8.0,
            value_t: 5.0,
            tooltip_ct: "CT rounds won".to_string(),
            tooltip_t: "T rounds won".to_string(),
        },
    );
    assert_eq!(team_pie.option.series[0].data[0].color, "#378ef0");
    assert_eq!(team_pie.option.series[0].data[1].color, "#f29423");
    assert!(
        format_team_side_tooltip(
            TeamSideKey::Ct,
            &TeamSidePieOptions {
                value_ct: 8.0,
                value_t: 5.0,
                tooltip_ct: "CT rounds won".to_string(),
                tooltip_t: "T rounds won".to_string(),
            },
            8.0,
            62.0
        )
        .contains("CT rounds won")
    );
}

#[test]
fn canvas_hooks_zoom_pan_lower_level_death_cross_and_map_loop() {
    let map = sample_map(2048.0, Some("/radars/de_nuke_lower.png".to_string()));
    let mut canvas = InteractiveMapCanvasState::new(map.clone(), 0.0, 0.0);
    canvas.set_wrapper(1024.0, 1024.0, 1.0);
    assert!((canvas.scale - 0.5).abs() < 1e-6);
    assert_eq!(canvas.get_scaled_radar_size(), 1024.0);
    // 2048px radar scales base-1024 sizes consistently
    assert_eq!(canvas.zoomed_size(10.0), 10.0);

    let upper_y = canvas.zoomed_to_radar_y(0.0, -100.0);
    let lower_y = canvas.zoomed_to_radar_y(0.0, -700.0);
    assert!(lower_y > upper_y);

    let death = draw_player_death(
        &canvas,
        &DrawPlayerDeathParams {
            x: 0.0,
            y: 0.0,
            z: -100.0,
            side: TeamNumber::Ct,
            color: None,
        },
    );
    assert_eq!(death.stroke_style, "#378ef07f");
    assert_eq!(death.line_width, 4.0);
    assert_ne!(death.paths[0].start, death.paths[0].end);

    canvas.on_mouse_event(CanvasMouseEventType::MouseDown, 100.0, 100.0);
    canvas.on_mouse_event(CanvasMouseEventType::MouseMove, 200.0, 150.0);
    canvas.on_mouse_event(CanvasMouseEventType::MouseUp, 200.0, 150.0);
    canvas.on_wheel(-128.0);
    assert!(canvas.scale > 0.5);
    canvas.reset_zoom();
    assert!((canvas.world_origin_x).abs() < 1e-6);

    let mut map_canvas = MapCanvasState::new(map, Game::Cs2, MapCanvasMode::Both);
    map_canvas.interactive_canvas.set_wrapper(1024.0, 1024.0, 1.0);
    map_canvas
        .load_radar_images(99, |_, _, lvl| match lvl {
            RadarLevel::Upper => Some("/upper.png".to_string()),
            RadarLevel::Lower => Some("/lower.png".to_string()),
        })
        .unwrap();
    map_canvas.start_animation();
    let cmds = map_canvas.render_frame();
    assert_eq!(cmds.len(), 2);
    assert_eq!(cmds[1].y, cmds[0].y + cmds[0].size);
    map_canvas.on_blur();
    assert!(map_canvas.render_frame().is_empty());
    map_canvas.on_focus();
    assert_eq!(map_canvas.render_frame().len(), 2);

    // Drag suppresses click; plain down+up triggers click
    map_canvas.on_mouse_down();
    map_canvas.on_mouse_move();
    assert!(!map_canvas.on_mouse_up());
    map_canvas.on_mouse_down();
    assert!(map_canvas.on_mouse_up());
}

#[test]
fn navigation_focus_blocker_and_outside_click_hooks() {
    assert_eq!(navigate_to_match("abc123", None).path, "/matches/abc123");
    assert_eq!(
        navigate_to_match_player("abc123", "7656119").path,
        "/matches/abc123/players/7656119"
    );
    assert_eq!(navigate_to_player("7656119").path, "/players/7656119");
    assert_eq!(navigate_to_team("NAVI").path, "/teams/NAVI");
    assert_eq!(
        navigate_to_demo("C:/demos/a b.dem", None).path,
        "/demos/C%3A%2Fdemos%2Fa%20b.dem"
    );

    let mut blocker = NavigationBlockerState::new(true);
    assert!(!blocker.attempt_navigate("/matches"));
    assert_eq!(blocker.status, NavigationBlockerStatus::Blocked);
    assert_eq!(blocker.proceed().as_deref(), Some("/matches"));
    blocker.set_blocked(false);
    assert!(blocker.attempt_navigate("/demos"));

    let mut focus = FocusLastActiveElementState::new();
    focus.update_element(Some("btn-play".to_string()));
    assert!(focus.focus_element());
    assert_eq!(focus.flush_idle_focus().as_deref(), Some("btn-play"));
    assert!(!focus.focus_element());

    let outside = OutsideClickState::new(Some("modal".to_string()));
    assert!(!outside.should_trigger("child", |c, t| c == "modal" && t == "child"));
    let mut fired = false;
    outside.handle_click("body", |c, t| c == t, |_| fired = true);
    assert!(fired);
}

#[test]
fn formatting_css_subscription_and_translation_hooks() {
    assert_eq!(format_boolean_human(true, LocaleKind::English), "Yes");
    assert_eq!(format_boolean_human(false, LocaleKind::French), "Non");

    let mut store = sample_css_store();
    let mut sub = CssVariableSubscription::subscribe(&store, "--gray-800");
    assert_eq!(sub.snapshot, "#1f2937");
    assert!(!sub.sync(&store));
    store.set_variable("--gray-800", "#f3f4f6");
    assert!(store.set_theme_class("dark"));
    assert!(sub.sync(&store));
    assert_eq!(sub.snapshot, "#f3f4f6");

    let dt = Utc.with_ymd_and_hms(2025, 6, 15, 14, 5, 9).unwrap();
    let custom = UiDateSettings {
        locale: "en-US".to_string(),
        date_format: Some("yyyy-MM-dd HH:mm:ss".to_string()),
        date_timezone: Some("+02:00".to_string()),
    };
    let ok = format_date_with_settings(dt, &custom);
    assert!(!ok.used_fallback);
    assert_eq!(ok.formatted, "2025-06-15 16:05:09");

    let bad = UiDateSettings {
        locale: "en-US".to_string(),
        date_format: Some("INVALID".to_string()),
        date_timezone: None,
    };
    let fb = format_date_with_settings(dt, &bad);
    assert!(fb.used_fallback);
    assert!(fb.warning.is_some());

    assert_eq!(format_money(16000.0, "en-US"), "$16,000");
    assert_eq!(
        format_time_to_damage(None, "en-US", FormatTimeToDamageOptions::default()),
        "-"
    );
    assert_eq!(
        format_time_to_damage(Some(425.2), "en-US", FormatTimeToDamageOptions::default()),
        "425 ms"
    );
    assert_eq!(use_game_options(true).len(), 3);
    assert_eq!(use_game_options(false).len(), 2);
    assert_eq!(get_game_mode_translation(GameMode::Premier), "Premier");
    assert_eq!(get_game_mode_translation(GameMode::GunGameBomb), "Arms Race Bomb");
    assert_eq!(get_rank_name(CompetitiveRank::GlobalElite), "The Global Elite");
    assert_eq!(get_rank_name(CompetitiveRank::Unknown), "Not ranked");
    assert_eq!(get_rank_tier_name(0), "Not ranked");
    assert_eq!(get_rank_tier_name(4), "Tier 4");
    assert_eq!(seconds_to_formatted_minutes(60.0, MinuteUnitDisplay::Long), "1 minute");
    assert_eq!(seconds_to_formatted_minutes(180.0, MinuteUnitDisplay::Short), "3 min");
    assert_eq!(translate_economy_ban(EconomyBan::Probation), "Probation");
    assert_eq!(translate_team_number(TeamNumber::Spectator), "SPEC");
    assert!(unix_timestamp_to_humanized_date(1_700_000_000, "en-US").is_some());
}

#[test]
fn action_hooks_counter_strike_export_and_demo_analysis_classification() {
    let missing: Option<&mut MockWsClient> = None;
    assert_eq!(
        require_web_socket_client(missing).err(),
        Some(Part6Error::WebSocketClientNotInitialized)
    );

    assert!(is_counter_strike_startable(Game::Csgo, PlatformInfo::macos()));
    assert!(!is_counter_strike_startable(Game::Cs2, PlatformInfo::macos()));
    assert!(is_video_generation_available(Game::Csgo, PlatformInfo::macos()));
    assert!(!is_video_generation_available(Game::Cs2, PlatformInfo::macos()));

    let mut ws = MockWsClient::new(vec![Ok(json!(true)), Ok(json!(false))]);
    assert!(is_kill_cs_required(&mut ws).unwrap());

    let mut copied = String::new();
    let toast = copy_to_clipboard("STEAM_1:0:123", |v| {
        copied = v.to_string();
        Ok(())
    })
    .unwrap();
    assert_eq!(copied, "STEAM_1:0:123");
    assert_eq!(toast.kind, ToastKind::Success);

    let mut ws_export = MockWsClient::new(vec![Ok(json!(true))]);
    let exported = export_match_chat_messages(
        &mut ws_export,
        ExportChatMessagesRequest {
            checksum: "chk1".to_string(),
            messages: None,
            steam_ids: None,
        },
        |_| SaveDialogReturnValue {
            canceled: false,
            file_path: Some("C:/out/messages-chk1.txt".to_string()),
        },
    )
    .unwrap();
    assert_eq!(exported.kind, ToastKind::Success);
    assert_eq!(
        exported.reveal_file_path.as_deref(),
        Some("C:/out/messages-chk1.txt")
    );

    let canceled = export_match_chat_messages(
        &mut ws_export,
        ExportChatMessagesRequest {
            checksum: "chk2".to_string(),
            messages: None,
            steam_ids: None,
        },
        |_| SaveDialogReturnValue {
            canceled: true,
            file_path: None,
        },
    );
    assert!(canceled.is_none());

    let mut path_state = PathExistsState::new("/demos/a.dem");
    path_state.refresh(|p| p.ends_with(".dem"));
    assert!(path_state.exists);

    let demos = vec![
        DemoSummary {
            checksum: "ok1".to_string(),
            file_path: "/ok1.dem".to_string(),
            game: Game::Cs2,
            source: DemoSource::Valve,
            demo_type: DemoType::Gotv,
        },
        DemoSummary {
            checksum: "bad_pov".to_string(),
            file_path: "/pov.dem".to_string(),
            game: Game::Cs2,
            source: DemoSource::Valve,
            demo_type: DemoType::Pov,
        },
        DemoSummary {
            checksum: "in_prog".to_string(),
            file_path: "/prog.dem".to_string(),
            game: Game::Cs2,
            source: DemoSource::FaceIt,
            demo_type: DemoType::Gotv,
        },
        DemoSummary {
            checksum: "in_db".to_string(),
            file_path: "/db.dem".to_string(),
            game: Game::Csgo,
            source: DemoSource::Esea,
            demo_type: DemoType::Gotv,
        },
    ];
    let mut ws_analyze = MockWsClient::new(vec![]);
    let outcome = process_demos_to_analyze(
        &mut ws_analyze,
        &demos,
        &["in_db".to_string()],
        |c| c == "in_prog",
    )
    .unwrap();
    match outcome {
        AnalyzeSelectionOutcome::ConfirmationRequired(props) => {
            assert_eq!(props.analyzable_demos.len(), 1);
            assert_eq!(props.demos_source_not_supported_count, 1);
            assert_eq!(props.demos_analyses_in_progress_count, 1);
            assert_eq!(props.demos_already_in_database.len(), 1);
        }
        AnalyzeSelectionOutcome::Submitted { .. } => panic!("expected confirmation dialog"),
    }

    let mut ws_update = MockWsClient::new(vec![Ok(json!(null))]);
    let updated = update_demo_location(&mut ws_update, "chk1", |_| OpenDialogReturnValue {
        canceled: false,
        file_paths: vec!["C:/demos/new.dem".to_string()],
    })
    .unwrap()
    .unwrap();
    assert_eq!(updated.0, "C:/demos/new.dem");
    assert_eq!(updated.1.checksum, "chk1");
}

#[test]
fn left_bar_routing_badges_bans_reset_and_settings_shortcut() {
    let mut bans = BansLinkState::new("/matches");
    bans.on_new_banned_accounts(&["1".to_string(), "2".to_string()]);
    // Navigating between non-ban pages preserves count
    bans.on_location_change("/demos");
    assert_eq!(bans.count, 2);
    bans.on_location_change("/ban");
    assert_eq!(bans.count, 2);
    // Leaving /ban resets count to 0
    bans.on_location_change("/players");
    assert_eq!(bans.count, 0);

    let analyses = vec![
        AnalysisEntry {
            checksum: "a1".to_string(),
            status: AnalysisStatus::Pending,
        },
        AnalysisEntry {
            checksum: "a2".to_string(),
            status: AnalysisStatus::InsertSuccess,
        },
        AnalysisEntry {
            checksum: "a3".to_string(),
            status: AnalysisStatus::Analyzing,
        },
    ];
    let videos = vec![
        VideoEntry {
            id: "v1".to_string(),
            status: VideoStatus::Recording,
        },
        VideoEntry {
            id: "v2".to_string(),
            status: VideoStatus::Success,
        },
        VideoEntry {
            id: "v3".to_string(),
            status: VideoStatus::Error,
        },
    ];
    assert_eq!(pending_analyses_badge(&analyses).number, 2);
    assert_eq!(pending_downloads_badge(4).number, 4);
    assert_eq!(pending_videos_badge(&videos).number, 1);

    assert!(pinned_player_context_menu("   ").is_none());
    assert_eq!(
        pinned_player_context_menu("7656119").unwrap().steam_id,
        "7656119"
    );

    let win_settings = build_settings_button(PlatformInfo::windows());
    let mac_settings = build_settings_button(PlatformInfo::macos());
    assert_eq!(win_settings.shortcut, "CTRL+,");
    assert_eq!(mac_settings.shortcut, "⌘+,");

    let bar = build_left_bar(&LeftBarInput {
        current_pathname: "/matches/abc123",
        pinned_player_steam_id: "7656119",
        pending_download_count: 3,
        analyses: &analyses,
        videos: &videos,
        bans_state: &bans,
        platform: PlatformInfo::windows(),
    });
    assert_eq!(bar.width_px, 60);
    assert_eq!(bar.entries.len(), 12);
    assert!(matches!(bar.entries[1], LeftBarEntry::Separator));
    if let LeftBarEntry::Link(matches_link) = &bar.entries[2] {
        assert!(matches_link.is_active);
        assert_eq!(matches_link.text_color_class, "text-gray-900");
        assert_eq!(matches_link.tooltip.placement, TooltipPlacement::Right);
    } else {
        panic!("expected matches link at index 2");
    }
}
