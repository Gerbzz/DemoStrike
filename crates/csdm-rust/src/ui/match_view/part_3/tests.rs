use std::collections::BTreeSet;

use chrono::{TimeZone, Utc};

use super::*;

fn sample_match() -> MatchSnapshot {
    MatchSnapshot {
        demo_file_path: String::from("/demos/dust2.dem"),
        checksum: String::from("abc123"),
        game: Game::Cs2,
        map_name: String::from("de_dust2"),
        tickrate: 64.0,
        tick_count: 100_000,
        players: vec![
            MatchPlayer {
                steam_id: String::from("76561198000000001"),
                name: String::from("Alice"),
            },
            MatchPlayer {
                steam_id: String::from("76561198000000002"),
                name: String::from("Bob"),
            },
            MatchPlayer {
                steam_id: String::from("76561198000000003"),
                name: String::from("Carol"),
            },
        ],
        rounds: vec![
            RoundSnapshot {
                number: 1,
                start_tick: 100,
                freezetime_end_tick: 500,
                end_tick: 3_700,
                comment: String::from("Pistol round"),
            },
            RoundSnapshot {
                number: 2,
                start_tick: 3_800,
                freezetime_end_tick: 4_200,
                end_tick: 7_400,
                comment: String::new(),
            },
        ],
        kills: vec![
            KillSnapshot {
                tick: 1_000,
                round_number: 1,
                killer_steam_id: String::from("76561198000000001"),
                killer_name: String::from("Alice"),
                victim_steam_id: String::from("76561198000000002"),
                victim_name: String::from("Bob"),
                weapon_name: String::from("ak47"),
                weapon_type: WeaponType::Rifle,
            },
            KillSnapshot {
                tick: 1_010,
                round_number: 1,
                killer_steam_id: String::from("76561198000000001"),
                killer_name: String::from("Alice"),
                victim_steam_id: String::from("76561198000000003"),
                victim_name: String::from("Carol"),
                weapon_name: String::from("ak47"),
                weapon_type: WeaponType::Rifle,
            },
            KillSnapshot {
                tick: 2_500,
                round_number: 1,
                killer_steam_id: String::from("world"),
                killer_name: String::from("World"),
                victim_steam_id: String::from("76561198000000002"),
                victim_name: String::from("Bob"),
                weapon_name: String::from("world"),
                weapon_type: WeaponType::World,
            },
        ],
        bombs_planted: vec![BombPlantedSnapshot {
            tick: 1_500,
            planter_steam_id: String::from("76561198000000001"),
            planter_name: String::from("Alice"),
            site: String::from("A"),
        }],
        bombs_defused: vec![BombDefusedSnapshot {
            tick: 2_200,
            defuser_steam_id: String::from("76561198000000002"),
            defuser_name: String::from("Bob"),
            site: String::from("A"),
        }],
        bombs_exploded: vec![BombExplodedSnapshot {
            tick: 6_000,
            planter_steam_id: String::from("76561198000000001"),
            site: String::from("B"),
        }],
    }
}

fn sample_cameras() -> Vec<CameraDefinition> {
    vec![
        CameraDefinition {
            id: String::from("cam-1"),
            name: String::from("A Long Overview"),
            color: String::from("#112233"),
            game: Game::Cs2,
            map_name: String::from("de_dust2"),
        },
        CameraDefinition {
            id: String::from("cam-2"),
            name: String::from("Mirage Window"),
            color: String::from("#445566"),
            game: Game::Cs2,
            map_name: String::from("de_mirage"),
        },
    ]
}

fn sample_sequence(number: i64, start_tick: i64, end_tick: i64) -> Sequence {
    Sequence {
        number,
        start_tick,
        end_tick,
        show_x_ray: true,
        show_assists: true,
        show_only_death_notices: false,
        players_options: vec![SequencePlayerOptions {
            steam_id: String::from("76561198000000001"),
            player_name: String::from("Alice"),
            show_kill: true,
            highlight_kill: false,
            is_voice_enabled: true,
        }],
        player_cameras: vec![],
        cameras: vec![],
        player_voices_enabled: false,
        record_audio: true,
        death_notices_duration: 5,
        cfg: None,
    }
}

