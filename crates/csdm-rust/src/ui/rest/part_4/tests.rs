//! Unit tests for `ui::rest::part_4` covering manifest integrity, bootstrap,
//! teams directory/table, cameras CRUD/preview, style tokens, and comment transitions.

use std::collections::BTreeSet;

use chrono::{TimeZone, Utc};

use super::bootstrap::{
    all_registered_web_socket_event_names, bootstrap_reducer, database_loader_view,
    describe_root, first_dropped_demo_path, format_web_socket_connection_error,
    get_documentation_link, get_next_sequence_number, handle_analyses_event,
    handle_ban_error_event, handle_counter_strike_error, handle_counter_strike_starting,
    handle_downloads_event, handle_game_video_sequence_event, handle_settings_updated_event,
    handle_video_queue_event, resolve_database_error_hint, resolve_initial_route,
    run_app_mount_effects, should_auto_connect_database, use_argument, use_arguments_context,
    use_database_status, AppLoaderState, ArgumentsState, BootstrapAction, BootstrapState,
    ConnectDatabaseError, ConnectDatabaseState, DatabaseLoaderView, DatabaseStatus,
    DispatchedEffect, ErrorHintKind, FocusedPlayer, GameVideoSequencePayload, LocaleProviderState,
    NavigationListenerConfig, SettingsProviderState, WebSocketProviderState, ROOT_PROVIDER_CHAIN,
};
use super::cameras::{
    cameras_reducer_with_now, describe_camera_preview, use_cameras, use_get_camera_image_src,
    Camera, CamerasAction, CamerasState,
};
use super::comment::{
    comment_update_error_toast, use_update_comment, CommentAction, CommentEditorState,
    UpdateCommentPayload,
};
use super::styles::{
    get_player_color_border_class_name, get_team_color, get_team_score_class_name, tw,
    DemoStrikeThemeTokens, ACCENT_STRIKE_ORANGE, COLOR_CT, COLOR_TERRO, SURFACE_BASE,
    SURFACE_ELEVATED, SURFACE_HIGHLIGHT, SURFACE_PRESSED, SURFACE_VOID, TYPOGRAPHY_TOKENS,
};
use super::teams::{
    compare_kill_death_diff, compare_last_match_date, describe_no_teams,
    describe_team_context_menu, describe_team_details_button, describe_teams_page,
    execute_fetch_teams, format_selected_team_count, format_team_column_value, format_team_count,
    format_team_utc_date, no_teams_message, on_fuzzy_search_text_change,
    resolve_fetch_teams_filter, team_details_target_route, teams_reducer,
    use_active_teams_filters, use_fuzzy_search_text, use_selected_team_names, use_teams,
    use_teams_columns, use_teams_status, use_teams_table, FetchTeamsOptions, SortDirection,
    TeamTable, TeamsAction, TeamsState, TeamsTableInstance,
};
use super::types::{
    renderer_client_messages, route_path, server_push_messages, AppSettings, ArgumentName,
    DatabaseMode, DatabaseSettings, ErrorCode, Game, Page, Platform, PlayerColor, StartupArgument,
    Status, TeamNumber, TeamsSettings, ToastType, VideoSettings,
};
use super::{ported_source_count, PORTED_SOURCE_FILES};

fn sample_team(
    name: &str,
    matches: u32,
    kills: u32,
    deaths: u32,
    date: &str,
) -> TeamTable {
    TeamTable {
        name: name.to_string(),
        match_count: matches,
        kill_count: kills,
        assist_count: 10,
        death_count: deaths,
        headshot_count: kills / 2,
        headshot_percentage: 51.4,
        average_damage_per_round: 78.36,
        kill_death_ratio: if deaths == 0 {
            kills as f64
        } else {
            kills as f64 / deaths as f64
        },
        kast: 72.84,
        three_kill_count: 3,
        four_kill_count: 1,
        five_kill_count: 0,
        last_match_date: date.to_string(),
        hltv_rating: 1.126,
        hltv_rating2: 1.184,
    }
}

