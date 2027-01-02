//! Unit tests for `ui_rest_part_3` covering manifest, reducers, store, keyboard, routes, WS, and view models.

use std::cell::Cell;
use std::collections::{BTreeMap, HashSet};
use std::rc::Rc;

use chrono::NaiveDate;

use super::*;

fn sample_match(checksum: &str, name: &str, map_name: &str, banned_count: u32) -> MatchTable {
    MatchTable {
        checksum: checksum.to_string(),
        game: Game::Cs2,
        assist_count: 4,
        demo_file_path: format!("C:/demos/{name}.dem"),
        kill_count: 20,
        death_count: 15,
        collateral_kill_count: 1,
        name: name.to_string(),
        map_name: map_name.to_string(),
        source: DemoSource::Valve,
        demo_type: DemoType::GOTV,
        client_name: "client".to_string(),
        duration: 2150.0,
        tick_count: 137_600,
        tickrate: 64.0,
        frame_rate: 63.6,
        server_name: "Valve CS2 EU".to_string(),
        analyze_date: format!("2025-01-01T00:00:0{}.000Z", checksum.len() % 10),
        game_mode: GameMode::Competitive,
        is_ranked: true,
        comment: String::new(),
        tag_ids: vec!["tag-1".to_string()],
        share_code: format!("CSGO-{checksum}"),
        date: "2025-01-01T00:00:00.000Z".to_string(),
        banned_player_count: banned_count,
        team_a_name: "Team Alpha".to_string(),
        team_b_name: "Team Bravo".to_string(),
        team_a_score: 13,
        team_b_score: 9,
        five_kill_count: 0,
        four_kill_count: 1,
        three_kill_count: 2,
        hltv_rating2: 1.24,
        players: vec![MatchTablePlayer {
            steam_id: "76561198000000001".to_string(),
            name: "PlayerOne".to_string(),
            team_name: "Team Alpha".to_string(),
        }],
    }
}

fn sample_demo(checksum: &str, with_valve_match: bool) -> Demo {
    let valve_match = if with_valve_match {
        Some(ValveMatch {
            id: "vm-1".to_string(),
            demo_checksum: Some(checksum.to_string()),
            name: "Valve Match".to_string(),
            game: Game::Cs2,
            map_name: "de_mirage".to_string(),
            date: "2025-01-02T12:00:00.000Z".to_string(),
            duration_in_seconds: 2400,
            score_team_started_ct: 13,
            score_team_started_t: 10,
            result: ValveMatchResult::CtWon,
            team_name_started_ct: "CT".to_string(),
            team_name_started_t: "T".to_string(),
            kill_count: 90,
            assist_count: 20,
            death_count: 85,
            players: vec![
                ValvePlayer {
                    steam_id: "1".to_string(),
                    name: "Low".to_string(),
                    score: 18,
                    ..ValvePlayer::default()
                },
                ValvePlayer {
                    steam_id: "2".to_string(),
                    name: "Mvp".to_string(),
                    score: 62,
                    ..ValvePlayer::default()
                },
            ],
            demo_url: "https://example.invalid/demo.dem.bz2".to_string(),
            sharecode: "CSGO-VALVE-SHARE".to_string(),
            download_status: DownloadStatus::Downloaded,
            protobuf_bytes: vec![1, 2, 3],
        })
    } else {
        None
    };

    Demo {
        checksum: checksum.to_string(),
        game: Game::Cs2,
        file_path: format!("C:/demos/{checksum}.dem"),
        name: "My Demo".to_string(),
        source: DemoSource::Valve,
        demo_type: DemoType::GOTV,
        date: "2025-01-02T12:00:00.000Z".to_string(),
        network_protocol: 13900,
        build_number: 10000,
        server_name: "Valve EU".to_string(),
        client_name: "Client".to_string(),
        tick_count: 100_000,
        tickrate: 64.0,
        frame_rate: 63.7,
        duration: 1562.5,
        map_name: "de_mirage".to_string(),
        comment: "nice ace".to_string(),
        share_code: "CSGO-DEMO-1".to_string(),
        tag_ids: vec!["t1".to_string()],
        valve_match,
        analyze_date: Some("2025-01-03T00:00:00.000Z".to_string()),
    }
}

