use std::collections::{HashMap, HashSet};

use super::{
    apply_audio_codec_blur, apply_crf_blur, apply_encoder_software_change,
    apply_ffmpeg_audio_bitrate, apply_ffmpeg_input_parameters_blur,
    apply_ffmpeg_output_parameters_blur, apply_framerate_blur, apply_height_blur,
    apply_hlae_config_folder_toggle, apply_hlae_parameters_change, apply_video_codec_blur,
    apply_video_container, build_clutches_panel, build_copy_player_data_item, build_crf_input_view,
    build_encoder_software_select, build_end_reason_panel, build_ffmpeg_browse_button,
    build_ffmpeg_install_button, build_ffmpeg_section, build_ffmpeg_update_button,
    build_hlae_browse_button, build_hlae_config_folder_path_view, build_hlae_install_button,
    build_hlae_section, build_hlae_update_button, build_match_comparisons,
    build_match_information_view, build_player_action_bar, build_player_headline_stats,
    build_player_rounds, build_player_rounds_view, build_player_stats_group,
    build_player_switcher, build_player_weapons_section, build_players_economy_chart,
    build_players_information, build_round_comment_icon, build_round_entry, build_round_page,
    build_round_tags_view, build_round_top_bar, build_rounds_entries, build_rounds_history,
    build_rounds_navigation_bar, build_rounds_overview, build_rounds_timeline,
    build_scoreboard_columns, build_scoreboard_context_menu, build_scoreboard_view,
    build_sprays_section, build_weapons_stats, build_weapons_table,
    build_concatenate_sequences_checkbox, evaluate_add_video_to_queue_click,
    execute_copy_crosshair_config, execute_update_round_comment, execute_update_round_tags,
    get_match_stat_averages, get_visible_weapons, handle_add_video_send_result,
    handle_player_round_keydown, handle_player_switcher_keydown, handle_round_keydown,
    handle_rounds_overview_keydown, kill_death_diff_sort, nullable_number_sort,
    reduce_ffmpeg_state, reduce_hlae_state, resolve_match_players_loader,
    resolve_match_players_view, round_end_reason_text, select_current_match,
    select_current_match_checksum, select_current_match_map, select_current_round,
    select_is_ffmpeg_installed, select_is_ffmpeg_update_available, select_match_overview,
    select_unsafe_current_match, AddVideoToQueueClickOutcome, AddVideoToQueueSendResult,
    BombDefused, BombExploded, BombPlanted, ButtonVariant, ChickenDeath, Clutch,
    CopyCrosshairConfigOutcome, CrosshairDecodeError, Damage, DeathNoticesDurationInputState,
    DeltaTrend, DemoSource, EconomyType, EncoderSoftware, ErrorCode, FfmpegAction, FfmpegState,
    FocusCameraPlayerSelectState, Game, GeneratePlayerEventsDialogState, HlaeAction,
    HlaeConfigFolderToggleOutcome, HlaeSettings, HlaeState, HostageRescued, KeyboardEventInput,
    Kill, MapInfo, MatchData, MatchEntityState, MatchOverviewContext, MatchPlayer,
    MatchSelectorError, PlayDemoAtTickAction, PlayDemoAtTickButtonState,
    PlayerColor, PlayerEconomy, PlayerSequenceEvent, RecordingOutput, Round, RoundCommentInputProps,
    RoundEndReason, RoundPageView, RoundsNavError, RoundsOverviewView, ScoreboardFormatterKind,
    SelectPlayerDialogState, Shot, TagInfo, Team, TeamNumber, TimelineAlignment, ToastType,
    UpdateRoundCommentOutcome, UpdateRoundTagsOutcome, VideoContainer, VideoSequence,
    VideoSettings, WeaponAverageSpray, BYTES_PER_GIB, GRENADE_FLASHBANG, GRENADE_INCENDIARY,
    GRENADE_MOLOTOV, GRENADE_SMOKE, PORTED_SOURCE_FILES, ROUTE_VIDEOS, WEAPON_KNIFE,
};
use std::cmp::Ordering;

fn make_player(steam_id: &str, name: &str, team_name: &str) -> MatchPlayer {
    MatchPlayer {
        steam_id: steam_id.to_string(),
        name: name.to_string(),
        team_name: team_name.to_string(),
        ..MatchPlayer::default()
    }
}

