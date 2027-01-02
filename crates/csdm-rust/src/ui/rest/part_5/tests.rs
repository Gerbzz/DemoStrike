//! Unit tests for `ui/rest/part_5` (players, analyses, ban, logos).

use super::analyses::{
    AnalysesAction, AnalysesContextMenuModel, AnalysesState, AnalysesTableModel, analyses_columns,
    analyses_reducer, analysis_status_cell_label, build_analyses_view_model,
    build_analysis_logs_model, generate_analysis_logs, get_demo_analysis_status,
    is_analysis_done_status, is_analysis_error_status, is_analysis_in_progress_status,
    is_demo_analysis_in_progress, select_selected_analysis, sort_analyses,
};
use super::ban::{
    BanAction, BanState, BanStatsRaw, BanStatsState, BanStatsViewModel, ban_reducer,
    build_ban_per_competitive_rank_chart, build_ban_per_date_chart,
    build_ban_per_premier_rank_chart, build_ban_stats_view_model, build_last_bans_view_model,
    format_date_to_duration_years, select_ignored_steam_accounts,
};
use super::logos::{ALL_LOGOS, LogoId, LogoProps, get_logo, logo_by_name, render_logo_svg};
use super::players::{
    BansFilterModel, BansIndicatorsModel, ExportPlayersItemModel, ExportPlayersToXlsxDialogModel,
    FetchPlayersOptions, PlayerCommentWidgetModel, PlayerContextMenuModel,
    PlayerDetailsButtonModel, PlayersAction, PlayersColumnsVisibilityModel,
    PlayersFilterDropdownModel, PlayersState, PlayersTableContext, PlayersTableInstance,
    PlayersTableViewModel, PlayersTagsDialogModel, build_fetch_players_payload,
    build_players_view_model, compute_active_players_filters, format_player_column_value,
    players_columns, players_reducer, prepare_fetch_players_request, require_players_table,
    sort_players,
};
use super::types::{
    ANALYSIS_ERRORS_DOCS_URL, Analysis, AnalysisStatus, BanFilter, BannedSteamAccount,
    CompetitiveRank, DateRange, DemoSource, ErrorCode, ExportOutputType, Game,
    IgnoredSteamAccount, Part5Error, PlayerSheetName, PlayerTable, PlayersSettings,
    RendererClientMessage, SortDirection, SortedColumn, Status, ToastType,
    are_arrays_values_the_same, get_premier_rank_tier, round_number,
};
use super::PORTED_SOURCE_FILES;
use chrono::{DateTime, Utc};
use std::collections::BTreeSet;

fn sample_player(steam_id: &str, name: &str, match_count: u32) -> PlayerTable {
    PlayerTable {
        steam_id: steam_id.to_string(),
        name: name.to_string(),
        game: Game::Cs2,
        avatar: Some(format!("https://cdn.example/{steam_id}.jpg")),
        match_count,
        kill_count: 100,
        assist_count: 20,
        death_count: 80,
        headshot_count: 55,
        mvp_count: 12,
        headshot_percentage: 55.4,
        utility_damage: 420.0,
        average_damage_per_round: 82.34,
        utility_damage_per_round: 9.67,
        rank: CompetitiveRank::GlobalElite.as_i32(),
        kill_death_ratio: 1.256,
        kast: 74.16,
        three_kill_count: 4,
        four_kill_count: 1,
        five_kill_count: 0,
        last_match_date: "2026-12-01T12:00:00Z".to_string(),
        last_ban_date: None,
        is_community_banned: false,
        is_vac_banned: false,
        is_game_banned: false,
        hltv_rating: 1.184,
        hltv_rating2: 1.219,
        average_time_to_damage: Some(412.4),
        average_time_to_kill: Some(610.8),
        comment: "IGL".to_string(),
        tag_ids: vec!["tag-1".to_string()],
    }
}