fn sample_camera(id: &str, name: &str, game: Game, map_name: &str, image_path: Option<&str>) -> Camera {
    Camera {
        id: id.to_string(),
        name: name.to_string(),
        game,
        map_name: map_name.to_string(),
        comment: "Smoke lineup".to_string(),
        color: ACCENT_STRIKE_ORANGE.to_string(),
        image_path: image_path.map(str::to_string),
        x: 100.0,
        y: 200.0,
        z: 64.0,
        yaw: 45.0,
        pitch: -10.0,
    }
}

#[test]
fn manifest_contains_exact_69_unique_paths() {
    assert_eq!(ported_source_count(), 69);
    let unique: BTreeSet<&str> = PORTED_SOURCE_FILES.iter().copied().collect();
    assert_eq!(unique.len(), 69);
    assert!(PORTED_SOURCE_FILES
        .iter()
        .all(|p| p.starts_with("rust-candidate/upstream/cs-demo-manager/src/ui/")));
}

#[test]
fn bootstrap_reducer_and_database_loader_transitions() {
    let initial = BootstrapState::default();
    assert_eq!(use_database_status(&initial), DatabaseStatus::Idle);
    assert!(should_auto_connect_database(initial.database_status));
    assert_eq!(database_loader_view(DatabaseStatus::Idle), DatabaseLoaderView::Loading);

    let err = ConnectDatabaseError {
        code: ErrorCode::DatabaseSchemaVersionMismatch,
        message: "schema mismatch".to_string(),
    };
    let errored = bootstrap_reducer(
        initial,
        BootstrapAction::ConnectDatabaseError {
            error: Some(err.clone()),
        },
    );
    assert_eq!(errored.database_status, DatabaseStatus::Error);
    assert_eq!(errored.error, Some(err));
    assert_eq!(
        database_loader_view(errored.database_status),
        DatabaseLoaderView::ConnectDatabase
    );
    assert!(!should_auto_connect_database(errored.database_status));

    let connected = bootstrap_reducer(errored, BootstrapAction::ConnectDatabaseSuccess);
    assert_eq!(connected.database_status, DatabaseStatus::Connected);
    assert!(connected.error.is_none());
    assert_eq!(
        database_loader_view(connected.database_status),
        DatabaseLoaderView::Children
    );

    let disconnected = bootstrap_reducer(connected, BootstrapAction::DisconnectDatabaseSuccess);
    assert_eq!(disconnected.database_status, DatabaseStatus::Disconnected);
    assert!(disconnected.error.is_none());
    assert_eq!(
        database_loader_view(disconnected.database_status),
        DatabaseLoaderView::ConnectDatabase
    );
}

#[test]
fn bootstrap_arguments_drop_zone_and_route_redirector() {
    assert!(use_arguments_context(None).is_err());

    let mut args = ArgumentsState::default();
    args.load_success(vec![StartupArgument {
        name: ArgumentName::StartPath,
        value: "teams".to_string(),
    }]);
    assert_eq!(use_argument(&args, ArgumentName::StartPath), Some("teams"));
    assert_eq!(use_argument(&args, ArgumentName::DemoPath), None);

    let effects = run_app_mount_effects(&mut args, true);
    assert!(effects.cleared_arguments);
    assert!(effects.show_changelog_dialog);
    assert!(args.arguments.is_empty());

    let dropped = vec!["notes.txt", "C:/demos/mirage.dem", "C:/demos/second.dem"];
    assert_eq!(first_dropped_demo_path(&dropped), Some("C:/demos/mirage.dem"));
    assert_eq!(first_dropped_demo_path(&["a.txt", "b.zip"]), None);

    let settings_route = resolve_initial_route(Some("settings"), Page::Players);
    assert!(settings_route.open_settings);
    assert_eq!(settings_route.route, route_path::PLAYERS);
    assert!(settings_route.replace);

    let downloads_route = resolve_initial_route(Some("downloads"), Page::Matches);
    assert!(!downloads_route.open_settings);
    assert_eq!(downloads_route.route, "/downloads/pending");

    let fallback_route = resolve_initial_route(None, Page::Demos);
    assert!(!fallback_route.open_settings);
    assert_eq!(fallback_route.route, route_path::DEMOS);
}

