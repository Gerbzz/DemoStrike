use chrono::{TimeZone, Utc};
use serde_json::json;
use std::collections::BTreeSet;

use super::*;

#[test]
fn manifest_count_and_uniqueness() {
    assert_eq!(ported_source_count(), 188);
    assert_eq!(PORTED_SOURCE_FILES.len(), 188);
    let unique: BTreeSet<&str> = PORTED_SOURCE_FILES.iter().copied().collect();
    assert_eq!(unique.len(), 188);
    for path in PORTED_SOURCE_FILES {
        assert!(
            path.starts_with("rust-candidate/upstream/cs-demo-manager/src/ui/settings/"),
            "unexpected path: {path}"
        );
    }
}

#[test]
fn default_settings_round_trip_and_schema_version() {
    let settings = default_settings();
    assert_eq!(settings.schema_version, CURRENT_SCHEMA_VERSION);
    assert_eq!(CURRENT_SCHEMA_VERSION, 16);
    assert_eq!(settings.database.mode, DatabaseMode::Embedded);
    assert_eq!(settings.database.port, 5432);
    assert_eq!(settings.ui.locale, "en");
    assert_eq!(settings.ui.theme, ThemeName::Dark);
    assert_eq!(settings.ui.initial_page, Page::Matches);
    assert_eq!(settings.analyze.max_concurrent_analyses, 4);
    assert_eq!(settings.playback.width, 1024);
    assert_eq!(settings.playback.height, 768);
    assert_eq!(settings.video.width, 1280);
    assert_eq!(settings.video.height, 720);
    assert_eq!(settings.viewer_2d.bomb_damage_opacity, 0.8);

    let serialized = serde_json::to_string(&settings).expect("serialize settings");
    let decoded: Settings = serde_json::from_str(&serialized).expect("deserialize settings");
    assert_eq!(decoded, settings);
}

#[test]
fn settings_overlay_and_reducer_transitions() {
    let mut overlay = SettingsOverlayState::default();
    assert!(!overlay.are_settings_visible);
    assert_eq!(overlay.category, SettingsCategory::Ui);
    assert_eq!(SettingsOverlayState::context_default_category(), SettingsCategory::Folders);

    overlay.open_settings(Some(SettingsCategory::Playback));
    assert!(overlay.are_settings_visible);
    assert!(overlay.app_element_inert);
    assert_eq!(overlay.category, SettingsCategory::Playback);

    let mut view = SettingsViewState::default();
    view.scroll_top = 240;
    view.on_category_change(SettingsCategory::Playback);
    assert_eq!(view.scroll_top, 0);
    assert!(view.content_focused);

    let behavior = SettingsOverlayBehavior::default();
    assert!(behavior.navigation_blocked);
    assert!(!behavior.handle_key_down("Enter", &mut overlay));
    assert!(overlay.are_settings_visible);
    assert!(behavior.handle_key_down("Escape", &mut overlay));
    assert!(!overlay.are_settings_visible);
    assert!(!overlay.app_element_inert);
    assert!(overlay.focus_restored);

    overlay.show_about();
    assert!(overlay.are_settings_visible);
    assert_eq!(overlay.category, SettingsCategory::About);

    overlay.toggle_settings_visibility();
    assert!(!overlay.are_settings_visible);

    assert_eq!(settings_tabs().len(), 13);
    assert_eq!(resolve_settings_panel(SettingsCategory::Cameras), SettingsPanel::CamerasSettings);
    assert_eq!(SettingsCategory::from_slug("ban"), Ok(SettingsCategory::Ban));
    assert!(SettingsCategory::from_slug("nope").is_err());

    let base = default_settings();
    let next = settings_reducer(
        &base,
        SettingsAction::InitializeVideoSuccess {
            output_folder_path: "C:\\Videos".to_string(),
        },
    );
    assert_eq!(next.video.output_folder_path, "C:\\Videos");
    let mut custom = next.clone();
    custom.pinned_player_steam_id = "76561198000000001".to_string();
    let applied = settings_reducer(
        &next,
        SettingsAction::SettingsUpdated {
            settings: Box::new(custom.clone()),
        },
    );
    assert_eq!(use_pinned_player_steam_id(&applied), "76561198000000001");
}