fn sample_match() -> MatchData {
    let mut p1 = make_player("76561198000000001", "Alpha", "Team A");
    p1.score = 40;
    p1.kill_count = 18;
    p1.death_count = 4;
    p1.assist_count = 3;
    p1.kill_death_ratio = 4.5;
    p1.headshot_count = 9;
    p1.headshot_percentage = 50.0;
    p1.average_damage_per_round = 95.0;
    p1.average_kills_per_round = 1.2;
    p1.average_deaths_per_round = 0.27;
    p1.hltv_rating2 = 1.55;
    p1.kast = 85.0;
    p1.utility_damage = 120;
    p1.average_utility_damage_per_round = 8.0;
    p1.average_time_to_damage = Some(400.0);
    p1.average_time_to_kill = Some(600.0);
    p1.crosshair_share_code = Some("CSGO-ABCDE-FGHIJ-KLMNO-PQRST-UVWXY".to_string());
    p1.rank = 21000;
    p1.last_ban_date = Some("2025-01-01".to_string());
    p1.first_kill_count = 3;
    p1.first_death_count = 1;
    p1.inspect_weapon_count = 5;
    p1.death_while_inspecting_weapon_count = 1;
    p1.color = Some(PlayerColor::Blue);

    let mut p2 = make_player("76561198000000002", "Beta", "Team B");
    p2.score = 30;
    p2.kill_count = 4;
    p2.death_count = 18;
    p2.kill_death_ratio = 0.22;
    p2.headshot_count = 1;
    p2.headshot_percentage = 25.0;
    p2.average_damage_per_round = 55.0;
    p2.average_kills_per_round = 0.27;
    p2.average_deaths_per_round = 1.2;
    p2.hltv_rating2 = 0.55;
    p2.kast = 45.0;
    p2.utility_damage = 20;
    p2.average_time_to_damage = Some(800.0);
    p2.average_time_to_kill = None;
    p2.rank = 18;

    let r1 = Round {
        match_checksum: "abc123".to_string(),
        number: 1,
        start_tick: 100,
        freezetime_end_tick: 500,
        end_tick: 5000,
        end_officially_tick: 5200,
        duration: 95_000,
        team_a_side: TeamNumber::Ct,
        team_b_side: TeamNumber::T,
        team_a_score: 1,
        team_b_score: 0,
        winner_side: TeamNumber::Ct,
        winner_team_name: "Team A".to_string(),
        end_reason: RoundEndReason::BombDefused as i32,
        team_a_start_money: 4000,
        team_b_start_money: 4000,
        team_a_money_spent: 3500,
        team_b_money_spent: 3200,
        team_a_equipment_value: 4500,
        team_b_equipment_value: 4200,
        team_a_economy_type: EconomyType::Pistol,
        team_b_economy_type: EconomyType::Pistol,
        comment: "Great pistol hold".to_string(),
        tag_ids: (0..12).map(|i| format!("tag-{i}")).collect(),
    };
    let r2 = Round {
        match_checksum: "abc123".to_string(),
        number: 2,
        start_tick: 5300,
        freezetime_end_tick: 5700,
        end_tick: 10000,
        end_officially_tick: 10200,
        duration: 72_000,
        team_a_side: TeamNumber::T,
        team_b_side: TeamNumber::Ct,
        team_a_score: 1,
        team_b_score: 1,
        winner_side: TeamNumber::Ct,
        winner_team_name: "Team B".to_string(),
        end_reason: RoundEndReason::CtWin as i32,
        team_a_start_money: 15000,
        team_b_start_money: 18000,
        team_a_money_spent: 10000,
        team_b_money_spent: 16000,
        team_a_equipment_value: 11000,
        team_b_equipment_value: 21000,
        team_a_economy_type: EconomyType::ForceBuy,
        team_b_economy_type: EconomyType::Full,
        comment: String::new(),
        tag_ids: vec!["tag-0".to_string()],
    };

    MatchData {
        checksum: "abc123".to_string(),
        game: Game::Cs2,
        demo_file_path: "/demos/match1.dem".to_string(),
        map_name: "de_mirage".to_string(),
        name: "Match 1".to_string(),
        client_name: "CS2".to_string(),
        server_name: "Valve EU".to_string(),
        source: DemoSource::Valve,
        date: "2026-01-15T12:30:00Z".to_string(),
        duration: 1865.0,
        tickrate: 64.0,
        frame_rate: 64.0,
        team_a: Team {
            name: "Team A".to_string(),
            score: 13,
        },
        team_b: Team {
            name: "Team B".to_string(),
            score: 9,
        },
        tag_ids: vec!["m-tag-1".to_string()],
        players: vec![p1, p2],
        rounds: vec![r1, r2],
        kills: vec![
            Kill {
                id: 1,
                round_number: 1,
                tick: 1000,
                killer_steam_id: Some("76561198000000001".to_string()),
                killer_name: "Alpha".to_string(),
                killer_side: TeamNumber::Ct,
                victim_steam_id: "76561198000000002".to_string(),
                victim_name: "Beta".to_string(),
                victim_side: TeamNumber::T,
                weapon_name: "AK-47".to_string(),
                is_headshot: true,
                is_killer_airborne: true,
                is_trade_kill: true,
                time_to_kill: Some(320.0),
                ..Kill::default()
            },
            Kill {
                id: 2,
                round_number: 2,
                tick: 7000,
                killer_steam_id: Some("76561198000000002".to_string()),
                killer_name: "Beta".to_string(),
                killer_side: TeamNumber::Ct,
                victim_steam_id: "76561198000000001".to_string(),
                victim_name: "Alpha".to_string(),
                victim_side: TeamNumber::T,
                weapon_name: "M4A1-S".to_string(),
                is_trade_death: true,
                is_victim_blinded: true,
                ..Kill::default()
            },
        ],
        damages: vec![
            // Enemy damage
            Damage {
                round_number: 1,
                tick: 900,
                attacker_steam_id: "76561198000000001".to_string(),
                attacker_side: TeamNumber::Ct,
                victim_steam_id: "76561198000000002".to_string(),
                victim_side: TeamNumber::T,
                victim_team_name: "Team B".to_string(),
                weapon_name: "Nova".to_string(),
                health_damage: 30,
            },
            // Same-tick shotgun pellet (must count as 1 hit)
            Damage {
                round_number: 1,
                tick: 900,
                attacker_steam_id: "76561198000000001".to_string(),
                attacker_side: TeamNumber::Ct,
                victim_steam_id: "76561198000000002".to_string(),
                victim_side: TeamNumber::T,
                victim_team_name: "Team B".to_string(),
                weapon_name: "Nova".to_string(),
                health_damage: 25,
            },
            // Team damage (excluded from player round damage, included in own_team_damage)
            Damage {
                round_number: 1,
                tick: 950,
                attacker_steam_id: "76561198000000001".to_string(),
                attacker_side: TeamNumber::Ct,
                victim_steam_id: "76561198000000001".to_string(),
                victim_side: TeamNumber::Ct,
                victim_team_name: "Team A".to_string(),
                weapon_name: "HE Grenade".to_string(),
                health_damage: 10,
            },
        ],
        shots: vec![
            Shot {
                round_number: 1,
                tick: 900,
                player_steam_id: "76561198000000001".to_string(),
                weapon_name: "Nova".to_string(),
                fire_mode: 0,
                is_player_controlling_bot: false,
            },
            Shot {
                round_number: 1,
                tick: 1100,
                player_steam_id: "76561198000000001".to_string(),
                weapon_name: WEAPON_KNIFE.to_string(),
                fire_mode: 0,
                is_player_controlling_bot: false,
            },
            Shot {
                round_number: 1,
                tick: 1200,
                player_steam_id: "76561198000000001".to_string(),
                weapon_name: GRENADE_FLASHBANG.to_string(),
                fire_mode: 0,
                is_player_controlling_bot: false,
            },
            Shot {
                round_number: 1,
                tick: 1300,
                player_steam_id: "76561198000000001".to_string(),
                weapon_name: GRENADE_MOLOTOV.to_string(),
                fire_mode: 0,
                is_player_controlling_bot: false,
            },
            Shot {
                round_number: 1,
                tick: 1400,
                player_steam_id: "76561198000000001".to_string(),
                weapon_name: GRENADE_INCENDIARY.to_string(),
                fire_mode: 0,
                is_player_controlling_bot: false,
            },
            Shot {
                round_number: 1,
                tick: 1500,
                player_steam_id: "76561198000000001".to_string(),
                weapon_name: GRENADE_SMOKE.to_string(),
                fire_mode: 0,
                is_player_controlling_bot: false,
            },
        ],
        clutches: vec![Clutch {
            round_number: 1,
            tick: 2500,
            clutcher_steam_id: "76561198000000001".to_string(),
            clutcher_name: "Alpha".to_string(),
            side: TeamNumber::Ct,
            opponent_count: 2,
            won: true,
        }],
        bombs_planted: vec![BombPlanted {
            round_number: 1,
            planter_steam_id: "76561198000000002".to_string(),
            is_planter_controlling_bot: false,
            site: "A".to_string(),
        }],
        bombs_defused: vec![BombDefused {
            round_number: 1,
            defuser_steam_id: "76561198000000001".to_string(),
            is_defuser_controlling_bot: false,
            site: "A".to_string(),
        }],
        bombs_exploded: vec![BombExploded {
            round_number: 2,
            site: "B".to_string(),
        }],
        hostages_rescued: vec![HostageRescued {
            round_number: 1,
            player_steam_id: "76561198000000001".to_string(),
            is_player_controlling_bot: true,
        }],
        chicken_deaths: vec![ChickenDeath {
            round_number: 1,
            killer_steam_id: "76561198000000001".to_string(),
        }],
        players_economies: vec![
            PlayerEconomy {
                round_number: 1,
                player_steam_id: "76561198000000001".to_string(),
                start_money: 800,
                money_spent: 650,
                equipment_value: 950,
                economy_type: EconomyType::Pistol,
            },
            PlayerEconomy {
                round_number: 1,
                player_steam_id: "76561198000000002".to_string(),
                start_money: 800,
                money_spent: 700,
                equipment_value: 900,
                economy_type: EconomyType::Pistol,
            },
        ],
    }
}

