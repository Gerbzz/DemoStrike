//! Comprehensive unit tests for `ui/match` pure-Rust port (`part_1`).

use super::PORTED_SOURCE_FILES;
use super::chat_messages::{
    ChatMessagesFilterAction, ChatMessagesFilterState, ChatMessagesView, EmptyChatNotice,
    INTERNAL_ALL_PLAYERS_VALUE, build_chat_message_row, build_chat_messages_view,
    build_empty_chat_messages_view, chat_messages_filter_reducer, should_handle_select_all_shortcut,
};
use super::core::{
    EntityAction, IgnoredSteamAccountPayload, MatchActionEnvelope, MatchLoaderView, MatchState,
    TimeElapsedParams, build_match_tabs, get_time_elapsed_between_ticks, match_reducer,
    resolve_match_loader_view,
};
use super::duels::{
    OpeningDuelsMapFilter, build_opening_duel_context_menu, build_opening_duel_drawings,
    build_opening_duels_stats_view, build_players_duels_matrix_view, extract_opening_kills,
    filter_opening_kills, hit_test_opening_duel, sort_kills_by_time_to_kill,
};
use super::economy::{
    build_economy_view, build_team_economy_advantage_chart, build_teams_economy_breakdown_chart,
    format_economy_advantage_tooltip, format_economy_advantage_y_label, get_economy_type_color,
    translate_economy_type,
};
use super::grenades_finder::{
    GrenadeDrawCommand, GrenadeImageCache, GrenadesFinderAction, GrenadesFinderState,
    MapTransform, build_grenade_drawings, build_grenade_setpos_command, draw_grenade_drawings,
    filter_grenades_throw, get_grenades_finder_columns, grenades_finder_reducer, velocity_formatter,
};
use super::grenades_stats::{
    GrenadeOption, build_grenades_stats_view, build_players_flashbang_matrix_view,
    compute_fire_stats, compute_flashbang_stats, compute_he_grenade_stats,
    compute_smoke_thrown_count,
};
use super::heatmap::{
    MatchHeatmapAction, MatchHeatmapState, build_heatmap_filter_payload,
    build_match_heatmap_filters_view, compute_bomb_plant_seconds, get_max_round_duration_seconds,
    heatmap_reducer,
};
use super::overview::{
    WatchAtTickAction, WatchAtTickDialogState, WatchAtTickSubmitOutcome, build_bans_cell,
    build_match_overview_view, build_scoreboard_context_menu, handle_scoreboard_key_down,
    resolve_reveal_match_demo_action, resolve_see_demo_action, submit_watch_at_tick,
    watch_at_tick_reducer,
};
use super::types::{
    BombPlantPhase, BombPlanted, ChatMessage, Coordinates, Damage, DemoSource, DemoType,
    DuelMatrixRow, EconomyType, ErrorCode, FlashbangMatrixRow, Game, GameMap, GrenadeBuy,
    GrenadeName, GrenadeThrow, HeatmapEvent, HeatmapTimeRange, Kill, MatchData, MatchPlayer,
    MatchViewError, OpeningDuelResult, PartialMatchHeatmapFilter, PlayerBlind, PlayerColor,
    RadarLevel, Round, RoundEndReason, Shot, SortDirection, Status, Team, TeamEconomyStats,
    TeamLetter, TeamNumber, WeaponName,
};

struct IdentityTransform;

impl MapTransform for IdentityTransform {
    fn zoomed_to_radar_x(&self, world_x: f64, _world_z: f64) -> f64 {
        world_x
    }
    fn zoomed_to_radar_y(&self, world_y: f64, _world_z: f64) -> f64 {
        world_y
    }
    fn zoomed_size(&self, size: f64) -> f64 {
        size
    }
}

