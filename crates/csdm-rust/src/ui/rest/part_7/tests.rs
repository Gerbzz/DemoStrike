//! Unit tests for `ui/rest/part_7` covering team state/views, search, dialogs, cache, and tags.

use std::collections::BTreeSet;

use chrono::NaiveDate;

use super::cache::{
    cache_reducer, has_match_checksum, initial_cache_state, use_cache, use_match_checksums,
    CacheAction,
};
use super::dialogs::{
    apply_update_demo_location_result, begin_update_player_name,
    build_update_checksums_tags_request, confirm_dialog_base_props, confirm_dialog_handle_confirm,
    confirm_dialog_handle_enter, finalize_checksums_tags_update, finish_update_player_name,
    handle_background_layer_click, handle_dialog_key_down, mount_full_screen_dialog,
    unmount_full_screen_dialog, ChecksumsTagsUpdateOutcome, ConfirmDialogOutcome,
    ConfirmDialogProps, DialogEventOutcome, DialogKey, DialogProps, FullScreenDialogState,
    SubmitPlayerNameStart, TagsDialogState, UpdateDemoLocationDialogState,
    UpdatePlayerNameDialogProps, UpdatePlayerNameDialogState, CHECKSUMS_TAGS_UPDATE_ERROR_TOAST_ID,
};
use super::search::{
    action_duration_seconds, build_kills_filter_model, build_multi_kills_results_models,
    build_search_event_request, build_search_maps_request, build_search_players_request,
    build_search_sidebar_model, compute_virtual_list_layout, initial_search_state,
    is_event_with_kills, period_range_to_action, resolve_search_results_view,
    search_event_options, search_reducer, should_trigger_search_shortcut, SearchAction,
    SearchResultsView, SEARCH_WEAPONS,
};
use super::tags::{
    filter_tags_by_ids, find_tag_by_id, initial_tags_state, tags_reducer, use_tags, TagsAction,
};
use super::team_state::{
    build_fetch_team_request, build_team_page_model, build_team_tabs, compute_active_team_filters,
    initial_team_state, load_team_error_message, resolve_team_loader_view,
    should_trigger_team_fetch, team_filter_change_to_patch, team_reducer, use_current_team_name,
    use_heatmap_state, use_selected_match_checksums, use_team, use_unsafe_team, TeamAction,
    TeamFilterChange, TeamHeatmapAction, TeamLoaderView,
};
use super::team_views::{
    build_team_bomb_plant_chart, build_team_bombs_stats_model, build_team_match_context_menu,
    build_team_match_result_ct_chart, build_team_match_result_terro_chart,
    build_team_overview_model, build_team_performance_model, build_teams_round_outcomes_chart,
    handle_team_matches_table_key_down, build_team_heatmap_request,
    resolve_team_heatmap_game, select_economy_side, EconomyRoundType, TeamMatchesTableKeyAction,
};
use super::types::{
    are_arrays_values_the_same, format_date, is_defuse_map_from_name, renderer_client_message_name,
    round_number, round_number_percentage, ClutchResult, CommentUpdatedPayload, DateRange,
    DeleteMatchesSuccessPayload, DemoRenamedPayload, ErrorCode, Game, HeatmapEvent, Kill,
    KillResult, MapInfo, MapStats, MatchTable, MatchesTypeUpdatedPayload, MultiKillResult,
    NinjaDefuseResult, PartialTeamFilters, PartialTeamHeatmapFilter, PlayerResult, RadarLevel,
    RoundCommentUpdatedPayload, RoundResult, SearchEvent, SearchResultItem, Status, Tag,
    TeamBombsStats, TeamEconomyStats, TeamHeatmapFilter, TeamMatchSideStats, TeamNumber,
    TeamProfile, TeamProfileSettings, TriStateFilter,
};
use super::PORTED_SOURCE_FILES;