#[test]
fn manifest_contains_91_unique_entries() {
    assert_eq!(PORTED_SOURCE_FILES.len(), 91);
    let unique: BTreeSet<&str> = PORTED_SOURCE_FILES.iter().copied().collect();
    assert_eq!(unique.len(), 91);
}

#[test]
fn hlae_state_reducer_and_selectors() {
    let state = HlaeState::default();
    assert!(!select_is_hlae_installed(&state));
    assert_eq!(select_installed_hlae_version(&state), None);
    assert!(!select_is_hlae_update_available(&state));

    let init = reduce_hlae_state(
        &state,
        HlaeAction::InitializeVideoSuccess {
            hlae_version: Some(String::from("2.160.0")),
            hlae_update_available: true,
        },
    );
    let slice = VideoHlaeSlice { hlae: init.clone() };
    assert!(select_is_hlae_installed(select_hlae_state(&slice)));
    assert_eq!(select_installed_hlae_version(&init), Some("2.160.0"));
    assert!(select_is_hlae_update_available(&init));

    let updated = reduce_hlae_state(
        &init,
        HlaeAction::UpdateSuccess {
            version: String::from("2.161.0"),
        },
    );
    assert_eq!(select_installed_hlae_version(&updated), Some("2.161.0"));
    assert!(!select_is_hlae_update_available(&updated));

    let mut settings = VideoSettings::default();
    assert!(select_is_hlae_enabled(&settings));
    settings.apply_patch(recording_system_patch(RecordingSystem::CounterStrike));
    assert!(!select_is_hlae_enabled(&settings));
}

#[test]
fn video_settings_visibility_and_placeholders() {
    let mut settings = VideoSettings::default();
    assert!(build_output_file_name_input(&settings).is_none());

    settings.concatenate_sequences = true;
    let vm = build_output_file_name_input(&settings).expect("input should be visible");
    assert_eq!(vm.placeholders.len(), 8);

    settings.apply_patch(output_file_name_blur_patch("  {map}_{game}_{date}_{time}_{encoder}_{resolution}_{framerate}_{checksum}  "));
    let now = Utc.with_ymd_and_hms(2027, 1, 2, 11, 22, 33).unwrap();
    let resolved = resolve_output_file_name_placeholders(
        &settings.output_file_name,
        &sample_match(),
        &settings,
        now,
    );
    assert_eq!(
        resolved,
        "de_dust2_CS2_2027-01-02_11-22-33_FFmpeg_1920x1080_60_abc123"
    );

    settings.apply_patch(recording_output_patch(RecordingOutput::Images));
    assert!(build_output_file_name_input(&settings).is_none());

    let output_select = build_recording_output_select(&settings);
    assert_eq!(output_select.options.len(), 3);
    assert_eq!(recording_output_label(RecordingOutput::ImagesAndVideo), "Images + video");

    let mut demo_loc = UpdateDemoLocationState::new("abc123", "/old/path.dem");
    assert!(demo_loc.missing_demo_message().contains("/old/path.dem"));
    assert_eq!(
        demo_loc.apply_update_result(Err(DemoLocationErrorCode::ChecksumsMismatch)),
        None
    );
    assert_eq!(
        demo_loc.error_message.as_deref(),
        Some("This demo checksum doesn't match the one associated with the match.")
    );
    assert_eq!(
        demo_loc.apply_update_result(Ok(Some(String::from("/new/path.dem")))),
        Some(String::from("/new/path.dem"))
    );
    assert_eq!(demo_loc.error_message, None);
}

