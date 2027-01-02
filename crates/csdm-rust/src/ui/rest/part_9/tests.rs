use std::collections::BTreeSet;

use super::PORTED_SOURCE_FILES;
use super::actions::{
    DownloadsAction, DownloadsRootAction, FaceitAction, FiveEPlayAction, PendingAction,
    RenownAction, ValveAction,
};
use super::components::{
    DownloadDemoButtonModel, DownloadDemosButtonModel, DownloadsShellModel, MatchDateModel,
    MatchDownloadStatusIcon, MatchDownloadStatusModel, MatchResultTextModel,
    RevealDemoInExplorerButtonModel, RevealDownloadFolderButtonModel, SeeDemoButtonModel,
    ShareCodeDialogState, WatchDemoButtonModel,
};
use super::errors::{
    download_demo_error_message, download_demos_error_message, faceit_fetch_error_message,
    five_eplay_fetch_error_message, get_boiler_error_message_from_error_code,
    get_downloaded_demo_path, is_counter_strike_startable, renown_fetch_error_message,
    share_code_error_message,
};
use super::faceit::{
    FaceitLastMatchesLoaderModel, FaceitMatchViewModel, NoFaceitAccountModel,
    build_download_from_faceit_match, build_faceit_sidebar_entries, faceit_fetch_matches_message,
    faceit_scoreboard_columns, get_faceit_match_result, select_current_faceit_match,
    update_current_faceit_account_error_toast,
};
use super::five_eplay::{
    FiveEPlayAccountInstructionsModel, FiveEPlayLastMatchesLoaderModel, FiveEPlayMatchViewModel,
    FiveEPlayScoreboardContextMenuModel, No5EPlayAccountModel,
    build_download_from_five_eplay_match, build_five_eplay_sidebar_entries,
    five_eplay_fetch_matches_message, five_eplay_profile_url, five_eplay_scoreboard_columns,
    get_five_eplay_match_result, select_current_five_eplay_match,
};
use super::pending::{
    DownloadActionsModel, PendingDownloadBottomContent, PendingDownloadsListModel,
    PendingDownloadsState, PendingDownloadsViewModel, PendingStatusIcon,
    RemoveDownloadButtonModel, RemoveDownloadsButtonModel, filter_pending_downloads,
    pending_downloads_reducer, select_download_progress, select_download_status,
    select_downloads, select_pending_download_count, summarize_pending_statuses,
};
use super::renown::{
    NoRenownAccountModel, RenownLastMatchesLoaderModel, RenownMatchViewModel,
    RenownScoreboardContextMenuModel, build_download_from_renown_match,
    build_renown_sidebar_entries, get_renown_match_result, renown_fetch_matches_message,
    renown_scoreboard_columns, renown_scoreboard_default_sort, select_current_renown_match,
};
use super::store::{DownloadsState, downloads_reducer, filter_all_matches, select_downloads_state};
use super::types::{
    Download, DownloadDemoProgressPayload, DownloadDemoSuccess, DownloadSource, DownloadStatus,
    DownloadsClientMessage, DownloadsError, DownloadsFilter, DownloadsRoute, ErrorCode,
    FaceitAccount, FaceitMatch, FaceitPlayer, FaceitTeam, FiveEPlayAccount, FiveEPlayMatch,
    FiveEPlayPlayer, FiveEPlayTeam, Game, InitializeAppSuccessPayload, MatchResult, RenownAccount,
    RenownMatch, RenownPlayer, RenownTeam, SortDirection, Status, TeamNumber, ValveMatch,
    ValveMatchResult, ValvePlayer, ValvePlayerRound, round_number,
};
use super::valve::{
    ValveActionBarModel, ValveLastMatchesLoaderModel, build_download_from_valve_match,
    build_valve_download_demo_button, build_valve_sidebar_entries,
    get_valve_match_result_for_player, select_current_steam_id, select_valve_selected_match,
    select_valve_selected_match_id, select_valve_selected_player, select_valve_selected_steam_id,
};