fn sample_match(checksum: &str, name: &str) -> MatchTable {
    MatchTable {
        checksum: checksum.to_string(),
        game: Game::Cs2,
        name: name.to_string(),
        demo_file_path: format!("/demos/{name}.dem"),
        share_code: format!("SC-{checksum}"),
        match_type: "MM".to_string(),
        ..MatchTable::default()
    }
}

fn sample_team() -> TeamProfile {
    TeamProfile {
        name: "Vitality".to_string(),
        match_count: 10,
        won_match_count: 7,
        lost_match_count: 2,
        tied_match_count: 1,
        maps_stats: vec![
            MapStats {
                map_name: "cs_office".to_string(),
                ..MapStats::default()
            },
            MapStats {
                map_name: "de_inferno".to_string(),
                ..MapStats::default()
            },
        ],
        matches: vec![
            sample_match("aaa111", "match-1"),
            sample_match("bbb222", "match-2"),
        ],
        economy_stats: TeamEconomyStats {
            team_name: "Vitality".to_string(),
            pistol_count: 20,
            pistol_won_count: 12,
            pistol_lost_count: 8,
            pistol_won_as_ct_count: 7,
            pistol_lost_as_ct_count: 3,
            pistol_won_as_t_count: 5,
            pistol_lost_as_t_count: 5,
            full_count: 40,
            full_won_count: 25,
            full_lost_count: 15,
            full_won_as_ct_count: 15,
            full_lost_as_ct_count: 5,
            full_won_as_t_count: 10,
            full_lost_as_t_count: 10,
            ..TeamEconomyStats::default()
        },
        side_stats: TeamMatchSideStats {
            match_count: 10,
            match_count_started_as_ct: 6,
            match_won_count_started_as_ct: 4,
            match_tie_count_started_as_ct: 1,
            match_count_started_as_t: 4,
            match_won_count_started_as_t: 3,
            match_tie_count_started_as_t: 0,
        },
        bombs_stats: TeamBombsStats {
            plant_count: 30,
            plant_count_site_a: 20,
            plant_count_site_b: 10,
            rounds_won_due_to_bomb_explosion: 9,
            rounds_won_by_player_deaths: 14,
            rounds_lost_due_to_defusal: 7,
            rounds_won_due_to_defusal: 6,
            rounds_lost_due_to_bomb_explosion: 5,
            rounds_lost_due_to_player_deaths: 8,
        },
        ..TeamProfile::default()
    }
}

#[test]
fn manifest_lists_70_unique_paths() {
    assert_eq!(PORTED_SOURCE_FILES.len(), 70);
    let unique: BTreeSet<&str> = PORTED_SOURCE_FILES.iter().copied().collect();
    assert_eq!(unique.len(), 70);
}

#[test]
fn helper_math_date_and_array_semantics() {
    assert!(is_defuse_map_from_name("de_mirage"));
    assert!(!is_defuse_map_from_name("cs_italy"));
    assert_eq!(round_number(f64::NAN, Some(2)), 0.0);
    assert_eq!(round_number(1.235, Some(2)), 1.24);
    assert_eq!(round_number_percentage(0.5, None), 50.0);
    assert_eq!(round_number_percentage(f64::NAN, None), 0.0);
    assert!(are_arrays_values_the_same(&["a", "b"], &["b", "a"]));
    assert!(!are_arrays_values_the_same(&["a"], &["a", "b"]));
    assert_eq!(
        format_date(NaiveDate::from_ymd_opt(2026, 3, 9)),
        Some("2026-03-09".to_string())
    );
    assert_eq!(format_date(None), None);
}