#[test]
fn sequence_camera_generation_and_tables() {
    let match_data = sample_match();
    let form = GenerateCamerasForm {
        player_focus_steam_id: Some(String::from("76561198000000001")),
        kill_camera_pov: Some(KillCameraPov::Killer),
        before_kill_delay_seconds: 2,
    };
    let cameras = generate_player_cameras(&form, 500, 3_000, &match_data);
    // Focus player + 2 non-world kills (world kill skipped).
    assert_eq!(cameras.len(), 3);
    assert_eq!(cameras[0].tick, 500);
    assert_eq!(cameras[1].tick, 1_000 - 128);
    assert_eq!(cameras[2].tick, 1_010 - 128);

    let victim_form = GenerateCamerasForm {
        player_focus_steam_id: None,
        kill_camera_pov: Some(KillCameraPov::Victim),
        before_kill_delay_seconds: 1,
    };
    let victim_cameras = generate_player_cameras(&victim_form, 500, 3_000, &match_data);
    // Includes the world kill for victim POV.
    assert_eq!(victim_cameras.len(), 3);
    assert_eq!(victim_cameras[2].player_steam_id, "76561198000000002");

    let player_table = build_sequence_player_cameras_table(&cameras, &match_data);
    assert_eq!(player_table.sorted_column.direction, SortDirection::Desc);
    assert!(player_table.rows[0].tick >= player_table.rows[1].tick);
    assert_eq!(player_table.heading, "Player cameras (3)");
    assert_eq!(player_camera_row_id(&cameras[0]), "500-76561198000000001");

    let custom_cameras = vec![
        CustomCameraFocus {
            tick: 100,
            id: String::from("c1"),
            name: String::from("Low"),
            color: String::from("#000000"),
        },
        CustomCameraFocus {
            tick: 400,
            id: String::from("c2"),
            name: String::from("High"),
            color: String::from("#ffffff"),
        },
    ];
    let custom_table = build_sequence_custom_cameras_table(&custom_cameras);
    assert_eq!(custom_table.rows[0].tick, 400);
    assert_eq!(custom_camera_row_id(&custom_table.rows[0]), "400-c2");

    let pov_select = build_kill_focus_camera_pov_select(None, 2);
    assert!(!pov_select.is_options_visible);
    assert!(pov_select.seconds_input.is_disabled);
    assert_eq!(toggle_kill_camera_pov(true), Some(KillCameraPov::Killer));
    assert_eq!(toggle_kill_camera_pov(false), None);
}

#[test]
fn sequence_form_state_validation_and_columns() {
    let match_data = sample_match();
    let cameras = sample_cameras();
    let initial = sample_sequence(2, 500, 1_500);
    let mut form_state = SequenceFormState::from_sequence(&initial);
    // Matches upstream `SequenceFormProvider` default override.
    assert!(form_state.sequence.player_voices_enabled);

    form_state.on_start_tick_blur("abc");
    assert_eq!(form_state.sequence.start_tick, "1");
    form_state.on_end_tick_blur("nope", 64.0);
    assert_eq!(form_state.sequence.end_tick, "65");
    form_state.on_sequence_number_blur("");
    assert_eq!(form_state.sequence.number, "2");

    assert!(form_state.set_camera_at_tick("cam-1", 1_000, None, &cameras, &match_data));
    // Wrong map camera rejected.
    assert!(!form_state.set_camera_at_tick("cam-2", 1_200, None, &cameras, &match_data));
    assert!(form_state.set_camera_on_player_at_tick("76561198000000001", 1_000, None, &match_data));
    form_state.remove_camera_at_tick(1_000);
    assert!(form_state.sequence.cameras.is_empty());
    assert!(form_state.sequence.player_cameras.is_empty());

    let existing = vec![sample_sequence(1, 100, 300), initial.clone()];
    assert_eq!(
        validate_sequence_form(
            &SequenceForm {
                number: String::from("1"),
                ..form_state.sequence.clone()
            },
            2,
            &existing
        ),
        Err(SequenceValidationError::DuplicateSequenceNumber(1))
    );
    assert_eq!(
        validate_sequence_form(
            &SequenceForm {
                start_tick: String::from("500"),
                end_tick: String::from("500"),
                ..form_state.sequence.clone()
            },
            2,
            &existing
        ),
        Err(SequenceValidationError::EndTickNotGreaterThanStartTick)
    );
    assert_eq!(
        validate_sequence_form(
            &SequenceForm {
                number: String::from("0"),
                ..form_state.sequence.clone()
            },
            2,
            &existing
        ),
        Err(SequenceValidationError::InvalidSequenceNumber)
    );
    assert_eq!(validate_sequence_form(&form_state.sequence, 2, &existing), Ok(()));

    // Column parity: SequencePlayers includes voice for CS2 even on non-Windows;
    // bulk EditSequenceSettings player options table nests voice under is_windows.
    let cs2_linux = sequence_players_columns(false, Game::Cs2);
    assert!(cs2_linux.iter().any(|c| c.id == "voice"));
    assert!(!cs2_linux.iter().any(|c| c.id == "show-kills"));

    let cs2_win = sequence_players_columns(true, Game::Cs2);
    assert_eq!(cs2_win.len(), 5);

    let bulk_linux = bulk_sequence_players_options_columns(false, Game::Cs2);
    assert_eq!(bulk_linux.len(), 1);
    let bulk_win_csgo = bulk_sequence_players_options_columns(true, Game::Csgo);
    assert_eq!(bulk_win_csgo.len(), 3);
    let bulk_win_cs2 = bulk_sequence_players_options_columns(true, Game::Cs2);
    assert_eq!(bulk_win_cs2.len(), 4);

    assert_eq!(get_sequence_player_color(0), "#f7f52f");
    assert_eq!(get_sequence_player_color(9), "#84cc16");
    assert_eq!(get_sequence_player_color(10), "red");
}