fn sample_analysis(checksum: &str, path: &str, status: AnalysisStatus) -> Analysis {
    Analysis {
        demo_path: path.to_string(),
        demo_checksum: checksum.to_string(),
        map_name: "de_mirage".to_string(),
        source: DemoSource::Valve,
        added_at: "2026-11-15T10:30:00Z".to_string(),
        status,
        output: String::new(),
        error_code: None,
        analyze_positions: Some(false),
    }
}

#[test]
fn manifest_contains_exact_69_unique_paths() {
    assert_eq!(PORTED_SOURCE_FILES.len(), 69);
    let unique: BTreeSet<&str> = PORTED_SOURCE_FILES.iter().copied().collect();
    assert_eq!(unique.len(), 69);
}

#[test]
fn players_reducer_handles_full_lifecycle() {
    let p1 = sample_player("76561198000000001", "Alice", 10);
    let p2 = sample_player("76561198000000002", "Bob", 25);

    let state = PlayersState::default();
    assert_eq!(state.status, Status::Loading);

    let state = players_reducer(
        &state,
        PlayersAction::FetchPlayersSuccess {
            players: vec![p1.clone(), p2.clone()],
        },
    );
    assert_eq!(state.status, Status::Success);
    assert_eq!(state.entities.len(), 2);

    let state = players_reducer(
        &state,
        PlayersAction::SelectionChanged {
            steam_ids: vec![p1.steam_id.clone()],
        },
    );
    let state = players_reducer(
        &state,
        PlayersAction::FuzzySearchTextChanged {
            text: "ali".to_string(),
        },
    );
    let state = players_reducer(
        &state,
        PlayersAction::PlayerCommentUpdated {
            steam_id: p1.steam_id.clone(),
            comment: "Anchor".to_string(),
        },
    );
    let state = players_reducer(
        &state,
        PlayersAction::PlayersTagsUpdated {
            steam_ids: vec![p1.steam_id.clone(), p2.steam_id.clone()],
            tag_ids: vec!["friend".to_string()],
        },
    );
    let state = players_reducer(
        &state,
        PlayersAction::SteamAccountNameUpdated {
            steam_id: p2.steam_id.clone(),
            name: "Bobby".to_string(),
        },
    );
    assert_eq!(state.fuzzy_search_text, "ali");
    assert_eq!(state.entities[0].comment, "Anchor");
    assert_eq!(state.entities[0].tag_ids, vec!["friend"]);
    assert_eq!(state.entities[1].tag_ids, vec!["friend"]);
    assert_eq!(state.entities[1].name, "Bobby");

    let state = players_reducer(&state, PlayersAction::FetchPlayersError);
    assert_eq!(state.status, Status::Error);

    let state = players_reducer(
        &state,
        PlayersAction::FetchPlayersStart {
            filter: Default::default(),
        },
    );
    assert_eq!(state.status, Status::Loading);
    assert!(state.entities.is_empty());
}