#[test]
fn tags_reducer_crud_and_selectors() {
    let t1 = Tag {
        id: "1".to_string(),
        name: "Highlight".to_string(),
        color: "#ff0000".to_string(),
    };
    let t2 = Tag {
        id: "2".to_string(),
        name: "Clutch".to_string(),
        color: "#00ff00".to_string(),
    };
    let state = tags_reducer(
        initial_tags_state(),
        TagsAction::InitializeAppSuccess {
            tags: vec![t1.clone()],
        },
    );
    let state = tags_reducer(state, TagsAction::tag_inserted(t2.clone()));
    assert_eq!(use_tags(&state).len(), 2);

    let updated = Tag {
        name: "Ace".to_string(),
        ..t1.clone()
    };
    let state = tags_reducer(state, TagsAction::tag_updated(updated));
    assert_eq!(find_tag_by_id(&state, "1").unwrap().name, "Ace");

    let filtered = filter_tags_by_ids(&state, &["2".to_string()]);
    assert_eq!(filtered.len(), 1);
    assert_eq!(filtered[0].id, "2");

    let state = tags_reducer(state, TagsAction::tag_deleted("1"));
    assert_eq!(state, vec![t2]);
}

#[test]
fn cache_reducer_deduplicates_inserts_and_deletes() {
    let state = cache_reducer(
        initial_cache_state(),
        CacheAction::InitializeAppSuccess {
            match_checksums: vec!["c1".to_string(), "c2".to_string()],
        },
    );
    assert!(has_match_checksum(use_cache(&state), "c1"));

    let state = cache_reducer(
        state,
        CacheAction::InsertMatchSuccess {
            checksum: "c1".to_string(),
        },
    );
    assert_eq!(use_match_checksums(&state).len(), 2);

    let state = cache_reducer(
        state,
        CacheAction::InsertMatchSuccess {
            checksum: "c3".to_string(),
        },
    );
    assert_eq!(use_match_checksums(&state), &["c1", "c2", "c3"]);

    let state = cache_reducer(
        state,
        CacheAction::DeleteMatchesSuccess {
            deleted_checksums: vec!["c2".to_string()],
        },
    );
    assert_eq!(use_match_checksums(&state), &["c1", "c3"]);

    let state = cache_reducer(
        state,
        CacheAction::FetchDemosSuccess {
            match_checksums: vec!["c9".to_string()],
        },
    );
    assert_eq!(use_match_checksums(&state), &["c9"]);
}

