//! Unit tests for `ui::rest::part_2` (shard `ui_rest_part_2`, 68 upstream files).

use std::collections::HashSet;

use chrono::NaiveDate;

use super::*;

fn sample_demo(checksum: &str, path: &str, name: &str, source: DemoSource) -> Demo {
    Demo {
        checksum: checksum.to_string(),
        game: Game::CS2,
        file_path: path.to_string(),
        name: name.to_string(),
        source,
        demo_type: DemoType::GOTV,
        date: "2026-03-10T14:30:00Z".to_string(),
        network_protocol: 14000,
        build_number: 10001,
        server_name: "Valve EU".to_string(),
        client_name: "PlayerOne".to_string(),
        tick_count: 96000,
        tickrate: 64.0,
        frame_rate: 63.8,
        duration: 1500.0,
        map_name: "de_mirage".to_string(),
        comment: String::new(),
        share_code: "CSGO-AAA".to_string(),
        tag_ids: vec!["tag-1".to_string()],
        valve_match: None,
        analyze_date: Some("2026-03-11T09:00:00Z".to_string()),
    }
}

fn sample_map(id: &str, name: &str, game: Game) -> MapEntry {
    MapEntry {
        id: id.to_string(),
        name: name.to_string(),
        game,
        pos_x: -3230.0,
        pos_y: 1713.0,
        threshold_z: -100.0,
        scale: 5.0,
        radar_size: 1024.0,
        radar_file_path: Some(format!("/radars/{name}.png")),
        lower_radar_file_path: Some(format!("/radars/{name}_lower.png")),
        thumbnail_file_path: Some(format!("/thumbs/{name}.png")),
    }
}

#[test]
fn manifest_has_exact_68_unique_paths() {
    assert_eq!(PORTED_SOURCE_FILES.len(), 68);
    let unique: HashSet<&str> = PORTED_SOURCE_FILES.iter().copied().collect();
    assert_eq!(unique.len(), 68);
    assert!(PORTED_SOURCE_FILES.iter().all(|p| {
        p.starts_with("rust-candidate/upstream/cs-demo-manager/src/ui/")
            && (p.ends_with(".ts") || p.ends_with(".tsx"))
    }));
}