#[test]
fn players_filters_and_fetch_payload_match_upstream_semantics() {
    let default_settings = PlayersSettings::default();
    let active = compute_active_players_filters(&default_settings);
    assert!(!active.has_active_filter);
    assert!(!active.has_active_ban_filters);
    assert!(!active.has_active_tags_filter);

    // Tags alone set hasActiveTagsFilter without flipping hasActiveFilter (exact upstream behavior).
    let tags_only = PlayersSettings {
        tag_ids: vec!["t1".to_string()],
        ..Default::default()
    };
    let active = compute_active_players_filters(&tags_only);
    assert!(!active.has_active_filter);
    assert!(active.has_active_tags_filter);

    let settings = PlayersSettings {
        bans: vec![BanFilter::VacBanned],
        start_date: Some("2026-01-01".to_string()),
        end_date: Some("2026-02-01".to_string()),
        tag_ids: vec!["t1".to_string()],
    };
    let active = compute_active_players_filters(&settings);
    assert!(active.has_active_filter);
    assert!(active.has_active_ban_filters);
    assert!(active.has_active_tags_filter);

    // Passing explicit None clears startDate while keeping endDate.
    let cleared = build_fetch_players_payload(
        &settings,
        Some(&FetchPlayersOptions {
            start_date: Some(None),
            ..Default::default()
        }),
    );
    assert_eq!(cleared.start_date, None);
    assert_eq!(cleared.end_date.as_deref(), Some("2026-02-01"));
    assert_eq!(cleared.bans, vec![BanFilter::VacBanned]);

    let (action, msg) = prepare_fetch_players_request(&settings, None);
    assert!(matches!(action, PlayersAction::FetchPlayersStart { .. }));
    assert!(matches!(msg, RendererClientMessage::FetchPlayersTable(_)));

    let dropdown = PlayersFilterDropdownModel::from_settings(&settings);
    let period_opts = dropdown.on_period_change(Some(&DateRange {
        from: Some("2026-03-01".to_string()),
        to: None,
    }));
    assert_eq!(period_opts.start_date, Some(Some("2026-03-01".to_string())));
    assert_eq!(period_opts.end_date, Some(None));

    let bans_filter = BansFilterModel::new(vec![BanFilter::VacBanned], true);
    assert_eq!(bans_filter.select_all().len(), 4);
    assert!(bans_filter.deselect_all().is_empty());
    assert!(bans_filter.toggle(BanFilter::VacBanned).is_empty());
    assert_eq!(
        bans_filter.toggle(BanFilter::GameBanned),
        vec![BanFilter::VacBanned, BanFilter::GameBanned]
    );
}

#[test]
fn players_columns_sorting_table_and_view_models() {
    assert_eq!(players_columns().len(), 27);
    assert!(are_arrays_values_the_same(
        &[1, 2, 3],
        &[3, 1, 2]
    ));
    assert_eq!(round_number(1.234, Some(2)), 1.23);

    let mut p1 = sample_player("1", "Zed", 5);
    p1.kill_count = 50;
    p1.death_count = 60;
    p1.average_time_to_damage = None;
    p1.is_vac_banned = true;

    let mut p2 = sample_player("2", "Amy", 20);
    p2.kill_count = 120;
    p2.death_count = 80;
    p2.average_time_to_damage = Some(300.0);
    p2.is_game_banned = true;
    p2.is_community_banned = true;

    let mut p3 = sample_player("3", "Mid", 12);
    p3.kill_count = 90;
    p3.death_count = 90;
    p3.average_time_to_damage = Some(500.0);

    let mut rows = vec![p1.clone(), p2.clone(), p3.clone()];
    sort_players(
        &mut rows,
        &SortedColumn {
            id: "kill-death-diff".to_string(),
            direction: SortDirection::Desc,
        },
    );
    assert_eq!(rows[0].steam_id, "2");
    assert_eq!(rows[1].steam_id, "3");
    assert_eq!(rows[2].steam_id, "1");

    // Nulls stay last in both asc and desc order.
    for dir in [SortDirection::Asc, SortDirection::Desc] {
        sort_players(
            &mut rows,
            &SortedColumn {
                id: "average-time-to-damage".to_string(),
                direction: dir,
            },
        );
        assert_eq!(rows[2].steam_id, "1");
    }

    assert_eq!(
        format_player_column_value(&p2, "average-time-to-damage").as_deref(),
        Some("300")
    );
    assert_eq!(
        format_player_column_value(&p1, "average-time-to-damage").as_deref(),
        Some("-")
    );
    assert_eq!(
        format_player_column_value(&p1, "last-ban-date"),
        None
    );

    let indicators = BansIndicatorsModel::from_rows(&rows);
    assert_eq!(indicators.vac_banned_player_count, 1);
    assert_eq!(indicators.vac_label, "1 VAC ban");
    assert_eq!(indicators.game_banned_player_count, 1);
    assert_eq!(indicators.community_banned_player_count, 1);

    let state = PlayersState {
        status: Status::Success,
        entities: vec![p1.clone(), p2.clone(), p3],
        selected_player_steam_ids: vec!["1".to_string(), "2".to_string()],
        fuzzy_search_text: String::new(),
    };
    let mut table = PlayersTableInstance::from_state(&state);
    assert_eq!(table.rows[0].steam_id, "2"); // default sort match-count desc
    table.show_comment_widget();

    let vm = build_players_view_model(&state, &PlayersSettings::default(), &table);
    assert!(!vm.action_bar.details_button.is_disabled);
    assert_eq!(
        vm.action_bar.details_button.target_steam_id.as_deref(),
        Some("2")
    );
    assert!(!vm.action_bar.columns_visibility.is_disabled);
    assert!(matches!(vm.table_view, PlayersTableViewModel::Ready { .. }));

    table.set_fuzzy_search_text(&state.entities, "amy".to_string());
    assert_eq!(table.row_count(), 1);
    assert_eq!(table.rows[0].steam_id, "2");

    // Empty search result under active fuzzy text renders filtered message.
    table.set_fuzzy_search_text(&state.entities, "zzzz".to_string());
    let empty_state = PlayersState {
        fuzzy_search_text: "zzzz".to_string(),
        ..state.clone()
    };
    let empty_vm = build_players_view_model(&empty_state, &PlayersSettings::default(), &table);
    match empty_vm.table_view {
        PlayersTableViewModel::Empty(no_players) => {
            assert!(no_players.filtered);
            assert_eq!(no_players.message, "No player found with current filters.");
        }
        other => panic!("expected empty table view, got {other:?}"),
    }

    assert_eq!(
        require_players_table(&PlayersTableContext::default()).unwrap_err(),
        Part5Error::MissingPlayersTableContext
    );
    assert!(PlayersColumnsVisibilityModel::from_status(Status::Loading).is_disabled);
    assert!(PlayerDetailsButtonModel::from_state(Status::Success, &[]).is_disabled);
}