fn sample_match() -> MatchData {
    MatchData {
        checksum: "abc123".to_string(),
        demo_file_path: "C:/demos/match.dem".to_string(),
        game: Game::CS2,
        name: "Mirage Match".to_string(),
        source: DemoSource::Valve,
        demo_type: DemoType::GOTV,
        tickrate: 64.0,
        map_name: "de_mirage".to_string(),
        players: vec![
            MatchPlayer {
                steam_id: "p1".to_string(),
                name: "Alice".to_string(),
                team_name: "Team A".to_string(),
                avatar: None,
                last_ban_date: Some("2025-01-01".to_string()),
                color: PlayerColor::Blue,
                tag_ids: vec!["t1".to_string()],
            },
            MatchPlayer {
                steam_id: "p2".to_string(),
                name: "Bob".to_string(),
                team_name: "Team B".to_string(),
                avatar: None,
                last_ban_date: None,
                color: PlayerColor::Orange,
                tag_ids: vec![],
            },
        ],
        rounds: vec![
            Round {
                id: "r1".to_string(),
                match_checksum: "abc123".to_string(),
                number: 1,
                start_tick: 0,
                freezetime_end_tick: 640,
                end_tick: 640 + 64 * 45,
                end_officially_tick: 640 + 64 * 50,
                team_a_score: 1,
                team_b_score: 0,
                team_a_side: TeamNumber::CT,
                team_b_side: TeamNumber::T,
                team_a_start_money: 4000,
                team_b_start_money: 4000,
                team_a_money_spent: 3500,
                team_b_money_spent: 3500,
                team_a_equipment_value: 4500,
                team_b_equipment_value: 4200,
                team_a_economy_type: EconomyType::Pistol,
                team_b_economy_type: EconomyType::Pistol,
                duration: 45.0,
                end_reason: RoundEndReason::BombDefused,
                winner_team_name: "Team A".to_string(),
                winner_side: TeamNumber::CT,
                tag_ids: vec![],
                comment: String::new(),
            },
            Round {
                id: "r2".to_string(),
                match_checksum: "abc123".to_string(),
                number: 2,
                start_tick: 7000,
                freezetime_end_tick: 7640,
                end_tick: 7640 + 64 * 90,
                end_officially_tick: 7640 + 64 * 95,
                team_a_score: 1,
                team_b_score: 1,
                team_a_side: TeamNumber::CT,
                team_b_side: TeamNumber::T,
                team_a_start_money: 15000,
                team_b_start_money: 22000,
                team_a_money_spent: 10000,
                team_b_money_spent: 18000,
                team_a_equipment_value: 14000,
                team_b_equipment_value: 24000,
                team_a_economy_type: EconomyType::Eco,
                team_b_economy_type: EconomyType::Full,
                duration: 90.0,
                end_reason: RoundEndReason::TargetBombed,
                winner_team_name: "Team B".to_string(),
                winner_side: TeamNumber::T,
                tag_ids: vec![],
                comment: String::new(),
            },
        ],
        kills: vec![
            Kill {
                id: "k1".to_string(),
                match_checksum: "abc123".to_string(),
                tick: 1280,
                round_number: 1,
                killer_steam_id: "p1".to_string(),
                killer_name: "Alice".to_string(),
                killer_side: TeamNumber::CT,
                killer_team_name: "Team A".to_string(),
                killer_x: 10.0,
                killer_y: 20.0,
                killer_z: 0.0,
                is_killer_controlling_bot: false,
                victim_steam_id: "p2".to_string(),
                victim_name: "Bob".to_string(),
                victim_side: TeamNumber::T,
                victim_team_name: "Team B".to_string(),
                victim_x: 110.0,
                victim_y: 20.0,
                victim_z: 0.0,
                assister_steam_id: "p1".to_string(),
                assister_name: "Alice".to_string(),
                weapon_name: WeaponName::HEGrenade,
                time_to_kill: Some(320.0),
            },
            Kill {
                id: "k2".to_string(),
                match_checksum: "abc123".to_string(),
                tick: 1600,
                round_number: 1,
                killer_steam_id: "p2".to_string(),
                killer_name: "Bob".to_string(),
                killer_side: TeamNumber::T,
                killer_team_name: "Team B".to_string(),
                killer_x: 50.0,
                killer_y: 50.0,
                killer_z: 0.0,
                is_killer_controlling_bot: false,
                victim_steam_id: "p1".to_string(),
                victim_name: "Alice".to_string(),
                victim_side: TeamNumber::CT,
                victim_team_name: "Team A".to_string(),
                victim_x: 60.0,
                victim_y: 60.0,
                victim_z: 0.0,
                assister_steam_id: String::new(),
                assister_name: String::new(),
                weapon_name: WeaponName::AK47,
                time_to_kill: None,
            },
            Kill {
                id: "k3".to_string(),
                match_checksum: "abc123".to_string(),
                tick: 9000,
                round_number: 2,
                killer_steam_id: "p2".to_string(),
                killer_name: "Bob".to_string(),
                killer_side: TeamNumber::T,
                killer_team_name: "Team B".to_string(),
                killer_x: 100.0,
                killer_y: 100.0,
                killer_z: 0.0,
                is_killer_controlling_bot: false,
                victim_steam_id: "p1".to_string(),
                victim_name: "Alice".to_string(),
                victim_side: TeamNumber::CT,
                victim_team_name: "Team A".to_string(),
                victim_x: 200.0,
                victim_y: 100.0,
                victim_z: 0.0,
                assister_steam_id: String::new(),
                assister_name: String::new(),
                weapon_name: WeaponName::AK47,
                time_to_kill: Some(150.0),
            },
        ],
        blinds: vec![PlayerBlind {
            id: "b1".to_string(),
            match_checksum: "abc123".to_string(),
            tick: 1200,
            round_number: 1,
            duration: 2.345,
            flasher_steam_id: "p1".to_string(),
            flasher_side: TeamNumber::CT,
            is_flasher_controlling_bot: false,
            flashed_steam_id: "p2".to_string(),
            flashed_side: TeamNumber::T,
        }],
        shots: vec![
            Shot {
                id: "s1".to_string(),
                match_checksum: "abc123".to_string(),
                tick: 1000,
                round_number: 1,
                weapon_name: WeaponName::Smoke,
                weapon_id: "w-smoke".to_string(),
                projectile_id: "pr1".to_string(),
                player_steam_id: "p1".to_string(),
                is_player_controlling_bot: false,
            },
            Shot {
                id: "s2".to_string(),
                match_checksum: "abc123".to_string(),
                tick: 1100,
                round_number: 1,
                weapon_name: WeaponName::Flashbang,
                weapon_id: "w-flash".to_string(),
                projectile_id: "pr2".to_string(),
                player_steam_id: "p1".to_string(),
                is_player_controlling_bot: false,
            },
            Shot {
                id: "s3".to_string(),
                match_checksum: "abc123".to_string(),
                tick: 1150,
                round_number: 1,
                weapon_name: WeaponName::HEGrenade,
                weapon_id: "w-he".to_string(),
                projectile_id: "pr3".to_string(),
                player_steam_id: "p1".to_string(),
                is_player_controlling_bot: false,
            },
            Shot {
                id: "s4".to_string(),
                match_checksum: "abc123".to_string(),
                tick: 1180,
                round_number: 1,
                weapon_name: WeaponName::Incendiary,
                weapon_id: "w-inc".to_string(),
                projectile_id: "pr4".to_string(),
                player_steam_id: "p1".to_string(),
                is_player_controlling_bot: false,
            },
        ],
        damages: vec![
            Damage {
                id: "d1".to_string(),
                match_checksum: "abc123".to_string(),
                tick: 1200,
                round_number: 1,
                health_damage: 45,
                weapon_name: WeaponName::HEGrenade,
                attacker_steam_id: "p1".to_string(),
                attacker_side: TeamNumber::CT,
                is_attacker_controlling_bot: false,
                victim_steam_id: "p2".to_string(),
                victim_side: TeamNumber::T,
                weapon_unique_id: "w-he".to_string(),
            },
            Damage {
                id: "d2".to_string(),
                match_checksum: "abc123".to_string(),
                tick: 1250,
                round_number: 1,
                health_damage: 35,
                weapon_name: WeaponName::Incendiary,
                attacker_steam_id: "p1".to_string(),
                attacker_side: TeamNumber::CT,
                is_attacker_controlling_bot: false,
                victim_steam_id: "p2".to_string(),
                victim_side: TeamNumber::T,
                weapon_unique_id: "w-inc".to_string(),
            },
            Damage {
                id: "d3".to_string(),
                match_checksum: "abc123".to_string(),
                tick: 1260,
                round_number: 1,
                health_damage: 10,
                weapon_name: WeaponName::Incendiary,
                attacker_steam_id: "p1".to_string(),
                attacker_side: TeamNumber::CT,
                is_attacker_controlling_bot: false,
                victim_steam_id: "p2".to_string(),
                victim_side: TeamNumber::T,
                weapon_unique_id: "w-inc".to_string(),
            },
        ],
        bombs_planted: vec![BombPlanted {
            id: "bp1".to_string(),
            match_checksum: "abc123".to_string(),
            tick: 640 + 64 * 30,
            round_number: 1,
            site: "A".to_string(),
            planter_steam_id: "p2".to_string(),
            planter_name: "Bob".to_string(),
            x: 0.0,
            y: 0.0,
            z: 0.0,
        }],
        chat_messages: vec![
            ChatMessage {
                id: "c1".to_string(),
                match_checksum: "abc123".to_string(),
                tick: 100,
                round_number: 1,
                message: "glhf".to_string(),
                sender_is_alive: true,
                sender_side: TeamNumber::CT,
                sender_steam_id: "p1".to_string(),
                sender_name: "Alice".to_string(),
            },
            ChatMessage {
                id: "c2".to_string(),
                match_checksum: "abc123".to_string(),
                tick: 200,
                round_number: 1,
                message: "nice shot".to_string(),
                sender_is_alive: false,
                sender_side: TeamNumber::T,
                sender_steam_id: "p2".to_string(),
                sender_name: "Bob".to_string(),
            },
        ],
        grenade_buys: vec![GrenadeBuy {
            player_steam_id: "p1".to_string(),
            weapon_name: WeaponName::Smoke,
            weapon_unique_id: "w-smoke".to_string(),
        }],
        team_a: Team {
            id: "ta".to_string(),
            match_checksum: "abc123".to_string(),
            current_side: TeamNumber::CT,
            name: "Team A".to_string(),
            letter: TeamLetter::A,
            score: 13,
            score_first_half: 7,
            score_second_half: 6,
        },
        team_b: Team {
            id: "tb".to_string(),
            match_checksum: "abc123".to_string(),
            current_side: TeamNumber::T,
            name: "Team B".to_string(),
            letter: TeamLetter::B,
            score: 11,
            score_first_half: 5,
            score_second_half: 6,
        },
        comment: "Good game".to_string(),
        tag_ids: vec![],
        share_code: "CSGO-SHARE".to_string(),
        teams_economy_stats: vec![
            TeamEconomyStats {
                team_name: "Team A".to_string(),
                pistol_count: 1,
                pistol_won_count: 1,
                pistol_lost_count: 0,
                pistol_won_as_ct_count: 1,
                pistol_lost_as_ct_count: 0,
                pistol_won_as_t_count: 0,
                pistol_lost_as_t_count: 0,
                eco_count: 1,
                eco_won_count: 0,
                eco_lost_count: 1,
                eco_won_as_ct_count: 0,
                eco_lost_as_ct_count: 1,
                eco_won_as_t_count: 0,
                eco_lost_as_t_count: 0,
                semi_count: 0,
                semi_won_count: 0,
                semi_lost_count: 0,
                semi_won_as_ct_count: 0,
                semi_lost_as_ct_count: 0,
                semi_won_as_t_count: 0,
                semi_lost_as_t_count: 0,
                force_buy_count: 0,
                force_buy_won_count: 0,
                force_buy_lost_count: 0,
                force_buy_won_as_ct_count: 0,
                force_buy_lost_as_ct_count: 0,
                force_buy_won_as_t_count: 0,
                force_buy_lost_as_t_count: 0,
                full_count: 0,
                full_won_count: 0,
                full_lost_count: 0,
                full_won_as_ct_count: 0,
                full_lost_as_ct_count: 0,
                full_won_as_t_count: 0,
                full_lost_as_t_count: 0,
            },
            TeamEconomyStats {
                team_name: "Team B".to_string(),
                pistol_count: 1,
                pistol_won_count: 0,
                pistol_lost_count: 1,
                pistol_won_as_ct_count: 0,
                pistol_lost_as_ct_count: 0,
                pistol_won_as_t_count: 0,
                pistol_lost_as_t_count: 1,
                eco_count: 0,
                eco_won_count: 0,
                eco_lost_count: 0,
                eco_won_as_ct_count: 0,
                eco_lost_as_ct_count: 0,
                eco_won_as_t_count: 0,
                eco_lost_as_t_count: 0,
                semi_count: 0,
                semi_won_count: 0,
                semi_lost_count: 0,
                semi_won_as_ct_count: 0,
                semi_lost_as_ct_count: 0,
                semi_won_as_t_count: 0,
                semi_lost_as_t_count: 0,
                force_buy_count: 0,
                force_buy_won_count: 0,
                force_buy_lost_count: 0,
                force_buy_won_as_ct_count: 0,
                force_buy_lost_as_ct_count: 0,
                force_buy_won_as_t_count: 0,
                force_buy_lost_as_t_count: 0,
                full_count: 1,
                full_won_count: 1,
                full_lost_count: 0,
                full_won_as_ct_count: 0,
                full_lost_as_ct_count: 0,
                full_won_as_t_count: 1,
                full_lost_as_t_count: 0,
            },
        ],
    }
}