#[test]
fn bootstrap_connect_database_hints_retry_and_providers() {
    let embedded_dir = "C:/csdm/pg";
    assert_eq!(
        resolve_database_error_hint(
            &ConnectDatabaseError {
                code: ErrorCode::DatabaseSchemaVersionMismatch,
                message: String::new(),
            },
            embedded_dir,
        ),
        ErrorHintKind::DatabaseSchemaVersionMismatch
    );
    assert_eq!(
        resolve_database_error_hint(
            &ConnectDatabaseError {
                code: ErrorCode::EmbeddedDatabaseBinariesNotFound,
                message: String::new(),
            },
            embedded_dir,
        ),
        ErrorHintKind::EmbeddedDatabaseBinariesNotFound
    );
    assert!(matches!(
        resolve_database_error_hint(
            &ConnectDatabaseError {
                code: ErrorCode::EmbeddedDatabaseVersionMismatch,
                message: String::new(),
            },
            embedded_dir,
        ),
        ErrorHintKind::EmbeddedDatabaseVersionMismatch { .. }
    ));
    assert_eq!(
        resolve_database_error_hint(
            &ConnectDatabaseError {
                code: ErrorCode::EmbeddedDatabaseStartFailed,
                message: String::new(),
            },
            embedded_dir,
        ),
        ErrorHintKind::EmbeddedDatabaseError {
            folder_path: embedded_dir.to_string(),
        }
    );
    assert_eq!(
        resolve_database_error_hint(
            &ConnectDatabaseError {
                code: ErrorCode::UnknownError,
                message: "connect ECONNREFUSED 127.0.0.1:5432".to_string(),
            },
            embedded_dir,
        ),
        ErrorHintKind::ConnectionRefused
    );
    assert_eq!(
        resolve_database_error_hint(
            &ConnectDatabaseError {
                code: ErrorCode::UnknownError,
                message: "auth failed".to_string(),
            },
            embedded_dir,
        ),
        ErrorHintKind::GenericPostgresCheck
    );

    let mut form = ConnectDatabaseState::new(DatabaseSettings::default(), Some("true"), None);
    assert!(form.is_embedded());
    assert_eq!(form.submit_button_label(), "Continue");
    assert!(!form.tick_auto_retry(6_000));
    assert_eq!(form.seconds_before_next_try, 4);
    assert!(form.tick_auto_retry(10_000));
    form.stop_retrying();
    assert_eq!(form.seconds_before_next_try, -1);
    assert!(ConnectDatabaseState::should_submit_on_key("Enter"));
    assert!(!ConnectDatabaseState::should_submit_on_key("Escape"));

    form.settings.mode = DatabaseMode::External;
    assert_eq!(form.submit_button_label(), "Connect");

    assert!(get_documentation_link(Platform::Windows).contains("os=windows"));
    assert!(get_documentation_link(Platform::MacOs).contains("os=macos"));
    assert!(get_documentation_link(Platform::Linux).contains("os=linux"));

    let locale_ok = LocaleProviderState::load("fr", &["en", "fr"]);
    assert!(!locale_ok.fell_back_to_english);
    assert_eq!(locale_ok.catalog_path, "../translations/fr/messages.po");
    let locale_fb = LocaleProviderState::load("zz", &["en", "fr"]);
    assert!(locale_fb.fell_back_to_english);
    assert_eq!(locale_fb.active_locale, "en");

    let mut app_loader = AppLoaderState::default();
    app_loader.on_error(None);
    assert_eq!(app_loader.status, Status::Error);
    assert!(app_loader.error.contains("loading the application"));
    let action = app_loader.on_success(serde_json::json!({"ok": true}));
    assert_eq!(action.action_type(), "bootstrap/initializationSuccess");
    assert_eq!(app_loader.status, Status::Success);

    let mut settings_provider = SettingsProviderState::loading();
    let effect = settings_provider.on_loaded(AppSettings::default());
    assert!(matches!(effect, DispatchedEffect::Dispatch { .. }));
    assert_eq!(settings_provider.status, Status::Success);

    let mut ws = WebSocketProviderState::default();
    assert!(!ws.registered_listeners.is_empty());
    ws.on_connection_error(4574, 1006);
    assert_eq!(ws.status, Status::Error);
    assert_eq!(ws.error, format_web_socket_connection_error(4574, 1006));
    ws.on_connection_success();
    assert_eq!(ws.status, Status::Success);

    let nav = NavigationListenerConfig::new(Some("C:/a.dem".to_string()));
    assert_eq!(
        nav.initial_outgoing_message(),
        Some((
            renderer_client_messages::NAVIGATE_TO_DEMO_OR_MATCH.to_string(),
            "C:/a.dem".to_string(),
        ))
    );

    let root = describe_root(true);
    assert_eq!(root.name, "StrictMode");
    assert_eq!(ROOT_PROVIDER_CHAIN.len(), 12);
}