#[test]
fn settings_patch_merge_and_preserve_source_array() {
    let mut settings = default_settings();
    settings.demos.tag_ids = vec!["t1".to_string(), "t2".to_string()];

    let (replaced, _) = update_demos_settings(&settings, &json!({ "tagIds": ["t3"] })).unwrap();
    assert_eq!(replaced.demos.tag_ids, vec!["t3".to_string()]);

    let (appended, _) = use_update_settings(
        &settings,
        &json!({ "demos": { "tagIds": ["t3"] } }),
        Some(UpdateSettingsOptions {
            preserve_source_array: false,
        }),
    )
    .unwrap();
    assert_eq!(
        appended.demos.tag_ids,
        vec!["t1".to_string(), "t2".to_string(), "t3".to_string()]
    );
}

#[test]
fn about_info_and_reset_preserves_database() {
    let mut settings = default_settings();
    settings.database.mode = DatabaseMode::External;
    settings.database.hostname = "db.example.local".to_string();
    settings.database.port = 5433;
    settings.steam_api_key = "secret".to_string();

    let info = AppInformation {
        app_version: "3.15.0".to_string(),
        platform: "win32".to_string(),
        arch: "x64".to_string(),
        os_version: "10.0".to_string(),
        electron_version: "36.0.0".to_string(),
        chrome_version: "136.0.0".to_string(),
    };
    let migrations = vec![Migration {
        version: "16".to_string(),
        date: "2026-01-01".to_string(),
    }];
    let vm = build_about_view_model(
        &info,
        &settings,
        Some("16.2"),
        &migrations,
        "C:\\logs\\app.log",
        Some("C:\\logs\\pg.log".to_string()),
    );
    assert!(!vm.is_embedded_database);
    assert!(!vm.show_postgresql_log_button);
    assert!(vm.info_lines.iter().any(|l| l == "Database: external (db.example.local:5433)"));
    assert!(vm.info_lines.iter().any(|l| l == "v16 - 2026-01-01"));
    assert_eq!(about_credits().len(), 8);

    let mut dialog = ResetSettingsDialogState::default();
    let reset = dialog.confirm_with_result(&settings, Ok(())).expect("reset settings");
    assert!(dialog.reload_requested);
    assert_eq!(reset.database, settings.database);
    assert!(reset.steam_api_key.is_empty());

    assert_eq!(reveal_cs_log_button_label(Game::Cs2), "Reveal CS2 log file");
    assert_eq!(
        handle_reveal_cs_log_result(Err(ErrorCode::FileNotFound)),
        RevealCsLogOutcome::Toast(SettingsToast::error(None, "The log file does not exist"))
    );
    assert_eq!(clear_logs_toast(Ok(())).kind, ToastKind::Success);
    assert_eq!(SeeChangelogButtonModel::new().label(), "See Changelog");
}

#[test]
fn analyze_and_bans_behaviors() {
    let settings = default_settings();
    assert_eq!(max_concurrent_analyses_options().len(), 8);
    assert!(update_max_concurrent_analyses(&settings, 0).is_err());
    assert!(update_max_concurrent_analyses(&settings, 9).is_err());
    let (s, _) = update_max_concurrent_analyses(&settings, 6).unwrap();
    assert_eq!(s.analyze.max_concurrent_analyses, 6);
    let (s, _) = toggle_analyze_positions(&s, true).unwrap();
    let (s, _) = toggle_compute_time_to_damage(&s, false).unwrap();
    let (s, _) = toggle_ignore_ban_before_first_seen(&s, false).unwrap();
    assert!(s.analyze.analyze_positions);
    assert!(!s.analyze.compute_time_to_damage);
    assert!(!current_ignore_ban_before_first_seen(&s));

    let mut accounts = Vec::new();
    let mut dlg = AddIgnoredSteamAccountDialogState::new();
    assert!(dlg.is_submit_disabled());
    dlg.set_steam_identifier("76561198000697560");
    assert!(!dlg.is_submit_disabled());
    dlg.begin_submit();
    assert!(!dlg.can_dismiss());
    dlg.finish_submit(Err(ErrorCode::SteamAccountAlreadyIgnored), &mut accounts);
    assert_eq!(dlg.status, Status::Error);
    assert_eq!(dlg.error_message, "This account is already ignored.");
    let acc = IgnoredSteamAccount {
        steam_id: "76561198000697560".to_string(),
        name: "Player".to_string(),
        avatar: "https://example.com/a.png".to_string(),
    };
    dlg.finish_submit(Ok(acc), &mut accounts);
    assert!(!dlg.dialog_open);
    assert_eq!(accounts.len(), 1);
    assert_eq!(
        build_player_steam_profile_url("76561198000697560"),
        "https://steamcommunity.com/profiles/76561198000697560"
    );
    assert!(remove_ignored_steam_account(&mut accounts, "76561198000697560", Ok(())).is_none());
    assert!(accounts.is_empty());
}