fn sample_columns() -> Vec<MatchColumnDef> {
    vec![
        MatchColumnDef {
            id: "mapName".to_string(),
            header_text: "Map".to_string(),
            width: 120,
            visible: true,
            allow_hiding: false,
            allow_sort: true,
        },
        MatchColumnDef {
            id: "serverName".to_string(),
            header_text: "Server".to_string(),
            width: 180,
            visible: true,
            allow_hiding: true,
            allow_sort: true,
        },
        MatchColumnDef {
            id: "clientName".to_string(),
            header_text: "Client".to_string(),
            width: 150,
            visible: false,
            allow_hiding: true,
            allow_sort: false,
        },
    ]
}

#[test]
fn manifest_contains_69_unique_files() {
    assert_eq!(ported_source_count(), 69);
    let set: HashSet<&str> = PORTED_SOURCE_FILES.iter().copied().collect();
    assert_eq!(set.len(), 69);
}

#[test]
fn keyboard_shortcuts_and_event_guards() {
    assert_eq!(modifier_key(true), "⌘");
    assert_eq!(modifier_key(false), "CTRL");
    assert_eq!(SHOW_COMMENT_KEY, "C");

    let mut mac_select_all = KeyboardEventData::new("A");
    mac_select_all.meta_key = true;
    assert!(is_select_all_keyboard_event(&mac_select_all, true));
    assert!(!is_select_all_keyboard_event(&mac_select_all, false));
    assert!(has_modifier_key(&mac_select_all));
    assert!(should_prevent_default_keydown(&mac_select_all, true));

    mac_select_all.target = EventTargetKind::Input;
    assert!(!should_prevent_default_keydown(&mac_select_all, true));
    assert!(is_editable_target(EventTargetKind::TextArea));
    assert!(is_editable_target(EventTargetKind::ContentEditable));
    assert!(!is_editable_target(EventTargetKind::NonEditableElement));
    assert!(!is_editable_target(EventTargetKind::None));

    let plain = KeyboardEventData::new("a");
    assert!(!has_modifier_key(&plain));
    assert!(!is_select_all_keyboard_event(&plain, false));
}

#[test]
fn routes_paths_and_router_tree() {
    let encoded = build_demo_path("C:/My Demos/match #1.dem");
    assert_eq!(encoded, "/demos/C%3A%2FMy%20Demos%2Fmatch%20%231.dem");
    assert_eq!(
        decode_uri_component("C%3A%2FMy%20Demos%2Fmatch%20%231.dem").unwrap(),
        "C:/My Demos/match #1.dem"
    );
    assert_eq!(build_match_path("abc"), "/matches/abc");
    assert_eq!(build_match_rounds_path("abc"), "/matches/abc/rounds");
    assert_eq!(build_match_round_path("abc", 12), "/matches/abc/rounds/12");
    assert_eq!(build_match_player_path("abc", "7656"), "/matches/abc/players/7656");
    assert_eq!(build_match_2d_viewer_round_path("abc", 3), "/matches/abc/viewer-2d/3");
    assert_eq!(build_match_video_path("abc"), "/matches/abc/video");
    assert_eq!(build_player_matches_path("7656"), "/players/7656/matches");
    assert_eq!(build_pending_download_path(), "/downloads/pending");
    assert_eq!(build_team_path("Vitality"), "/teams/Vitality");

    let router = build_app_router();
    assert_eq!(router.error_element, Some(RouteElement::ErrorBoundary));
    let flat = flatten_routes(&router);
    assert!(flat.iter().any(|r| r.full_path == "/matches/:checksum/duels/opening-duels-map"));
    assert!(flat.iter().any(|r| r.full_path == "/demos/:path" && r.element == RouteElement::DemoLoader));
    assert!(flat.iter().any(|r| r.full_path == "/downloads/5eplay"));
    assert!(flat.iter().any(|r| r.full_path == "/pinned-player"));
}