#[test]
fn players_context_menu_comment_tags_and_xlsx_export() {
    let p1 = sample_player("100", "One", 3);
    let mut p2 = sample_player("200", "Two", 7);
    p2.tag_ids = vec!["tag-2".to_string()];

    let single_menu = PlayerContextMenuModel::from_players(&[p1.clone()]).unwrap();
    assert!(!single_menu.is_multiple_selection);
    assert!(single_menu.show_comment_item);
    assert!(single_menu.show_update_name_item);
    assert_eq!(single_menu.selected_player_steam_id, "100");

    let multi_menu = PlayerContextMenuModel::from_players(&[p1.clone(), p2]).unwrap();
    assert!(multi_menu.is_multiple_selection);
    assert!(!multi_menu.show_comment_item);
    assert!(!multi_menu.show_update_name_item);
    assert_eq!(multi_menu.selected_player_steam_id, "200");
    assert_eq!(multi_menu.tags_dialog.default_tag_ids, vec!["tag-1", "tag-2"]);
    assert!(ExportPlayersItemModel::from_steam_ids(&[]).is_none());

    let widget = PlayerCommentWidgetModel::from_players(&[p1]).unwrap();
    assert!(widget.on_blur("IGL").is_none());
    assert!(widget.on_blur("Entry").is_some());

    let tags_dialog = PlayersTagsDialogModel::new(vec!["100".to_string()], vec![]);
    let (msg, action) = tags_dialog.build_update_command(vec!["pro".to_string()]);
    assert!(matches!(msg, RendererClientMessage::UpdatePlayersTags { .. }));
    assert!(matches!(action, PlayersAction::PlayersTagsUpdated { .. }));
    assert_eq!(
        PlayersTagsDialogModel::error_toast().toast_type,
        ToastType::Error
    );

    assert_eq!(ExportPlayersToXlsxDialogModel::checkboxes(true).len(), 5);
    assert_eq!(ExportPlayersToXlsxDialogModel::checkboxes(false).len(), 6);

    let mut dialog = ExportPlayersToXlsxDialogModel::new(vec!["100".to_string()], None);
    let mut fields = BTreeSet::new();
    fields.insert(PlayerSheetName::General.form_field_name().to_string());
    fields.insert(PlayerSheetName::Maps.form_field_name().to_string());
    let msg = dialog.select_output(ExportOutputType::File, "C:/out.xlsx".to_string(), &fields);
    match msg {
        RendererClientMessage::ExportPlayersToXlsx(payload) => {
            assert!(!payload.export_each_player_to_single_file);
            assert_eq!(payload.output_file_path.as_deref(), Some("C:/out.xlsx"));
            assert_eq!(payload.sheets.get(&PlayerSheetName::General), Some(&true));
            assert_eq!(payload.sheets.get(&PlayerSheetName::Economy), Some(&false));
        }
        other => panic!("unexpected export message: {other:?}"),
    }
}