#[test]
fn demos_reducer_lifecycle_and_mutations() {
    let mut state = DemosState::initial();
    assert!(!select_demos_loaded(&state));
    assert_eq!(select_demos_status(&state), Status::Idle);

    state = demos_reducer(state, DemosAction::FetchStart);
    assert_eq!(state.status, Status::Loading);
    assert!(!select_demos_loaded(&state));

    let progress = LoadDemosProgress {
        step: LoadDemosStep::ScanningArchives,
        current: 2,
        total: 5,
    };
    state = demos_reducer(state, DemosAction::FetchProgress(progress));
    assert_eq!(state.progress, progress);

    let d1 = sample_demo("chk1", "/d/one.dem", "one", DemoSource::Valve);
    let d2 = sample_demo("chk2", "/d/two.dem", "two", DemoSource::FaceIt);
    state = demos_reducer(
        state,
        DemosAction::FetchSuccess(FetchDemosSuccessPayload {
            demos: vec![d1, d2],
            match_checksums: vec!["chk1".to_string()],
        }),
    );
    assert!(select_demos_loaded(&state));
    assert_eq!(state.entities.len(), 2);

    state = demos_reducer(
        state,
        DemosAction::CommentUpdated {
            checksum: "chk1".to_string(),
            comment: "great match".to_string(),
        },
    );
    assert_eq!(state.entities[0].comment, "great match");

    state = demos_reducer(
        state,
        DemosAction::ChecksumsTagsUpdated {
            checksums: vec!["chk1".to_string()],
            tag_ids: vec!["t9".to_string()],
        },
    );
    assert_eq!(state.entities[0].tag_ids, vec!["t9".to_string()]);

    state = demos_reducer(
        state,
        DemosAction::SourceUpdated {
            checksums: vec!["chk2".to_string()],
            source: DemoSource::MatchZy,
        },
    );
    assert_eq!(state.entities[1].source, DemoSource::MatchZy);

    state = demos_reducer(
        state,
        DemosAction::TypeUpdated {
            checksums: vec!["chk1".to_string()],
            demo_type: DemoType::POV,
        },
    );
    assert_eq!(state.entities[0].demo_type, DemoType::POV);

    state = demos_reducer(
        state,
        DemosAction::MatchesTypeUpdated {
            checksums: vec!["chk2".to_string()],
            demo_type: DemoType::POV,
        },
    );
    assert_eq!(state.entities[1].demo_type, DemoType::POV);

    state = demos_reducer(
        state,
        DemosAction::Renamed {
            checksum: "chk1".to_string(),
            name: "renamed".to_string(),
        },
    );
    assert_eq!(state.entities[0].name, "renamed");

    state = demos_reducer(
        state,
        DemosAction::FuzzySearchTextChanged {
            text: "mirage".to_string(),
        },
    );
    assert_eq!(select_fuzzy_search_text(&state), "mirage");

    state = demos_reducer(
        state,
        DemosAction::SelectionChanged {
            demos_path: vec!["/d/one.dem".to_string()],
        },
    );
    assert_eq!(state.selected_demos_path, vec!["/d/one.dem".to_string()]);

    // Replace existing downloaded demo by filePath
    let mut updated_d1 = sample_demo("chk1-final", "/d/one.dem", "final", DemoSource::Valve);
    updated_d1.comment = "done".to_string();
    state = demos_reducer(
        state,
        DemosAction::DemoDownloadedInCurrentFolderLoaded(updated_d1),
    );
    assert_eq!(state.entities.len(), 2);
    assert_eq!(state.entities[0].checksum, "chk1-final");

    // Push brand new downloaded demo
    let d3 = sample_demo("chk3", "/d/three.dem", "three", DemoSource::Esea);
    state = demos_reducer(state, DemosAction::DemoDownloadedInCurrentFolderLoaded(d3));
    assert_eq!(state.entities.len(), 3);

    // insertMatchSuccess matches by demoFilePath even when checksum changed
    state = demos_reducer(
        state,
        DemosAction::InsertMatchSuccess(InsertedMatchPayload {
            checksum: "chk2-new".to_string(),
            demo_file_path: "/d/two.dem".to_string(),
            game: None,
            name: Some("synced".to_string()),
            source: None,
            demo_type: None,
            date: None,
            server_name: None,
            client_name: None,
            tick_count: None,
            tickrate: None,
            frame_rate: None,
            duration: None,
            map_name: None,
            comment: None,
            share_code: None,
            tag_ids: None,
            analyze_date: Some(Some("2026-03-12T00:00:00Z".to_string())),
        }),
    );
    assert_eq!(state.entities[1].checksum, "chk2-new");
    assert_eq!(state.entities[1].name, "synced");

    state = demos_reducer(state, DemosAction::DeleteSuccess(vec!["/d/three.dem".to_string()]));
    assert_eq!(state.entities.len(), 2);

    for reset_action in [
        DemosAction::Deleted {
            checksums: vec!["chk1-final".to_string()],
        },
        DemosAction::FolderAdded,
        DemosAction::FolderUpdated,
        DemosAction::FolderRemoved,
        DemosAction::TagDeleted,
    ] {
        let reset = demos_reducer(state.clone(), reset_action);
        assert_eq!(reset, DemosState::initial());
    }
}

