//! Unit tests for `ui/rest/part_1` (`ui/player`, `ui/videos`, `ui/xlsx`).

use std::collections::{BTreeMap, BTreeSet};

use super::PORTED_SOURCE_FILES;
use super::player_aim::{
    MIN_VIEW_HEIGHT, PullDownRating, VIEW_ASPECT_RATIO, VIEW_MARGIN, build_player_aim_view,
    build_weapon_spray_card_view, classify_pull_down,
};
use super::player_charts::{
    Axis, ChartColors, build_average_player_chart_data, build_competitive_rank_repartition_chart,
    build_match_count_chart, build_player_charts_view, build_premier_rank_repartition_chart,
    format_time_axis_label,
};
use super::player_core::{
    PinnedPlayerView, PlayerAction, PlayerLoaderView, PlayerState, UpdatePlayerCommentPayload,
    build_pinned_player_view, build_player_loader_view, build_player_shell_view,
    compute_active_player_filters, extract_current_player_steam_id,
    handle_update_player_comment_result, load_player_error_message, player_reducer,
    prepare_fetch_player_request, select_player, select_unsafe_player,
};
use super::player_heatmap::{
    PlayerHeatmapAction, build_player_heatmap_filter, build_player_heatmap_filters_view,
    resolve_heatmap_game, select_heatmap_state,
};
use super::player_matches::{
    PlayerMatchesKeyAction, build_delete_matches_dialog, build_player_match_context_menu,
    build_player_matches_table_descriptor, get_match_row_id, resolve_player_matches_key_action,
    select_selected_match_checksums,
};
use super::player_overview::build_player_overview;
use super::player_rank::{
    build_player_rank_view, format_premier_rank_axis_label, format_win_count,
};
use super::types::{
    CompetitiveRank, CompetitiveRankHistory, CustomCameraFocus, EconomyBan, ErrorCode, Game,
    HeatmapEvent, MapDefinition, MapStats, MatchTable, PlayerCameraFocus, PlayerChartDataField,
    PlayerChartsData, PlayerHeatmapFilter, PlayerHeatmapFilterPatch, PlayerMatchFiltersPatch,
    PlayerOpeningDuelsStats, PlayerProfile, PlayerProfileSettings, PlayerSheetName,
    PremierRankHistory, RadarLevel, RankingFilter, SheetName, SprayPoint, Status, TeamNumber,
    UiRestPart1Error, Video, VideoSequence, VideoStatus, WeaponAverageSpray,
};
use super::videos::{
    RemoveVideosState, VideoStepIcon, VideosAction, VideosState, build_videos_view,
    format_video_status_message, resolve_first_camera_name, select_is_video_queue_paused,
    select_videos_sorted, videos_reducer,
};
use super::xlsx::{get_sheet_translation, sheet_translations};

fn sample_match(checksum: &str, game: Game, name: &str) -> MatchTable {
    MatchTable {
        checksum: checksum.to_string(),
        name: name.to_string(),
        game,
        map_name: "de_mirage".to_string(),
        demo_file_path: format!("/demos/{checksum}.dem"),
        share_code: format!("CSGO-{checksum}"),
        ..MatchTable::default()
    }
}