#[test]
fn dialogs_keyboard_confirm_fullscreen_tags_and_updates() {
    let dialog = DialogProps {
        has_on_close: true,
        has_on_enter_pressed: true,
        ..DialogProps::default()
    };
    assert_eq!(
        handle_dialog_key_down(&dialog, DialogKey::Escape),
        DialogEventOutcome::Closed {
            invoke_on_close: true
        }
    );
    assert_eq!(
        handle_dialog_key_down(&dialog, DialogKey::Enter),
        DialogEventOutcome::EnterPressed
    );
    assert_eq!(
        handle_background_layer_click(&dialog, 2),
        DialogEventOutcome::Ignored
    );
    assert_eq!(
        handle_background_layer_click(&dialog, 0),
        DialogEventOutcome::Closed {
            invoke_on_close: true
        }
    );

    let busy_confirm = ConfirmDialogProps {
        is_busy: true,
        close_on_confirm: false,
        ..ConfirmDialogProps::default()
    };
    assert!(!confirm_dialog_base_props(&busy_confirm).close_on_esc_pressed);
    assert_eq!(
        confirm_dialog_handle_enter(&busy_confirm),
        ConfirmDialogOutcome::NoOp
    );
    assert_eq!(
        confirm_dialog_handle_confirm(&busy_confirm),
        ConfirmDialogOutcome::Confirmed { hide_dialog: false }
    );

    let mut fs = FullScreenDialogState::default();
    mount_full_screen_dialog(&mut fs, "owner-1", Some("btn-open".to_string()));
    assert!(fs.is_app_inert());
    let restore = unmount_full_screen_dialog(&mut fs, "owner-1");
    assert_eq!(restore.as_deref(), Some("btn-open"));
    assert!(!fs.is_app_inert());

    let mut tags_dlg = TagsDialogState::new(vec!["a".to_string()]);
    assert_eq!(tags_dlg.submit().updated_tag_ids, None);
    tags_dlg.toggle_tag("b");
    assert_eq!(
        tags_dlg.submit().updated_tag_ids,
        Some(vec!["a".to_string(), "b".to_string()])
    );
    let chips = tags_dlg.chip_models(&[
        Tag {
            id: "a".to_string(),
            name: "A".to_string(),
            color: "#111".to_string(),
        },
        Tag {
            id: "c".to_string(),
            name: "C".to_string(),
            color: "#222".to_string(),
        },
    ]);
    assert_eq!(chips[0].color_bar_opacity, 1.0);
    assert_eq!(chips[1].color_bar_opacity, 0.5);

    let req = build_update_checksums_tags_request(&["c1".to_string()], &["t1".to_string()]);
    assert_eq!(
        req.message_name,
        renderer_client_message_name::UPDATE_CHECKSUM_TAGS
    );
    assert!(matches!(
        finalize_checksums_tags_update(vec!["c1".to_string()], vec!["t1".to_string()], true),
        ChecksumsTagsUpdateOutcome::Dispatched(TagsAction::ChecksumsTagsUpdated(_))
    ));
    match finalize_checksums_tags_update(vec![], vec![], false) {
        ChecksumsTagsUpdateOutcome::ErrorToast(t) => {
            assert_eq!(t.id.as_deref(), Some(CHECKSUMS_TAGS_UPDATE_ERROR_TOAST_ID));
        }
        other => panic!("expected toast, got {other:?}"),
    }

    let mut loc_state = UpdateDemoLocationDialogState::default();
    apply_update_demo_location_result(&mut loc_state, Err(ErrorCode::ChecksumsMismatch));
    assert!(loc_state.error.as_deref().unwrap().contains("checksum"));
    apply_update_demo_location_result(&mut loc_state, Ok(()));
    assert!(loc_state.dialog_hidden);
    assert_eq!(loc_state.error, None);

    let mut name_state = UpdatePlayerNameDialogState::default();
    let name_props = UpdatePlayerNameDialogProps {
        steam_id: "7656119".to_string(),
        name: "zywoo".to_string(),
    };
    assert_eq!(
        begin_update_player_name(&mut name_state, &name_props, "zywoo"),
        SubmitPlayerNameStart::UnchangedClosed
    );
    name_state.dialog_hidden = false;
    assert!(matches!(
        begin_update_player_name(&mut name_state, &name_props, "ZywOo"),
        SubmitPlayerNameStart::SendRequest(_)
    ));
    assert!(name_state.is_updating());
    assert_eq!(
        begin_update_player_name(&mut name_state, &name_props, "Other"),
        SubmitPlayerNameStart::IgnoredAlreadyUpdating
    );
    assert!(
        finish_update_player_name(&mut name_state, "7656119", Err(ErrorCode::SteamAccountNameTooLong))
            .is_none()
    );
    assert_eq!(name_state.error, "The name is too long");
    assert_eq!(name_state.status, Status::Error);
    let saved = finish_update_player_name(&mut name_state, "7656119", Ok("ZywOo".to_string()))
        .expect("saved name");
    assert_eq!(saved.name, "ZywOo");
    assert!(name_state.dialog_hidden);
}