fn sample_valve_match(id: &str, map: &str, result: ValveMatchResult) -> ValveMatch {
    ValveMatch {
        id: id.to_owned(),
        demo_checksum: Some("abc123".to_owned()),
        name: format!("match730_{id}"),
        game: Game::Cs2,
        map_name: map.to_owned(),
        date: "2026-11-15T18:30:45Z".to_owned(),
        duration_in_seconds: 2525,
        score_team_started_ct: 13,
        score_team_started_t: 9,
        result,
        team_name_started_ct: "CT".to_owned(),
        team_name_started_t: "T".to_owned(),
        kill_count: 24,
        assist_count: 6,
        death_count: 14,
        players: vec![
            ValvePlayer {
                start_match_team_number: TeamNumber::Ct,
                steam_id: "76561198000000001".to_owned(),
                name: "Alice".to_owned(),
                avatar: "https://example.com/a.png".to_owned(),
                kill_count: 24,
                death_count: 14,
                assist_count: 6,
                score: 58,
                mvp: 4,
                headshot_count: 12,
                rounds: vec![ValvePlayerRound {
                    number: 1,
                    kill_count: 2,
                    death_count: 0,
                    assist_count: 0,
                    headshot_count: 1,
                    mvp_count: 1,
                    has_won: true,
                    team_number: TeamNumber::Ct,
                }],
            },
            ValvePlayer {
                start_match_team_number: TeamNumber::T,
                steam_id: "76561198000000002".to_owned(),
                name: "Bob".to_owned(),
                avatar: "https://example.com/b.png".to_owned(),
                kill_count: 15,
                death_count: 18,
                assist_count: 3,
                score: 36,
                mvp: 1,
                headshot_count: 6,
                rounds: vec![],
            },
        ],
        demo_url: format!("https://demos.valve.example/{id}.dem.bz2"),
        sharecode: "CSGO-11111-22222-33333-44444-55555".to_owned(),
        download_status: DownloadStatus::NotDownloaded,
        protobuf_bytes: vec![1, 2, 3],
    }
}

fn sample_faceit_account(id: &str, is_current: bool) -> FaceitAccount {
    FaceitAccount {
        id: id.to_owned(),
        nickname: format!("nick_{id}"),
        avatar_url: "https://example.com/f.png".to_owned(),
        is_current,
    }
}

fn sample_faceit_match(id: &str, map: &str) -> FaceitMatch {
    FaceitMatch {
        id: id.to_owned(),
        game: Game::Cs2,
        date: "2026-11-14T12:00:00Z".to_owned(),
        duration_in_seconds: 1800,
        demo_url: format!("https://demos.faceit.example/{id}.dem.gz"),
        map_name: map.to_owned(),
        game_mode: "5v5".to_owned(),
        url: format!("https://www.faceit.com/en/cs2/room/{id}"),
        players: vec![FaceitPlayer {
            id: "acc1".to_owned(),
            name: "PlayerOne".to_owned(),
            avatar_url: "https://example.com/p1.png".to_owned(),
            team_id: "t1".to_owned(),
            team_name: "Team Alpha".to_owned(),
            kill_count: 22,
            assist_count: 5,
            death_count: 11,
            headshot_count: 10,
            headshot_percentage: 45.45,
            kill_death_ratio: 2.0,
            kill_per_round: 1.0,
            mvp_count: 3,
            three_kill_count: 2,
            four_kill_count: 1,
            five_kill_count: 0,
        }],
        teams: vec![
            FaceitTeam {
                id: "t1".to_owned(),
                name: "Team Alpha".to_owned(),
                score: 13,
                first_half_score: 8,
                second_half_score: 5,
                overtime_score: 0,
            },
            FaceitTeam {
                id: "t2".to_owned(),
                name: "Team Beta".to_owned(),
                score: 9,
                first_half_score: 4,
                second_half_score: 5,
                overtime_score: 0,
            },
        ],
        winner_id: "t1".to_owned(),
        winner_name: "Team Alpha".to_owned(),
        download_status: DownloadStatus::NotDownloaded,
    }
}

fn sample_five_eplay_account(id: &str, is_current: bool) -> FiveEPlayAccount {
    FiveEPlayAccount {
        id: id.to_owned(),
        nickname: format!("5e_{id}"),
        avatar_url: "https://example.com/5e.png".to_owned(),
        is_current,
        domain_id: "111111".to_owned(),
    }
}

fn sample_five_eplay_match(id: &str, map: &str) -> FiveEPlayMatch {
    FiveEPlayMatch {
        id: id.to_owned(),
        game: Game::Cs2,
        date: "2026-11-13T10:15:00Z".to_owned(),
        duration_in_seconds: 2100,
        demo_url: format!("https://demos.5eplay.example/{id}.dem"),
        map_name: map.to_owned(),
        url: format!("https://arena.5eplay.com/data/match/{id}"),
        players: vec![FiveEPlayPlayer {
            id: "e1".to_owned(),
            domain_id: "111111".to_owned(),
            uid: 42,
            name: "FivePlayer".to_owned(),
            avatar_url: "https://example.com/fp.png".to_owned(),
            has_won: true,
            kill_count: 19,
            assist_count: 4,
            death_count: 12,
            headshot_count: 8,
            headshot_percentage: 42.1,
            kill_death_ratio: 1.58,
            kill_per_round: 0.9,
            kast: 76.4,
            three_kill_count: 1,
            four_kill_count: 0,
            five_kill_count: 0,
            first_kill_count: 3,
            first_death_count: 1,
            bomb_defused_count: 1,
            bomb_planted_count: 2,
            average_damage_per_round: 91.2,
        }],
        teams: vec![
            FiveEPlayTeam {
                name: "Red".to_owned(),
                score: 13,
                first_half_score: 7,
                second_half_score: 6,
                player_ids: vec![42],
            },
            FiveEPlayTeam {
                name: "Blue".to_owned(),
                score: 10,
                first_half_score: 5,
                second_half_score: 5,
                player_ids: vec![99],
            },
        ],
        download_status: DownloadStatus::NotDownloaded,
    }
}