#[test]
fn manifest_contains_exact_91_unique_entries() {
    assert_eq!(PORTED_SOURCE_FILES.len(), 91);
    let unique: std::collections::HashSet<&str> = PORTED_SOURCE_FILES.iter().copied().collect();
    assert_eq!(unique.len(), 91);
}

#[test]
fn entity_and_match_reducers_propagate_updates_and_reset_slices() {
    let m = sample_match();
    let mut state = MatchState::default();
    state = match_reducer(
        state,
        &MatchActionEnvelope::Heatmap(MatchHeatmapAction::RadiusChanged(42.0)),
    );
    state = match_reducer(
        state,
        &MatchActionEnvelope::Grenades(super::grenades_stats::GrenadesAction::Finder(
            GrenadesFinderAction::GrenadeNameChanged {
                grenade_name: GrenadeName::Flashbang,
            },
        )),
    );
    state = match_reducer(
        state,
        &MatchActionEnvelope::Entity(EntityAction::FetchMatchSuccess {
            match_data: Box::new(m),
        }),
    );

    assert_eq!(state.entity.status, Status::Success);
    assert_eq!(state.heatmap.radius, 10.0);
    assert_eq!(state.grenades.finder.grenade_name, GrenadeName::Smoke);

    state = match_reducer(
        state,
        &MatchActionEnvelope::Entity(EntityAction::SteamAccountNameUpdated {
            steam_id: "p1".to_string(),
            name: "AliceRenamed".to_string(),
        }),
    );
    state = match_reducer(
        state,
        &MatchActionEnvelope::Entity(EntityAction::RoundCommentUpdated {
            checksum: "abc123".to_string(),
            number: 2,
            comment: "clutch".to_string(),
        }),
    );
    state = match_reducer(
        state,
        &MatchActionEnvelope::Entity(EntityAction::AddIgnoredSteamAccountSuccess {
            account: IgnoredSteamAccountPayload {
                steam_id: "p1".to_string(),
                last_ban_date: Some("2025-01-01".to_string()),
            },
        }),
    );

    let loaded = state.entity.match_data.as_ref().unwrap();
    assert_eq!(loaded.players[0].name, "AliceRenamed");
    assert_eq!(loaded.players[0].last_ban_date, None);
    assert_eq!(loaded.kills[0].killer_name, "AliceRenamed");
    assert_eq!(loaded.kills[0].assister_name, "AliceRenamed");
    assert_eq!(loaded.kills[1].victim_name, "AliceRenamed");
    assert_eq!(loaded.chat_messages[0].sender_name, "AliceRenamed");
    assert_eq!(loaded.rounds[1].comment, "clutch");

    state = match_reducer(
        state,
        &MatchActionEnvelope::Entity(EntityAction::InsertMatchSuccess {
            checksum: "abc123".to_string(),
        }),
    );
    assert!(state.entity.match_data.is_none());
    assert_eq!(state.entity.status, Status::Loading);
}