#[test]
fn team_reducer_filters_loader_and_selectors() {
    let state = initial_team_state();
    assert!(use_team(&state).is_err());
    assert!(use_unsafe_team(&state).is_none());
    assert!(use_current_team_name(None).is_err());
    assert_eq!(use_current_team_name(Some("Vitality")).unwrap(), "Vitality");

    let mut should_fetch = true;
    assert!(should_trigger_team_fetch(Status::Idle, &mut should_fetch));
    assert!(!should_fetch);
    assert!(!should_trigger_team_fetch(Status::Success, &mut should_fetch));

    let state = team_reducer(state, TeamAction::FetchTeamStart);
    assert_eq!(state.status, Status::Loading);

    let state = team_reducer(state, TeamAction::FetchTeamSuccess(Box::new(sample_team())));
    assert_eq!(use_team(&state).unwrap().name, "Vitality");
    // Selects first `de_` map (`de_inferno`) over `cs_office`.
    assert_eq!(use_heatmap_state(&state).map_name, "de_inferno");

    let state = team_reducer(
        state,
        TeamAction::SelectedMatchesChanged {
            selected_checksums: vec!["aaa111".to_string()],
        },
    );
    assert_eq!(use_selected_match_checksums(&state), &["aaa111"]);

    let state = team_reducer(
        state,
        TeamAction::CommentUpdated(CommentUpdatedPayload {
            checksum: "aaa111".to_string(),
            comment: "great game".to_string(),
        }),
    );
    let state = team_reducer(
        state,
        TeamAction::MatchesTypeUpdated(MatchesTypeUpdatedPayload {
            checksums: vec!["aaa111".to_string()],
            match_type: "FACEIT".to_string(),
        }),
    );
    let state = team_reducer(
        state,
        TeamAction::DemoRenamed(DemoRenamedPayload {
            checksum: "prefix-aaa111-suffix".to_string(),
            name: "final-map".to_string(),
        }),
    );
    assert_eq!(state.team.as_ref().unwrap().matches[0].comment, "great game");
    assert_eq!(state.team.as_ref().unwrap().matches[0].match_type, "FACEIT");
    assert_eq!(state.team.as_ref().unwrap().matches[0].name, "final-map");

    // Heatmap fetch on same map preserves radarLevel; on new map resets to Upper.
    let mut filter = TeamHeatmapFilter {
        map_name: "de_inferno".to_string(),
        radar_level: RadarLevel::Lower,
        event: HeatmapEvent::Deaths,
        ..TeamHeatmapFilter::default()
    };
    let state = team_reducer(
        state,
        TeamAction::Heatmap(TeamHeatmapAction::FetchPointsSuccess(filter.clone())),
    );
    assert_eq!(state.heatmap.radar_level, RadarLevel::Lower);
    filter.map_name = "de_nuke".to_string();
    let state = team_reducer(
        state,
        TeamAction::Heatmap(TeamHeatmapAction::FetchPointsSuccess(filter)),
    );
    assert_eq!(state.heatmap.radar_level, RadarLevel::Upper);

    let state = team_reducer(
        state,
        TeamAction::DeleteMatchesSuccess(DeleteMatchesSuccessPayload {
            deleted_checksums: vec!["aaa111".to_string()],
        }),
    );
    assert_eq!(state.team.as_ref().unwrap().matches.len(), 1);
    assert!(state.selected_match_checksums.is_empty());

    let state = team_reducer(
        state,
        TeamAction::TagDeleted {
            tag_id: "t1".to_string(),
        },
    );
    assert_eq!(state, initial_team_state());

    // Filter patch & loader tests.
    let settings = TeamProfileSettings::default();
    assert!(!compute_active_team_filters(&settings).has_active_filter);
    let patch = team_filter_change_to_patch(TeamFilterChange::Period(Some(DateRange {
        from: NaiveDate::from_ymd_opt(2026, 1, 1),
        to: None,
    })));
    let req = build_fetch_team_request("Vitality", &settings, Some(&patch));
    assert_eq!(req.message_name, renderer_client_message_name::FETCH_TEAM);
    assert_eq!(req.payload.start_date.as_deref(), Some("2026-01-01"));
    assert!(compute_active_team_filters(&req.updated_settings).has_active_filter);

    let explicit_clear = PartialTeamFilters {
        start_date: Some(None),
        ..PartialTeamFilters::default()
    };
    let cleared = build_fetch_team_request("Vitality", &req.updated_settings, Some(&explicit_clear));
    assert_eq!(cleared.payload.start_date, None);

    assert_eq!(
        load_team_error_message(ErrorCode::TeamNotFound, true),
        "No data was found with active filters."
    );
    assert_eq!(
        load_team_error_message(ErrorCode::TeamNotFound, false),
        "This team is not in any analyzed demos."
    );
    assert_eq!(build_team_tabs().len(), 5);
    let page = build_team_page_model(
        &TeamAction::FetchTeamError {
            error_code: ErrorCode::TeamNotFound,
        }
        .apply_to(initial_team_state()),
        &req.updated_settings,
    );
    assert!(matches!(page.loader_view, TeamLoaderView::Error { .. }));
    assert!(matches!(
        resolve_team_loader_view(&initial_team_state(), false),
        TeamLoaderView::Loading { .. }
    ));
}