#[test]
fn manifest_contains_all_91_unique_paths() {
    assert_eq!(PORTED_SOURCE_FILES.len(), 91);
    let unique: HashSet<&str> = PORTED_SOURCE_FILES.iter().copied().collect();
    assert_eq!(unique.len(), 91);
}

#[test]
fn match_selectors_and_overview_context() {
    let empty = MatchEntityState { match_data: None };
    assert!(select_unsafe_current_match(&empty).is_none());
    assert_eq!(
        select_current_match(&empty),
        Err(MatchSelectorError::CurrentMatchNotDefined)
    );
    assert_eq!(
        select_current_match_checksum(&empty),
        Err(MatchSelectorError::CurrentMatchNotDefined)
    );

    let state = MatchEntityState {
        match_data: Some(sample_match()),
    };
    assert_eq!(select_current_match_checksum(&state).unwrap(), "abc123");
    let maps = vec![
        MapInfo {
            name: "de_mirage".to_string(),
            game: Game::Csgo,
            thumbnail_src: None,
        },
        MapInfo {
            name: "de_mirage".to_string(),
            game: Game::Cs2,
            thumbnail_src: Some("/mirage.png".to_string()),
        },
    ];
    assert_eq!(
        select_current_match_map(&state, &maps)
            .unwrap()
            .and_then(|m| m.thumbnail_src.as_deref()),
        Some("/mirage.png")
    );

    let bad_ctx: MatchOverviewContext<i32> = MatchOverviewContext {
        table_team_a: Some(1),
        table_team_b: None,
    };
    assert_eq!(
        select_match_overview(&bad_ctx),
        Err(MatchSelectorError::MissingMatchOverviewContext)
    );
    let ok_ctx = MatchOverviewContext {
        table_team_a: Some("A"),
        table_team_b: Some("B"),
    };
    assert_eq!(select_match_overview(&ok_ctx).unwrap(), (&"A", &"B"));
}