fn sample_player() -> PlayerProfile {
    let mut enemy_count_per_rank = BTreeMap::new();
    enemy_count_per_rank.insert(CompetitiveRank::SilverI.as_u32(), 4);
    enemy_count_per_rank.insert(CompetitiveRank::GlobalElite.as_u32(), 2);
    enemy_count_per_rank.insert(CompetitiveRank::Unknown.as_u32(), 0);
    enemy_count_per_rank.insert(10_500, 3);
    enemy_count_per_rank.insert(12_000, 5);
    enemy_count_per_rank.insert(26_000, 1);

    PlayerProfile {
        steam_id: "76561198000000001".to_string(),
        name: "DemoPlayer".to_string(),
        avatar: Some("https://example.com/avatar.png".to_string()),
        match_count: 3,
        won_match_count: 2,
        lost_match_count: 1,
        competitive_rank: CompetitiveRank::GlobalElite,
        premier_rank: 18_500,
        wins_count: 42,
        comment: "initial".to_string(),
        economy_ban: EconomyBan::Probation,
        has_private_profile: true,
        last_ban_date: Some("2025-01-10T12:00:00Z".to_string()),
        average_blind_time: 2.5,
        opening_duels_stats: PlayerOpeningDuelsStats {
            success_percentage: 60.0,
            trade_percentage: 25.0,
            best_weapon: "ak47".to_string(),
        },
        maps_stats: vec![
            MapStats {
                map_name: "cs_office".to_string(),
                match_count: 1,
                ..MapStats::default()
            },
            MapStats {
                map_name: "de_inferno".to_string(),
                match_count: 2,
                ..MapStats::default()
            },
        ],
        matches: vec![
            sample_match("chk-1", Game::CS2, "Match 1"),
            sample_match("chk-2", Game::CSGO, "Match 2"),
        ],
        charts_data: vec![
            PlayerChartsData {
                headshot_percentage: 70.0,
                kill_death_ratio: 1.4,
                average_damage_per_round: 90.0,
                clutch_won_percentage: 50.0,
                match_date: "2025-01-01T10:00:00Z".to_string(),
            },
            PlayerChartsData {
                headshot_percentage: 10.0,
                kill_death_ratio: 1.0,
                average_damage_per_round: 70.0,
                clutch_won_percentage: 0.0,
                match_date: "2025-01-02T10:00:00Z".to_string(),
            },
            PlayerChartsData {
                headshot_percentage: 50.0,
                kill_death_ratio: 1.6,
                average_damage_per_round: 100.0,
                clutch_won_percentage: 100.0,
                match_date: "2025-01-03T10:00:00Z".to_string(),
            },
        ],
        enemy_count_per_rank,
        competitive_rank_history: vec![CompetitiveRankHistory {
            match_date: "2025-01-01T10:00:00Z".to_string(),
            old_rank: CompetitiveRank::SupremeMasterFirstClass,
            rank: CompetitiveRank::GlobalElite,
            win_count: 100,
        }],
        premier_rank_history: vec![PremierRankHistory {
            match_date: "2025-01-02T10:00:00Z".to_string(),
            rank: 15_000,
            win_count: 25,
        }],
        tag_ids: vec!["tag-1".to_string()],
        ..PlayerProfile::default()
    }
}

fn sample_video(id: &str, date: &str, status: VideoStatus) -> Video {
    Video {
        id: id.to_string(),
        date: date.to_string(),
        map_name: "de_dust2".to_string(),
        game: Game::CS2,
        width: 1920,
        height: 1080,
        framerate: 60,
        demo_path: "/demos/a.dem".to_string(),
        output_folder_path: "/videos".to_string(),
        status,
        current_sequence: Some(2),
        current_sequence_position: Some(1),
        sequences: vec![VideoSequence {
            number: 2,
            start_tick: 100,
            end_tick: 500,
            show_x_ray: true,
            player_cameras: vec![PlayerCameraFocus {
                tick: 150,
                player_steam_id: "1".to_string(),
                player_name: "Alice".to_string(),
            }],
            cameras: vec![CustomCameraFocus {
                tick: 120,
                name: "MidCam".to_string(),
            }],
            ..VideoSequence::default()
        }],
        ..Video::default()
    }
}

#[test]
fn manifest_contains_68_unique_paths() {
    assert_eq!(PORTED_SOURCE_FILES.len(), 68);
    let unique: BTreeSet<&str> = PORTED_SOURCE_FILES.iter().copied().collect();
    assert_eq!(unique.len(), 68);
}