#[test]
fn demos_selectors_filters_and_fetch_request() {
    let d1 = sample_demo("none", "/d/1.dem", "d1", DemoSource::Valve);
    let d2 = sample_demo("pending", "/d/2.dem", "d2", DemoSource::FaceIt);
    let d3 = sample_demo("analyzing", "/d/3.dem", "d3", DemoSource::Esea);
    let d4 = sample_demo("err", "/d/4.dem", "d4", DemoSource::Esl);
    let d5 = sample_demo("ok", "/d/5.dem", "d5", DemoSource::Renown);
    let state = DemosState {
        status: Status::Success,
        entities: vec![d1, d2, d3, d4, d5],
        ..DemosState::initial()
    };

    let lookup = |checksum: &str| match checksum {
        "pending" => Some(AnalysisStatus::Pending),
        "analyzing" => Some(AnalysisStatus::Analyzing),
        "err" => Some(AnalysisStatus::AnalyzeError),
        "ok" => Some(AnalysisStatus::InsertSuccess),
        _ => None,
    };

    assert_eq!(select_demos(&state, AnalysisStatusFilter::All, lookup).len(), 5);
    assert_eq!(
        select_demos(&state, AnalysisStatusFilter::NotInDatabase, lookup)
            .iter()
            .map(|d| d.checksum.as_str())
            .collect::<Vec<_>>(),
        vec!["none"]
    );
    assert_eq!(
        select_demos(&state, AnalysisStatusFilter::InProgress, lookup)
            .iter()
            .map(|d| d.checksum.as_str())
            .collect::<Vec<_>>(),
        vec!["pending", "analyzing"]
    );
    assert_eq!(
        select_demos(&state, AnalysisStatusFilter::Pending, lookup).len(),
        1
    );
    assert_eq!(select_demos(&state, AnalysisStatusFilter::Error, lookup).len(), 1);
    assert_eq!(
        select_demos(&state, AnalysisStatusFilter::InDatabase, lookup).len(),
        1
    );

    assert_eq!(DEMO_SOURCE_OPTIONS.len(), 20);
    assert_eq!(get_demo_source_name(DemoSource::FiveEPlay), "5EPlay");
    assert_eq!(get_demo_source_name(DemoSource::Xplay), "XPLAY.GG");

    let mut settings = DemosSettings::default();
    assert!(!select_active_demos_filters(&settings).has_active_filter);

    // Preserve upstream behavior: games filter sets has_active_games_filter without has_active_filter.
    settings.games = vec![Game::CS2];
    let active_games_only = select_active_demos_filters(&settings);
    assert!(active_games_only.has_active_games_filter);
    assert!(!active_games_only.has_active_filter);

    settings.start_date = Some("2026-01-01".to_string());
    let req = build_fetch_demos_request(
        &settings,
        Some(&FetchDemosOptions {
            start_date: Some(None),
            sources: Some(vec![DemoSource::Valve]),
            ..FetchDemosOptions::default()
        }),
    );
    assert_eq!(req.filter.start_date, None);
    assert_eq!(req.filter.sources, vec![DemoSource::Valve]);
    assert_eq!(req.message_name, FETCH_DEMOS_TABLE_MESSAGE);
}

#[test]
fn action_bar_and_folder_select_view_models() {
    let demo_view = build_demos_view_descriptor();
    assert_eq!(demo_view.children.len(), 4);

    let bar = build_demos_action_bar();
    assert_eq!(bar.start.len(), 5);
    assert_eq!(bar.end.len(), 4);

    let d1 = sample_demo("c1", "/a/1.dem", "one", DemoSource::Valve);
    let d2 = sample_demo("c2", "/a/2.dem", "two", DemoSource::FaceIt);
    let selected = vec![&d1, &d2];

    let details = build_demo_details_button(true, &["/a/1.dem".into(), "/a/2.dem".into()]).unwrap();
    assert_eq!(details.target_demo_path, "/a/2.dem");
    assert!(build_demo_details_button(true, &[]).is_none());

    let watch = build_watch_demo_button(true, &selected).unwrap();
    assert_eq!(watch.demo_path, "/a/2.dem");
    assert_eq!(watch.game, Game::CS2);

    let reveal = build_reveal_demos_in_explorer_button(false, &selected).unwrap();
    assert!(reveal.is_disabled);
    assert_eq!(reveal.demo_path, "/a/2.dem");

    let analyze = build_analyze_demos_button(true, &selected);
    assert_eq!(analyze.demo_checksums, vec!["c1", "c2"]);
    let analyze_all = build_analyze_all_demos_button(false, &selected);
    assert!(analyze_all.is_disabled);
    assert_eq!(analyze_all.label, "Analyze all demos");

    assert_eq!(
        fuzzy_search_input_changed_action("inferno"),
        DemosAction::FuzzySearchTextChanged {
            text: "inferno".to_string()
        }
    );

    let period_effect = apply_demos_filter_change(DemosFilterChange::Period(Some(DateRange {
        from: NaiveDate::from_ymd_opt(2026, 1, 5),
        to: NaiveDate::from_ymd_opt(2026, 2, 10),
    })));
    assert_eq!(
        period_effect,
        DemosFilterEffect::FetchDemos(FetchDemosOptions {
            start_date: Some(Some("2026-01-05".to_string())),
            end_date: Some(Some("2026-02-10".to_string())),
            ..FetchDemosOptions::default()
        })
    );
    assert_eq!(
        apply_demos_filter_change(DemosFilterChange::AnalysisStatus(
            AnalysisStatusFilter::InDatabase
        )),
        DemosFilterEffect::UpdateAnalysisStatus(AnalysisStatusFilter::InDatabase)
    );

    let folders = vec![Folder {
        path: "/demos".to_string(),
        include_sub_folders: true,
    }];
    let settings = DemosSettings {
        current_folder_path: "/demos".to_string(),
        ..DemosSettings::default()
    };
    let folder_vm = build_current_folder_select(true, &folders, &settings);
    assert!(folder_vm.can_interact);
    assert!(folder_vm.include_sub_folders_visible);
    assert!(folder_vm.include_sub_folders_checked);
    assert!(!folder_vm.select_is_disabled);
}