#[test]
fn match_loader_elapsed_time_and_tabs_work() {
    assert_eq!(
        get_time_elapsed_between_ticks(TimeElapsedParams {
            tickrate: 64.0,
            start_tick: 640,
            end_tick: 640 + 64 * 80,
        }),
        "01:20"
    );

    let mut state = super::core::EntityState::default();
    assert_eq!(
        resolve_match_loader_view(None, &state, false),
        Err(MatchViewError::MissingChecksum)
    );
    state.status = Status::Error;
    state.error_code = Some(ErrorCode::MatchNotFound);
    let (view, should_fetch) = resolve_match_loader_view(Some("abc123"), &state, false).unwrap();
    assert!(should_fetch);
    assert!(matches!(view, MatchLoaderView::Error { message, .. } if message == "Match not found."));

    let siblings = vec!["m1".to_string(), "m2".to_string(), "m3".to_string()];
    let tabs_win = build_match_tabs(Game::CS2, "m2", &siblings, 4, false);
    assert_eq!(tabs_win.previous.to, "/matches/m1");
    assert_eq!(tabs_win.next.to, "/matches/m3");
    assert!(tabs_win.tabs.iter().any(|t| t.url == "video" && t.badge_count == Some(4)));

    let tabs_mac = build_match_tabs(Game::CS2, "m2", &siblings, 4, true);
    assert!(!tabs_mac.tabs.iter().any(|t| t.url == "video"));
    assert_eq!(tabs_mac.previous.tooltip, "Previous match (Cmd+←)");
}