#[test]
fn player_reducer_lifecycle_and_heatmap_transitions() {
    let initial = PlayerState::default();
    assert_eq!(select_player(&initial), Err(UiRestPart1Error::PlayerNotDefined));
    assert_eq!(select_unsafe_player(&initial), None);

    let loading = player_reducer(&initial, PlayerAction::FetchPlayerStart);
    assert_eq!(loading.status, Status::Loading);

    let loaded = player_reducer(
        &loading,
        PlayerAction::FetchPlayerSuccess(Box::new(sample_player())),
    );
    assert_eq!(loaded.status, Status::Success);
    // Picks first defuse map (de_inferno) over cs_office.
    assert_eq!(select_heatmap_state(&loaded).map_name, "de_inferno");

    let selected = player_reducer(
        &loaded,
        PlayerAction::SelectedMatchesChanged {
            selected_checksums: vec!["chk-1".to_string(), "chk-2".to_string()],
        },
    );
    assert_eq!(
        select_selected_match_checksums(&selected),
        &["chk-1".to_string(), "chk-2".to_string()]
    );

    let updated = player_reducer(
        &selected,
        PlayerAction::PlayerCommentUpdated(UpdatePlayerCommentPayload {
            steam_id: "76561198000000001".to_string(),
            comment: "updated".to_string(),
        }),
    );
    assert_eq!(select_player(&updated).unwrap().comment, "updated");

    let match_commented = player_reducer(
        &updated,
        PlayerAction::MatchCommentUpdated {
            checksum: "chk-1".to_string(),
            comment: "ace".to_string(),
        },
    );
    assert_eq!(match_commented.player.as_ref().unwrap().matches[0].comment, "ace");

    let renamed = player_reducer(
        &match_commented,
        PlayerAction::DemoRenamed {
            checksum: "chk-2".to_string(),
            name: "Renamed".to_string(),
        },
    );
    assert_eq!(renamed.player.as_ref().unwrap().matches[1].name, "Renamed");

    let tagged = player_reducer(
        &renamed,
        PlayerAction::PlayersTagsUpdated {
            steam_ids: vec!["76561198000000001".to_string()],
            tag_ids: vec!["tag-x".to_string()],
        },
    );
    assert_eq!(tagged.player.as_ref().unwrap().tag_ids, vec!["tag-x"]);

    let deleted = player_reducer(
        &tagged,
        PlayerAction::DeleteMatchesSuccess {
            deleted_checksums: vec!["chk-1".to_string()],
        },
    );
    assert_eq!(deleted.player.as_ref().unwrap().matches.len(), 1);
    assert_eq!(deleted.selected_match_checksums, vec!["chk-2"]);

    let heatmap_updated = player_reducer(
        &deleted,
        PlayerAction::Heatmap(PlayerHeatmapAction::FetchPointsSuccess(PlayerHeatmapFilter {
            steam_id: "76561198000000001".to_string(),
            event: HeatmapEvent::Deaths,
            games: vec![Game::CS2],
            map_name: "de_nuke".to_string(),
            demo_types: vec![],
            start_date: None,
            end_date: None,
            game_modes: vec![],
            max_rounds: vec![],
            sides: vec![TeamNumber::CT],
            sources: vec![],
            radar_level: RadarLevel::Lower,
            threshold_z: Some(-495.0),
            tag_ids: vec![],
        })),
    );
    // Changing maps resets radar_level to Upper.
    assert_eq!(heatmap_updated.heatmap.radar_level, RadarLevel::Upper);
    assert_eq!(heatmap_updated.heatmap.map_name, "de_nuke");
    assert_eq!(heatmap_updated.heatmap.event, HeatmapEvent::Deaths);

    let lower_same_map = player_reducer(
        &heatmap_updated,
        PlayerAction::Heatmap(PlayerHeatmapAction::FetchPointsSuccess(PlayerHeatmapFilter {
            steam_id: "76561198000000001".to_string(),
            event: HeatmapEvent::Deaths,
            games: vec![Game::CS2],
            map_name: "de_nuke".to_string(),
            demo_types: vec![],
            start_date: None,
            end_date: None,
            game_modes: vec![],
            max_rounds: vec![],
            sides: vec![TeamNumber::CT],
            sources: vec![],
            radar_level: RadarLevel::Lower,
            threshold_z: Some(-495.0),
            tag_ids: vec![],
        })),
    );
    assert_eq!(lower_same_map.heatmap.radar_level, RadarLevel::Lower);

    let reset = player_reducer(&lower_same_map, PlayerAction::TagDeleted);
    assert_eq!(reset, PlayerState::default());
}