#[test]
fn bootstrap_web_socket_listeners_dispatch_expected_effects() {
    let registered = all_registered_web_socket_event_names();
    assert_eq!(registered.len(), 24);

    assert!(handle_analyses_event(
        server_push_messages::MATCH_INSERTED,
        serde_json::json!({"id": 1})
    )
    .is_some());
    assert!(handle_analyses_event("unknown-event", serde_json::json!({})).is_none());

    match handle_ban_error_event(ErrorCode::SteamApiTooManyRequests) {
        DispatchedEffect::ShowToast(toast) => {
            assert_eq!(toast.id, "check-new-banned-accounts-error");
            assert_eq!(toast.toast_type, ToastType::Error);
            assert!(toast.content.contains("429"));
        }
        other => panic!("unexpected effect: {other:?}"),
    }

    assert!(matches!(
        handle_counter_strike_starting(),
        DispatchedEffect::ShowToast(_)
    ));
    assert!(matches!(
        handle_counter_strike_error(ErrorCode::UnknownError, Game::Cs2),
        DispatchedEffect::ShowToast(ToastDescriptor { toast_type: ToastType::Error, .. })
    ));
    use super::types::ToastDescriptor;

    assert!(handle_downloads_event(
        server_push_messages::DOWNLOAD_DEMO_PROGRESS,
        serde_json::json!({"matchId": "m1", "progress": 50})
    )
    .is_some());
    assert!(matches!(
        handle_settings_updated_event(AppSettings::default()),
        DispatchedEffect::Dispatch { action_type, .. } if action_type == "settings/updated"
    ));
    assert!(handle_video_queue_event(
        server_push_messages::VIDEO_QUEUE_PAUSED,
        serde_json::json!({})
    )
    .is_some());

    let video_settings = VideoSettings::default();
    let payload_unanalyzed = GameVideoSequencePayload {
        demo_path: "C:/demos/a.dem".to_string(),
        checksum: None,
        start_tick: 1000,
        end_tick: 2000,
        focused_player: None,
    };
    let (seq1, eff1) = handle_game_video_sequence_event(&payload_unanalyzed, &[], &video_settings);
    assert_eq!(seq1.number, 1);
    assert!(seq1.player_cameras.is_empty());
    assert_eq!(eff1.len(), 2);
    assert!(matches!(
        &eff1[1],
        DispatchedEffect::ShowToast(t) if t.toast_type == ToastType::Warning
    ));

    let payload_analyzed = GameVideoSequencePayload {
        demo_path: "C:/demos/a.dem".to_string(),
        checksum: Some("abc123".to_string()),
        start_tick: 2500,
        end_tick: 4000,
        focused_player: Some(FocusedPlayer {
            steam_id: "76561198000000001".to_string(),
            name: "PlayerOne".to_string(),
        }),
    };
    assert_eq!(get_next_sequence_number(&[1, 4, 2]), 5);
    let (seq2, eff2) = handle_game_video_sequence_event(&payload_analyzed, &[1, 4, 2], &video_settings);
    assert_eq!(seq2.number, 5);
    assert_eq!(seq2.player_cameras.len(), 1);
    assert_eq!(eff2.len(), 3);
    assert!(matches!(
        &eff2[2],
        DispatchedEffect::Navigate { path } if path == "/matches/abc123/video"
    ));
}