fn sample_renown_account(id: &str, is_current: bool) -> RenownAccount {
    RenownAccount {
        id: id.to_owned(),
        nickname: format!("rn_{id}"),
        avatar_url: "https://example.com/rn.png".to_owned(),
        is_current,
    }
}

fn sample_renown_match(id: &str, map: &str, leetify_match_url: Option<String>) -> RenownMatch {
    RenownMatch {
        id: id.to_owned(),
        game: Game::Cs2,
        date: "2026-11-12T20:00:00Z".to_owned(),
        duration_in_seconds: 1950,
        demo_url: format!("https://demos.renown.example/{id}.dem"),
        map_name: map.to_owned(),
        url: format!("https://renown.gg/match/{id}"),
        download_status: DownloadStatus::NotDownloaded,
        players: vec![
            RenownPlayer {
                steam_id: "76561198000000010".to_owned(),
                name: "RenownOne".to_owned(),
                avatar_url: "https://example.com/r1.png".to_owned(),
                team_name: "team1".to_owned(),
                adr: 88.4,
                kill_count: 20,
                assist_count: 5,
                death_count: 13,
                kill_death_ratio: 1.54,
                mvp_count: 2,
                three_kill_count: 1,
                four_kill_count: 0,
                five_kill_count: 0,
                headshot_count: 11,
                headshot_percentage: 55.0,
                damage_dealt: 2033.0,
                utility_damage: 112.5,
                elo_before: Some(1500.0),
                elo_change: Some(25.0),
                leetify_rating: Some(3.4),
            },
            RenownPlayer {
                steam_id: "76561198000000020".to_owned(),
                name: "RenownTwo".to_owned(),
                avatar_url: "https://example.com/r2.png".to_owned(),
                team_name: "team2".to_owned(),
                adr: 61.0,
                kill_count: 11,
                assist_count: 2,
                death_count: 18,
                kill_death_ratio: 0.61,
                mvp_count: 0,
                three_kill_count: 0,
                four_kill_count: 0,
                five_kill_count: 0,
                headshot_count: 3,
                headshot_percentage: 27.3,
                damage_dealt: 1200.0,
                utility_damage: 40.0,
                elo_before: None,
                elo_change: None,
                leetify_rating: None,
            },
        ],
        team1: RenownTeam {
            name: "Squad 1".to_owned(),
            score: 13,
        },
        team2: RenownTeam {
            name: "Squad 2".to_owned(),
            score: 7,
        },
        winner_team_name: "team1".to_owned(),
        leetify_match_url,
    }
}

#[test]
fn manifest_contains_120_unique_downloads_paths() {
    assert_eq!(PORTED_SOURCE_FILES.len(), 120);
    let unique: BTreeSet<&str> = PORTED_SOURCE_FILES.iter().copied().collect();
    assert_eq!(unique.len(), 120);
    for path in PORTED_SOURCE_FILES {
        assert!(
            path.starts_with("rust-candidate/upstream/cs-demo-manager/src/ui/downloads/"),
            "unexpected path: {path}"
        );
    }
    assert!(PORTED_SOURCE_FILES.contains(
        &"rust-candidate/upstream/cs-demo-manager/src/ui/downloads/dowload-required-tooltip.tsx"
    ));
}