#[test]
fn scoreboard_columns_context_menu_info_and_timeline() {
    let match_data = sample_match();
    let defuse_cols = build_scoreboard_columns(true);
    let hostage_cols = build_scoreboard_columns(false);
    assert_eq!(defuse_cols.len(), 43);
    assert_eq!(hostage_cols.len(), 42);
    assert!(defuse_cols.iter().any(|c| c.id == "bomb-planted-count"));
    assert!(defuse_cols.iter().any(|c| c.id == "bomb-defused-count"));
    assert!(!hostage_cols.iter().any(|c| c.id == "bomb-planted-count"));
    assert!(hostage_cols.iter().any(|c| c.id == "hostage-rescued-count"));
    assert_eq!(
        ScoreboardFormatterKind::TimeToDamageNoUnit.format_opt_f64(None),
        "-"
    );
    assert_eq!(
        kill_death_diff_sort(&match_data.players[0], &match_data.players[1]),
        Ordering::Greater
    );
    assert_eq!(nullable_number_sort(Some(400.0), None), Ordering::Less);
    assert_eq!(nullable_number_sort(None, Some(400.0)), Ordering::Greater);

    let menu = build_scoreboard_context_menu(
        &match_data,
        "76561198000000001",
        "Alpha",
        "/demos/match1.dem",
        vec![],
    );
    assert!(menu.show_watch_player);
    assert!(menu.generate_video.is_some());
    assert!(menu.copy_data.crosshair_share_code.is_some());

    let copy_none = build_copy_player_data_item(&match_data, "76561198000000002");
    assert!(copy_none.crosshair_share_code.is_none());

    let bad = execute_copy_crosshair_config("BAD", |_| {
        Err(CrosshairDecodeError::InvalidCrosshairShareCode)
    });
    assert_eq!(
        bad,
        CopyCrosshairConfigOutcome::Error(super::ToastMessage {
            id: "copy-crosshair-config-error".to_string(),
            toast_type: ToastType::Error,
            content: "Invalid crosshair share code".to_string(),
        })
    );
    let ok = execute_copy_crosshair_config("CSGO-X", |_| Ok("cl_crosshairsize 2".to_string()));
    assert_eq!(
        ok,
        CopyCrosshairConfigOutcome::Copied("cl_crosshairsize 2".to_string())
    );

    let sub = GeneratePlayerEventsDialogState::new_for_rounds("76561198000000001")
        .submit(&match_data, VideoSettings::default());
    assert_eq!(sub.navigate_to, "/matches/abc123/video");
    assert_eq!(sub.navigate_delay_ms, 300);
    assert_eq!(sub.payload.start_seconds_before_event, 0);
    assert_eq!(sub.payload.perspective, None);

    let info = build_match_information_view(&match_data);
    assert_eq!(info.formatted_date_utc, "2026-01-15 12:30 UTC");
    assert_eq!(info.formatted_duration, "31m 05s");
    assert_eq!(info.team_scores.score_class_team_a, "text-green-700");
    assert_eq!(info.team_scores.score_class_team_b, "text-red-700");

    let timeline = build_rounds_timeline(&match_data.rounds);
    assert_eq!(timeline.len(), 2);
    assert_eq!(timeline[0].align_self, TimelineAlignment::FlexStart);
    assert!(timeline[0].is_next_round_side_switch);
    assert_eq!(timeline[1].align_self, TimelineAlignment::FlexEnd);
    assert!(!timeline[1].is_next_round_side_switch);

    let sb = build_scoreboard_view("Team A", 13, 9, false, vec![]);
    assert_eq!(sb.loading_message.as_deref(), Some("Loading…"));
}

