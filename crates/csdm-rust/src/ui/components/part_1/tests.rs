use std::collections::HashSet;

use chrono::NaiveDate;

use super::*;

fn sample_demo(checksum: &str, file_path: &str) -> UiDemo {
    UiDemo {
        checksum: checksum.to_string(),
        name: format!("demo-{checksum}"),
        file_path: file_path.to_string(),
        game: Game::Cs2,
        source: DemoSource::FaceIt,
    }
}

fn sample_player(steam_id: &str, name: &str) -> UiMatchTablePlayer {
    UiMatchTablePlayer {
        steam_id: steam_id.to_string(),
        name: name.to_string(),
    }
}

#[test]
fn manifest_contains_exact_93_unique_paths() {
    assert_eq!(ported_source_count(), 93);
    assert_eq!(PORTED_SOURCE_FILES.len(), 93);
    let unique: HashSet<&str> = PORTED_SOURCE_FILES.iter().copied().collect();
    assert_eq!(unique.len(), 93);
}

#[test]
fn action_bar_layout_reflects_center_slot() {
    let without_center = resolve_action_bar_layout(&ActionBarProps::default());
    assert!(!without_center.has_center);
    assert!(!without_center.end_class_name.contains("justify-end"));

    let with_center = resolve_action_bar_layout(&ActionBarProps {
        center: Some("Title".to_string()),
        ..Default::default()
    });
    assert!(with_center.has_center);
    assert!(with_center.end_class_name.contains("justify-end"));
}

#[test]
fn avatar_initials_and_error_fallback() {
    assert_eq!(get_player_initials("Tapz_Silver"), "TS");
    assert_eq!(get_player_initials("-_Elo_-"), "EL");
    assert_eq!(get_player_initials("___"), "");
    assert_eq!(avatar_initials_font_size(100), 40);
    assert_eq!(avatar_initials_font_size(32), 13);

    let props = AvatarProps {
        avatar_url: Some("https://cdn.example/a.png".to_string()),
        player_name: Some("Tapz_Silver".to_string()),
        player_color: Some(PlayerColor::Blue),
        size: Some(40),
        show_name_on_hover: true,
    };
    let mut state = AvatarState::new();
    match state.resolve(&props, "default.png") {
        AvatarRenderPlan::Image { src, .. } => assert_eq!(src, "https://cdn.example/a.png"),
        other => panic!("expected image plan, got {other:?}"),
    }

    state.on_error(props.avatar_url.as_deref());
    match state.resolve(&props, "default.png") {
        AvatarRenderPlan::Initials {
            initials,
            pixel_size,
            font_size_px,
            border_class_name,
            fill_class_name,
            ..
        } => {
            assert_eq!(initials, "TS");
            assert_eq!(pixel_size, 40);
            assert_eq!(font_size_px, 16);
            assert_eq!(border_class_name, "border border-cs-blue");
            assert_eq!(fill_class_name, "bg-cs-blue/30");
        }
        other => panic!("expected initials plan, got {other:?}"),
    }
}

#[test]
fn collapse_panel_respects_enabled_flag_and_height_sync() {
    let mut disabled = CollapsePanelState::new(false);
    assert!(!disabled.toggle(180));
    assert!(!disabled.is_content_visible);
    assert_eq!(disabled.height_px, 0);

    let mut enabled = CollapsePanelState::new(true);
    assert!(enabled.toggle(240));
    assert!(enabled.is_content_visible);
    assert_eq!(enabled.height_style(), "240px");
    enabled.sync_height(300);
    assert_eq!(enabled.height_px, 300);
    assert!(enabled.toggle(300));
    assert_eq!(enabled.height_px, 0);
}