#[test]
fn pending_queue_lifecycle_and_selectors() {
    let valve_dl = Download::Valve(build_download_from_valve_match(&sample_valve_match(
        "v1",
        "de_mirage",
        ValveMatchResult::TWon,
    )));
    let faceit_dl = Download::Faceit(build_download_from_faceit_match(&sample_faceit_match(
        "f1",
        "de_inferno",
    )));

    let mut state = PendingDownloadsState::default();
    state = pending_downloads_reducer(
        state,
        &DownloadsRootAction::InitializeAppSuccess(InitializeAppSuccessPayload {
            downloads: vec![valve_dl.clone()],
            ..Default::default()
        }),
    );
    assert_eq!(select_downloads(&state).len(), 1);
    assert_eq!(select_pending_download_count(&state), 0);

    state = pending_downloads_reducer(
        state,
        &DownloadsRootAction::Downloads(DownloadsAction::DownloadsAdded {
            downloads: vec![valve_dl.clone(), faceit_dl.clone(), valve_dl.clone()],
        }),
    );
    assert_eq!(select_downloads(&state).len(), 2);
    assert_eq!(select_pending_download_count(&state), 2);
    assert_eq!(select_download_progress(&state).get("v1"), Some(&0.0));
    assert_eq!(
        select_download_status(&state).get("v1"),
        Some(&DownloadStatus::NotDownloaded)
    );

    state = pending_downloads_reducer(
        state,
        &DownloadsRootAction::Downloads(DownloadsAction::DownloadDemoProgressChanged(
            DownloadDemoProgressPayload {
                match_id: "v1".to_owned(),
                progress: 0.42,
            },
        )),
    );
    assert_eq!(select_download_progress(&state).get("v1"), Some(&0.42));
    assert_eq!(
        select_download_status(&state).get("v1"),
        Some(&DownloadStatus::Downloading)
    );
    let actions_model = DownloadActionsModel::build(&state, "v1", "match730_v1", Some("C:/demos"));
    match actions_model.bottom_content {
        PendingDownloadBottomContent::ProgressBar { percent } => {
            assert!((percent - 42.0).abs() < 1e-6);
        }
        other => panic!("expected ProgressBar, got {other:?}"),
    }

    state = pending_downloads_reducer(
        state,
        &DownloadsRootAction::Downloads(DownloadsAction::DownloadDemoSuccess(DownloadDemoSuccess {
            download: valve_dl,
            demo_checksum: "sum".to_owned(),
        })),
    );
    assert_eq!(select_pending_download_count(&state), 1);

    let done_model = DownloadActionsModel::build(&state, "v1", "match730_v1", Some("C:/demos"));
    assert_eq!(done_model.status_icon, Some(PendingStatusIcon::CheckCircle));

    state = pending_downloads_reducer(
        state,
        &DownloadsRootAction::Downloads(DownloadsAction::DownloadDemoCorrupted {
            match_id: "f1".to_owned(),
        }),
    );
    assert_eq!(select_pending_download_count(&state), 0);
    let summary = summarize_pending_statuses(&state);
    assert_eq!(summary.get("downloaded"), Some(&1));
    assert_eq!(summary.get("corrupted"), Some(&1));

    let only_corrupted = filter_pending_downloads(
        &state,
        &DownloadsFilter {
            statuses: vec![DownloadStatus::Corrupted],
            ..Default::default()
        },
    );
    assert_eq!(only_corrupted.len(), 1);
    assert_eq!(only_corrupted[0].match_id(), "f1");

    state = pending_downloads_reducer(
        state,
        &DownloadsRootAction::Pending(PendingAction::AbortDownload {
            match_id: "f1".to_owned(),
        }),
    );
    assert_eq!(state.downloads.len(), 1);
    assert!(!state.status.contains_key("f1"));

    state = pending_downloads_reducer(
        state,
        &DownloadsRootAction::Pending(PendingAction::AbortDownloads),
    );
    assert_eq!(state, PendingDownloadsState::default());

    let list_empty = PendingDownloadsListModel::build(&state, Some("C:/demos"));
    assert!(matches!(list_empty, PendingDownloadsListModel::Empty { .. }));
    assert!(matches!(
        PendingDownloadsViewModel::build(&state, None),
        PendingDownloadsViewModel::FolderRequired(_)
    ));
    assert!(RemoveDownloadsButtonModel::new(0).is_disabled);
    assert_eq!(
        RemoveDownloadButtonModel {
            match_id: "v1".to_owned()
        }
        .click_message(),
        DownloadsClientMessage::AbortDownload("v1".to_owned())
    );
}