// Faithful port of all 8 tests from get-match-stat-averages.test.ts
#[test]
fn match_stat_averages_all_upstream_cases() {
    let mut a = MatchPlayer::default();
    let mut b = MatchPlayer::default();
    a.average_damage_per_round = 60.0;
    b.average_damage_per_round = 90.0;
    let avg = get_match_stat_averages(&[a, b]);
    assert_eq!(avg.average_damage_per_round.average, 75.0);
    assert_eq!(avg.average_damage_per_round.best, 90.0);

    let mut a = MatchPlayer::default();
    let mut b = MatchPlayer::default();
    a.average_deaths_per_round = 0.5;
    b.average_deaths_per_round = 0.75;
    assert_eq!(get_match_stat_averages(&[a, b]).average_deaths_per_round, 0.625);

    let mut a = MatchPlayer::default();
    let mut b = MatchPlayer::default();
    a.kill_count = 18;
    a.death_count = 4;
    a.kill_death_ratio = 4.5;
    b.kill_count = 4;
    b.death_count = 18;
    b.kill_death_ratio = 0.22;
    let kd = get_match_stat_averages(&[a, b]).kill_death_ratio;
    assert_eq!(kd.average, 1.0);
    assert_eq!(kd.best, 4.5);

    let mut a = MatchPlayer::default();
    a.kill_count = 2;
    a.kill_death_ratio = 2.0;
    let kd_zero_deaths = get_match_stat_averages(&[a, MatchPlayer::default()]).kill_death_ratio;
    assert_eq!(kd_zero_deaths.average, 2.0);
    assert_eq!(kd_zero_deaths.best, 2.0);

    let mut a = MatchPlayer::default();
    let mut b = MatchPlayer::default();
    a.kill_count = 1;
    a.headshot_count = 1;
    a.headshot_percentage = 100.0;
    b.kill_count = 9;
    b.headshot_count = 1;
    b.headshot_percentage = 11.1;
    let hs = get_match_stat_averages(&[a, b]).headshot_percentage;
    assert!((hs.average - 20.0).abs() < 1e-9);
    assert_eq!(hs.best, 100.0);

    let hs_empty = get_match_stat_averages(&[MatchPlayer::default(), MatchPlayer::default()])
        .headshot_percentage;
    assert_eq!(hs_empty.average, 0.0);
    assert_eq!(hs_empty.best, 0.0);

    let mut a = MatchPlayer::default();
    let mut b = MatchPlayer::default();
    a.average_time_to_damage = Some(400.0);
    a.average_time_to_kill = Some(600.0);
    b.average_time_to_damage = Some(800.0);
    b.average_time_to_kill = None;
    let t = get_match_stat_averages(&[a, b, MatchPlayer::default()]);
    assert_eq!(t.average_time_to_damage, Some(600.0));
    assert_eq!(t.average_time_to_kill, Some(600.0));

    let none_t = get_match_stat_averages(&[MatchPlayer::default(), MatchPlayer::default()]);
    assert_eq!(none_t.average_time_to_damage, None);
    assert_eq!(none_t.average_time_to_kill, None);
}

#[test]
fn players_comparisons_panels_weapons_and_sprays() {
    let mut match_data = sample_match();
    let p1 = match_data.players[0].clone();
    let cmp = build_match_comparisons(&match_data, &p1);
    assert_eq!(cmp.kill_death_ratio.delta.as_ref().unwrap().trend, DeltaTrend::Better);
    // Lower DPR is better
    assert_eq!(
        cmp.average_deaths_per_round.delta.as_ref().unwrap().trend,
        DeltaTrend::Better
    );
    assert_eq!(
        cmp.average_time_to_damage
            .as_ref()
            .unwrap()
            .delta
            .as_ref()
            .unwrap()
            .trend,
        DeltaTrend::Better
    );

    let headline = build_player_headline_stats(&match_data, &p1);
    assert_eq!(headline.kill_death_ratio.big_value.as_deref(), Some("4.50"));
    assert_eq!(headline.headshots.caption.as_deref(), Some("9 headshots"));
    let group = build_player_stats_group(&p1);
    assert_eq!(group.opening_duels.rows[2].value, "75%");
    let weapons_section = build_player_weapons_section(&match_data, &p1);
    assert_eq!(
        weapons_section
            .inspections
            .as_ref()
            .unwrap()
            .inspections_label,
        "5 inspections"
    );

    // Shotgun pellet dedup: 2 damage events at same tick 900 with 1 shot => 1 hit, 100% accuracy
    let ws = build_weapons_stats(&match_data, &p1, Some(1));
    let nova = ws.iter().find(|w| w.weapon_name == "Nova").unwrap();
    assert_eq!(nova.damage_count, 55);
    assert_eq!(nova.shot_count, Some(1));
    assert_eq!(nova.hit_count, Some(1));
    assert_eq!(nova.accuracy, Some(100.0));
    let knife = ws.iter().find(|w| w.weapon_name == WEAPON_KNIFE).unwrap();
    assert_eq!(knife.shot_count, None);
    assert_eq!(knife.hit_count, None);
    let table = build_weapons_table(&match_data, &p1, None);
    assert!(table.total_row.is_some());

    // Sprays outdated detection
    for shot in &mut match_data.shots {
        shot.fire_mode = -1;
    }
    let empty_spray = build_sprays_section(&match_data, &p1, |_, _, _| Vec::new());
    assert!(empty_spray.empty_state.unwrap().is_analysis_outdated);

    let non_empty = build_sprays_section(&match_data, &p1, |m, _, _| {
        vec![WeaponAverageSpray {
            game: m.game,
            weapon_name: "AK-47".to_string(),
            weapon: Vec::new(),
            player: Vec::new(),
            spray_count: 3,
        }]
    });
    assert!(non_empty.empty_state.is_none());
    assert_eq!(non_empty.averages.len(), 1);
}