#[test]
fn analyses_reducer_selectors_logs_and_context_menu() {
    let a1 = sample_analysis("chk1", "C:/demos/a1.dem", AnalysisStatus::Pending);
    let mut a2 = sample_analysis("chk2", "C:/demos/a2.dem", AnalysisStatus::InsertSuccess);
    a2.map_name = "de_inferno".to_string();
    a2.added_at = "2026-11-20T10:30:00Z".to_string();

    let state = analyses_reducer(
        &AnalysesState::default(),
        AnalysesAction::DemosAddedToAnalyses(vec![a1.clone(), a1.clone(), a2.clone()]),
    );
    assert_eq!(state.analyses.len(), 2);

    let mut a1_err = a1.clone();
    a1_err.status = AnalysisStatus::InsertError;
    a1_err.error_code = Some(ErrorCode::InsertMatchDuplicatedChecksum);
    a1_err.output = "duplicate checksum".to_string();

    let state = analyses_reducer(&state, AnalysesAction::AnalysisUpdated(a1_err.clone()));
    let state = analyses_reducer(&state, AnalysesAction::AnalysisSelected(a1_err.clone()));
    assert_eq!(
        select_selected_analysis(&state).map(|a| a.demo_checksum.as_str()),
        Some("chk1")
    );

    assert!(is_analysis_error_status(AnalysisStatus::InsertError));
    assert!(is_analysis_in_progress_status(AnalysisStatus::Analyzing));
    assert!(!is_analysis_done_status(AnalysisStatus::InsertSuccess));
    assert!(is_analysis_done_status(AnalysisStatus::Pending));
    assert_eq!(
        analysis_status_cell_label(AnalysisStatus::AnalyzeSuccess),
        "Inserting"
    );
    assert_eq!(
        get_demo_analysis_status(&state.analyses, &["chk3".to_string()], "chk3"),
        Some(AnalysisStatus::InsertSuccess)
    );
    assert!(!is_demo_analysis_in_progress(&state.analyses, "chk1"));

    let logs = generate_analysis_logs(AnalysisStatus::InsertSuccess);
    assert_eq!(logs.len(), 5);
    assert_eq!(logs[4], "Match inserted into the database.");
    let logs_model = build_analysis_logs_model(select_selected_analysis(&state)).unwrap();
    assert_eq!(
        logs_model
            .error
            .as_ref()
            .and_then(|e| e.error_code_label.as_deref()),
        Some("INSERT_MATCH_DUPLICATED_CHECKSUM")
    );
    assert_eq!(
        logs_model.error.as_ref().and_then(|e| e.docs_url.as_deref()),
        Some(ANALYSIS_ERRORS_DOCS_URL)
    );
    assert_eq!(logs_model.raw_output.as_deref(), Some("duplicate checksum"));

    let menu_err = AnalysesContextMenuModel::from_selected(Some(&a1_err)).unwrap();
    assert!(menu_err.see_match.is_disabled);
    assert!(!menu_err.see_demo.is_disabled);
    assert!(menu_err.see_match.activate().is_none());

    let menu_ok = AnalysesContextMenuModel::from_selected(Some(&a2)).unwrap();
    assert!(!menu_ok.see_match.is_disabled);
    assert!(menu_ok.see_match.activate().is_some());

    assert_eq!(analyses_columns().len(), 5);
    let mut sortable = state.analyses.clone();
    sort_analyses(
        &mut sortable,
        &SortedColumn {
            id: "date-added".to_string(),
            direction: SortDirection::Desc,
        },
    );
    assert_eq!(sortable[0].demo_checksum, "chk2");

    let vm = build_analyses_view_model(&state);
    match vm.table {
        AnalysesTableModel::Ready { action_bar, .. } => {
            assert_eq!(action_bar.remove_all.checksums.len(), 2);
            assert_eq!(action_bar.remove_succeed.checksums, vec!["chk2"]);
        }
        other => panic!("expected ready analyses table, got {other:?}"),
    }

    let state = analyses_reducer(
        &state,
        AnalysesAction::DemoRemovedFromAnalyses(vec!["chk2".to_string()]),
    );
    assert_eq!(state.analyses.len(), 1);
    let state = analyses_reducer(
        &state,
        AnalysesAction::DeleteMatchesSuccess {
            deleted_checksums: vec!["chk1".to_string()],
        },
    );
    assert!(state.analyses.is_empty());
}