#[test]
fn chat_messages_filtering_and_empty_notices() {
    let m = sample_match();
    let row = build_chat_message_row(&m.chat_messages[1]);
    assert_eq!(row.status_prefix, "*DEAD*");
    assert!(should_handle_select_all_shortcut(false, "a", true));
    assert!(!should_handle_select_all_shortcut(true, "a", true));

    let filter = chat_messages_filter_reducer(
        ChatMessagesFilterState::default(),
        &ChatMessagesFilterAction::TeamChanged("Team B".to_string()),
    );
    assert_eq!(filter.player_steam_id, INTERNAL_ALL_PLAYERS_VALUE);
    match build_chat_messages_view(&m, &filter) {
        ChatMessagesView::Populated { list, export_button, .. } => {
            assert_eq!(list.rows.len(), 1);
            assert_eq!(list.rows[0].sender_name, "Bob");
            assert!(!export_button.is_disabled);
        }
        ChatMessagesView::Empty(_) => panic!("expected populated chat view"),
    }

    let empty_cs2 = build_empty_chat_messages_view(Game::CS2, DemoSource::Valve);
    assert!(matches!(empty_cs2.notice, EmptyChatNotice::ValveCs2UpdateDate { .. }));
    let empty_csgo = build_empty_chat_messages_view(Game::CSGO, DemoSource::Valve);
    assert!(matches!(empty_csgo.notice, EmptyChatNotice::ValveCsgoInfoFile { .. }));
}