#[test]
fn player_rounds_switcher_and_loader() {
    let match_data = sample_match();
    let p1 = &match_data.players[0];
    let rounds = build_player_rounds(&match_data, p1);
    assert_eq!(rounds.len(), 2);
    assert!(rounds[0].has_won);
    assert_eq!(rounds[0].damage, 55); // team damage excluded
    assert!(rounds[0].is_opening_kill);
    assert!(rounds[0].has_defused_bomb);
    assert!(!rounds[0].has_rescued_hostage); // bot-controlled ignored
    assert!(rounds[1].has_died);

    let view = build_player_rounds_view(&match_data, p1, Some(1));
    assert!(view.is_defuse_map);
    assert!(view.columns[1].is_side_switch_before);
    assert_eq!(view.columns[0].clutch_badge.as_deref(), Some("1v2"));
    assert_eq!(view.columns[0].damage_bar_height_pct, 100.0);

    let shift_right = KeyboardEventInput {
        key: "ArrowRight",
        shift_key: true,
        ..KeyboardEventInput::default()
    };
    assert_eq!(handle_player_round_keydown(shift_right, &rounds, 1), Some(2));
    assert_eq!(handle_player_round_keydown(shift_right, &rounds, 2), Some(2));

    let switcher = build_player_switcher(&match_data, p1, "?round=1");
    let right = KeyboardEventInput {
        key: "ArrowRight",
        ..KeyboardEventInput::default()
    };
    let left = KeyboardEventInput {
        key: "ArrowLeft",
        ..KeyboardEventInput::default()
    };
    assert_eq!(
        handle_player_switcher_keydown(right, &switcher),
        Some("76561198000000002")
    );
    assert_eq!(
        handle_player_switcher_keydown(left, &switcher),
        Some("76561198000000002")
    );

    let action_bar = build_player_action_bar(&match_data, p1, "?round=1");
    assert!(action_bar.is_premier_rank);
    assert!(action_bar.show_ban_indicator);

    assert!(matches!(
        resolve_match_players_loader(&match_data),
        super::MatchPlayersLoaderOutcome::Navigate { .. }
    ));
    assert!(matches!(
        resolve_match_players_view(&match_data, Some("missing")),
        super::MatchPlayersViewOutcome::NotFound { .. }
    ));
}

#[test]
fn rounds_overview_and_round_detail_views() {
    let match_data = sample_match();
    let round1 = select_current_round(&match_data, 1).unwrap();
    let entry = build_round_entry(&match_data, round1);
    assert_eq!(entry.bomb_event_site.as_deref(), Some("A"));
    assert_eq!(entry.avatars_team_b[0].opacity, 0.3);
    assert_eq!(entry.avatars_team_a[0].kill_dot_colors.len(), 1);

    let entries = build_rounds_entries(&match_data);
    assert!(entries[0].show_side_switch_after);
    assert!(!entries[1].show_side_switch_after);

    let all_tags: Vec<TagInfo> = (0..12)
        .map(|i| TagInfo {
            id: format!("tag-{i}"),
            name: format!("Tag {i}"),
            color: "#fff".to_string(),
        })
        .collect();
    let history = build_rounds_history(&match_data, &all_tags);
    assert_eq!(history.columns[0].visible_tags.len(), 9);
    assert_eq!(history.grid_template_columns, "auto repeat(2, 40px)");

    assert!(matches!(
        build_rounds_overview(&match_data, &all_tags).unwrap(),
        RoundsOverviewView::Loaded { .. }
    ));
    assert_eq!(
        handle_rounds_overview_keydown(
            KeyboardEventInput {
                key: "ArrowRight",
                ..KeyboardEventInput::default()
            },
            "abc123",
            2
        ),
        Some("/matches/abc123/rounds/1".to_string())
    );

    let mut btn = PlayDemoAtTickButtonState::new("/d.dem", Game::Cs2, 500, "Watch", None, None);
    assert_eq!(btn.on_click(true), PlayDemoAtTickAction::ConfirmKillCounterStrike);
    assert!(matches!(btn.on_click(false), PlayDemoAtTickAction::WatchDemo(_)));
    let mut non_startable =
        PlayDemoAtTickButtonState::new("/d.dem", Game::Cs2D, 500, "Watch", None, None);
    assert!(!non_startable.is_visible);
    assert_eq!(non_startable.on_click(false), PlayDemoAtTickAction::Ignored);

    assert_eq!(
        build_rounds_navigation_bar(&match_data, None, None),
        Err(RoundsNavError::MissingChecksum)
    );
    let nav = build_rounds_navigation_bar(&match_data, Some("abc123"), Some(1)).unwrap();
    assert_eq!(nav.previous_round_url, "/matches/abc123/rounds/1");
    assert_eq!(nav.next_round_url, "/matches/abc123/rounds/2");

    assert_eq!(build_clutches_panel(&match_data, round1).lines.len(), 1);
    assert_eq!(
        build_end_reason_panel(round1).text,
        "The bomb has been defused!"
    );
    assert_eq!(round_end_reason_text(999), "Unknown");
    assert_eq!(build_round_comment_icon("hi").max_tooltip_height_px, 400);
    let comment_input = RoundCommentInputProps {
        checksum: "abc123".to_string(),
        number: 1,
        current_comment: "old".to_string(),
    };
    assert!(matches!(
        execute_update_round_comment(comment_input.to_update_payload("new"), true),
        UpdateRoundCommentOutcome::Dispatched(_)
    ));
    assert!(matches!(
        execute_update_round_comment(comment_input.to_update_payload("new"), false),
        UpdateRoundCommentOutcome::Error(_)
    ));

    let tags_view = build_round_tags_view(round1);
    assert_eq!(tags_view.visible_tag_ids.len(), 10);
    assert_eq!(tags_view.hidden_count_badge.as_deref(), Some("+2"));
    assert!(matches!(
        execute_update_round_tags("abc123", 1, vec![], false),
        UpdateRoundTagsOutcome::Error(_)
    ));

    let econ_chart = build_players_economy_chart(&match_data, round1);
    assert!(econ_chart.chart_option_team_a.x_axis_inverse);
    assert!(!econ_chart.chart_option_team_b.x_axis_inverse);
    assert_eq!(econ_chart.chart_option_team_a.x_axis_max, 950);
    assert_eq!(econ_chart.chart_height_team_a, 100);

    let info = build_players_information(&match_data, round1);
    assert_eq!(info.team_a[0].fire_grenades, 2);
    assert_eq!(info.team_a[0].chicken_kills, 1);
    assert_eq!(info.team_a[0].own_damage, 10);
    assert_eq!(info.team_a[0].own_team_damage, 10);
    assert_eq!(info.team_a[0].opponents_hurt, 1);

    let top = build_round_top_bar(&match_data, round1);
    assert_eq!(top.formatted_duration, "1:35");
    assert!(matches!(
        build_round_page(&match_data, "abc123", 1).unwrap(),
        RoundPageView::Loaded { .. }
    ));
    let json = serde_json::to_string(&build_round_page(&match_data, "abc123", 1).unwrap()).unwrap();
    let roundtrip: RoundPageView = serde_json::from_str(&json).unwrap();
    assert!(matches!(roundtrip, RoundPageView::Loaded { .. }));
    assert_eq!(
        handle_round_keydown(
            KeyboardEventInput {
                key: "ArrowLeft",
                ..KeyboardEventInput::default()
            },
            "abc123",
            1,
            2
        ),
        Some("/matches/abc123/rounds".to_string())
    );
}