#[test]
fn demos_table_columns_menus_shortcuts_and_states() {
    let cols = demos_columns();
    assert_eq!(cols.len(), 17);
    assert_eq!(cols[0].id, "comment");
    assert_eq!(cols[16].id, "analyzeDate");
    assert_eq!(cols[11].text_align, ColumnTextAlign::Right);

    let d1 = sample_demo("c1", "/d/1.dem", "one", DemoSource::Valve);
    let mut d2 = sample_demo("c2", "/d/2.dem", "two", DemoSource::FaceIt);
    d2.tag_ids = vec!["tag-2".to_string()];

    assert_eq!(format_demo_column_value("duration", &d1), "25:00");
    assert_eq!(format_demo_column_value("frameRate", &d1), "64");
    assert_eq!(format_demo_column_value("tickrate", &d1), "64");
    assert_eq!(
        compare_demos_by_status(&d1, &d2, SortDirection::Asc, |c| match c {
            "c1" => Some(AnalysisStatus::Pending),
            _ => Some(AnalysisStatus::InsertSuccess),
        }),
        std::cmp::Ordering::Less
    );

    assert_eq!(build_demo_status_cell(None).tooltip, "Not in database");
    assert_eq!(
        build_demo_status_cell(Some(AnalysisStatus::Analyzing)).icon,
        DemoStatusIcon::Spinner { size: 18 }
    );

    let table = DemosTableInstance::new(vec![d1.clone(), d2.clone()], vec!["/d/1.dem".into()], String::new());
    assert!(require_demos_table(Some(&table)).is_ok());
    assert_eq!(
        require_demos_table(None),
        Err(Part2Error::MissingDemosTableContext)
    );
    assert_eq!(select_selected_demos_paths(&table), vec!["/d/1.dem"]);
    assert_eq!(select_selected_demos(&table).len(), 1);

    let status_bar = build_demos_table_status_bar(&table);
    assert_eq!(status_bar.demos_count_text, "2 demos");
    assert_eq!(status_bar.selected_count_text, "1 demo selected");

    assert_eq!(
        format_loading_demos_message(LoadDemosProgress {
            step: LoadDemosStep::ExtractingArchives,
            current: 1,
            total: 3,
        }),
        "Extracting demo 1 of 3 from archives…"
    );
    assert_eq!(
        format_no_demos_message(false, "abc"),
        "No demos found with current filters."
    );
    assert_eq!(
        format_no_demos_message(false, ""),
        "No demos found in the current folder."
    );

    let menu = build_demo_context_menu(
        &[&d1],
        vec!["/d/1.dem".into(), "/d/2.dem".into()],
        |c| c == "c1",
        |_| false,
    )
    .unwrap();
    assert!(menu.iter().any(|item| matches!(
        item,
        DemoContextMenuItem::NavigateToMatch { is_disabled: false, .. }
    )));
    assert!(build_demo_comment_update(&[&d1], "").is_none());
    assert!(build_demo_comment_update(&[&d1], "new").is_some());
    assert_eq!(build_demos_tags_dialog(&[&d1, &d2]).default_tag_ids, vec!["tag-1", "tag-2"]);
    assert_eq!(build_rename_demo_dialog(&[&d1]).unwrap().current_name, "one");

    assert_eq!(
        resolve_demos_table_key_action("Enter", true),
        DemosTableKeyAction::OpenRenameDialog
    );
    assert_eq!(
        resolve_demos_table_key_action("F2", false),
        DemosTableKeyAction::OpenRenameDialog
    );
    assert_eq!(
        resolve_demos_table_key_action("Backspace", false),
        DemosTableKeyAction::OpenDeleteDialog
    );
    assert_eq!(
        resolve_demos_table_key_action("t", false),
        DemosTableKeyAction::OpenTagsDialog
    );
    assert_eq!(
        resolve_demo_open_target(&d1, true, true, vec![]),
        DemoOpenTarget::Match {
            checksum: "c1".to_string()
        }
    );

    assert!(should_fetch_demos_on_mount(Status::Idle));
    assert!(!should_fetch_demos_on_mount(Status::Success));
    let folders = vec![Folder {
        path: "/d".into(),
        include_sub_folders: false,
    }];
    assert!(matches!(
        build_demos_table_view(Status::Success, LoadDemosProgress::default(), &table, &folders, false, ""),
        DemosTableViewState::Table { row_count: 2 }
    ));
}