#[test]
fn cameras_parsing_form_and_selection() {
    let spec = extract_coordinates_from_command("spec_goto 249.4 -608.6 226.9 4.0 117.0").unwrap();
    assert!((spec.x - 249.4).abs() < 1e-6);
    assert!((spec.pitch - 4.0).abs() < 1e-6);
    assert!((spec.yaw - 117.0).abs() < 1e-6);

    let setpos = extract_coordinates_from_command(
        "setpos 249.449814 -608.647339 226.903336;setang 3.952865 117.020721 0.000000",
    )
    .unwrap();
    assert!((setpos.z - 226.903336).abs() < 1e-6);
    assert!((setpos.yaw - 117.020721).abs() < 1e-6);

    let exact = extract_coordinates_from_command(
        "setpos_exact 10 20 30;setang_exact 5 90 0",
    )
    .unwrap();
    assert_eq!(exact.x, 10.0);
    assert!(extract_coordinates_from_command("spec_goto bad input").is_err());
    assert!(extract_coordinates_from_command("setpos 1 2 3").is_err());

    let mut form = open_add_camera_form(Game::Cs2, "de_dust2");
    assert!(!form.validate());
    assert_eq!(form.field(CameraFieldName::Name).error.as_deref(), Some("Name is required."));
    set_camera_name_field(&mut form, "A Site");
    assert!(handle_camera_coordinate_paste(&mut form, "spec_goto 100 -200 50 10 45"));
    let payload = build_camera_payload(&mut form).expect("valid camera payload");
    assert_eq!(payload.name, "A Site");
    assert_eq!(payload.color, DEFAULT_CAMERA_COLOR);
    assert_eq!(payload.y, -200.0);

    let cam = Camera {
        id: "c1".to_string(),
        name: "A Site".to_string(),
        game: Game::Cs2,
        map_name: "de_dust2".to_string(),
        x: 100.0,
        y: -200.0,
        z: 50.0,
        yaw: 45.0,
        pitch: 10.0,
        comment: String::new(),
        color: DEFAULT_CAMERA_COLOR.to_string(),
    };
    assert_eq!(format_spec_goto_command(&cam), "spec_goto 100 -200 50 10 45");

    let maps = vec![
        Map { id: "1".into(), name: "de_mirage".into(), game: Game::Cs2, pos_x: 0.0, pos_y: 0.0, threshold_z: 0.0, scale: 1.0 },
        Map { id: "2".into(), name: "DE_DUST2".into(), game: Game::Cs2, pos_x: 0.0, pos_y: 0.0, threshold_z: 0.0, scale: 1.0 },
    ];
    let cam_state = CamerasSettingsState::new(&maps);
    assert_eq!(cam_state.map_name, "DE_DUST2");
    assert_eq!(camera_game_options().len(), 2);
}