#[test]
fn valve_reducer_half_swap_and_throwing_selectors() {
    let mut state = DownloadsState::default();
    assert_eq!(
        select_current_steam_id(&state.valve),
        Err(DownloadsError::MissingCurrentValveSteamId)
    );
    assert_eq!(
        select_valve_selected_match_id(&state.valve),
        Err(DownloadsError::MissingSelectedValveMatchId)
    );
    assert_eq!(
        select_valve_selected_steam_id(&state.valve),
        Err(DownloadsError::MissingSelectedSteamId)
    );

    state = downloads_reducer(
        state,
        &DownloadsRootAction::Valve(ValveAction::CurrentSteamIdDetected {
            steam_id: "76561198000000001".to_owned(),
        }),
    );
    state = downloads_reducer(
        state,
        &DownloadsRootAction::Valve(ValveAction::FetchLastMatchesStart),
    );
    assert_eq!(state.valve.status, Status::Loading);

    let m1 = sample_valve_match("v1", "de_anubis", ValveMatchResult::TWon);
    let m2 = sample_valve_match("v2", "de_nuke", ValveMatchResult::CtWon);
    state = downloads_reducer(
        state,
        &DownloadsRootAction::Valve(ValveAction::FetchLastMatchesSuccess {
            matches: vec![m1.clone(), m2.clone()],
        }),
    );
    assert_eq!(select_valve_selected_match_id(&state.valve), Ok("v1"));
    assert_eq!(
        select_valve_selected_player(&state.valve).unwrap().name,
        "Alice"
    );

    // Upstream half-swap: TWon means starting-CT won, CtWon means starting-T won.
    assert_eq!(
        get_valve_match_result_for_player(ValveMatchResult::TWon, Some(&m1.players[0])),
        MatchResult::Victory
    );
    assert_eq!(
        get_valve_match_result_for_player(ValveMatchResult::TWon, Some(&m1.players[1])),
        MatchResult::Defeat
    );
    assert_eq!(
        get_valve_match_result_for_player(ValveMatchResult::CtWon, Some(&m2.players[1])),
        MatchResult::Victory
    );
    assert_eq!(
        get_valve_match_result_for_player(ValveMatchResult::Tied, Some(&m1.players[0])),
        MatchResult::Tied
    );
    assert_eq!(
        get_valve_match_result_for_player(ValveMatchResult::TWon, None),
        MatchResult::Unplayed
    );

    state = downloads_reducer(
        state,
        &DownloadsRootAction::Valve(ValveAction::SteamIdSelected {
            steam_id: "76561198000000002".to_owned(),
        }),
    );
    assert_eq!(
        select_valve_selected_player(&state.valve).unwrap().name,
        "Bob"
    );

    // Selecting a match resets selected_steam_id back to current_steam_id.
    state = downloads_reducer(
        state,
        &DownloadsRootAction::Valve(ValveAction::MatchSelected {
            match_id: "v2".to_owned(),
        }),
    );
    assert_eq!(select_valve_selected_match(&state.valve).unwrap().id, "v2");
    assert_eq!(
        select_valve_selected_steam_id(&state.valve),
        Ok("76561198000000001")
    );

    let sidebar = build_valve_sidebar_entries(&state.valve).unwrap();
    assert_eq!(sidebar.len(), 2);
    assert_eq!(sidebar[0].result, MatchResult::Victory);
    assert!(sidebar[1].is_selected);

    assert!(!ValveActionBarModel::build(&state.valve).download_all.is_disabled);
    assert!(build_valve_download_demo_button(&state.valve).is_ok());
    assert!(matches!(
        ValveLastMatchesLoaderModel::build(&state.valve, Some("C:/demos"), false),
        ValveLastMatchesLoaderModel::Loaded { .. }
    ));

    state = downloads_reducer(
        state,
        &DownloadsRootAction::Valve(ValveAction::FetchLastMatchesError {
            error_code: ErrorCode::BoilerSteamNotRunningOrLoggedIn,
        }),
    );
    match ValveLastMatchesLoaderModel::build(&state.valve, Some("C:/demos"), false) {
        ValveLastMatchesLoaderModel::Error(err) => {
            assert!(err.error.contains("Steam is not running"));
        }
        other => panic!("expected Error, got {other:?}"),
    }

    state = downloads_reducer(state, &DownloadsRootAction::DownloadFolderChanged);
    assert_eq!(state.valve.status, Status::Idle);
    assert!(state.valve.matches.is_empty());
}