#[test]
fn duels_opening_kills_drawing_stats_and_matrix() {
    let m = sample_match();
    let opening = extract_opening_kills(&m.kills);
    assert_eq!(opening.len(), 2);
    assert_eq!(opening[0].id, "k1");
    assert_eq!(opening[1].id, "k3");

    let filtered = filter_opening_kills(
        &opening,
        &OpeningDuelsMapFilter {
            selected_steam_ids: vec!["p1".to_string()],
            selected_sides: vec![TeamNumber::CT],
        },
    );
    assert_eq!(filtered.len(), 1);

    let drawings = build_opening_duel_drawings(&opening, Some("k1"), &IdentityTransform);
    assert_eq!(drawings[0].killer_stroke_color, "red");
    assert_eq!(hit_test_opening_duel(&drawings, 55.0, 20.0, 5.0), Some("k1"));

    let mut sortable = m.kills.clone();
    sort_kills_by_time_to_kill(&mut sortable, SortDirection::Asc);
    assert_eq!(sortable[0].id, "k3");
    assert_eq!(sortable[1].id, "k1");
    assert_eq!(sortable[2].id, "k2");

    let stats = build_opening_duels_stats_view(&m, Some(OpeningDuelResult::Won), &[]);
    assert_eq!(stats.team_a_chart.won_count, 1);
    assert_eq!(stats.team_b_chart.won_count, 1);
    assert_eq!(stats.max_opening_duel_count, 1);

    let ctx = build_opening_duel_context_menu(&m, &opening[0], false);
    assert_eq!(ctx.len(), 4);

    let matrix = build_players_duels_matrix_view(
        Status::Success,
        &[
            DuelMatrixRow {
                killer_steam_id: "p1".to_string(),
                killer_name: "Alice".to_string(),
                killer_team_side: TeamNumber::CT,
                victim_steam_id: "p2".to_string(),
                victim_name: "Bob".to_string(),
                victim_team_side: TeamNumber::T,
                kill_count: 3,
                death_count: 1,
            },
            DuelMatrixRow {
                killer_steam_id: "p2".to_string(),
                killer_name: "Bob".to_string(),
                killer_team_side: TeamNumber::T,
                victim_steam_id: "p1".to_string(),
                victim_name: "Alice".to_string(),
                victim_team_side: TeamNumber::CT,
                kill_count: 1,
                death_count: 3,
            },
        ],
    );
    assert!(matrix.has_kills);
    assert_eq!(matrix.ct_rows[0].cells[0].win_rate_percent, 75.0);
}