#[test]
fn database_dialogs_and_import_v2_validation() {
    let mut opt = OptimizeDatabaseDialogState::new();
    assert!(opt.is_confirm_disabled());
    opt.payload.clear_positions = true;
    assert!(!opt.is_confirm_disabled());
    opt.confirm_with_result(Ok(()));
    assert!(!opt.dialog_open);

    let mut import_dlg = ImportV2DataDialogState::default();
    let folders = vec![Folder {
        path: "C:\\Demos".to_string(),
        include_sub_folders: false,
    }];
    assert!(!import_dlg.validate(&folders));
    assert_eq!(
        import_dlg.error.as_deref(),
        Some("You must select a CS:DM V2 backup file.")
    );
    import_dlg.backup_file_path = "C:\\backup.json".to_string();
    assert!(!import_dlg.validate(&[]));
    assert_eq!(import_dlg.error.as_deref(), Some("You need at least one folder."));
    assert!(import_dlg.validate(&folders));
    import_dlg.import_comments = false;
    import_dlg.import_statuses = false;
    assert!(!import_dlg.validate(&folders));
    assert_eq!(
        ImportV2DataDialogState::map_error_code(ErrorCode::InvalidBackupFile),
        "The backup file is invalid."
    );

    let mut disc = DisconnectDatabaseDialogState::new();
    disc.confirm_with_result(Ok(()));
    assert!(disc.disconnected && disc.app_inert_reset && !disc.dialog_open);
    assert_eq!(database_mode_option_cards().len(), 2);
}

#[test]
fn downloads_folders_and_integrations() {
    let settings = default_settings();
    assert!(matches!(
        use_download_folder_path_or_err(&settings),
        Err(SettingsError::DownloadFolderNotSetup)
    ));
    let (settings, actions) = set_download_folder_path(&settings, "C:\\Downloads").unwrap();
    assert_eq!(use_download_folder_path(&settings), Some("C:\\Downloads"));
    assert_eq!(actions.len(), 2);
    let (settings, _) =
        toggle_third_party_startup_download(&settings, ThirdPartyDownloadProvider::FiveEPlay, false)
            .unwrap();
    assert!(!settings.download.download_5eplay_demos_at_startup);
    assert_eq!(faceit_account_url("AkiVer"), "https://www.faceit.com/en/players/AkiVer");
    assert_eq!(renown_account_url("123"), "https://renown.gg/profile/123");
    assert_eq!(five_eplay_account_url("99"), "https://arena.5eplay.com/data/player/99");
    let mut avatar = AccountAvatarModel::new(Some(""), "Bob", "default.png");
    assert_eq!(avatar.src, "default.png");
    avatar.on_error("fallback.png");
    assert_eq!(avatar.src, "fallback.png");

    let mut faceit_accounts = Vec::new();
    let mut f_state = AddFaceitAccountState {
        nickname: "AkiVer".into(),
        ..Default::default()
    };
    assert!(!f_state.submit(Err(ErrorCode::FaceItApiUnauthorized), &mut faceit_accounts));
    assert_eq!(
        f_state.error_message.as_deref(),
        Some("The API returned a 401 code, please check you API key.")
    );

    // Folders
    assert!(path_contains_invalid_csgo_chars("C:\\demos&1"));
    assert!(path_contains_invalid_csgo_chars("C:\\demos;1"));
    assert!(path_contains_invalid_csgo_chars("C:\\demos@1"));
    assert!(path_contains_invalid_csgo_chars("C:\\demos^1"));
    assert!(!path_contains_invalid_csgo_chars("C:\\CS2Demos\\2026"));

    let AddFolderOutcome::Added { settings: s1, .. } = add_folder(&settings, "C:\\D1").unwrap() else {
        panic!("expected Added");
    };
    assert!(matches!(
        add_folder(&s1, "C:\\D1").unwrap(),
        AddFolderOutcome::AlreadyExists { .. }
    ));
    let AddFolderOutcome::Added { settings: s2, .. } = add_folder(&s1, "C:\\D2").unwrap() else {
        panic!("expected Added");
    };
    assert_eq!(use_current_demo_folder(&s2), "C:\\D2");
    let (s3, _, _) = toggle_folder_sub_folders_inclusion(&s2, "C:\\D1", true).unwrap();
    assert!(s3.folders[0].include_sub_folders);
    let (s4, _, _) = remove_folder(&s3, "C:\\D2").unwrap();
    assert_eq!(use_current_demo_folder(&s4), "C:\\D1");
    let (s5, _) = toggle_archive_format_extraction(&s4, ArchiveFormat::Zst, true).unwrap();
    let (s5, _) = toggle_archive_format_extraction(&s5, ArchiveFormat::Zst, true).unwrap();
    assert_eq!(s5.auto_extract_demos_from_archives, vec![ArchiveFormat::Zst]);

    // Integrations
    let (applied, toast) =
        apply_steam_api_key_probe(&s5, "abc123", ApiKeyProbeOutcome::HttpStatus(200)).unwrap();
    let (s6, _) = applied.expect("steam key applied");
    assert_eq!(s6.steam_api_key, "abc123");
    assert_eq!(toast.unwrap().kind, ToastKind::Success);
    assert!(build_steam_api_key_probe_url("abc123").contains("key=abc123"));
    assert_eq!(build_faceit_auth_header("xyz"), "Bearer xyz");
    let (s7, _) = reset_steam_api_key(&s6).unwrap();
    assert!(s7.steam_api_key.is_empty());
    let (applied_err, toast_err) =
        apply_faceit_api_key_probe(&s7, "bad", ApiKeyProbeOutcome::HttpStatus(403)).unwrap();
    assert!(applied_err.is_none());
    assert_eq!(toast_err.unwrap().message, "Invalid API key");
}