#[test]
fn teams_reducer_columns_table_and_action_bar_models() {
    assert!(use_teams_table(None).is_err());

    let mut settings = TeamsSettings::default();
    assert!(!use_active_teams_filters(&settings).has_active_filter);

    let team_a = sample_team("Alpha", 5, 100, 80, "2026-01-10T12:00:00Z");
    let team_b = sample_team("Bravo", 12, 200, 210, "2026-01-15T18:30:00Z");
    let team_c = sample_team("alpha academy", 2, 40, 40, "2026-01-12T00:00:00Z");

    let start_opts = FetchTeamsOptions {
        start_date: Some(Some("2026-01-01".to_string())),
        end_date: None,
    };
    let resolved = resolve_fetch_teams_filter(&settings, Some(&start_opts));
    assert_eq!(resolved.start_date.as_deref(), Some("2026-01-01"));
    assert!(resolved.end_date.is_none());

    let (state, actions, msg_name) = execute_fetch_teams(
        TeamsState::default(),
        &mut settings,
        Some(&start_opts),
        |_| Ok(vec![team_a.clone(), team_b.clone(), team_c.clone()]),
    );
    assert_eq!(msg_name, renderer_client_messages::FETCH_TEAMS_TABLE);
    assert_eq!(actions.len(), 2);
    assert_eq!(use_teams_status(&state), Status::Success);
    assert_eq!(use_teams(&state).len(), 3);
    assert!(use_active_teams_filters(&settings).has_active_filter);

    let cols = use_teams_columns();
    assert_eq!(cols.len(), 17);
    assert_eq!(format_team_column_value("kill-death-ratio", 1.256), "1.26");
    assert_eq!(format_team_column_value("headshot-percent", 51.6), "52");
    assert_eq!(format_team_column_value("adr", 78.36), "78.4");
    assert_eq!(format_team_utc_date("2026-01-15T18:30:00Z"), "2026-01-15");
    assert!(compare_kill_death_diff(&team_b, &team_a).is_lt());
    assert!(compare_last_match_date(&team_a, &team_b).is_lt());

    let mut table = TeamsTableInstance::from_state(&state);
    assert_eq!(table.sorted_column.id, "match-count");
    assert_eq!(table.sorted_column.direction, SortDirection::Desc);
    assert_eq!(table.visible_rows()[0].name, "Bravo");

    let search_action = on_fuzzy_search_text_change(&mut table, "alpha");
    let state = teams_reducer(state, search_action);
    assert_eq!(use_fuzzy_search_text(&state), "alpha");
    assert_eq!(table.get_row_count(), 2);

    table.toggle_column_visibility("kast");
    assert!(!table.is_column_visible("kast"));
    table.toggle_column_visibility("kast");
    assert!(table.is_column_visible("kast"));

    let sel_action = table.on_selection_changed(vec!["Alpha".to_string(), "Bravo".to_string()]);
    let state = teams_reducer(state, sel_action);
    assert_eq!(use_selected_team_names(&state).len(), 2);
    assert_eq!(team_details_target_route(&table).as_deref(), Some("/teams/Bravo"));
    assert_eq!(format_team_count(1), "1 team");
    assert_eq!(format_team_count(2), "2 teams");
    assert_eq!(format_selected_team_count(1), "1 team selected");
    assert_eq!(format_selected_team_count(2), "2 teams selected");
    assert!(describe_team_context_menu(&[]).is_none());
    assert!(describe_team_context_menu(table.get_selected_row_ids()).is_some());
    assert!(describe_team_details_button(state.status, &table).props["isDisabled"] == false);

    assert_eq!(
        no_teams_message("", false),
        "No team found, you have to analyze demos to generate teams."
    );
    assert_eq!(
        no_teams_message("xyz", false),
        "No team found with current filters."
    );
    assert!(describe_no_teams(&state, &settings).name == "NoTeams");
    assert_eq!(describe_teams_page(&state, &settings, &table).name, "TeamsTableProvider");

    let err_state = teams_reducer(state, TeamsAction::FetchTeamsStart {
        filter: Default::default(),
    });
    assert_eq!(err_state.status, Status::Loading);
    assert!(err_state.entities.is_empty());
    let err_state = teams_reducer(err_state, TeamsAction::FetchTeamsError);
    assert_eq!(err_state.status, Status::Error);
}