trait TeamActionExt {
    fn apply_to(self, state: super::team_state::TeamState) -> super::team_state::TeamState;
}

impl TeamActionExt for TeamAction {
    fn apply_to(self, state: super::team_state::TeamState) -> super::team_state::TeamState {
        team_reducer(state, self)
    }
}

#[test]
fn team_views_economy_bombs_sides_heatmap_and_matches() {
    let team = sample_team();
    assert!(build_teams_round_outcomes_chart(&[], &[], true).is_none());

    let ct_sides = select_economy_side(Some(TeamNumber::CT));
    let econ = build_teams_round_outcomes_chart(&[team.economy_stats.clone()], &ct_sides, false)
        .expect("chart");
    let pistol = &econ.charts[0].groups[0];
    assert_eq!(pistol.round_type, EconomyRoundType::Pistol);
    assert_eq!(pistol.total, 10);
    assert_eq!(pistol.won, 7);
    assert_eq!(pistol.won_percentage_label, "70%");

    let bombs = build_team_bomb_plant_chart(&team.bombs_stats);
    // Sorted ascending: B (10) before A (20).
    assert_eq!(bombs.slices[0].name, "B");
    assert_eq!(bombs.slices[1].name, "A");
    assert_eq!(build_team_bombs_stats_model(&team.bombs_stats).title, "Bombs");

    let ct_pie = build_team_match_result_ct_chart(&team.side_stats).unwrap();
    assert_eq!(ct_pie.lost, 1);
    let zero_t = TeamMatchSideStats {
        match_count_started_as_t: 0,
        ..team.side_stats.clone()
    };
    assert!(build_team_match_result_terro_chart(&zero_t).is_none());
    assert!(build_team_match_result_terro_chart(&team.side_stats).is_some());

    let perf = build_team_performance_model(&team, &[]);
    assert_eq!(perf.side_stats.distribution.value_ct, 6);
    assert_eq!(build_team_overview_model(&team).win_rate.match_count, 10);

    assert_eq!(resolve_team_heatmap_game(&[Game::Csgo]), Game::Csgo);
    assert_eq!(resolve_team_heatmap_game(&[Game::Cs2]), Game::Cs2);
    let state = team_reducer(
        initial_team_state(),
        TeamAction::FetchTeamSuccess(Box::new(team.clone())),
    );
    let hm_req = build_team_heatmap_request(
        "Vitality",
        &TeamProfileSettings::default(),
        &state.heatmap,
        &[MapInfo {
            name: "de_inferno".to_string(),
            game: Game::Cs2,
            threshold_z: Some(128.0),
        }],
        Some(&PartialTeamHeatmapFilter::default()),
    );
    assert_eq!(hm_req.payload.threshold_z, Some(128.0));

    assert!(build_team_match_context_menu(&[], &[], false).is_none());
    let menu = build_team_match_context_menu(&team.matches, &["aaa111".to_string()], false).unwrap();
    assert_eq!(menu.selected_checksum, "bbb222");
    assert!(menu.is_comment_disabled);
    assert!(menu.can_watch);
    assert_eq!(
        handle_team_matches_table_key_down("F2", false, &team.matches[..1]),
        TeamMatchesTableKeyAction::OpenRenameMatchDialog {
            checksums: vec!["aaa111".to_string()]
        }
    );
    assert_eq!(
        handle_team_matches_table_key_down("Enter", true, &team.matches[..1]),
        TeamMatchesTableKeyAction::OpenRenameMatchDialog {
            checksums: vec!["aaa111".to_string()]
        }
    );
}