#[test]
fn button_click_guards_and_spinnable_and_watch_button() {
    let btn = ButtonProps::new("Save").with_variant(ButtonVariant::Primary);
    assert!(btn.should_fire_click(0));
    assert!(btn.should_fire_click(1));
    assert!(!btn.should_fire_click(2));
    assert!(!btn.with_disabled(true).should_fire_click(1));

    let analyze_empty = AnalyzeButtonProps {
        demos: Vec::new(),
        is_disabled: false,
        label: None,
    };
    assert!(analyze_empty.to_button().is_none());

    let share_empty = CopyShareCodeButtonProps {
        share_code: String::new(),
    };
    assert!(share_empty.to_copy_button().is_none());

    let install = InstallButtonProps {
        is_disabled: false,
        is_installing: true,
    }
    .to_spinnable_button();
    assert!(!install.effective_disabled()); // explicit Some(false) mirrors `isDisabled ?? isLoading`
    assert_eq!(install.label_opacity_class(), "opacity-0");

    let spinner_only = SpinnableButtonProps {
        label: "Go".to_string(),
        is_loading: true,
        is_disabled: None,
        variant: None,
        button_type: ButtonType::Button,
        form: None,
    };
    assert!(spinner_only.effective_disabled());
    assert_eq!(spinner_only.effective_variant(), ButtonVariant::Primary);

    let watch_props = WatchButtonProps {
        demo_path: Some("a.dem".to_string()),
        game: Game::Cs2,
        is_disabled: false,
        tick: Some(500),
        focus_steam_id: Some("7656".to_string()),
    };
    let mut watch_state = WatchButtonState::new();
    assert!(!watch_state.is_visible(&watch_props, true));
    assert!(watch_state.is_visible(&watch_props, false));
    watch_state.begin_check();
    assert!(watch_state.is_effectively_disabled(&watch_props));
    assert_eq!(
        watch_state.complete_check(&watch_props, true),
        WatchButtonAction::ShowCounterStrikeRunningDialog {
            demo_path: "a.dem".to_string(),
            start_tick: Some(500),
            focus_steam_id: Some("7656".to_string()),
        }
    );
    assert!(!watch_state.is_checking_cs_status);

    let reveal_win = RevealFolderInExplorerButtonProps {
        path: "C:\\demos".to_string(),
        is_disabled: false,
        variant: ButtonVariant::Default,
    };
    assert_eq!(reveal_win.to_button(Platform::Win32).label, "Reveal in Explorer");
    assert_eq!(reveal_win.to_button(Platform::Darwin).label, "Reveal in Finder");
    assert_eq!(
        reveal_win.resolve_click(false),
        RevealFolderOutcome::ShowErrorToast(ToastPayload {
            id: Some("folder-not-found".to_string()),
            content: "Folder not found".to_string(),
            kind: ToastKind::Error,
            on_click_browse_folder: None,
        })
    );
}

#[test]
fn context_menu_clamping_dismiss_and_submenu_timer() {
    let mut state: ContextMenuState<&str> = ContextMenuState::new();
    state.show(MenuPosition { x: 950.0, y: 760.0 }, "match-menu");
    let clamped = state
        .clamped_position(
            MenuSize { width: 200.0, height: 150.0 },
            MenuSize { width: 1000.0, height: 800.0 },
        )
        .expect("menu open");
    assert_eq!(clamped, MenuPosition { x: 800.0, y: 650.0 });

    assert!(state.handle_window_click(true));
    assert!(state.is_open());
    assert!(state.handle_key_down("Escape"));
    assert!(!state.is_open());

    state.show(MenuPosition { x: 10.0, y: 10.0 }, "player-menu");
    assert!(!state.handle_window_click(false));
    assert!(!state.is_open());

    let mut sub = SubContextMenuState::new();
    sub.on_mouse_enter(
        MenuItemRect { right: 980.0, bottom: 780.0, width: 224.0, height: 32.0 },
        MenuSize { width: 180.0, height: 120.0 },
        MenuSize { width: 1000.0, height: 800.0 },
    );
    assert!(sub.is_open);
    assert_eq!(sub.offset, MenuPosition { x: -180.0, y: -88.0 });
    sub.on_mouse_leave();
    sub.advance_time(50);
    assert!(sub.is_open);
    sub.advance_time(50);
    assert!(!sub.is_open);
}