#[test]
fn ban_reducer_stats_and_charts() {
    let acc1 = IgnoredSteamAccount {
        steam_id: "1".to_string(),
        name: "Safe".to_string(),
        avatar: String::new(),
        last_ban_date: None,
    };
    let state = ban_reducer(
        &BanState::default(),
        BanAction::InitializeAppSuccess {
            ignored_steam_accounts: vec![acc1.clone()],
        },
    );
    let state = ban_reducer(
        &state,
        BanAction::AddIgnoredSteamAccountSuccess {
            account: acc1.clone(),
        },
    );
    assert_eq!(select_ignored_steam_accounts(&state).len(), 1);
    let state = ban_reducer(
        &state,
        BanAction::DeleteIgnoredSteamAccountSuccess { account: acc1 },
    );
    assert!(select_ignored_steam_accounts(&state).is_empty());

    let now: DateTime<Utc> = "2026-07-01T00:00:00Z".parse().unwrap();
    assert_eq!(format_date_to_duration_years("2024-07-01T00:00:00Z", now), 2.0);
    assert_eq!(get_premier_rank_tier(15_200), 3);
    assert_eq!(get_premier_rank_tier(45_000), 6);

    let mut banned = Vec::new();
    for i in 0..10 {
        let rank = if i < 6 {
            CompetitiveRank::GoldNovaMaster.as_i32()
        } else {
            16_500
        };
        banned.push(BannedSteamAccount {
            steam_id: format!("7656119800000000{i}"),
            name: format!("Cheater{i}"),
            avatar: String::new(),
            last_ban_date: if i < 4 {
                "2026-01-15T00:00:00Z".to_string()
            } else {
                "2026-03-20T00:00:00Z".to_string()
            },
            rank,
        });
    }

    let last = build_last_bans_view_model(&banned);
    assert_eq!(last.entries.len(), 8);
    assert_eq!(last.entries[0].profile_path, "/players/76561198000000000");

    let comp = build_ban_per_competitive_rank_chart(&banned);
    assert_eq!(comp.max_banned_count, 6);
    assert_eq!(comp.bars.len(), 19);
    let gnm = comp
        .bars
        .iter()
        .find(|b| b.rank == CompetitiveRank::GoldNovaMaster)
        .unwrap();
    assert_eq!(gnm.banned_count, 6);
    assert_eq!(gnm.height_pct, 100.0);

    let premier = build_ban_per_premier_rank_chart(&banned);
    assert_eq!(premier.max_banned_count, 4);
    assert_eq!(premier.bars.len(), 7);
    assert_eq!(premier.bars[3].display_rank_value, 15_000);
    assert_eq!(premier.bars[3].banned_count, 4);

    let date_chart = build_ban_per_date_chart(&banned);
    let opt = date_chart.option.unwrap();
    assert_eq!(opt.points.len(), 2);
    assert_eq!(opt.y_min, 3);
    assert_eq!(opt.y_max, 7);
    assert_eq!(opt.mark_line_y, 3.0);

    let raw = BanStatsRaw {
        account_count: 100,
        banned_account_count: 10,
        banned_account_percentage: 10.0,
        banned_accounts: banned,
        average_banned_account_per_match: 1.0,
        average_banned_account_age_in_months: Some("2024-07-01T00:00:00Z".to_string()),
        median_banned_account_age_in_months: Some("2025-07-01T00:00:00Z".to_string()),
    };
    let stats_state = BanStatsState::from_raw(raw, now);
    match build_ban_stats_view_model(Status::Success, &stats_state) {
        BanStatsViewModel::Ready { cards, .. } => {
            assert_eq!(cards.len(), 6);
            assert_eq!(cards[2].value, "10%");
            assert_eq!(cards[4].value, "2 years");
            assert_eq!(cards[5].value, "1 year");
        }
        other => panic!("expected ready ban stats, got {other:?}"),
    }

    assert!(matches!(
        build_ban_stats_view_model(Status::Success, &BanStatsState::default()),
        BanStatsViewModel::NoStats(_)
    ));
}