#[test]
fn economy_charts_cards_and_formatters() {
    let m = sample_match();
    assert_eq!(get_economy_type_color(EconomyType::Full), "#14532d");
    assert_eq!(translate_economy_type(EconomyType::ForceBuy), "Force buy");
    assert_eq!(format_economy_advantage_y_label(0), "0");
    assert_eq!(format_economy_advantage_y_label(-7000), "+7000");
    assert_eq!(
        format_economy_advantage_tooltip("Team B", "Team A", "Team B", -7000),
        "Team B has +$7,000 more than Team A"
    );

    let adv = build_team_economy_advantage_chart(&m, &Default::default());
    assert_eq!(adv.team_a_series.data, vec![0, 0]);
    assert_eq!(adv.team_b_series.data, vec![0, -7000]);

    let breakdown = build_teams_economy_breakdown_chart(&m);
    assert_eq!(breakdown.rounds_number_reversed, vec![2, 1]);
    assert!(breakdown.team_a_x_axis_inverse);
    assert_eq!(breakdown.chart_height_px, 70);
    assert_eq!(breakdown.cards.as_ref().unwrap().0.items[0].percentage, 50.0);

    let full_view = build_economy_view(&m, &Default::default());
    assert_eq!(full_view.equipment_values_chart.team_b_series.data, vec![4000, 22000]);
}