#[test]
fn match_timeline_stacking_and_context_menus() {
    let match_data = sample_match();
    let cameras = sample_cameras();
    let player_cams = vec![
        PlayerCameraFocus {
            tick: 1_000,
            player_steam_id: String::from("76561198000000001"),
            player_name: String::from("Alice"),
        },
        PlayerCameraFocus {
            tick: 1_000,
            player_steam_id: String::from("76561198000000002"),
            player_name: String::from("Bob"),
        },
        PlayerCameraFocus {
            tick: 1_000,
            player_steam_id: String::from("unknown"),
            player_name: String::from("Ghost"),
        },
    ];
    let custom_cams = vec![CustomCameraFocus {
        tick: 1_200,
        id: String::from("cam-1"),
        name: String::from("A Long Overview"),
        color: String::from("#112233"),
    }];

    // At 0.1 px/tick, kills at 1000 and 1010 are 1px apart (< 20px iconSize), so kill #2 stacks.
    let layout = build_match_timeline_layout(&match_data, 500, 3_000, &player_cams, &custom_cams, 0.1);
    assert_eq!(layout.groups.len(), 5);
    assert_eq!(layout.groups[0].row_height, 48.0);
    let kills_group = &layout.groups[1];
    assert_eq!(kills_group.items[0].y, 0.0);
    assert_eq!(kills_group.items[1].y, 20.0);
    assert_eq!(kills_group.items[2].y, 0.0);
    assert_eq!(kills_group.height, 40.0);

    // First camera per tick wins and unknown steamId is ignored.
    assert_eq!(layout.player_camera_markers.len(), 1);
    assert_eq!(layout.player_camera_markers[0].background_color, "#f7f52f");
    assert_eq!(layout.start_time_marker.as_ref().unwrap().x, 50.0);
    assert_eq!(layout.end_time_marker.as_ref().unwrap().x, 300.0);

    let tick_menu = build_tick_context_menu(500, &match_data, &cameras);
    assert_eq!(tick_menu.len(), 3);

    let mut dialog = SelectSecondsDialogState::new(1_000, TickOperation::Minus);
    dialog.seconds_input = String::from("5");
    assert_eq!(dialog.compute_submit_tick(64.0, 100_000), Some(680));
    dialog.seconds_input = String::from("100");
    assert_eq!(dialog.compute_submit_tick(64.0, 100_000), None);
}