#[test]
fn error_boundary_and_renderer_shell() {
    let info = AppInformation {
        app_version: "3.12.0".to_string(),
        platform: "win32".to_string(),
        arch: "x64".to_string(),
        os_version: "10.0.22631".to_string(),
        electron_version: "31.0.0".to_string(),
        chrome_version: "126.0.0".to_string(),
    };
    let data = format_error_data(None, Some("boom"), &serde_json::json!({"a": 1}));
    assert_eq!(data, "boom");
    let vm = build_error_boundary_view_model(&info, data);
    assert_eq!(vm.buttons.len(), 5);
    assert!(vm.issue_url.starts_with(GITHUB_NEW_ISSUE_URL));
    assert!(vm.issue_url.contains("template=bug_report.yml"));
    assert!(vm.issue_url.contains("3.12.0"));
    assert_eq!(vm.reset_inert_element_id, APP_ELEMENT_ID);

    let mut shell = RendererShellState::bootstrap(ThemeName::Light);
    assert!(!shell.dark_class_enabled);
    assert_eq!(shell.document_title, DOCUMENT_TITLE);
    assert_eq!(shell.root_element_id, ROOT_ELEMENT_ID);
    shell.record_error(create_error_report("fail", None, "in App", false));
    assert_eq!(shell.error_logs.len(), 1);
    assert!(RendererShellState::bootstrap(ThemeName::Dark).dark_class_enabled);
}