#[test]
fn root_reducer_routes_source_filtered_downloads_across_providers() {
    let f_acc = sample_faceit_account("acc1", true);
    let e_acc = sample_five_eplay_account("e1", true);
    let r_acc = sample_renown_account("76561198000000010", true);
    let v_match = sample_valve_match("shared_id", "de_dust2", ValveMatchResult::Tied);
    let f_match = sample_faceit_match("f_1", "de_ancient");
    let e_match = sample_five_eplay_match("e_1", "de_overpass");
    let r_match = sample_renown_match(
        "r_1",
        "de_vertigo",
        Some("https://leetify.com/app/match-details/r_1".to_owned()),
    );

    let mut state = DownloadsState::default();
    state = downloads_reducer(
        state,
        &DownloadsRootAction::InitializeAppSuccess(InitializeAppSuccessPayload {
            downloads: vec![],
            faceit_accounts: vec![f_acc.clone()],
            five_eplay_accounts: vec![e_acc.clone()],
            renown_accounts: vec![r_acc.clone()],
        }),
    );
    state = downloads_reducer(
        state,
        &DownloadsRootAction::Valve(ValveAction::FetchLastMatchesSuccess {
            matches: vec![v_match.clone()],
        }),
    );
    state = downloads_reducer(
        state,
        &DownloadsRootAction::Faceit(FaceitAction::FetchLastMatchesSuccess {
            matches: vec![f_match.clone()],
        }),
    );
    state = downloads_reducer(
        state,
        &DownloadsRootAction::FiveEPlay(FiveEPlayAction::FetchLastMatchesSuccess {
            matches: vec![e_match.clone()],
        }),
    );
    state = downloads_reducer(
        state,
        &DownloadsRootAction::Renown(RenownAction::FetchLastMatchesSuccess {
            matches: vec![r_match.clone()],
        }),
    );

    // Only FACEIT should switch to Downloading when adding a FACEIT download.
    state = downloads_reducer(
        state,
        &DownloadsRootAction::Downloads(DownloadsAction::DownloadsAdded {
            downloads: vec![Download::Faceit(build_download_from_faceit_match(&f_match))],
        }),
    );
    assert_eq!(state.valve.matches[0].download_status, DownloadStatus::NotDownloaded);
    assert_eq!(state.faceit.matches[0].download_status, DownloadStatus::Downloading);
    assert_eq!(state.five_eplay.matches[0].download_status, DownloadStatus::NotDownloaded);
    assert_eq!(state.renown.matches[0].download_status, DownloadStatus::NotDownloaded);

    // AbortDownloads resets Downloading back to NotDownloaded across all providers.
    state = downloads_reducer(
        state,
        &DownloadsRootAction::Pending(PendingAction::AbortDownloads),
    );
    assert_eq!(state.faceit.matches[0].download_status, DownloadStatus::NotDownloaded);

    // Cross-provider filter works (both "de_overpass" and "de_vertigo" match "VER").
    let ver_matches = filter_all_matches(
        &state,
        &DownloadsFilter {
            sources: vec![DownloadSource::Renown, DownloadSource::FiveEPlay],
            map_query: Some("VER".to_owned()),
            ..Default::default()
        },
    );
    assert_eq!(ver_matches.len(), 2);

    let matches = filter_all_matches(
        &state,
        &DownloadsFilter {
            sources: vec![DownloadSource::Renown, DownloadSource::FiveEPlay],
            map_query: Some("VERT".to_owned()),
            ..Default::default()
        },
    );
    assert_eq!(matches.len(), 1);
    assert_eq!(matches[0].match_id, "r_1");

    // Provider helpers and accountsUpdated reset state while replacing accounts.
    assert_eq!(get_faceit_match_result(Some(&f_acc), &f_match), MatchResult::Victory);
    assert_eq!(get_five_eplay_match_result(Some(&e_acc), &e_match), MatchResult::Victory);
    assert_eq!(get_renown_match_result(Some(&r_acc), &r_match), MatchResult::Victory);
    assert!(faceit_fetch_matches_message(&state.faceit).is_some());
    assert!(five_eplay_fetch_matches_message(&state.five_eplay).is_some());
    assert!(renown_fetch_matches_message(&state.renown).is_some());
    assert_eq!(select_current_faceit_match(&state.faceit).unwrap().id, "f_1");
    assert_eq!(select_current_five_eplay_match(&state.five_eplay).unwrap().id, "e_1");
    assert_eq!(select_current_renown_match(&state.renown).unwrap().id, "r_1");
    assert_eq!(select_downloads_state(&state).faceit.accounts.len(), 1);

    state = downloads_reducer(
        state,
        &DownloadsRootAction::Faceit(FaceitAction::AccountsUpdated {
            accounts: vec![sample_faceit_account("acc2", true)],
        }),
    );
    assert_eq!(state.faceit.status, Status::Idle);
    assert!(state.faceit.matches.is_empty());
    assert_eq!(state.faceit.accounts[0].id, "acc2");
    assert_eq!(
        update_current_faceit_account_error_toast().id,
        "update-current-faceit-account-error"
    );
    assert!(matches!(
        FaceitLastMatchesLoaderModel::build(&state.faceit, Some("C:/demos"), false),
        FaceitLastMatchesLoaderModel::NoMatches { .. }
    ));

    state = downloads_reducer(
        state,
        &DownloadsRootAction::FiveEPlay(FiveEPlayAction::AccountsUpdated { accounts: vec![] }),
    );
    assert!(matches!(
        FiveEPlayLastMatchesLoaderModel::build(&state.five_eplay, Some("C:/demos"), false),
        FiveEPlayLastMatchesLoaderModel::NoAccount { .. }
    ));

    state = downloads_reducer(
        state,
        &DownloadsRootAction::Renown(RenownAction::AccountAdded {
            account: sample_renown_account("76561198000000099", false),
        }),
    );
    assert_eq!(state.renown.accounts.len(), 2);
    assert!(matches!(
        RenownLastMatchesLoaderModel::build(&state.renown, Some(""), false),
        RenownLastMatchesLoaderModel::FolderRequired(_)
    ));

    assert_eq!(build_faceit_sidebar_entries(&state.faceit).len(), 0);
    assert_eq!(build_five_eplay_sidebar_entries(&state.five_eplay).len(), 0);
    assert_eq!(build_renown_sidebar_entries(&state.renown).len(), 1);

    let e_dl = build_download_from_five_eplay_match(&e_match);
    assert_eq!(e_dl.file_name, "e_1");
    let r_dl = build_download_from_renown_match(&r_match);
    assert_eq!(r_dl.file_name, "r_1");
}