#[test]
fn context_menu_items_domain_rules_and_voice_export_state_machine() {
    assert!(copy_sharecode_item(&["CSGO-1".to_string(), String::new()]).is_disabled);
    assert!(!copy_sharecode_item(&["CSGO-1".to_string()]).is_disabled);

    let many_ids: Vec<String> = (0..15).map(|i| format!("id{i}")).collect();
    assert_eq!(build_steam_profile_urls(&many_ids).len(), 10);

    let (pin_item, next_pin) = resolve_pin_player_item("765611", "765611");
    assert_eq!(pin_item.label, "Unpin this player");
    assert_eq!(next_pin, "");
    let (pin_item2, next_pin2) = resolve_pin_player_item("765611", "");
    assert_eq!(pin_item2.label, "Pin this player");
    assert_eq!(next_pin2, "765611");

    assert_eq!(build_watch_player_submenu(Game::Csgo).len(), 4);
    assert_eq!(build_watch_player_submenu(Game::Cs2).len(), 3);
    assert_eq!(
        resolve_watch_player_highlights_start("d.dem", "123", Game::Csgo, false),
        WatchPlayerActionsOutcome::DirectPlayback {
            demo_path: "d.dem".to_string(),
            steam_id: "123".to_string(),
            perspective: Perspective::Player,
            watch_type: WatchType::Highlights,
        }
    );
    assert_eq!(
        resolve_watch_player_highlights_start("d.dem", "123", Game::Cs2, false),
        WatchPlayerActionsOutcome::OpenSelectActionsPovDialog {
            demo_path: "d.dem".to_string(),
            player_steam_id: "123".to_string(),
            watch_type: WatchType::Highlights,
        }
    );

    let matches = vec![
        UiMatchTable {
            checksum: "c1".to_string(),
            share_code: "s1".to_string(),
            demo_file_path: "m1.dem".to_string(),
            players: vec![sample_player("1", "Alice"), sample_player("2", "Bob")],
        },
        UiMatchTable {
            checksum: "c2".to_string(),
            share_code: "s2".to_string(),
            demo_file_path: "m2.dem".to_string(),
            players: vec![sample_player("2", "Bob"), sample_player("3", "Cara")],
        },
    ];
    let summary = build_export_matches_summary(&matches).expect("non-empty");
    assert_eq!(summary.checksums, vec!["c1", "c2"]);
    assert_eq!(summary.unique_players.len(), 3);
    assert!(update_match_demo_location_item(&matches).is_disabled);
    assert_eq!(
        update_match_demo_location_error_toast(UiErrorCode::ChecksumsMismatch).content,
        "This demo is not the same as the one of the match"
    );

    let mut mode_state = SelectExportModeDialogState::new(Some(vec![sample_player("1", "Alice")]));
    assert_eq!(mode_state.mode, ExportVoiceMode::SingleFull);
    assert!(!mode_state.is_confirm_disabled());
    mode_state.selected_steam_ids.clear();
    assert!(mode_state.is_confirm_disabled());

    let mut voice_state = ExportPlayersVoiceDialogState::new("C:\\out");
    assert!(!voice_state.can_dismiss());
    voice_state.on_progress(1, 3);
    assert_eq!(voice_state.message, "Exporting demo 1 of 3...");
    voice_state.on_error("a.dem", UiErrorCode::CsVoiceExtractorNoVoiceDataFound);
    assert_eq!(voice_state.warnings, vec!["No voice data found for demo: a.dem"]);
    voice_state.on_error("a.dem", UiErrorCode::BadCpuType);
    assert!(voice_state.error.as_deref().unwrap().contains(ROSETTA_SUPPORT_URL));
    voice_state.on_done();
    assert!(voice_state.can_dismiss());
    assert_eq!(voice_state.message, "Export done.");
}

#[test]
fn date_picker_locale_and_csgo_release_validation() {
    assert_eq!(DatePickerLocale::from_locale_str("pt-BR"), DatePickerLocale::PtBr);
    assert_eq!(DatePickerLocale::from_locale_str("zh-CN"), DatePickerLocale::ZhCn);
    assert_eq!(DatePickerLocale::from_locale_str("unknown"), DatePickerLocale::EnUs);

    let min = csgo_release_date();
    assert_eq!(min, NaiveDate::from_ymd_opt(2011, 11, 30).unwrap());

    let bounds = DatePickerBounds::for_today(NaiveDate::from_ymd_opt(2026, 6, 15).unwrap());
    assert!(bounds.is_date_hidden(NaiveDate::from_ymd_opt(2011, 11, 29).unwrap()));
    assert!(!bounds.is_date_hidden(min));
    assert_eq!(bounds.end_month, NaiveDate::from_ymd_opt(2026, 12, 1).unwrap());

    let invalid = DatePickerProps {
        start_date: Some("2025-05-10".to_string()),
        end_date: Some("2025-05-01".to_string()),
        ..Default::default()
    };
    assert!(matches!(
        invalid.parse_range(),
        Err(ComponentError::InvertedDateRange { .. })
    ));

    let valid = DatePickerProps {
        start_date: Some("2025-05-01T12:00:00Z".to_string()),
        end_date: Some("2025-05-10".to_string()),
        reduced_motion: true,
        ..Default::default()
    };
    assert!(!valid.animate());
    assert!(valid.parse_range().is_ok());
}