#[test]
fn cameras_reducer_sorting_filtering_and_image_src() {
    let cam_b = sample_camera("cam-2", "B Site", Game::Cs2, "de_mirage", Some("C:/cam_b.png"));
    let cam_a = sample_camera("cam-1", "a main", Game::Cs2, "de_mirage", None);
    let cam_c = sample_camera("cam-3", "Long", Game::Csgo, "de_dust2", Some("C:/cam_c.png"));

    let state = CamerasState::with_timestamp(1000);
    let state = cameras_reducer_with_now(
        state,
        CamerasAction::InitializeAppSuccess {
            cameras: vec![cam_b.clone(), cam_c.clone()],
        },
        1001,
    );
    assert_eq!(state.cache_timestamp, 1000);
    assert_eq!(state.entities[0].id, "cam-2");

    let state = cameras_reducer_with_now(
        state,
        CamerasAction::AddCameraSuccess { camera: cam_a },
        1002,
    );
    assert_eq!(state.entities[0].id, "cam-1");
    assert_eq!(use_cameras(&state, Game::Cs2, "de_mirage").len(), 2);
    assert_eq!(use_cameras(&state, Game::Csgo, "de_dust2").len(), 1);

    assert_eq!(
        use_get_camera_image_src(&state, "cam-2", "C:/unknown.png"),
        "file://C:/cam_b.png?timestamp=1000"
    );
    assert_eq!(
        use_get_camera_image_src(&state, "cam-1", "C:/unknown.png"),
        "file://C:/unknown.png?timestamp=1000"
    );

    let mut updated_b = cam_b.clone();
    updated_b.name = "Z Mid".to_string();
    let state = cameras_reducer_with_now(
        state,
        CamerasAction::UpdateCameraSuccess { camera: updated_b },
        2050,
    );
    assert_eq!(state.cache_timestamp, 2050);
    assert_eq!(
        use_get_camera_image_src(&state, "cam-2", "C:/unknown.png"),
        "file://C:/cam_b.png?timestamp=2050"
    );

    // Updating a non-existent camera must not bump cacheTimestamp.
    let missing = sample_camera("cam-999", "Ghost", Game::Cs2, "de_inferno", None);
    let state = cameras_reducer_with_now(
        state,
        CamerasAction::UpdateCameraSuccess { camera: missing },
        9999,
    );
    assert_eq!(state.cache_timestamp, 2050);

    // Exact ID deletion must not delete prefix-matching IDs.
    let cam_10 = sample_camera("cam-10", "Ten", Game::Cs2, "de_mirage", None);
    let state = cameras_reducer_with_now(
        state,
        CamerasAction::AddCameraSuccess { camera: cam_10 },
        2051,
    );
    let state = cameras_reducer_with_now(
        state,
        CamerasAction::DeleteCameraSuccess {
            camera_id: "cam-10".to_string(),
        },
        2052,
    );
    assert!(state.entities.iter().any(|c| c.id == "cam-1"));
    assert!(!state.entities.iter().any(|c| c.id == "cam-10"));

    let preview = describe_camera_preview(&state, "cam-2", "C:/unknown.png");
    assert_eq!(preview.name, "CameraPreview");
    assert_eq!(preview.props["found"], true);
}