#[test]
fn player_filters_loader_pinned_and_comment_outcome() {
    let defaults = PlayerProfileSettings::default();
    assert!(!compute_active_player_filters(&defaults).has_active_filter);

    let patch = PlayerMatchFiltersPatch {
        ranking: Some(RankingFilter::Ranked),
        start_date: Some(Some("2025-01-01".to_string())),
        ..PlayerMatchFiltersPatch::default()
    };
    let (updated, payload) = prepare_fetch_player_request("123", &defaults, Some(&patch));
    assert_eq!(payload.steam_id, "123");
    assert_eq!(updated.ranking, RankingFilter::Ranked);
    let active = compute_active_player_filters(&updated);
    assert!(active.has_active_filter);
    assert!(!active.has_active_sources_filter);

    assert_eq!(
        load_player_error_message(ErrorCode::PlayerNotFound, true),
        "No data was found with active filters."
    );
    assert_eq!(
        load_player_error_message(ErrorCode::PlayerNotFound, false),
        "This player is not in any analyzed demos."
    );
    assert_eq!(
        load_player_error_message(ErrorCode::UnknownError, false),
        "An error occurred."
    );

    assert_eq!(
        extract_current_player_steam_id(None),
        Err(UiRestPart1Error::MissingSteamId)
    );
    assert_eq!(extract_current_player_steam_id(Some("42")), Ok("42"));

    assert_eq!(
        build_pinned_player_view(Some("  ")),
        PinnedPlayerView::Empty {
            title: "No pinned player found.",
            hint: "You can pin a player from scoreboards or the players list.",
        }
    );
    assert_eq!(
        build_pinned_player_view(Some("76561198")),
        PinnedPlayerView::Redirect {
            to: "/players/76561198".to_string()
        }
    );

    let err_state = PlayerState {
        status: Status::Error,
        error_code: ErrorCode::PlayerNotFound,
        ..PlayerState::default()
    };
    assert_eq!(
        build_player_loader_view(&err_state, &updated),
        PlayerLoaderView::Error {
            error_code: ErrorCode::PlayerNotFound,
            message: "No data was found with active filters.",
        }
    );
    let shell = build_player_shell_view(&err_state, &defaults);
    assert_eq!(shell.tabs.len(), 7);
    assert!(shell.action_bar.export_xlsx.is_none());

    let ok_comment = handle_update_player_comment_result(
        UpdatePlayerCommentPayload {
            steam_id: "1".to_string(),
            comment: "hi".to_string(),
        },
        true,
    );
    assert!(ok_comment.dispatched_action.is_some());
    assert!(ok_comment.toast_error_id.is_none());

    let err_comment = handle_update_player_comment_result(
        UpdatePlayerCommentPayload {
            steam_id: "1".to_string(),
            comment: "hi".to_string(),
        },
        false,
    );
    assert_eq!(err_comment.toast_error_id, Some("comment-update-error"));
}

#[test]
fn player_aim_view_and_spray_card_geometry() {
    let avg = WeaponAverageSpray {
        game: Game::CS2,
        weapon_name: "ak47".to_string(),
        weapon: vec![
            SprayPoint { x: 0.0, y: 0.0 },
            SprayPoint { x: 0.2, y: -1.0 },
            SprayPoint { x: -0.4, y: -2.0 },
            SprayPoint { x: -0.5, y: -3.0 },
        ],
        player: vec![
            SprayPoint { x: 0.0, y: 0.0 },
            SprayPoint { x: 0.1, y: -0.9 },
        ],
        spray_count: 12,
        pull_down_ratio: 0.92,
        vertical_control: 0.85,
    };

    assert_eq!(classify_pull_down(0.92).rating, PullDownRating::Good);
    assert_eq!(classify_pull_down(1.25).rating, PullDownRating::Off);
    assert_eq!(classify_pull_down(1.5).rating, PullDownRating::Bad);

    let card = build_weapon_spray_card_view(&avg);
    assert_eq!(card.view_box.height, MIN_VIEW_HEIGHT * (1.0 + 2.0 * VIEW_MARGIN));
    assert!((card.view_box.width - card.view_box.height * VIEW_ASPECT_RATIO).abs() < 1e-9);
    assert_eq!(card.compared_weapon_path.points.len(), 2);
    // Dashed continuation shares bullet index 1 so there is no gap.
    assert_eq!(card.remaining_weapon_path.as_ref().unwrap().points.len(), 3);
    assert_eq!(card.vertical_control_percentage, 85.0);

    let empty_view = build_player_aim_view(Status::Success, &[]);
    assert_eq!(empty_view.message, Some("Not enough long sprays found."));

    let mut avg_csgo = avg.clone();
    avg_csgo.game = Game::CSGO;
    let grouped = build_player_aim_view(Status::Success, &[avg, avg_csgo]);
    assert_eq!(grouped.groups.len(), 2);
    assert_eq!(grouped.groups[0].title, Some("CS2"));
    assert_eq!(grouped.groups[1].title, Some("CS:GO"));
}