#[test]
fn search_reducer_filters_virtual_list_and_results() {
    assert_eq!(SEARCH_WEAPONS.len(), 41);
    assert_eq!(search_event_options().len(), 8);
    assert!(is_event_with_kills(SearchEvent::FiveKill));
    assert!(!is_event_with_kills(SearchEvent::NinjaDefuse));
    assert!(should_trigger_search_shortcut("Enter", true, false, false));
    assert!(!should_trigger_search_shortcut("Enter", true, false, true));
    assert!(should_trigger_search_shortcut("Enter", false, true, true));

    let state = initial_search_state();
    assert_eq!(state.event, SearchEvent::FiveKill);
    assert!(matches!(
        resolve_search_results_view(&state, &[]),
        SearchResultsView::Message("You have to analyze demos first to search for events.")
    ));
    assert!(matches!(
        resolve_search_results_view(&state, &["m1".to_string()]),
        SearchResultsView::Message("Click on the search button to reveal events.")
    ));

    let player = PlayerResult {
        steam_id: "s1".to_string(),
        name: "ropz".to_string(),
    };
    let state = search_reducer(
        state,
        SearchAction::PlayerSelected {
            player: player.clone(),
        },
    );
    // Deduplicate player insert.
    let state = search_reducer(state, SearchAction::PlayerSelected { player });
    assert_eq!(state.players.len(), 1);

    let state = search_reducer(
        state,
        SearchAction::MapSelected {
            map_name: "de_dust2".to_string(),
        },
    );
    let state = search_reducer(
        state,
        period_range_to_action(Some(&DateRange {
            from: NaiveDate::from_ymd_opt(2026, 2, 1),
            to: NaiveDate::from_ymd_opt(2026, 2, 28),
        })),
    );
    let state = search_reducer(
        state,
        SearchAction::SearchEventChanged {
            event: SearchEvent::Kills,
        },
    );
    let state = search_reducer(
        state,
        SearchAction::HeadshotChanged {
            headshot: TriStateFilter::Yes,
        },
    );
    assert!(build_kills_filter_model(&state).is_visible);
    let sidebar = build_search_sidebar_model(&state);
    assert!(sidebar.can_filter_on_victims);
    assert!(sidebar.can_filter_on_weapons);

    let search_req = build_search_event_request(&state);
    assert_eq!(search_req.payload.headshot, TriStateFilter::Yes);
    assert_eq!(search_req.payload.steam_ids, vec!["s1"]);

    let maps_req = build_search_maps_request("de_", &["de_mirage".to_string()]);
    assert_eq!(maps_req.payload.ignored_names, vec!["de_mirage"]);
    let players_req = build_search_players_request("ropz", &state.players);
    assert_eq!(players_req.payload.ignored_steam_ids, vec!["s1"]);

    let state = search_reducer(
        state,
        SearchAction::SearchSuccess {
            result: vec![SearchResultItem::Kill(KillResult {
                id: "k1".to_string(),
                match_checksum: "m1".to_string(),
                round_number: 5,
                tick: 1000,
                kills: vec![Kill {
                    id: "kk1".to_string(),
                    time_to_kill: Some(210.0),
                    ..Kill::default()
                }],
                ..KillResult::default()
            })],
        },
    );
    let state = search_reducer(
        state,
        SearchAction::RoundCommentUpdated(RoundCommentUpdatedPayload {
            checksum: "m1".to_string(),
            number: 5,
            comment: "insane shot".to_string(),
        }),
    );
    match resolve_search_results_view(&state, &["m1".to_string()]) {
        SearchResultsView::Kills(rows) => {
            assert!(rows[0].is_single_kill);
            assert!(!rows[0].collapse_enabled);
            assert_eq!(rows[0].watch_tick, 1000 - 320);
            assert_eq!(rows[0].single_kill_time_to_kill, Some(210.0));
            assert_eq!(rows[0].round_comment.as_deref(), Some("insane shot"));
        }
        other => panic!("expected kills view, got {other:?}"),
    }

    // Multi-kills filter out < 2 kills and compute duration.
    let mk_rows = build_multi_kills_results_models(&[
        MultiKillResult {
            id: "skip".to_string(),
            kills: vec![Kill::default()],
            ..MultiKillResult::default()
        },
        MultiKillResult {
            id: "keep".to_string(),
            match_tickrate: 128,
            tick: 1000,
            kills: vec![
                Kill {
                    tick: 1000,
                    ..Kill::default()
                },
                Kill {
                    tick: 1256,
                    ..Kill::default()
                },
            ],
            ..MultiKillResult::default()
        },
    ]);
    assert_eq!(mk_rows.len(), 1);
    assert_eq!(mk_rows[0].action_duration_secs, 2.0);
    assert_eq!(mk_rows[0].watch_tick, 1000 - 640);
    assert_eq!(action_duration_seconds(100, 50, 64), 0.0);

    // Virtual list layout.
    let vl = compute_virtual_list_layout(100, 58 * 20, 58 * 5);
    assert_eq!(vl.total_size, 5800);
    assert_eq!(vl.virtual_items.first().unwrap().index, 10);
    assert_eq!(vl.virtual_items.last().unwrap().index, 34);
    assert_eq!(vl.padding_top, 580);
    assert_eq!(vl.padding_bottom, 5800 - 35 * 58);

    // Sanity check Clutch/Ninja/Round variants also round-trip through resolver.
    let clutch_state = search_reducer(
        search_reducer(
            initial_search_state(),
            SearchAction::SearchEventChanged {
                event: SearchEvent::OneVsThree,
            },
        ),
        SearchAction::SearchSuccess {
            result: vec![SearchResultItem::Clutch(ClutchResult {
                id: "cl1".to_string(),
                tick: 640,
                ..ClutchResult::default()
            })],
        },
    );
    assert!(matches!(
        resolve_search_results_view(&clutch_state, &["m1".to_string()]),
        SearchResultsView::Clutches(rows) if rows[0].watch_tick == 320
    ));

    let ninja_state = search_reducer(
        search_reducer(
            initial_search_state(),
            SearchAction::SearchEventChanged {
                event: SearchEvent::NinjaDefuse,
            },
        ),
        SearchAction::SearchSuccess {
            result: vec![SearchResultItem::NinjaDefuse(NinjaDefuseResult {
                id: "n1".to_string(),
                tick: 2000,
                ..NinjaDefuseResult::default()
            })],
        },
    );
    assert!(matches!(
        resolve_search_results_view(&ninja_state, &["m1".to_string()]),
        SearchResultsView::NinjaDefuses(rows) if rows[0].watch_tick == 720
    ));

    let round_state = search_reducer(
        search_reducer(
            initial_search_state(),
            SearchAction::SearchEventChanged {
                event: SearchEvent::RoundStart,
            },
        ),
        SearchAction::SearchSuccess {
            result: vec![SearchResultItem::Round(RoundResult {
                id: "r1".to_string(),
                start_tick: 500,
                ..RoundResult::default()
            })],
        },
    );
    assert!(matches!(
        resolve_search_results_view(&round_state, &["m1".to_string()]),
        SearchResultsView::Rounds(rows) if rows[0].watch_tick == 180
    ));
}