#[test]
fn style_tokens_and_color_helpers() {
    let tokens = DemoStrikeThemeTokens::default();
    assert_eq!(tokens.surface_void, SURFACE_VOID);
    assert_eq!(tokens.surface_base, SURFACE_BASE);
    assert_eq!(tokens.surface_elevated, SURFACE_ELEVATED);
    assert_eq!(tokens.surface_highlight, SURFACE_HIGHLIGHT);
    assert_eq!(tokens.surface_pressed, SURFACE_PRESSED);
    assert_eq!(tokens.accent_strike_orange, ACCENT_STRIKE_ORANGE);
    assert_eq!(
        tokens.neutral_surface_ramp(),
        ["#000000", "#121212", "#181818", "#242424", "#282828"]
    );
    assert_eq!(ACCENT_STRIKE_ORANGE, "#F97316");
    assert_eq!(TYPOGRAPHY_TOKENS.len(), 5);

    assert_eq!(tw("flex gap-4"), "flex gap-4");
    assert_eq!(get_team_color(TeamNumber::CounterTerrorist), COLOR_CT);
    assert_eq!(get_team_color(TeamNumber::Terrorist), COLOR_TERRO);
    assert_eq!(get_team_score_class_name(13, 13), "text-blue-400");
    assert_eq!(get_team_score_class_name(13, 9), "text-green-400");
    assert_eq!(get_team_score_class_name(8, 13), "text-red-400");

    assert_eq!(get_player_color_border_class_name(None), None);
    assert_eq!(
        get_player_color_border_class_name(Some(PlayerColor::Grey)),
        Some("border border-cs-gray")
    );
    assert_eq!(
        get_player_color_border_class_name(Some(PlayerColor::Yellow)),
        Some("border border-cs-yellow")
    );
    assert_eq!(
        get_player_color_border_class_name(Some(PlayerColor::Purple)),
        Some("border border-cs-purple")
    );
    assert_eq!(
        get_player_color_border_class_name(Some(PlayerColor::Green)),
        Some("border border-cs-green")
    );
    assert_eq!(
        get_player_color_border_class_name(Some(PlayerColor::Blue)),
        Some("border border-cs-blue")
    );
    assert_eq!(
        get_player_color_border_class_name(Some(PlayerColor::Orange)),
        Some("border border-cs-orange")
    );

    let json = serde_json::to_string(&tokens).expect("serialize theme tokens");
    let decoded: DemoStrikeThemeTokens = serde_json::from_str(&json).expect("deserialize");
    assert_eq!(decoded, tokens);
}

#[test]
fn comment_editor_state_transitions_and_hook_execution() {
    let now = Utc.with_ymd_and_hms(2026, 2, 1, 10, 0, 0).unwrap();
    let mut editor = CommentEditorState::open("chk-001", "initial");
    assert!(!editor.is_dirty());

    editor.edit("updated note");
    assert!(editor.is_dirty());

    // Error path preserves draft and emits canonical error toast.
    let err_outcome = editor
        .submit(|_| Err("socket closed".to_string()), now)
        .expect("submit should run");
    assert!(err_outcome.dispatched_action.is_none());
    assert_eq!(err_outcome.toast, Some(comment_update_error_toast()));
    assert!(!editor.is_saving);
    assert!(editor.is_dirty());
    assert_eq!(editor.draft_comment, "updated note");
    assert_eq!(editor.emitted_toasts.len(), 1);

    // Success path commits draft and emits `comment/commentUpdated`.
    let ok_outcome = editor
        .submit(|req| {
            assert_eq!(req.name, renderer_client_messages::UPDATE_COMMENT);
            assert_eq!(req.payload.checksum, "chk-001");
            Ok(())
        }, now)
        .expect("submit should succeed");
    assert_eq!(
        ok_outcome.dispatched_action,
        Some(CommentAction::CommentUpdated {
            checksum: "chk-001".to_string(),
            comment: "updated note".to_string(),
        })
    );
    assert!(ok_outcome.toast.is_none());
    assert!(!editor.is_dirty());
    assert_eq!(editor.saved_comment, "updated note");
    assert_eq!(editor.last_updated_at, Some(now));

    // Discard reverts uncommitted edits.
    editor.edit("scratch");
    assert!(editor.is_dirty());
    editor.discard();
    assert!(!editor.is_dirty());
    assert_eq!(editor.draft_comment, "updated note");

    // External action syncs matching checksum and ignores others.
    editor.apply_action(&CommentAction::CommentUpdated {
        checksum: "other".to_string(),
        comment: "ignore me".to_string(),
    });
    assert_eq!(editor.saved_comment, "updated note");
    editor.apply_action(&CommentAction::CommentUpdated {
        checksum: "chk-001".to_string(),
        comment: "synced".to_string(),
    });
    assert_eq!(editor.saved_comment, "synced");

    // Direct hook helper check.
    let direct = use_update_comment(
        UpdateCommentPayload {
            checksum: "chk-002".to_string(),
            comment: "hello".to_string(),
        },
        |_| Ok(()),
    );
    assert_eq!(
        direct.dispatched_action.unwrap().action_type(),
        "comment/commentUpdated"
    );

    // Missing checksum validation.
    let mut empty = CommentEditorState::open("   ", "");
    assert!(empty.begin_save().is_err());
}