#[test]
fn player_charts_cumulative_averages_and_repartitions() {
    let player = sample_player();
    // Matches the doc example in build-average-player-chart-data.ts: 70 -> 40 -> 45.
    let hs_data = build_average_player_chart_data(
        PlayerChartDataField::HeadshotPercentage,
        &player.charts_data,
        Axis::Day,
    );
    let values: Vec<f64> = hs_data.into_iter().map(|(_, v)| v).collect();
    assert_eq!(values, vec![70.0, 40.0, 45.0]);

    let match_count = build_match_count_chart(&player.charts_data, Axis::Month, ChartColors::default());
    assert_eq!(match_count.data.len(), 1);
    assert_eq!(match_count.data[0].1, 3.0);

    let comp = build_competitive_rank_repartition_chart(&player.enemy_count_per_rank, ChartColors::default());
    assert_eq!(comp.slices.len(), 2);
    assert_eq!(comp.slices[0].value, 2);
    assert_eq!(comp.slices[1].value, 4);

    let prem = build_premier_rank_repartition_chart(&player.enemy_count_per_rank, ChartColors::default());
    assert_eq!(prem.slices.len(), 2);
    // 10_500 and 12_000 both bucket into tier 2 (3 + 5 = 8); 26_000 buckets into tier 5 (1).
    assert_eq!(prem.slices[0].tier, 5);
    assert_eq!(prem.slices[0].value, 1);
    assert_eq!(prem.slices[1].tier, 2);
    assert_eq!(prem.slices[1].value, 8);

    assert_eq!(format_time_axis_label(Axis::Match, 0, 2), "3");
    assert_eq!(format_time_axis_label(Axis::Year, 1735689600, 0), "2025");

    let charts_view = build_player_charts_view(
        Axis::Day,
        &player.charts_data,
        &player.enemy_count_per_rank,
        ChartColors::default(),
    );
    assert_eq!(charts_view.axis_options.len(), 4);
    assert_eq!(charts_view.clutch_won_percentage.min_value, 0.0);
    assert_eq!(charts_view.clutch_won_percentage.max_value, 100.0);
}

#[test]
fn player_heatmap_matches_overview_and_rank_builders() {
    let player = sample_player();
    let settings = PlayerProfileSettings {
        games: vec![Game::CSGO],
        ..PlayerProfileSettings::default()
    };
    assert_eq!(resolve_heatmap_game(&settings.games), Game::CSGO);
    let maps = vec![MapDefinition {
        name: "de_nuke".to_string(),
        game: Game::CSGO,
        threshold_z: Some(-495.0),
    }];
    let filter = build_player_heatmap_filter(
        &player.steam_id,
        &settings,
        &super::player_heatmap::PlayerHeatmapState::default(),
        &maps,
        Some(&PlayerHeatmapFilterPatch {
            map_name: Some("de_nuke".to_string()),
            ..PlayerHeatmapFilterPatch::default()
        }),
    );
    assert_eq!(filter.threshold_z, Some(-495.0));
    let filters_view = build_player_heatmap_filters_view(
        &super::player_heatmap::PlayerHeatmapState::default(),
        &settings,
        &player.maps_stats,
    );
    assert_eq!(filters_view.map_names, vec!["cs_office", "de_inferno"]);

    assert_eq!(get_match_row_id(&player.matches[0]), "chk-1");
    let menu = build_player_match_context_menu(&player.matches, &["chk-1".into(), "chk-2".into()], true)
        .expect("menu");
    assert!(menu.show_watch_item); // last selected match is CSGO on macOS
    assert!(menu.comment_disabled); // 2 selected
    assert_eq!(
        resolve_player_matches_key_action("Enter", true, &player.matches),
        PlayerMatchesKeyAction::RenameMatches
    );
    assert_eq!(
        resolve_player_matches_key_action("Backspace", false, &player.matches),
        PlayerMatchesKeyAction::DeleteMatches(vec!["chk-1".into(), "chk-2".into()])
    );
    let table = build_player_matches_table_descriptor(&player.steam_id, &player.matches, &["chk-1".into()], false);
    assert_eq!(table.focus.focus_type, "player");
    assert!(build_delete_matches_dialog(vec!["chk-1".into()]).refetch_player_on_success);

    let overview = build_player_overview(&player);
    assert_eq!(overview.opening_duels.win_rate_text, "60%");
    assert!(!overview.opening_duels.display_best_weapon_dash);
    assert_eq!(overview.utilities.average_blind_time_label, "2.5s");
    assert!(overview.vac.is_banned);
    assert_eq!(overview.vac.economy_ban_label, "Probation");
    assert_eq!(overview.vac.profile_visibility_label, "Private");

    assert_eq!(format_win_count(25), "Win count: 25");
    assert_eq!(format_premier_rank_axis_label(15_000), "{15000| }");
    assert_eq!(format_premier_rank_axis_label(12_345), "12345");
    let rank_view = build_player_rank_view(
        &player.premier_rank_history,
        &player.competitive_rank_history,
        ChartColors::default(),
    );
    assert_eq!(rank_view.premier_history.rich_labels.len(), 7);
    assert_eq!(rank_view.competitive_history.y_axis_ranks.len(), 18);
}