#[test]
fn logos_registry_and_svg_rendering() {
    assert_eq!(ALL_LOGOS.len(), 3);
    assert_eq!(get_logo(LogoId::Faceit).view_box, "0 0 86 68");
    assert_eq!(get_logo(LogoId::Renown).view_box, "0 0 62 36");
    assert_eq!(get_logo(LogoId::Valve).view_box, "0 0 436 121.06");
    assert_eq!(logo_by_name("FACEIT").map(|l| l.id), Some(LogoId::Faceit));
    assert_eq!(logo_by_name("unknown"), None);

    let svg = render_logo_svg(
        LogoId::Valve,
        &LogoProps {
            class_name: Some("h-16".to_string()),
        },
    );
    assert!(svg.contains("class=\"h-16\""));
    assert!(svg.contains("<polygon"));
    assert!(svg.contains("#f74843"));

    let faceit_svg = render_logo_svg(LogoId::Faceit, &LogoProps::default());
    assert!(faceit_svg.contains("linearGradient"));
    assert!(faceit_svg.contains("rgb(255,94,0)"));

    let renown_svg = render_logo_svg(LogoId::Renown, &LogoProps::default());
    assert!(renown_svg.contains("id=\"crown\""));
    assert!(renown_svg.contains("#FF94AB"));
}

#[test]
fn serde_json_round_trips_preserve_upstream_names() {
    assert_eq!(
        serde_json::to_string(&BanFilter::VacBanned).unwrap(),
        "\"vacBanned\""
    );
    assert_eq!(
        serde_json::to_string(&AnalysisStatus::InsertSuccess).unwrap(),
        "\"insert-success\""
    );
    assert_eq!(
        serde_json::to_string(&CompetitiveRank::GlobalElite).unwrap(),
        "18"
    );
    let rank: CompetitiveRank = serde_json::from_str("10").unwrap();
    assert_eq!(rank, CompetitiveRank::GoldNovaMaster);

    let player = sample_player("76561198000000099", "SerdePlayer", 7);
    let state = PlayersState {
        status: Status::Success,
        entities: vec![player],
        selected_player_steam_ids: vec!["76561198000000099".to_string()],
        fuzzy_search_text: "serde".to_string(),
    };
    let json = serde_json::to_string(&state).unwrap();
    assert!(json.contains("\"selectedPlayerSteamIds\""));
    assert!(json.contains("\"fuzzySearchText\""));
    let decoded: PlayersState = serde_json::from_str(&json).unwrap();
    assert_eq!(decoded, state);

    let logo_json = serde_json::to_string(get_logo(LogoId::Faceit)).unwrap();
    assert!(logo_json.contains("\"view_box\":\"0 0 86 68\""));
}