#[test]
fn scoreboard_columns_context_menus_and_match_views() {
    let f_cols = faceit_scoreboard_columns();
    assert_eq!(f_cols.len(), 13);
    assert_eq!(f_cols[0].id, "avatar");
    assert_eq!(f_cols[12].id, "5k-count");

    let e_cols = five_eplay_scoreboard_columns();
    assert_eq!(e_cols.len(), 16);
    assert_eq!(e_cols[10].id, "adr");
    assert_eq!(e_cols[11].width, 40);

    let r_cols = renown_scoreboard_columns();
    assert_eq!(r_cols.len(), 17);
    assert!(r_cols.iter().any(|c| c.id == "mvp"));
    assert!(r_cols.iter().any(|c| c.id == "mvp-count"));

    let leetify_sort = renown_scoreboard_default_sort(true);
    assert_eq!(leetify_sort.id, "leetify-rating");
    assert_eq!(leetify_sort.direction, SortDirection::Desc);
    let non_leetify_sort = renown_scoreboard_default_sort(false);
    assert_eq!(non_leetify_sort.id, "kill-count");
    assert_eq!(non_leetify_sort.direction, SortDirection::Asc);

    let f_view = FaceitMatchViewModel::build(&sample_faceit_match("f1", "de_mirage"));
    assert!(f_view.show_warning);
    assert_eq!(f_view.scoreboards[0].score_opposite_team, 9);
    assert_eq!(f_view.scoreboards[1].score_opposite_team, 13);

    let e_view = FiveEPlayMatchViewModel::build(&sample_five_eplay_match("e1", "de_nuke"));
    assert_eq!(e_view.scoreboards[0].players.len(), 1);
    assert_eq!(e_view.scoreboards[1].players.len(), 0);
    assert_eq!(
        five_eplay_profile_url("111111"),
        "https://arena.5eplay.com/data/player/111111"
    );
    assert_eq!(
        FiveEPlayScoreboardContextMenuModel::new("111111").label,
        "Open 5EPlay profile"
    );
    assert_eq!(FiveEPlayAccountInstructionsModel::default().example_id, "111111");

    let r_view = RenownMatchViewModel::build(&sample_renown_match("r1", "de_inferno", None));
    assert!(!r_view.is_on_leetify);
    assert_eq!(r_view.team1.players.len(), 1);
    assert_eq!(r_view.team2.players.len(), 1);
    let r_menu = RenownScoreboardContextMenuModel::new("76561198000000010");
    assert!(r_menu.has_renown_profile_item && r_menu.has_leetify_profile_item);

    assert!(NoFaceitAccountModel::default().is_submit_disabled());
    assert!(No5EPlayAccountModel::default().is_submit_disabled());
    assert!(NoRenownAccountModel::default().is_submit_disabled());

    assert_eq!(round_number(1.256, Some(1)), 1.3);
    assert_eq!(round_number(f64::NAN, Some(1)), 0.0);
}