#[test]
fn dialogs_state_machines_and_plurals() {
    let mut analyze = AnalyzeConfirmationDialogState::new(
        Vec::new(),
        vec![sample_demo("1", "a.dem")],
        2,
        1,
    );
    assert!(analyze.is_confirm_button_disabled());
    assert_eq!(
        analyze.warning_messages(),
        vec![
            "The demo's source is not supported",
            "2 demos are already in pending analyses",
            "1 demo is already in the database",
        ]
    );
    analyze.set_reanalyze(true);
    assert!(!analyze.is_confirm_button_disabled());
    assert_eq!(analyze.summary_message(), "1 demo will be analyzed");

    let mut change_src =
        ChangeDemosSourceDialogState::new(vec!["c1".to_string(), "c2".to_string()], Some(DemoSource::Valve));
    assert!(change_src.is_confirm_button_disabled());
    change_src.select_source(DemoSource::FaceIt);
    assert!(!change_src.is_confirm_button_disabled());
    let payload = change_src.begin_submit().expect("valid source");
    assert_eq!(payload.source, DemoSource::FaceIt);
    assert!(change_src.is_busy());
    let toast = change_src.finish_success();
    assert_eq!(toast.content, "2 demos updated");
    assert!(!change_src.is_open);

    assert!(CounterStrikeRunningDialogProps::default().close_on_confirm);

    let d1 = sample_demo("1", "one.dem");
    let d2 = sample_demo("2", "two.dem");
    let mut del_demos = DeleteDemosDialogState::new(vec![d1.clone(), d2.clone()]);
    assert_eq!(del_demos.title(), "Delete demos");
    assert_eq!(DeleteDemosDialogState::confirm_button_variant(), ButtonVariant::Danger);
    del_demos.begin_delete();
    assert!(del_demos.is_busy());
    let (deleted_paths, toasts) = del_demos.finish_delete(
        &DeleteDemosResult {
            deleted_demos: vec![d1],
            not_deleted_demos: vec![d2],
        },
        42,
    );
    assert_eq!(deleted_paths, vec!["one.dem"]);
    assert_eq!(toasts.len(), 2);
    assert_eq!(toasts[0].content, "The demo has been deleted.");
    assert_eq!(toasts[1].content, "The demo has not been deleted.");

    let mut del_matches = DeleteMatchesDialogState::new(vec!["m1".to_string()]);
    assert_eq!(
        del_matches.warning_message(),
        "The match will be deleted only from the database not your filesystem."
    );
    del_matches.begin_delete();
    del_matches.finish_error();
    assert_eq!(del_matches.error_message(), Some("An error occurred"));
    assert_eq!(del_matches.finish_success(), vec!["m1"]);
    assert!(!del_matches.is_open);

    let missing = DemoNotFoundDialogProps {
        demo_path: "missing.dem".to_string(),
    };
    assert_eq!(DemoNotFoundDialogProps::MESSAGE, "Demo not found.");
    assert_eq!(missing.demo_path, "missing.dem");
}

#[test]
fn serde_wire_formats_match_upstream_enums() {
    assert_eq!(serde_json::to_string(&DemoSource::FiveEPlay).unwrap(), r#""5eplay""#);
    assert_eq!(serde_json::to_string(&DemoSource::FaceIt).unwrap(), r#""faceit""#);
    assert_eq!(serde_json::to_string(&Game::Cs2Lt).unwrap(), r#""CS2 LT""#);
    assert_eq!(serde_json::to_string(&DemoType::Gotv).unwrap(), r#""GOTV""#);
    assert_eq!(serde_json::to_string(&ExportVoiceMode::SingleFull).unwrap(), r#""single-full""#);
    assert_eq!(serde_json::to_string(&Status::Loading).unwrap(), r#""loading""#);

    let range = DateRange {
        from: Some(NaiveDate::from_ymd_opt(2024, 1, 15).unwrap()),
        to: Some(NaiveDate::from_ymd_opt(2024, 2, 20).unwrap()),
    };
    let json = serde_json::to_string(&range).unwrap();
    let decoded: DateRange = serde_json::from_str(&json).unwrap();
    assert_eq!(decoded, range);
}