#[test]
fn maps_form_and_png_validators() {
    let mut form = open_add_map_form(Game::Cs2);
    assert!(!form.validate());
    set_map_name_field(&mut form, "de_custom");
    set_map_pos_x_field(&mut form, "-2476");
    set_map_pos_y_field(&mut form, "3239");
    set_map_threshold_z_field(&mut form, "-100");
    set_map_scale_field(&mut form, "4.4");

    apply_radar_image(&mut form, Ok((ImageInfo { width: 1024, height: 512 }, "bad".into())));
    assert_eq!(
        form.field(MapFieldName::RadarBase64).error.as_deref(),
        Some("The radar image must be a square.")
    );
    apply_radar_image(&mut form, Ok((ImageInfo { width: 1024, height: 1024 }, "ok_radar".into())));
    assert_eq!(form.field(MapFieldName::RadarBase64).value, "ok_radar");
    assert!(form.field(MapFieldName::RadarBase64).error.is_none());

    apply_thumbnail_image(&mut form, Ok((ImageInfo { width: 601, height: 340 }, "bad".into())));
    assert!(form.field(MapFieldName::ThumbnailBase64).error.is_some());
    apply_thumbnail_image(&mut form, Ok((ImageInfo { width: 600, height: 340 }, "ok_thumb".into())));
    assert_eq!(form.field(MapFieldName::ThumbnailBase64).value, "ok_thumb");

    let payload = build_map_payload(&form).expect("valid map payload");
    assert_eq!(payload.name, "de_custom");
    assert_eq!(payload.scale, 4.4);

    let mut add_dlg = AddMapDialogState::new();
    let mut maps = Vec::new();
    add_dlg.finish_submit(Err(ErrorCode::MapAlreadyExists), &mut maps);
    assert_eq!(add_dlg.error.as_deref(), Some("This map already exists."));
    assert!(EditMapDialogState::new().name_disabled);
}