#[test]
fn title_bar_navigation_and_window_controls() {
    let win_bar = build_title_bar("3.12.0", false, DatabaseStatus::Connected, true, false, false, true);
    assert_eq!(win_bar.title, "CS Demo Manager 3.12.0");
    assert!(win_bar.show_menu_button);
    assert!(win_bar.show_history_navigation);
    assert!(!win_bar.history_back.unwrap().is_disabled);
    assert!(win_bar.history_forward.unwrap().is_disabled);
    assert!(win_bar.update_available_button.is_some());
    assert_eq!(win_bar.window_controls.len(), 3);
    assert_eq!(win_bar.window_controls[1].command, TitleBarCommand::MaximizeWindow);
    assert_eq!(window_control_hover_class(WindowControlVariant::Danger), "hover:bg-[#c42b1c]");

    let mac_bar = build_title_bar("3.12.0", true, DatabaseStatus::Idle, false, false, true, false);
    assert!(!mac_bar.show_menu_button);
    assert!(!mac_bar.show_history_navigation);
    assert!(!mac_bar.show_window_controls);
    assert_eq!(
        resolve_title_bar_double_click(true, true),
        Some(TitleBarCommand::UnMaximizeWindow)
    );
    assert_eq!(resolve_title_bar_double_click(false, false), None);

    let back_win = KeyboardEventSnapshot {
        key: "ArrowLeft".into(),
        shift_key: false,
        ctrl_key: false,
        alt_key: true,
        meta_key: false,
        target_is_non_empty_input: false,
    };
    assert_eq!(
        resolve_history_keyboard_command(&back_win, false),
        Some(TitleBarCommand::NavigateBack)
    );
    assert_eq!(resolve_history_keyboard_command(&back_win, true), None);

    let fwd_mac = KeyboardEventSnapshot {
        key: "]".into(),
        shift_key: false,
        ctrl_key: false,
        alt_key: false,
        meta_key: true,
        target_is_non_empty_input: false,
    };
    assert_eq!(
        resolve_history_keyboard_command(&fwd_mac, true),
        Some(TitleBarCommand::NavigateForward)
    );
    let mut blocked = fwd_mac;
    blocked.target_is_non_empty_input = true;
    assert_eq!(resolve_history_keyboard_command(&blocked, true), None);
}