#[test]
fn videos_reducer_selectors_and_view_models() {
    let v_late = sample_video("v2", "2025-02-01T00:00:00Z", VideoStatus::Converting);
    let v_early = sample_video("v1", "2025-01-01T00:00:00Z", VideoStatus::Success);
    let v_err = sample_video("v3", "2025-01-15T00:00:00Z", VideoStatus::Error);

    let state = videos_reducer(
        &VideosState::default(),
        VideosAction::InitializeAppSuccess {
            videos: vec![v_late.clone(), v_early.clone(), v_err.clone()],
            is_video_queue_paused: true,
        },
    );
    assert!(select_is_video_queue_paused(&state));
    let sorted_ids: Vec<&str> = select_videos_sorted(&state).iter().map(|v| v.id.as_str()).collect();
    assert_eq!(sorted_ids, vec!["v1", "v3", "v2"]);

    assert_eq!(
        format_video_status_message(&v_late),
        "Generating video for sequence #2 (1 / 1)…"
    );
    assert_eq!(
        resolve_first_camera_name(&v_late.sequences[0]).as_deref(),
        Some("MidCam")
    );

    let view = build_videos_view(&state, false);
    assert!(view.empty_message.is_none());
    assert_eq!(view.entries.len(), 3);
    assert_eq!(view.entries[1].step_icon, VideoStepIcon::TimesCircle);
    assert!(view.entries[1].show_retry_button);
    assert!(view.entries[2].sequence_rows[0].is_current_sequence);
    assert_eq!(
        view.resume_or_pause_button.as_ref().unwrap().warning_message,
        Some("The video queue is paused!")
    );

    let resumed = videos_reducer(&state, VideosAction::ResumeQueue);
    assert!(!select_is_video_queue_paused(&resumed));

    let pruned = videos_reducer(&resumed, VideosAction::RemoveCompletedVideos);
    assert_eq!(pruned.videos.len(), 1);
    assert_eq!(pruned.videos[0].id, "v2");

    let empty = videos_reducer(
        &pruned,
        VideosAction::VideosRemovedFromQueue(vec!["v2".to_string()]),
    );
    assert_eq!(
        build_videos_view(&empty, false).empty_message,
        Some("No video generation in progress.")
    );

    let mut rm = RemoveVideosState::default();
    rm.begin();
    assert!(rm.is_removing_videos);
    rm.finish(false);
    assert!(!rm.is_removing_videos);
    assert_eq!(rm.last_error_toast, Some("An error occurred"));
}

#[test]
fn xlsx_sheet_translations_preserve_upstream_map() {
    let map = sheet_translations();
    assert_eq!(map.len(), 11);
    assert_eq!(
        get_sheet_translation(PlayerSheetName::General.as_str())
            .unwrap()
            .message,
        "General"
    );
    // Upstream intentionally/historically swaps Kills and Rounds labels.
    assert_eq!(
        get_sheet_translation(SheetName::Kills.as_str())
            .unwrap()
            .message,
        "Rounds"
    );
    assert_eq!(
        get_sheet_translation(SheetName::Rounds.as_str())
            .unwrap()
            .message,
        "Kills"
    );
    assert_eq!(
        get_sheet_translation(SheetName::PlayersFlashbangMatrix.as_str())
            .unwrap()
            .message,
        "Players Flashbang matrix"
    );
    let json = serde_json::to_string(&map).expect("serialize sheet translations");
    assert!(json.contains("\"Players Flashbang matrix\""));
}

#[test]
fn state_and_filter_serde_json_round_trip() {
    let state = VideosState {
        videos: vec![sample_video("v1", "2025-01-01T00:00:00Z", VideoStatus::Pending)],
        is_paused: false,
    };
    let encoded = serde_json::to_string(&state).expect("encode VideosState");
    let decoded: VideosState = serde_json::from_str(&encoded).expect("decode VideosState");
    assert_eq!(decoded, state);

    let filter = PlayerProfileSettings {
        ranking: RankingFilter::Ranked,
        games: vec![Game::CS2, Game::CSGO],
        ..PlayerProfileSettings::default()
    };
    let filter_json = serde_json::to_string(&filter).expect("encode settings");
    let filter_back: PlayerProfileSettings =
        serde_json::from_str(&filter_json).expect("decode settings");
    assert_eq!(filter_back, filter);
}