#[test]
fn playback_shared_tags_ui_and_video() {
    let settings = default_settings();
    assert_eq!(game_display_mode_options(Platform::Windows).len(), 3);
    assert_eq!(game_display_mode_options(Platform::Linux).len(), 2);
    assert!(validate_executable_path("C:\\Steam\\cs2.exe", Some("cs2.exe")));
    assert!(!validate_executable_path("C:\\Steam\\other.exe", Some("cs2.exe")));
    assert!(cs2_plugin_warning(Cs2PluginVersion::V14088, Platform::Windows).1.is_some());
    assert!(cs2_plugin_warning(Cs2PluginVersion::V14088, Platform::Linux).1.is_none());
    assert!(validate_delay_seconds(-1).is_err());
    assert!(validate_delay_seconds(31).is_err());
    assert_eq!(validate_delay_seconds(30), Ok(30));
    assert_eq!(parse_delay_change("10", 5), Some(10));
    assert_eq!(parse_delay_change("5", 5), None);
    assert_eq!(parse_delay_change("40", 5), None);

    let mut overlay = SettingsOverlayState::default();
    navigate_to_video_settings_from_hlae(&mut overlay);
    assert_eq!(overlay.category, SettingsCategory::Video);

    let vis_mac = PlaybackSettingsVisibility::for_platform(Platform::Mac);
    assert!(!vis_mac.show_cs2_plugin_select);
    let vis_linux = PlaybackSettingsVisibility::for_platform(Platform::Linux);
    assert!(vis_linux.show_linux_steam_runtime && !vis_linux.show_use_hlae);

    // Shared
    assert!(validate_game_width(799).is_err());
    assert_eq!(validate_game_width(800), Ok(800));
    assert!(validate_game_height(599).is_err());
    assert_eq!(validate_game_height(600), Ok(600));

    // Tags
    let mut tags = Vec::new();
    let mut add_tag = AddTagState::default();
    assert_eq!(add_tag.color, "#000000");
    assert!(add_tag.is_add_disabled());
    add_tag.name = "Clutch".to_string();
    let tag = Tag {
        id: "t1".into(),
        name: "Clutch".into(),
        color: "#ff0000".into(),
    };
    assert!(add_tag.finish_insert(Ok(tag.clone()), &mut tags).is_none());
    assert!(add_tag.name.is_empty());
    let mut entry = TagEntryState::new(tag);
    assert!(entry.finish_update(Err(ErrorCode::TagNameAlreadyTaken), &mut tags).is_none()); // unchanged -> noop
    entry.name = "Dup".to_string();
    let toast = entry.finish_update(Err(ErrorCode::TagNameAlreadyTaken), &mut tags).unwrap();
    assert_eq!(toast.message, "The name is already taken");
    assert_eq!(entry.name, "Clutch");

    // UI settings
    assert_eq!(language_options().len(), 7);
    let (s_ui, _, cls) = update_theme(&settings, ThemeName::Light).unwrap();
    assert_eq!(cls, "");
    assert_eq!(use_theme_name(&s_ui), ThemeName::Light);
    let sample = Utc.with_ymd_and_hms(2026, 5, 14, 9, 30, 45).unwrap();
    assert_eq!(validate_date_format("dd/MM/yyyy HH:mm:ss", sample).unwrap(), "14/05/2026 09:30:45");
    assert!(validate_date_format("qqq", sample).is_err());
    assert!(validate_date_timezone("Europe/Paris").is_ok());
    assert!(validate_date_timezone("UTC+02:00").is_ok());
    assert!(validate_date_timezone("Mars/Olympus_Mons").is_err());
    let mut hw = HardwareAccelerationConfirmState::new(false);
    let (s_hw, _) = hw.confirm(&s_ui).unwrap();
    assert!(hw.restart_requested);
    assert!(!s_hw.ui.enable_hardware_acceleration);

    // Video settings
    let win_vid = VideoSettingsViewModel::from_settings(&settings, Platform::Windows);
    let lin_vid = VideoSettingsViewModel::from_settings(&settings, Platform::Linux);
    assert!(win_vid.show_hlae_section && win_vid.recording.show_death_notices_duration);
    assert!(!lin_vid.show_hlae_section && !lin_vid.recording.show_death_notices_duration);
    assert!(win_vid.ffmpeg_location.change_disabled);
    assert!(win_vid.ffmpeg_location.reveal_disabled);
    assert!(win_vid.ffmpeg_location.reset_disabled);
    let err_toast = handle_enable_ffmpeg_custom_location(Err(ErrorCode::InvalidFfmpegExecutable))
        .unwrap_err();
    assert_eq!(err_toast.message, "Invalid FFmpeg executable");
    let (s_hlae, _) = set_hlae_config_folder(&settings, "C:\\HLAE\\cfg").unwrap();
    assert!(!HlaeConfigFolderModel::from_settings(&s_hlae).reveal_disabled);
    let (s_dur, _) = update_recording_death_notices_duration(&s_hlae, "12").unwrap().unwrap();
    assert_eq!(s_dur.video.death_notices_duration, 12);
    assert!(update_recording_death_notices_duration(&s_dur, "-1").unwrap().is_none());
}