#[test]
fn grenades_finder_and_stats_pipelines() {
    let m = sample_match();
    let throws = vec![GrenadeThrow {
        id: "g1".to_string(),
        tick: 1500,
        round_number: 1,
        projectile_id: "pr1".to_string(),
        grenade_name: GrenadeName::Smoke,
        positions: vec![
            Coordinates {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            Coordinates {
                x: 100.0,
                y: 0.0,
                z: 0.0,
            },
        ],
        thrower_steam_id: "p1".to_string(),
        thrower_name: "Alice".to_string(),
        thrower_side: TeamNumber::CT,
        thrower_velocity_x: 12.6,
        thrower_velocity_y: -3.2,
        thrower_velocity_z: 0.4,
        thrower_yaw: 90.0,
        thrower_pitch: -15.0,
    }];

    assert_eq!(
        build_grenade_setpos_command(&throws[0]).as_deref(),
        Some("setpos 0 0 0; setang -15 90")
    );
    assert_eq!(velocity_formatter(12.6), 13.0);
    assert_eq!(get_grenades_finder_columns().len(), 6);

    let state = grenades_finder_reducer(
        GrenadesFinderState::default(),
        &GrenadesFinderAction::RoundsChanged { rounds: vec![1] },
    );
    assert_eq!(filter_grenades_throw(&throws, &state).len(), 1);

    let mut cache = GrenadeImageCache::default();
    let drawings = build_grenade_drawings(&throws, None, &IdentityTransform, "/imgs", &mut cache);
    assert_eq!(drawings.len(), 1);
    let (hovered, cmds) = draw_grenade_drawings(&drawings, 50.0, 0.5, &IdentityTransform);
    assert_eq!(hovered.as_deref(), Some("g1"));
    assert!(matches!(&cmds[0], GrenadeDrawCommand::StrokePath { stroke_style, .. } if stroke_style == "green"));

    let fire = compute_fire_stats(&m, "p1");
    assert_eq!(fire.total_damage, 45.0);
    assert_eq!(fire.enemies_damaged_per_throw, 1.0);
    assert_eq!(fire.damage_per_round, 23.0); // 45 / 2 = 22.5 rounded to 0 places = 23

    let flash = compute_flashbang_stats(&m, "p1");
    assert_eq!(flash.total_duration, 2.35);
    assert_eq!(flash.players_flashed, 1);

    let he = compute_he_grenade_stats(&m, "p1");
    assert_eq!(he.kill_count, 1);
    assert_eq!(he.damage_per_round, 22.5);

    assert_eq!(compute_smoke_thrown_count(&m, "p1"), 1);

    let stats_view = build_grenades_stats_view(&m, GrenadeOption::Smoke);
    assert_eq!(stats_view.labels.len(), 3); // Bought, Usage, Thrown
    assert_eq!(stats_view.team_a_grid.columns[0].cells[1].text, "100%");

    let fb_matrix = build_players_flashbang_matrix_view(
        Status::Success,
        &[FlashbangMatrixRow {
            flasher_steam_id: "p1".to_string(),
            flasher_name: "Alice".to_string(),
            flasher_team_side: TeamNumber::CT,
            flashed_steam_id: "p2".to_string(),
            flashed_name: "Bob".to_string(),
            flashed_team_side: TeamNumber::T,
            duration: 2.5,
        }],
        None,
    );
    assert_eq!(fb_matrix.max_duration, 2.5);
    assert_eq!(fb_matrix.players[0].cells[0].background_color, "rgb(9,90,186)");
}

#[test]
fn heatmap_and_overview_workflows() {
    let m = sample_match();
    let map = GameMap {
        id: "map1".to_string(),
        name: "de_mirage".to_string(),
        game: Game::CS2,
        pos_x: 0.0,
        pos_y: 0.0,
        threshold_z: 10.0,
        scale: 5.0,
        radar_size: 1024,
        radar_file_path: Some("mirage.png".to_string()),
        lower_radar_file_path: None,
        thumbnail_file_path: None,
    };

    assert_eq!(get_max_round_duration_seconds(&m, &[]), 90);
    assert_eq!(get_max_round_duration_seconds(&m, &[1]), 45);
    assert_eq!(compute_bomb_plant_seconds(&m, &[1]), Some(30.0));
    assert_eq!(compute_bomb_plant_seconds(&m, &[1, 2]), None);

    let hm_state = heatmap_reducer(
        MatchHeatmapState::default(),
        &MatchHeatmapAction::BlurChanged(30.0),
    );
    let payload = build_heatmap_filter_payload(
        &m,
        Some(&map),
        &hm_state,
        Some(&PartialMatchHeatmapFilter {
            event: Some(HeatmapEvent::Deaths),
            rounds: Some(vec![1]),
            time_range: Some(HeatmapTimeRange {
                start_seconds: 10.0,
                end_seconds: Some(80.0),
            }),
            plant_phase: Some(Some(BombPlantPhase::PostPlant)),
            radar_level: Some(RadarLevel::Lower),
            ..Default::default()
        }),
    );
    assert_eq!(payload.threshold_z, Some(10.0));
    assert_eq!(payload.time_range.end_seconds, None);
    assert_eq!(payload.plant_phase, Some(BombPlantPhase::PostPlant));

    let filters_view = build_match_heatmap_filters_view(&m, &hm_state);
    assert!(filters_view.show_plant_phase_select);

    let overview = build_match_overview_view(&m, false);
    assert!(overview.scoreboard_team_a.table.is_defuse_map);
    assert!(overview.action_bar.watch_at_tick.visible);
    assert!(build_bans_cell(Some("2025-01-01")).show_vac_banned);
    assert!(!build_bans_cell(None).show_vac_banned);
    assert!(build_scoreboard_context_menu(&m, &m.players[..1]).is_some());
    assert!(handle_scoreboard_key_down("t", &m.players[..1]).is_some());
    assert!(matches!(
        resolve_reveal_match_demo_action(&m, false),
        super::overview::RevealMatchDemoOutcome::OpenUpdateDemoLocationDialog { .. }
    ));
    assert!(matches!(
        resolve_see_demo_action(&m, true),
        super::overview::SeeDemoOutcome::NavigateToDemo { .. }
    ));

    let dlg = watch_at_tick_reducer(
        WatchAtTickDialogState::default(),
        &WatchAtTickAction::TickChanged("5000".to_string()),
    );
    assert!(matches!(
        submit_watch_at_tick(&m, &dlg, false).unwrap(),
        WatchAtTickSubmitOutcome::WatchDemo(p) if p.start_tick == 5000
    ));
    assert!(matches!(
        submit_watch_at_tick(&m, &dlg, true).unwrap(),
        WatchAtTickSubmitOutcome::ShowCsRunningDialog
    ));
}