#[test]
fn sequences_reducer_disk_space_and_timeline() {
    let match_data = sample_match();
    let settings = VideoSettings::default();
    let mut state = SequencesByDemoFilePath::new();

    reduce_sequences(
        &mut state,
        SequencesAction::AddSequence {
            demo_file_path: match_data.demo_file_path.clone(),
            sequence: sample_sequence(2, 1_000, 1_640),
        },
    );
    reduce_sequences(
        &mut state,
        SequencesAction::AddSequence {
            demo_file_path: match_data.demo_file_path.clone(),
            sequence: sample_sequence(1, 500, 1_140),
        },
    );
    assert_eq!(state[&match_data.demo_file_path][0].number, 1);
    assert_eq!(state[&match_data.demo_file_path][1].number, 2);

    reduce_sequences(
        &mut state,
        SequencesAction::SwapSequences {
            demo_file_path: match_data.demo_file_path.clone(),
            current_number: 1,
            new_number: 2,
        },
    );
    assert_eq!(state[&match_data.demo_file_path][0].start_tick, 1_000);
    assert_eq!(state[&match_data.demo_file_path][1].start_tick, 500);

    reduce_sequences(
        &mut state,
        SequencesAction::GeneratePlayersKillsSequences(Box::new(GeneratePlayersEventPayload {
            steam_ids: vec![String::from("76561198000000001")],
            match_data: match_data.clone(),
            rounds: vec![1],
            perspective: Perspective::Player,
            weapons: vec![String::from("ak47")],
            settings: settings.clone(),
            start_seconds_before_event: 2.0,
            end_seconds_after_event: 2.0,
            preserve_existing_sequences: true,
            voice_steam_ids: None,
        })),
    );
    // Two adjacent kills merge into one sequence with a midpoint camera focus.
    let seqs = &state[&match_data.demo_file_path];
    assert_eq!(seqs.len(), 3);
    assert_eq!(seqs[2].number, 3);
    assert_eq!(seqs[2].player_cameras.len(), 2);
    assert_eq!(seqs[2].player_cameras[1].tick, 1_005);

    // Duration & disk space (CRF interpolation + summary + warning threshold).
    assert_eq!(get_crf_factor(0.0), 5.8);
    assert_eq!(get_crf_factor(23.0), 0.2);
    assert_eq!(get_crf_factor(51.0), 0.01);
    assert!(get_crf_factor(15.0) < 1.4 && get_crf_factor(15.0) > 0.2);

    let ffmpeg_bytes = compute_required_bytes(100.0, 740.0, 64.0, &settings);
    assert!(ffmpeg_bytes > 0.0);
    let mut tga_settings = settings.clone();
    tga_settings.recording_output = RecordingOutput::Images;
    let tga_bytes = compute_required_bytes(100.0, 740.0, 64.0, &tga_settings);
    assert!(tga_bytes > ffmpeg_bytes);

    let disk_vm = build_required_disk_space_view_model(25.0 * 1024.0 * 1024.0 * 1024.0);
    assert_eq!(disk_vm.label, "~25GB");
    assert!(disk_vm.is_warning);
    let small_vm = build_required_disk_space_view_model(50.0 * 1024.0 * 1024.0);
    assert_eq!(small_vm.label, "~50MB");
    assert!(!small_vm.is_warning);

    let summary = build_sequences_summary(seqs, match_data.tickrate, &settings);
    assert_eq!(summary.sequence_count, 3);
    assert_eq!(summary.count_label, "3 sequences");

    // Overlapping sequences timeline stacks Y by 120px.
    let timeline = build_sequences_timeline_group(&seqs[..2], 1.0, 64.0);
    assert_eq!(timeline.items[0].y, 0.0);
    assert_eq!(timeline.items[1].y, 120.0);
    assert_eq!(timeline.height, 240.0);

    // Bulk edit dialog state.
    assert_eq!(
        on_edit_sequences_settings_click(&[]),
        EditSequencesSettingsClickOutcome::ShowWarningToast {
            id: String::from("no-sequences"),
            message: String::from("No sequences to edit"),
        }
    );
    let mut edit_state = EditSequencesSettingsState::from_sequences(&seqs[..2]);
    edit_state.override_player_focus_steam_id = true;
    edit_state.player_focus_steam_id = Some(String::from("76561198000000002"));
    edit_state.override_cfg = true;
    edit_state.cfg = Some(String::from("sv_cheats 1"));
    let updated = edit_state.apply_to_sequences(&seqs[..2], &match_data, &[]);
    assert_eq!(updated[0].cfg.as_deref(), Some("sv_cheats 1"));
    assert_eq!(updated[0].player_cameras[0].player_name, "Bob");

    // Serde round-trip check.
    let json = serde_json::to_string(&updated[0]).expect("serialize sequence");
    let round_tripped: Sequence = serde_json::from_str(&json).expect("deserialize sequence");
    assert_eq!(round_tripped, updated[0]);
}