#[test]
fn websocket_client_queue_flush_replies_and_listeners() {
    let mut ws = WebSocketClient::new(4574);
    assert_eq!(ws.url(), "ws://localhost:4574?process=renderer");
    assert!(!ws.is_connected());

    // Send before connect -> queued.
    let pre_uuid = ws
        .send(WsClientMessage::new(MSG_FETCH_MATCHES_TABLE, None))
        .unwrap();
    assert_eq!(ws.queued_count(), 1);
    assert!(ws.drain_outbound_wire().is_empty());

    // Connect -> flushes queue with fresh UUID and cleans stale handler.
    let flushed = ws.on_connect().unwrap();
    assert!(ws.is_connected());
    assert_eq!(ws.queued_count(), 0);
    assert_eq!(flushed.len(), 1);
    assert_ne!(flushed[0], pre_uuid);
    assert_eq!(ws.pending_reply_count(), 1);
    let wire = ws.drain_outbound_wire();
    assert_eq!(wire.len(), 1);

    // Reply resolves handler.
    let reply_json = serde_json::json!({
        "name": SHARED_MSG_REPLY,
        "uuid": flushed[0],
        "payload": [1, 2, 3]
    })
    .to_string();
    assert_eq!(
        ws.on_message(&reply_json),
        WsMessageEffect::Reply(ReplyOutcome::Resolved {
            uuid: flushed[0].clone(),
            payload: serde_json::json!([1, 2, 3]),
        })
    );
    assert_eq!(ws.pending_reply_count(), 0);

    // Reply error rejects handler.
    let err_uuid = ws.send(WsClientMessage::new(MSG_RENAME_DEMO, None)).unwrap();
    let err_json = serde_json::json!({
        "name": SHARED_MSG_REPLY_ERROR,
        "uuid": err_uuid,
        "payload": 507
    })
    .to_string();
    assert_eq!(
        ws.on_message(&err_json),
        WsMessageEffect::Reply(ReplyOutcome::Rejected {
            uuid: err_uuid,
            error: serde_json::json!(507),
        })
    );

    // Listeners on/off/push/remove_all.
    let l1 = ws.on(PUSH_TEAM_NAMES_UPDATED);
    let l2 = ws.on(PUSH_TEAM_NAMES_UPDATED);
    assert_eq!(ws.listener_count(PUSH_TEAM_NAMES_UPDATED), 2);
    ws.off(PUSH_TEAM_NAMES_UPDATED, l1);
    let push_json = serde_json::json!({
        "name": PUSH_TEAM_NAMES_UPDATED,
        "payload": 3
    })
    .to_string();
    assert_eq!(
        ws.on_message(&push_json),
        WsMessageEffect::Push(vec![PushDispatch {
            listener_id: l2.0,
            message_name: PUSH_TEAM_NAMES_UPDATED.to_string(),
            payload: serde_json::json!(3),
        }])
    );
    ws.remove_all_event_listeners(PUSH_TEAM_NAMES_UPDATED);
    assert_eq!(ws.listener_count(PUSH_TEAM_NAMES_UPDATED), 0);

    // Invalid JSON and missing UUID are logged and ignored.
    assert!(matches!(ws.on_message("not-json"), WsMessageEffect::Ignored { .. }));
    assert!(matches!(
        ws.on_message(r#"{"name":"reply","payload":null}"#),
        WsMessageEffect::Ignored { .. }
    ));

    ws.on_disconnect();
    assert!(!ws.is_connected());
    assert_eq!(ws.connection_error_count(), 1);
    ws.on_error("socket reset");
    assert!(ws.reconnect_attempts() >= 3);
}

#[test]
fn matches_reducer_transitions_and_selectors() {
    let m1 = sample_match("chk1", "Alpha", "de_inferno", 0);
    let m2 = sample_match("chk22", "Beta", "de_nuke", 1);

    let mut state = MatchesState::initial();
    assert_eq!(select_matches_status(&state), Status::Idle);
    assert!(!select_matches_loaded(&state));

    state = matches_reducer(state, &MatchesAction::FetchMatchesStart);
    assert_eq!(state.status, Status::Loading);

    state = matches_reducer(
        state,
        &MatchesAction::FetchMatchesSuccess {
            matches: vec![m1.clone(), m2.clone()],
        },
    );
    assert!(select_matches_loaded(&state));
    assert_eq!(select_matches(&state).len(), 2);

    state = matches_reducer(
        state,
        &MatchesAction::SelectedMatchesChanged {
            selected_checksums: vec!["chk1".to_string(), "chk22".to_string()],
        },
    );
    assert_eq!(select_selected_match_checksums(&state).len(), 2);
    assert_eq!(select_selected_matches(&state).len(), 2);

    state = matches_reducer(
        state,
        &MatchesAction::FuzzySearchTextChanged {
            text: "nuke".to_string(),
        },
    );
    assert_eq!(select_fuzzy_search_text(&state), "nuke");

    state = matches_reducer(
        state,
        &MatchesAction::CommentUpdated {
            checksum: "chk1".to_string(),
            comment: "gg wp".to_string(),
        },
    );
    assert_eq!(state.entities[0].comment, "gg wp");

    state = matches_reducer(
        state,
        &MatchesAction::DemoRenamed {
            checksum: "chk1".to_string(),
            name: "Renamed".to_string(),
        },
    );
    assert_eq!(state.entities[0].name, "Renamed");

    state = matches_reducer(
        state,
        &MatchesAction::UpdateMatchDemoLocationSuccess {
            checksum: "chk1".to_string(),
            demo_file_path: "D:/new.dem".to_string(),
        },
    );
    assert_eq!(state.entities[0].demo_file_path, "D:/new.dem");

    let mut team_updates: TeamNamesPerChecksum = BTreeMap::new();
    team_updates.insert(
        "chk1".to_string(),
        TeamNames {
            team_name_a: "New A".to_string(),
            team_name_b: "New B".to_string(),
        },
    );
    state = matches_reducer(state, &MatchesAction::TeamNamesUpdated(team_updates));
    assert_eq!(state.entities[0].team_a_name, "New A");
    assert_eq!(state.entities[0].team_b_name, "New B");

    state = matches_reducer(
        state,
        &MatchesAction::MatchesTypeUpdated {
            checksums: vec!["chk1".to_string()],
            demo_type: DemoType::POV,
        },
    );
    assert_eq!(state.entities[0].demo_type, DemoType::POV);

    state = matches_reducer(
        state,
        &MatchesAction::DemosSourceUpdated {
            checksums: vec!["chk22".to_string()],
            source: DemoSource::FaceIt,
        },
    );
    assert_eq!(state.entities[1].source, DemoSource::FaceIt);

    // Upstream quirk preserved: `some(a => a.demoChecksum !== m.checksum)` keeps `chk22` when
    // payload contains only `chk1`, and removes `chk1`.
    state = matches_reducer(
        state,
        &MatchesAction::DemosAddedToAnalyses(vec![AnalysisRef {
            demo_checksum: "chk1".to_string(),
        }]),
    );
    assert_eq!(state.entities.len(), 1);
    assert_eq!(state.entities[0].checksum, "chk22");

    // Re-insert match and test delete prunes selection.
    state = matches_reducer(state, &MatchesAction::InsertMatchSuccess(Box::new(m1)));
    assert_eq!(state.entities.len(), 2);
    state = matches_reducer(
        state,
        &MatchesAction::DeleteMatchesSuccess {
            deleted_checksums: vec!["chk1".to_string()],
        },
    );
    assert_eq!(state.entities.len(), 1);
    assert_eq!(state.selected_checksums, vec!["chk22".to_string()]);

    state = matches_reducer(state, &MatchesAction::TagDeleted);
    assert_eq!(state, MatchesState::initial());
}

#[test]
fn matches_filters_and_fetch_payload() {
    let mut settings = default_matches_settings();
    assert!(!compute_active_matches_filters(&settings).has_active_filter);

    settings.start_date = Some("2025-01-01".to_string());
    settings.end_date = Some("2025-01-31".to_string());
    settings.demo_sources = vec![DemoSource::FaceIt];
    let active = compute_active_matches_filters(&settings);
    assert!(active.has_active_filter);
    assert!(active.has_active_sources_filter);
    assert!(!active.has_active_games_filter);

    // Explicit `Some(None)` clears date; `None` keeps existing date.
    let opts = FetchMatchesOptions {
        start_date: Some(None),
        ranking: Some(RankingFilter::Ranked),
        ..FetchMatchesOptions::default()
    };
    let plan = create_fetch_matches_plan(&settings, Some(&opts));
    assert_eq!(plan.payload.start_date, None);
    assert_eq!(plan.payload.end_date.as_deref(), Some("2025-01-31"));
    assert_eq!(plan.payload.ranking, RankingFilter::Ranked);
    assert_eq!(plan.message_name, MSG_FETCH_MATCHES_TABLE);

    let period_opts = matches_filter_change_to_options(MatchesFilterChange::Period(Some(DateRange {
        from: NaiveDate::from_ymd_opt(2025, 3, 1),
        to: NaiveDate::from_ymd_opt(2025, 3, 15),
    })));
    assert_eq!(period_opts.start_date, Some(Some("2025-03-01".to_string())));
    assert_eq!(period_opts.end_date, Some(Some("2025-03-15".to_string())));
}

#[test]
fn matches_table_context_menu_status_bar_and_dialogs() {
    let m1 = sample_match("chk1", "First Match", "de_inferno", 0);
    let m2 = sample_match("chk22", "Second Match", "de_mirage", 2);

    let missing_ctx = MatchesTableContext::default();
    assert_eq!(
        require_matches_table(&missing_ctx),
        Err(Part3Error::MissingMatchesTableContext)
    );

    let mut state = MatchesState {
        status: Status::Success,
        entities: vec![m1.clone(), m2.clone()],
        selected_checksums: vec!["chk1".to_string(), "chk22".to_string()],
        fuzzy_search_text: String::new(),
    };
    let provider = build_matches_table_provider_view_model("76561198000000001", &state, sample_columns(), true);
    assert!(provider.is_comment_widget_visible);
    assert_eq!(provider.table.get_row_count(), 2);
    assert_eq!(provider.table.get_hideable_columns().len(), 2);
    assert!(!provider.table.is_column_visible("clientName"));

    let mut table = provider.table;
    let status_bar = build_matches_table_status_bar_view_model(&table);
    assert_eq!(status_bar.match_count.text, "2 matches");
    assert_eq!(status_bar.selected_match_count.text, "2 matches selected");
    assert_eq!(status_bar.cheater_indicator.text, "1 match with a cheater");

    // Keyboard shortcuts differ between Mac and Win/Linux for Rename.
    let f2 = KeyboardEventData::new("F2");
    let enter = KeyboardEventData::new("Enter");
    assert!(matches!(
        handle_matches_table_keydown(&f2, &table, false),
        MatchesTableKeyAction::OpenRenameDialog { .. }
    ));
    assert!(matches!(
        handle_matches_table_keydown(&enter, &table, true),
        MatchesTableKeyAction::OpenRenameDialog { .. }
    ));
    assert!(matches!(
        handle_matches_table_keydown(&KeyboardEventData::new("t"), &table, false),
        MatchesTableKeyAction::OpenTagsDialog { .. }
    ));
    assert!(matches!(
        handle_matches_table_keydown(&KeyboardEventData::new("Backspace"), &table, false),
        MatchesTableKeyAction::OpenDeleteDialog { .. }
    ));
    assert_eq!(
        handle_matches_table_keydown(&KeyboardEventData::new("c"), &table, false),
        MatchesTableKeyAction::DelegateToCommentWidget
    );

    // Fuzzy search updates table and action.
    let action = on_fuzzy_search_text_change(&mut table, "mirage");
    assert_eq!(
        action,
        MatchesAction::FuzzySearchTextChanged {
            text: "mirage".to_string()
        }
    );
    assert_eq!(table.get_row_count(), 1);
    state = matches_reducer(state, &action);

    let bar = build_matches_action_bar(&state, &table, &default_matches_settings());
    assert!(bar.details_button.is_some());
    assert!(bar.watch_button.is_some());
    assert!(bar.reveal_button.is_some());
    assert!(!bar.fuzzy_search_input.disabled);

    let selected_rows = table.get_selected_rows();
    let menu = build_match_context_menu_view_model(&selected_rows, &table.get_row_ids(), false).unwrap();
    assert!(menu.items.iter().any(|i| matches!(i, MatchContextMenuItem::Watch { .. })));
    assert!(menu.items.iter().any(|i| matches!(i, MatchContextMenuItem::Comment { disabled: false })));

    // CS2 is not startable on macOS -> Watch item omitted.
    let mac_menu = build_match_context_menu_view_model(&selected_rows, &table.get_row_ids(), true).unwrap();
    assert!(!mac_menu.items.iter().any(|i| matches!(i, MatchContextMenuItem::Watch { .. })));

    // No matches view model.
    table.set_fuzzy_search_text("nonexistent");
    let page = build_matches_page_view_model(
        &table,
        Status::Success,
        &compute_active_matches_filters(&default_matches_settings()),
        "nonexistent",
    );
    assert!(matches!(
        page.table,
        MatchesTableViewModel::Empty(NoMatchesViewModel { filtered: true, .. })
    ));

    // Dialogs.
    let rename = build_rename_match_dialog(&[m1.clone()]).unwrap();
    assert_eq!(rename.checksum, "chk1");
    let tags = build_matches_tags_dialog(&[m1.clone(), m2.clone()]);
    assert_eq!(tags.checksums, vec!["chk1", "chk22"]);
    assert_eq!(tags.default_tag_ids, vec!["tag-1", "tag-1"]);

    let mut dialog = UpdateTeamNamesDialogState::new(&[m1, m2]);
    assert_eq!(dialog.team_name_a, "Team Alpha");
    assert!(!dialog.is_updating());
    let req = dialog.start_submit().unwrap();
    assert_eq!(req.message_name, MSG_UPDATE_MATCHES_TEAM_NAMES);
    assert!(dialog.start_submit().is_none());
    assert!(dialog.block_navigation());
    assert!(!dialog.close_on_esc_pressed());
    dialog.on_progress(1);
    assert_eq!(
        dialog.progress_message().as_deref(),
        Some("Updating team names of match 1 out of 2.")
    );
    dialog.on_error(ErrorCode::DuplicateTeamName);
    assert_eq!(dialog.status, Status::Error);
    assert_eq!(dialog.error, "The team names must be different.");
    assert_eq!(dialog.cancel(), MSG_ABORT_CURRENT_TASK);
    assert_eq!(dialog.status, Status::Idle);
    assert_eq!(format_team_names_updated_toast(1), "The match has been updated");
    assert_eq!(format_team_names_updated_toast(3), "3 matches have been updated");
}

#[test]
fn demo_reducer_selectors_and_views() {
    let mut state = DemoState::initial();
    assert_eq!(state.status, Status::Loading);
    assert_eq!(select_current_demo(&state), Err(Part3Error::DemoNotDefined));
    assert_eq!(select_selected_player(&state), Err(Part3Error::NoPlayerSelected));

    let demo = sample_demo("d1", true);
    state = demo_reducer(state, &DemoAction::LoadDemoSuccess(Box::new(demo.clone())));
    assert_eq!(state.status, Status::Success);
    assert_eq!(select_selected_player(&state).unwrap().name, "Mvp");

    // Cross-slice patches.
    state = demo_reducer(
        state,
        &DemoAction::InsertMatchSuccess(InsertedMatchPatch {
            checksum: "d1".to_string(),
            comment: Some("updated".to_string()),
            ..InsertedMatchPatch::default()
        }),
    );
    assert_eq!(select_current_demo(&state).unwrap().comment, "updated");

    // View models.
    let view = build_demo_view(&state, false, &["d1".to_string()]).unwrap();
    assert!(matches!(view, DemoViewVariant::WithValveMatch(_)));
    let info = build_demo_information(
        &demo,
        "/maps/de_mirage.png",
        "Jan 2, 2025",
        "26:02",
        "Valve",
        Some("Jan 3, 2025".to_string()),
    );
    assert_eq!(info.framerate.value, "64");
    assert_eq!(info.path.copy_value(), Some("C:/demos/d1.dem"));

    assert!(on_demo_name_blur("d1", "Old", "   ").is_none());
    assert!(on_demo_name_blur("d1", "Old", "Old").is_none());
    assert_eq!(
        on_demo_name_blur("d1", "Old", "New").unwrap().name,
        "New"
    );
    assert!(on_demo_comment_blur("d1", "same", "same").is_none());
    assert!(on_demo_comment_blur("d1", "same", "diff").is_some());

    let siblings = vec!["a.dem".to_string(), "b.dem".to_string(), "c.dem".to_string()];
    let prev = build_previous_demo_link(Some("b.dem"), &siblings, true).unwrap();
    assert_eq!(prev.to, "/demos/a.dem");
    assert_eq!(prev.tooltip, "Previous demo (⌘+←)");
    let next = build_next_demo_link(Some("b.dem"), &siblings, false).unwrap();
    assert_eq!(next.to, "/demos/c.dem");
    assert_eq!(next.tooltip, "Next demo (CTRL+→)");
    assert_eq!(
        build_next_demo_link(None, &siblings, false),
        Err(Part3Error::CurrentDemoPathNotFound)
    );

    // Unsupported source on CS2LT.
    let mut unsupported = sample_demo("d2", false);
    unsupported.game = Game::Cs2Lt;
    unsupported.source = DemoSource::Renown;
    assert!(matches!(
        build_demo_match_status(&unsupported, false, &[]),
        DemoMatchStatusViewModel::UnsupportedSource { .. }
    ));

    // Loader states.
    let (decoded, req) = resolve_demo_loader_fetch_path("C%3A%2Fdemos%2Fd1.dem", &state).unwrap();
    assert_eq!(decoded, "C:/demos/d1.dem");
    assert_eq!(req, None);
    let err_state = demo_reducer(
        state.clone(),
        &DemoAction::LoadDemoError {
            error_code: ErrorCode::DemoNotFound,
        },
    );
    assert!(matches!(
        build_demo_loader_view("C:/demos/x.dem", Some("chk-x"), &err_state),
        DemoLoaderViewModel::UpdateLocation { .. }
    ));

    // Deleting current demo resets demo + status + selectedPlayer.
    let after_del = demo_reducer(
        state,
        &DemoAction::DeleteDemosSuccess {
            deleted_file_paths: vec!["C:/demos/d1.dem".to_string()],
        },
    );
    assert!(after_del.demo.is_none());
    assert!(after_del.selected_player.is_none());
    assert_eq!(after_del.status, Status::Loading);
}

#[test]
fn store_root_state_cross_slice_and_subscriptions() {
    assert_eq!(ROOT_SLICE_KEYS.len(), 19);
    let mut store = AppStore::new();
    assert!(!store.middleware().serializable_check);
    assert_eq!(store.middleware().immutable_check_warn_after_ms, 200);

    let hits = Rc::new(Cell::new(0u32));
    let hits_cb = Rc::clone(&hits);
    let sub = store.subscribe(move |_| hits_cb.set(hits_cb.get() + 1));

    let m = sample_match("shared-chk", "Original", "de_dust2", 0);
    let d = sample_demo("shared-chk", false);
    use_dispatch(
        &mut store,
        RootAction::Matches(MatchesAction::FetchMatchesSuccess { matches: vec![m] }),
    );
    use_dispatch(
        &mut store,
        RootAction::Demo(DemoAction::LoadDemoSuccess(Box::new(d))),
    );
    // Cross-slice action fans out to both `matches` and `demo`.
    use_dispatch(
        &mut store,
        RootAction::Demo(DemoAction::DemoRenamed {
            checksum: "shared-chk".to_string(),
            name: "Synced Name".to_string(),
        }),
    );

    let match_name = use_selector(&store, |s| s.matches.entities[0].name.as_str());
    let demo_name = use_selector(&store, |s| s.demo.demo.as_ref().unwrap().name.as_str());
    assert_eq!(match_name, "Synced Name");
    assert_eq!(demo_name, "Synced Name");
    assert_eq!(hits.get(), 3);

    store.unsubscribe(sub);
    use_dispatch(&mut store, RootAction::Matches(MatchesAction::FetchMatchesError));
    assert_eq!(hits.get(), 3);
    assert_eq!(store.dispatch_count(), 4);

    // Serde round-trip of RootState ensures all 19 keys match upstream (`match` key renamed).
    let json = serde_json::to_value(store.get_state()).unwrap();
    let obj = json.as_object().unwrap();
    assert_eq!(obj.len(), 19);
    for key in ROOT_SLICE_KEYS {
        assert!(obj.contains_key(*key), "missing RootState key {key}");
    }
}