#[test]
fn video_controls_ffmpeg_and_hlae_state_machines() {
    let mut match_data = sample_match();
    let mut settings = VideoSettings::default();
    let seqs = vec![VideoSequence {
        number: 1,
        start_tick: 100,
        end_tick: 500,
        player_focus_steam_id: None,
    }];

    assert_eq!(
        evaluate_add_video_to_queue_click(&match_data, settings.clone(), vec![], 0, false),
        AddVideoToQueueClickOutcome::Disabled
    );
    let warn = evaluate_add_video_to_queue_click(
        &match_data,
        settings.clone(),
        seqs.clone(),
        (41.0 * BYTES_PER_GIB) as u64,
        false,
    );
    assert!(matches!(
        warn,
        AddVideoToQueueClickOutcome::DiskSpaceWarning { required_gb, ref message, .. }
        if required_gb == 41.0 && message.contains("CS2")
    ));
    assert_eq!(
        handle_add_video_send_result(Ok(()), Game::Cs2),
        AddVideoToQueueSendResult::Navigate {
            route: ROUTE_VIDEOS.to_string()
        }
    );
    assert!(matches!(
        handle_add_video_send_result(Err(ErrorCode::DemoNotFound), Game::Csgo),
        AddVideoToQueueSendResult::Error(_)
    ));

    // Encoder software switches reset concatenateSequences
    settings.concatenate_sequences = true;
    assert!(build_concatenate_sequences_checkbox(&settings).is_some());
    assert!(build_encoder_software_select(&settings, true).is_some());
    assert!(build_encoder_software_select(&settings, false).is_none());
    apply_encoder_software_change(&mut settings, EncoderSoftware::VirtualDub);
    assert!(!settings.concatenate_sequences);
    assert!(build_concatenate_sequences_checkbox(&settings).is_none());
    apply_encoder_software_change(&mut settings, EncoderSoftware::FFmpeg);

    assert_eq!(apply_framerate_blur(&mut settings, "0"), 60);
    assert_eq!(apply_height_blur(&mut settings, "480"), 600);
    assert_eq!(apply_height_blur(&mut settings, "1080"), 1080);

    let mut dnd = DeathNoticesDurationInputState::new(5, true);
    dnd.set_raw_value("12");
    assert_eq!(dnd.commit_on_blur(), Some(12));

    let mut focus = FocusCameraPlayerSelectState::new(&match_data, None, None);
    assert!(!focus.is_checked());
    assert_eq!(
        focus.toggle_checked(true),
        Some("76561198000000001".to_string())
    );
    focus.select_player("76561198000000002");
    assert_eq!(focus.toggle_checked(false), None);
    assert_eq!(
        focus.toggle_checked(true),
        Some("76561198000000002".to_string())
    );

    // SelectPlayerDialog
    let weapons = get_visible_weapons(
        PlayerSequenceEvent::Kills,
        &["76561198000000001".to_string()],
        &match_data,
    );
    assert_eq!(weapons, vec!["AK-47".to_string()]);
    let mut dialog = SelectPlayerDialogState::new(&match_data, &settings, &HashMap::new());
    dialog.set_selected_event(PlayerSequenceEvent::Deaths, &match_data);
    assert_eq!(dialog.visible_weapons, vec!["M4A1-S".to_string()]);
    let sub = dialog.confirm(&match_data, settings.clone()).unwrap();
    assert_eq!(sub.event, PlayerSequenceEvent::Deaths);
    match_data.game = Game::Csgo;
    let mut csgo_dialog = SelectPlayerDialogState::new(&match_data, &settings, &HashMap::new());
    assert!(!csgo_dialog.uses_per_player_voices());
    csgo_dialog.set_csgo_voices_enabled(true, &match_data);
    assert_eq!(csgo_dialog.voice_steam_ids.len(), 2);

    // FFmpeg reducer, selectors, CRF warning, buttons
    let ff0 = FfmpegState::default();
    assert!(!select_is_ffmpeg_installed(&ff0));
    let ff1 = reduce_ffmpeg_state(
        &ff0,
        FfmpegAction::InitializeVideoSuccess {
            ffmpeg_version: Some("7.0".to_string()),
            ffmpeg_update_available: true,
        },
    );
    assert!(select_is_ffmpeg_installed(&ff1));
    assert!(select_is_ffmpeg_update_available(&ff1));
    assert_eq!(
        build_ffmpeg_update_button(&ff1, &settings.ffmpeg_settings, false).variant,
        ButtonVariant::Primary
    );
    assert!(build_ffmpeg_install_button(&ff1, &settings.ffmpeg_settings, false).is_disabled);
    assert!(!build_ffmpeg_browse_button(&ff1).is_disabled);
    let ff2 = reduce_ffmpeg_state(
        &ff1,
        FfmpegAction::UpdateSuccess {
            version: "7.1".to_string(),
        },
    );
    assert!(!select_is_ffmpeg_update_available(&ff2));
    assert_eq!(apply_audio_codec_blur(&mut settings, "  "), "libmp3lame");
    assert_eq!(apply_video_codec_blur(&mut settings, "libx265"), "libx265");
    apply_video_codec_blur(&mut settings, "libx264");
    assert_eq!(apply_crf_blur(&mut settings, "99"), 51);
    assert_eq!(apply_crf_blur(&mut settings, "-5"), 23);
    assert_eq!(apply_crf_blur(&mut settings, "0"), 0);
    assert!(build_crf_input_view(&settings)
        .lossless_compatibility_warning
        .is_some());
    assert!(apply_ffmpeg_input_parameters_blur(&mut settings, "-threads 4"));
    assert!(apply_ffmpeg_output_parameters_blur(&mut settings, "-crf 18"));
    assert!(build_crf_input_view(&settings).is_disabled);
    apply_ffmpeg_audio_bitrate(&mut settings, 320);
    apply_video_container(&mut settings, VideoContainer::Mkv);
    assert!(build_ffmpeg_section(&ff2, &settings, false, false).is_some());
    settings.recording_output = RecordingOutput::Images;
    assert!(build_ffmpeg_section(&ff2, &settings, false, false).is_none());

    // HLAE reducer, config folder toggle, buttons
    let hlae0 = HlaeState::default();
    assert!(build_hlae_browse_button(&hlae0).is_disabled);
    let hlae1 = reduce_hlae_state(
        &hlae0,
        HlaeAction::InstallSuccess {
            version: "2.170.0".to_string(),
        },
    );
    assert!(build_hlae_install_button(&hlae1, false).is_disabled);
    let hlae2 = reduce_hlae_state(
        &hlae1,
        HlaeAction::VersionChanged {
            version: Some("2.170.0".to_string()),
            is_update_available: true,
        },
    );
    assert_eq!(
        build_hlae_update_button(&hlae2, false).variant,
        ButtonVariant::Primary
    );
    let mut hlae_settings = HlaeSettings::default();
    assert_eq!(
        apply_hlae_config_folder_toggle(&mut hlae_settings, true, false, None),
        HlaeConfigFolderToggleOutcome::Cancelled
    );
    assert!(matches!(
        apply_hlae_config_folder_toggle(
            &mut hlae_settings,
            true,
            false,
            Some("C:\\hlae-cfg".to_string())
        ),
        HlaeConfigFolderToggleOutcome::Updated {
            config_folder_enabled: true,
            ..
        }
    ));
    apply_hlae_parameters_change(&mut hlae_settings, "-novid");
    assert!(!build_hlae_config_folder_path_view(&hlae_settings).is_input_disabled);
    assert!(build_hlae_section(&hlae2, &hlae_settings, false, false, false).is_none());
    assert!(build_hlae_section(&hlae2, &hlae_settings, true, false, false).is_some());
}