#[test]
fn maps_scaling_reducer_and_asset_selectors() {
    let mirage_csgo = sample_map("1", "de_mirage", Game::CSGO);
    let mirage_cs2 = sample_map("2", "de_mirage", Game::CS2);
    let ancient = sample_map("3", "de_ancient", Game::CS2);

    assert!((get_scaled_coordinate_x(&mirage_cs2, 1024.0, -3230.0) - 0.0).abs() < 1e-6);
    assert!((get_scaled_coordinate_y(&mirage_cs2, 1024.0, 1713.0) - 0.0).abs() < 1e-6);
    assert!((get_scaled_coordinate_x(&mirage_cs2, 512.0, -3230.0 + 500.0) - 50.0).abs() < 1e-6);
    assert!((get_scaled_coordinate_y(&mirage_cs2, 512.0, 1713.0 - 500.0) - 50.0).abs() < 1e-6);

    let mut state = MapsState::with_timestamp(1000);
    state = maps_reducer_at(
        state,
        MapsAction::AddMapSuccess { map: mirage_cs2.clone() },
        1001,
    );
    state = maps_reducer_at(
        state,
        MapsAction::AddMapSuccess { map: ancient.clone() },
        1002,
    );
    state = maps_reducer_at(
        state,
        MapsAction::AddMapSuccess { map: mirage_csgo },
        1003,
    );
    assert_eq!(select_maps(&state)[0].name, "de_ancient");
    assert_eq!(select_game_maps(&state, Game::CSGO).len(), 1);

    let mut updated = mirage_cs2;
    updated.scale = 4.5;
    state = maps_reducer_at(state, MapsAction::UpdateMapSuccess { map: updated }, 2000);
    assert_eq!(state.cache_timestamp, 2000);

    assert_eq!(
        get_map_radar_src(&state, Some("de_mirage"), Game::CS2, RadarLevel::Lower),
        Some("file:///radars/de_mirage_lower.png?timestamp=2000".to_string())
    );
    assert_eq!(
        get_map_thumbnail_src(&state, "de_missing", Some(Game::CS2), "/unknown.png"),
        "file:///unknown.png?timestamp=2000"
    );

    state = maps_reducer_at(
        state,
        MapsAction::DeleteMapSuccess {
            map_id: "3".to_string(),
        },
        2001,
    );
    assert_eq!(state.entities.len(), 2);
}

#[test]
fn changelog_preprocessing_and_view_model() {
    let mdx = "\
## v2.9.0\nOld notes\n\
## v3.12.0\n\
Version 3.12.0 highlights!\n\
:::info\nOSS only note\n:::\n\
See [docs](/docs/guides/start).\n\
## v3.11.0\nPrevious notes\n";

    let cleaned = extract_latest_v3_changelog_markdown(mdx).unwrap();
    assert!(!cleaned.contains("3.12.0"));
    assert!(!cleaned.contains("OSS only note"));
    assert!(cleaned.contains("](https://cs-demo-manager.com/docs/guides/start)"));

    assert_eq!(
        extract_latest_v3_changelog_markdown("## v2.1.0\nNope"),
        Err(Part2Error::ChangelogNoVersionsFound)
    );
    assert_eq!(
        directive_class_names(DirectiveKind::Warning),
        &["directive", "warning"]
    );
    assert_eq!(parse_directive_kind("danger"), Some(DirectiveKind::Danger));

    let loading_vm = build_changelog_dialog_view("3.12.0", &ChangelogDialogState::loading());
    assert_eq!(loading_vm.title, "Changelog version 3.12.0");
    assert_eq!(
        loading_vm.body,
        ChangelogBodyView::Loading {
            spinner_size_px: 48
        }
    );

    let err_vm = build_changelog_dialog_view("3.12.0", &ChangelogDialogState::error("timeout"));
    assert_eq!(
        err_vm.body,
        ChangelogBodyView::Error {
            message: "Failed to load changelog."
        }
    );

    let ok_vm = build_changelog_dialog_view("3.12.0", &ChangelogDialogState::loaded("<p>hi</p>"));
    assert_eq!(
        ok_vm.body,
        ChangelogBodyView::Html {
            html: "<p>hi</p>".to_string()
        }
    );

    // Serde roundtrip sanity check
    let roundtrip: DemosAction = serde_json::from_str(
        &serde_json::to_string(&DemosAction::FuzzySearchTextChanged {
            text: "nuke".to_string(),
        })
        .unwrap(),
    )
    .unwrap();
    assert_eq!(
        roundtrip,
        DemosAction::FuzzySearchTextChanged {
            text: "nuke".to_string()
        }
    );
}