#[test]
fn components_error_messages_and_platform_guards() {
    let dl = Download::Valve(build_download_from_valve_match(&sample_valve_match(
        "v1",
        "de_mirage",
        ValveMatchResult::TWon,
    )));
    let btn_ok = DownloadDemoButtonModel::new(dl.clone(), DownloadStatus::NotDownloaded);
    assert!(!btn_ok.is_disabled);
    assert!(btn_ok.tooltip.is_none());

    let btn_corrupt = DownloadDemoButtonModel::new(dl.clone(), DownloadStatus::Corrupted);
    assert!(!btn_corrupt.is_disabled);
    assert_eq!(btn_corrupt.tooltip.as_deref(), Some("The demo is corrupted"));

    let btn_exp = DownloadDemoButtonModel::new(dl.clone(), DownloadStatus::Expired);
    assert!(btn_exp.is_disabled);
    assert_eq!(btn_exp.tooltip.as_deref(), Some("Download link expired"));

    let batch_disabled = DownloadDemosButtonModel::new(vec![dl], Status::Loading);
    assert!(batch_disabled.is_disabled);

    let mut dialog = ShareCodeDialogState::default();
    assert!(dialog.is_submit_disabled());
    assert!(dialog.begin_submit(false).is_none());
    dialog.set_share_code("CSGO-1-2-3-4-5".to_owned());
    assert!(dialog.begin_submit(true).is_none());
    assert!(dialog.cs_is_running);
    assert!(matches!(
        dialog.confirm_while_cs_running(),
        DownloadsClientMessage::AddDownloadFromShareCode(_)
    ));
    dialog.mark_error(ErrorCode::InvalidShareCode);
    assert_eq!(dialog.error.as_deref(), Some("Invalid share code."));
    assert!(dialog.can_close());

    let shell = DownloadsShellModel::new(3);
    assert_eq!(shell.tabs.len(), 5);
    assert_eq!(shell.tabs[4].route, DownloadsRoute::Pending);
    assert_eq!(shell.tabs[4].badge_count, Some(3));

    assert!(RevealDemoInExplorerButtonModel::try_new(None, "d", DownloadStatus::Downloaded).is_err());
    assert!(SeeDemoButtonModel::try_new(Some("C:/d"), "a", DownloadStatus::Downloading).unwrap().is_disabled);
    assert!(RevealDownloadFolderButtonModel::new(None).is_disabled);

    assert!(is_counter_strike_startable(Game::Csgo, true));
    assert!(!is_counter_strike_startable(Game::Cs2, true));
    assert!(is_counter_strike_startable(Game::Cs2, false));
    assert!(WatchDemoButtonModel::build(Some("C:/d"), "a", DownloadStatus::Downloaded, Game::Cs2, true).is_none());
    assert_eq!(get_downloaded_demo_path(Some("C:/d"), "a").as_deref(), Some("C:/d/a.dem"));
    assert_eq!(get_downloaded_demo_path(Some(""), "a"), None);

    let date = MatchDateModel::from_iso("2026-11-15T18:30:45Z");
    assert_eq!(date.date_only_utc, "2026-11-15");
    assert_eq!(date.full_datetime_utc, "2026-11-15 18:30:45 UTC");
    assert_eq!(
        MatchDownloadStatusModel::new(DownloadStatus::Downloading).icon,
        MatchDownloadStatusIcon::Spinner
    );
    assert_eq!(MatchResultTextModel::new(MatchResult::Victory).text, "Victory");

    assert_eq!(
        download_demo_error_message(ErrorCode::DemoLinkExpired),
        "The download link has expired."
    );
    assert_eq!(
        download_demos_error_message(ErrorCode::DownloadFolderNotDefined),
        "A download folder is required. You can change it from settings."
    );
    assert_eq!(
        share_code_error_message(ErrorCode::BoilerNoMatchesFound),
        "No matches found."
    );
    assert_eq!(
        get_boiler_error_message_from_error_code("fallback", ErrorCode::UnknownError),
        "fallback"
    );
    assert_eq!(
        faceit_fetch_error_message(Some(ErrorCode::FaceItApiForbidden)),
        "The API returned a forbidden error, please check your API key."
    );
    assert_eq!(
        five_eplay_fetch_error_message(Some(ErrorCode::FiveEPlayApiInvalidRequest)),
        "Invalid request."
    );
    assert_eq!(
        renown_fetch_error_message(Some(ErrorCode::RenownTooManyRequests)),
        "Too many requests sent to the API."
    );
}

#[test]
fn dto_and_state_json_round_trips() {
    let mut state = DownloadsState::default();
    let v_match = sample_valve_match("v1", "de_mirage", ValveMatchResult::CtWon);
    let f_match = sample_faceit_match("f1", "de_inferno");
    let e_match = sample_five_eplay_match("e1", "de_nuke");
    let r_match = sample_renown_match("r1", "de_ancient", None);

    state.valve.matches.push(v_match.clone());
    state.valve.selected_match_id = Some("v1".to_owned());
    state.faceit.matches.push(f_match.clone());
    state.five_eplay.matches.push(e_match.clone());
    state.renown.matches.push(r_match.clone());
    state.pending.downloads.push(Download::Valve(build_download_from_valve_match(&v_match)));
    state.pending.progress.insert("v1".to_owned(), 0.75);
    state.pending.status.insert("v1".to_owned(), DownloadStatus::Downloading);

    let json = serde_json::to_string(&state).unwrap();
    assert!(json.contains("\"5eplay\""));
    assert!(json.contains("\"scoreTeamStartedCT\""));
    assert!(json.contains("\"not-downloaded\""));
    let decoded: DownloadsState = serde_json::from_str(&json).unwrap();
    assert_eq!(decoded, state);

    let err_json = serde_json::to_string(&ErrorCode::RenownTooManyRequests).unwrap();
    assert_eq!(err_json, "1302");
    assert_eq!(
        serde_json::from_str::<ErrorCode>(&err_json).unwrap(),
        ErrorCode::RenownTooManyRequests
    );

    let game_json = serde_json::to_string(&Game::Cs2Lt).unwrap();
    assert_eq!(game_json, "\"CS2 LT\"");
    assert_eq!(serde_json::from_str::<Game>(&game_json).unwrap(), Game::Cs2Lt);

    let team_json = serde_json::to_string(&TeamNumber::Ct).unwrap();
    assert_eq!(team_json, "3");
    assert_eq!(serde_json::from_str::<TeamNumber>(&team_json).unwrap(), TeamNumber::Ct);
}
