//! Pure-Rust port of `ui_components_part_3` (92 upstream TS/TSX files).
//! Self-contained under `ui::components::part_3` using `super::` relative imports only.

pub mod display;
pub mod helpers;
pub mod matches;
pub mod panel;
pub mod popover_tooltip;
pub mod table_cells;
pub mod table_core;
pub mod tabs_tags;
pub mod timeline_toasts;
pub mod types;
pub mod valve_match_and_weapons;

pub const PORTED_SOURCE_FILES: &[&str] = &[
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/links/see-round-link.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/maps-stats.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/markdown.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/match/team-indicator.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/match/team-score.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/matches/bans-cell.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/matches/focus-opponent-score-cell.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/matches/focus-result-cell.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/matches/focus-team-score-cell.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/matches/match-comment-widget.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/matches/matches-focus-context.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/matches/matches-focus.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/matches/team-a-score-cell.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/matches/team-b-score-cell.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/matches/use-matches-columns.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/message.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/messages/hlae-error.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/number-badge.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/panel.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/panels/average-damages-per-round-panel.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/panels/average-deaths-per-round-panel.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/panels/average-kills-per-round-panel.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/panels/clutches.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/panels/headshot-panel.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/panels/hltv-rating-2-panel.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/panels/hltv-rating-panel.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/panels/kast-panel.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/panels/kill-death-ratio-panel.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/panels/kills-panel.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/panels/multi-kills-panel.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/panels/objectives-panel.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/panels/rounds-panel.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/panels/time-to-damage-panels.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/panels/weapon-inspections-panel.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/panels/win-rate-panel.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/panels/win-rate.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/popover/popover.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/premier-rank.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/progress.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/section.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/spinner.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/table/build-rows.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/table/cells/avatar-cell.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/table/cells/bans-cell.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/table/cells/comment-cell.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/table/cells/kill-attributes-cell.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/table/cells/kill-death-diff-cell.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/table/cells/leetify-rating-diff-cell.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/table/cells/rank-cell.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/table/cells/source-cell.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/table/cells/tags-cell.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/table/column-visibility.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/table/columns-visibility-dropdown.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/table/comment-widget.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/table/date-sort-function.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/table/get-table-row-height.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/table/kill-death-diff-sort-function.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/table/nullable-number-sort-function.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/table/status-bar/table-status-bar-legend.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/table/status-bar/table-status-bar-rectangle.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/table/status-bar/table-status-bar-separator.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/table/status-bar/table-status-bar.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/table/table-types.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/table/table.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/table/use-table-comment-widget-visibility.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/table/use-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/tabs/tab-link-number-badge.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/tabs/tab-link.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/tabs/tab-links.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/tags/tag-indicator.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/tags/tag.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/tags/tags.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/team-text.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/term-tooltip.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/time-to-kill.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/timeline/timestamp-item.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/timeline/use-timeline.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/toasts/toasts-context.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/toasts/toasts-provider.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/toasts/use-show-toast.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/tooltip.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/transitions/collapse-transition.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/unsupported-map.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/valve-match/avatar-cell.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/valve-match/player-performance/performance-timeline-bar.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/valve-match/player-performance/performance-timeline.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/valve-match/player-performance/round-context-menu.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/valve-match/use-valve-scoreboard-columns.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/valve-match/valve-match-overview.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/valve-match/valve-match-scoreboard.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/valve-match/valve-scoreboard-context-menu.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/weapons-icons.ts",
];

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::display::*;
    use super::helpers::*;
    use super::matches::*;
    use super::panel::*;
    use super::popover_tooltip::*;
    use super::table_cells::*;
    use super::table_core::*;
    use super::tabs_tags::*;
    use super::timeline_toasts::*;
    use super::types::*;
    use super::valve_match_and_weapons::*;
    use super::PORTED_SOURCE_FILES;

    fn sample_match(
        checksum: &str,
        team_a_name: &str,
        team_b_name: &str,
        team_a_score: i32,
        team_b_score: i32,
        players: Vec<MatchPlayerSummary>,
    ) -> MatchTable {
        MatchTable {
            checksum: checksum.to_string(),
            game: Game::CS2,
            source: DemoSource::FaceIt,
            demo_type: DemoType::GOTV,
            map_name: "de_mirage".to_string(),
            team_a_name: team_a_name.to_string(),
            team_b_name: team_b_name.to_string(),
            team_a_score,
            team_b_score,
            kill_count: 24,
            assist_count: 5,
            death_count: 14,
            five_kill_count: 1,
            four_kill_count: 0,
            three_kill_count: 2,
            hltv_rating_2: 1.32,
            date: "2026-06-15T18:30:00Z".to_string(),
            game_mode: GameMode::Competitive,
            duration: 2145.0,
            collateral_kill_count: 1,
            tick_count: 137_280,
            tickrate: 64.0,
            name: "match.dem".to_string(),
            demo_file_path: "C:/demos/match.dem".to_string(),
            server_name: "FACEIT".to_string(),
            client_name: "GOTV".to_string(),
            analyze_date: "2026-06-15T19:00:00Z".to_string(),
            comment: "good game".to_string(),
            tag_ids: vec!["t1".to_string()],
            banned_player_count: 1,
            players,
        }
    }

    fn sample_players() -> Vec<ValvePlayer> {
        vec![
            ValvePlayer {
                steam_id: "1".to_string(),
                name: "Alpha".to_string(),
                avatar: Some("https://example.com/a.png".to_string()),
                kill_count: 20,
                assist_count: 4,
                death_count: 10,
                mvp: 4,
                score: 52,
                start_match_team_number: TeamNumber::CT,
                rounds: vec![ValvePlayerRound {
                    number: 1,
                    kill_count: 3,
                    headshot_count: 2,
                    death_count: 0,
                    mvp_count: 1,
                    has_won: true,
                    team_number: TeamNumber::CT,
                }],
            },
            ValvePlayer {
                steam_id: "2".to_string(),
                name: "Bravo".to_string(),
                avatar: None,
                kill_count: 25,
                assist_count: 2,
                death_count: 18,
                mvp: 3,
                score: 48,
                start_match_team_number: TeamNumber::CT,
                rounds: vec![],
            },
            ValvePlayer {
                steam_id: "3".to_string(),
                name: "Charlie".to_string(),
                avatar: None,
                kill_count: 12,
                assist_count: 7,
                death_count: 19,
                mvp: 1,
                score: 30,
                start_match_team_number: TeamNumber::T,
                rounds: vec![],
            },
        ]
    }

    #[test]
    fn manifest_has_92_unique_paths() {
        assert_eq!(PORTED_SOURCE_FILES.len(), 92);
        let unique: HashSet<&str> = PORTED_SOURCE_FILES.iter().copied().collect();
        assert_eq!(unique.len(), 92);
    }

    #[test]
    fn helpers_round_color_and_formatting() {
        assert_eq!(round_number(f64::NAN, Some(2)), 0.0);
        assert_eq!(round_number(1.255, Some(2)), 1.26);
        assert_eq!(round_number_percentage(0.4567, Some(1)), 45.7);
        assert_eq!(safe_percent(0, 0, 1), 0.0);
        assert_eq!(safe_percent(3, 4, 1), 75.0);
        assert_eq!(format_int_en_us(15_432), "15,432");
        assert_eq!(format_int_en_us(-1_000_000), "-1,000,000");
        assert_eq!(format_time_to_damage(None, true), "-");
        assert_eq!(format_time_to_damage(Some(423.7), true), "424 ms");
        assert_eq!(format_time_to_damage(Some(1234.0), false), "1,234");
        assert_eq!(format_seconds_to_minutes_short(125.0), "2m 05s");
        assert_eq!(format_seconds_to_minutes_short(3725.0), "1h 02m 05s");
        assert_eq!(hex_to_rgba("#378ef0", 0.5).unwrap(), "rgba(55, 142, 240, 0.5)");
        assert!(hex_to_rgb("bad").is_err());
        assert_eq!(get_color_at_percentage((0, 0, 0), (100, 200, 50), 50.0), "rgb(50,100,25)");
        assert!(is_blank_string("   \t\n"));
        assert!(!is_blank_string(" a "));
        assert_eq!(format_date_utc("2026-06-15T18:30:00Z"), "2026-06-15 18:30:00 UTC");
    }

    #[test]
    fn display_markdown_premier_rank_and_maps_stats() {
        let link = build_see_round_link(&SeeRoundLinkProps {
            checksum: "abc".to_string(),
            round_number: 12,
        });
        assert_eq!(link.href, "/matches/abc/rounds/12");
        assert_eq!(build_number_badge(0), None);
        assert_eq!(build_number_badge(7).unwrap().label, "7");
        assert_eq!(
            build_premier_rank_view(0),
            PremierRankView::Unknown { rank_id: 0 }
        );
        match build_premier_rank_view(15_432) {
            PremierRankView::Rated {
                tier, major, minor, ..
            } => {
                assert_eq!(tier, 3);
                assert_eq!(major, "15");
                assert_eq!(minor.as_deref(), Some("432"));
            }
            _ => panic!("expected rated premier rank"),
        }
        match build_premier_rank_view(750) {
            PremierRankView::Rated { major, minor, .. } => {
                assert_eq!(major, "750");
                assert_eq!(minor, None);
            }
            _ => panic!("expected rated premier rank"),
        }
        assert!(build_progress(ProgressProps { value: 50.0, max: 0.0 }).is_err());
        assert_eq!(
            build_progress(ProgressProps { value: 50.0, max: 200.0 })
                .unwrap()
                .ratio,
            0.25
        );
        let md = render_markdown(&MarkdownProps {
            markdown: "# Title\n- **Bold** and `code`\n<script>alert(1)</script>".to_string(),
            allow_dangerous_html: false,
        });
        assert!(md.contains("<h1>Title</h1>"));
        assert!(md.contains("<strong>Bold</strong>"));
        assert!(md.contains("<code>code</code>"));
        assert!(md.contains("&lt;script&gt;"));

        let view = build_maps_stats_view(&[]);
        assert!(matches!(view, MapsStatsView::Empty { .. }));
        let entry = build_map_entry_view(&MapStats {
            map_name: "de_inferno".to_string(),
            match_count: 10,
            win_count: 6,
            lost_count: 3,
            tied_count: 1,
            round_count: 200,
            round_win_count: 110,
            round_lost_count: 90,
            round_win_count_as_ct: 60,
            round_count_as_ct: 100,
            round_win_count_as_t: 50,
            round_count_as_t: 100,
            kill_death_ratio: 1.234,
            average_damages_per_round: 82.56,
            kast: 74.22,
            headshot_percentage: 51.14,
        });
        assert_eq!(entry.match_win_rate, 60.0);
        assert_eq!(entry.kill_death_ratio, 1.23);
        assert_eq!(build_time_to_kill(None), None);
        assert_eq!(build_time_to_kill(Some(320.0)).unwrap().label, "TTK 320 ms");
        assert_eq!(CollapseTransitionState { is_visible: true }.grid_template_rows(), "1fr");
        assert_eq!(CollapseTransitionState { is_visible: false }.opacity(), 0);
        assert_eq!(build_team_score(&TeamScoreProps {
            team_name: "CT".to_string(),
            team_score: 13,
            score_opposite_team: 9,
        }).score_class_name, "text-title text-green-400");
        assert_eq!(build_team_indicator(TeamIndicatorProps { team_number: TeamNumber::T }).color, "#f29423");
        assert_eq!(build_team_text(&TeamTextProps {
            text: "A".to_string(),
            team_number: TeamNumber::CT,
            class_name: None,
        }).color, "#378ef0");
        assert_eq!(SpinnerProps { size: 24 }.width_px(), "24px");
        assert_eq!(build_message("Empty").message, "Empty");
        assert!(build_hlae_error().github_issues_url.contains("advancedfx"));
        assert!(build_unsupported_map().documentation_url.contains("guides/maps"));
    }

    #[test]
    fn panels_and_clutches_compute_accurately() {
        let clutches = vec![
            Clutch { opponent_count: 1, won: true, has_clutcher_survived: true, clutcher_kill_count: 1 },
            Clutch { opponent_count: 1, won: false, has_clutcher_survived: true, clutcher_kill_count: 0 },
            Clutch { opponent_count: 2, won: false, has_clutcher_survived: false, clutcher_kill_count: 1 },
        ];
        let section = build_clutches_section(&clutches);
        assert_eq!(section.len(), 6);
        assert_eq!(section[0].total, 3);
        assert_eq!(section[0].won, 1);
        assert_eq!(section[0].lost, 2);
        assert_eq!(section[0].win_rate.value, 33.3);
        assert_eq!(section[0].save_rate.value, 50.0);
        assert_eq!(section[1].save_rate.value, 100.0);

        let bar = ComparisonBarProps { value: 150.0, reference: 50.0, best: 100.0, tooltip: "t".to_string() };
        assert_eq!(bar.value_percent(), 100.0);
        assert_eq!(bar.reference_percent(), 50.0);
        assert_eq!(PanelDeltaTrend::Better.class_name(), "text-green-700");

        let ttd = build_average_time_to_damage_panel(None, None);
        assert_eq!(ttd.big_value.as_deref(), Some("-"));
        assert!(ttd.big_value_is_dash);
        assert_eq!(ttd.caption.as_deref(), Some("Not available"));
        let ttk = build_average_time_to_kill_panel(Some(512.0), None);
        assert_eq!(ttk.big_value.as_deref(), Some("512 ms"));
        assert_eq!(build_win_rate_panel(0, 0, 0, 0).big_value.as_deref(), Some("0%"));
        assert_eq!(build_win_rate_panel(10, 7, 2, 1).big_value.as_deref(), Some("70%"));
        assert_eq!(build_headshot_panel(55.55, 10, 18, 1200, 1005).rows[1].value, "1,200");
        assert_eq!(build_multi_kills_panel(1, 2, 3, 4, 5).rows[0].label, "5K");
        assert_eq!(build_objectives_panel(2, 5, 1).min_width, Some(200));
        assert_eq!(build_rounds_panel(1000, 500, 500).rows[0].value, "1,000");
        assert_eq!(build_weapon_inspections_panel(12, 1).rows.len(), 2);
        assert_eq!(build_kills_panel(2, 3).rows[0].value, "3");
        assert_eq!(build_average_damages_per_round_panel(88.46, None).big_value.as_deref(), Some("88.5"));
        assert_eq!(build_average_deaths_per_round_panel(0.678).big_value.as_deref(), Some("0.68"));
        assert_eq!(build_average_kills_per_round_panel(0.912).big_value.as_deref(), Some("0.91"));
        assert_eq!(build_hltv_rating_panel(1.123).big_value.as_deref(), Some("1.12"));
        assert_eq!(build_hltv_rating_2_panel(1.236).big_value.as_deref(), Some("1.24"));
        assert_eq!(build_kast_panel(73.46, None).big_value.as_deref(), Some("73.5%"));
        assert_eq!(build_kill_death_ratio_panel(1.456).big_value.as_deref(), Some("1.46"));
    }

    #[test]
    fn matches_focus_and_columns_work() {
        let p = vec![MatchPlayerSummary {
            steam_id: "7656119".to_string(),
            team_name: "Team B".to_string(),
        }];
        let m_win = sample_match("1", "Team A", "Team B", 10, 13, p.clone());
        let m_same = sample_match("2", "Same", "Same", 13, 10, p);
        let focus = MatchesFocus::Player { steam_id: "7656119".to_string() };
        assert_eq!(get_focus_scores(&m_win, &focus), Some(FocusScores { score: 13, opponent_score: 10 }));
        assert_eq!(get_focus_result(&m_win, &focus), Some(1));
        assert_eq!(get_focus_scores(&m_same, &focus), None);
        assert_eq!(build_focus_result_cell(&m_win, &focus).unwrap().label, "W");
        assert_eq!(build_focus_team_score_cell(&m_win, &focus).unwrap().score, 13);
        assert_eq!(build_focus_opponent_score_cell(&m_win, &focus).unwrap().class_name, "text-red-400");
        assert_eq!(build_team_a_score_cell(&m_win).class_name, "text-red-400");
        assert_eq!(build_team_b_score_cell(&m_win).class_name, "text-green-400");
        assert_eq!(build_match_bans_cell(&m_win).len(), 1);
        assert_eq!(plan_match_comment_update(&[m_win.clone()], "good game"), None);
        assert_eq!(plan_match_comment_update(&[m_win.clone()], "updated").unwrap().checksum, "1");
        assert!(require_matches_focus(None).is_err());

        assert_eq!(
            compare_focus_values(&m_same, &m_win, Some(SortDirection::Asc), |m| get_focus_result(m, &focus)),
            std::cmp::Ordering::Greater
        );
        assert_eq!(
            compare_focus_values(&m_same, &m_win, Some(SortDirection::Desc), |m| get_focus_result(m, &focus)),
            std::cmp::Ordering::Greater
        );

        let cols_blank = build_matches_columns(&MatchesFocus::PinnedPlayer { steam_id: "  ".to_string() });
        assert_eq!(cols_blank.len(), 32);
        assert!(!cols_blank.iter().find(|c| c.id == "focusResult").unwrap().visible);
        let cols_team = build_matches_columns(&MatchesFocus::Team { team_name: "Team A".to_string() });
        assert!(cols_team.iter().find(|c| c.id == "focusResult").unwrap().visible);
    }

    #[test]
    fn popover_and_tooltip_state_machines() {
        let mut pop = PopoverState::new(PopoverOptions {
            placement: FloatingPlacement::BottomStart,
            open_on_hover: true,
            ..PopoverOptions::default()
        });
        assert!(pop.middleware().flip_cross_axis);
        assert!(!pop.is_open());
        pop.handle_trigger_click();
        assert!(pop.is_open());
        assert_eq!(pop.take_pending_open_change(), Some(true));
        pop.handle_dismiss();
        assert!(!pop.is_open());
        pop.handle_hover_enter();
        assert!(pop.is_open());
        pop.set_controlled_open(Some(false));
        assert!(!pop.click_enabled());
        assert!(!pop.is_open());
        assert!(PopoverState::require_context(None).is_err());

        let mut tip = TooltipState::new(TooltipProps {
            content: "Hint".to_string(),
            ..TooltipProps::default()
        });
        assert!(tip.uses_auto_placement());
        tip.show();
        let wrapper = tip
            .build_wrapper(
                TooltipPlacement::Top,
                10.0,
                20.0,
                PositionStrategy::Absolute,
                Some(ShiftMiddlewareData { x: 8.0, y: 3.0 }),
            )
            .unwrap();
        assert_eq!(wrapper.arrow_offset, -8.0);
        assert_eq!(wrapper.arrow_class_name, "tooltip-top");
        assert_eq!(get_arrow_offset(TooltipPlacement::Left, Some(ShiftMiddlewareData { x: 8.0, y: 3.0 })), -3.0);
        assert_eq!(build_term_tooltip("ADR", TooltipProps::default()).tab_index, 0);
        assert!(build_client_point_tooltip("x", false, None, 0.0, 0.0, None).is_none());
    }

    #[test]
    fn table_cells_and_table_engine_state_machine() {
        let mut avatar = AvatarCellState::new(Some("https://x/a.png"), "default.png", "Alice", Some(PlayerColor::Blue));
        assert_eq!(avatar.border_class_name.as_deref(), Some("border border-cs-blue"));
        avatar.on_error();
        assert_eq!(avatar.src, "default.png");

        assert_eq!(build_bans_cell(true, true, true).len(), 3);
        assert!(build_comment_cell(Some("")).is_none());
        assert_eq!(build_comment_cell(Some("note")).unwrap().icon_size, 12);
        let badges = build_kill_attributes_cell(&KillAttributesData {
            is_headshot: true,
            penetrated_objects: 2,
            is_killer_blinded: true,
            is_killer_airborne: true,
        });
        assert_eq!(badges.len(), 4);
        assert_eq!(build_kill_death_diff_cell(15, 10).text, "+5");
        assert_eq!(build_kill_death_diff_cell(10, 10).color_class, "text-gray-800");
        assert_eq!(build_leetify_rating_diff_cell(Some(6.0)).unwrap().color, "#7bdbbc");
        assert_eq!(build_leetify_rating_diff_cell(Some(-6.0)).unwrap().color, "#fd947c");
        assert!(matches!(build_rank_cell(18, "/img"), RankCellView::Competitive { .. }));
        assert!(matches!(build_rank_cell(12_000, "/img"), RankCellView::Premier(_)));
        assert_eq!(get_demo_source_image_filename(DemoSource::FaceIt, ThemeName::Dark), "faceit-white.png");
        assert_eq!(get_demo_source_image_filename(DemoSource::MatchZy, ThemeName::Light), "matchzy.png");
        assert_eq!(build_source_cell(DemoSource::Valve, ThemeName::Light, "/img").src, "file:///img/sources/valve-black.png");

        let tags = (1..=6)
            .map(|i| Tag { id: format!("t{i}"), name: format!("Tag {i}"), color: "#fff".to_string() })
            .collect::<Vec<_>>();
        let tag_ids: Vec<String> = tags.iter().map(|t| t.id.clone()).collect();
        let cell_tags = build_tags_cell(&tags, &tag_ids);
        assert_eq!(cell_tags.len(), 4);
        assert_eq!(cell_tags[0].top_px, 5);
        assert_eq!(cell_tags[3].top_px, 20);

        // TableState sorting, filtering, selection, resizing, drag-reorder, persistence
        let mut table = TableState::new(
            sample_players(),
            build_valve_scoreboard_columns(32),
            RowSelection::Multiple,
            Some(SortedColumn { id: "kill-count".to_string(), direction: Some(SortDirection::Desc) }),
            Some(vec!["name".to_string()]),
            true,
            false,
        );
        assert_eq!(table.get_row_ids(), vec!["2", "1", "3"]);
        assert_eq!(table.toggle_column_sort("kill-count"), None);
        assert_eq!(table.toggle_column_sort("kill-death-diff"), Some(SortDirection::Asc));
        assert_eq!(table.get_row_ids(), vec!["3", "2", "1"]);
        table.set_fuzzy_search_text("br".to_string());
        assert_eq!(table.get_row_ids(), vec!["2"]);
        table.set_fuzzy_search_text(String::new());
        assert_eq!(table.get_row_count(), 3);

        table.handle_row_mouse_down(0, false, false);
        table.handle_row_mouse_down(2, false, true);
        assert_eq!(table.get_selected_row_count(), 3);
        table.handle_row_mouse_down(1, true, false);
        assert_eq!(table.get_selected_row_count(), 2);
        assert!(table.handle_row_key_down(0, "Enter", false, false, Platform::Windows));
        assert!(!table.handle_row_key_down(0, "Enter", false, false, Platform::Mac));
        assert!(table.handle_row_key_down(0, "ArrowDown", false, true, Platform::Mac));
        table.handle_row_context_menu("3");

        assert!(table.resize_column("name", 10).is_err());
        assert!(table.resize_column("name", 250).is_ok());
        assert_eq!(table.get_column_width("name"), Some(250));
        table.start_column_drag(1);
        table.drop_column(0).unwrap();
        assert_eq!(table.get_ordered_columns()[0].id, "name");
        let saved = table.export_column_states();
        table.reset_state();
        assert_eq!(table.get_column_width("name"), Some(300));
        table.load_column_states(&saved);
        assert_eq!(table.get_column_width("name"), Some(250));

        assert_eq!(parse_table_row_height("36px"), 36.0);
        assert_eq!(compare_date_strings("", "2026-01-01T00:00:00Z", Some(SortDirection::Asc)), std::cmp::Ordering::Greater);
        assert_eq!(compare_nullable_f64(None, Some(1.0), Some(SortDirection::Asc)), std::cmp::Ordering::Greater);
        let snap = build_table_snapshot(&table, 32.0, 64.0);
        assert_eq!(snap.row_count, 3);
        assert_eq!(TableStatusBarModel::separator_glyph(), "|");
        let mut vis = TableCommentWidgetVisibility::default();
        vis.on_table_key_down("c", false);
        assert!(vis.is_visible());
        vis.on_document_key_down("ArrowDown", false);
        assert!(!vis.is_visible());
        vis.on_document_key_up();
        assert!(vis.is_visible());
        vis.on_document_key_down("Escape", false);
        assert!(!vis.is_visible());
        let mut cw = TableCommentWidgetState::new("k", "hi");
        assert!(cw.handle_key_down("Tab", false));
        assert!(cw.editor_focused);
        cw.close();
        assert!(!cw.is_open);
    }

    #[test]
    fn tabs_tags_timeline_toasts_and_valve_match() {
        let links = build_tab_links(
            &[
                TabLinkProps { url: "/matches".to_string(), label: "Matches".to_string(), end: true, badge_count: Some(0) },
                TabLinkProps { url: "/matches/abc".to_string(), label: "Match".to_string(), end: false, badge_count: Some(3) },
            ],
            "/matches/abc/rounds",
        );
        assert!(!links.links[0].is_active);
        assert!(links.links[0].badge.is_none());
        assert!(links.links[1].is_active);
        assert_eq!(links.links[1].badge.as_ref().unwrap().badge.label, "3");

        let tags: Vec<Tag> = (1..=5)
            .map(|i| Tag { id: format!("t{i}"), name: format!("T{i}"), color: "#123456".to_string() })
            .collect();
        let ids: Vec<String> = tags.iter().map(|t| t.id.clone()).collect();
        let tv = build_tags_view(&tags, &ids, true);
        assert_eq!(tv.visible_tags.len(), 3);
        assert_eq!(tv.hidden_count_label.as_deref(), Some("+2"));
        assert_eq!(build_tag_indicator(&tags[0], Some(10)).position, "absolute");
        assert_eq!(build_tag_indicator(&tags[0], None).position, "relative");

        assert!(TimelineState::new(0.0, 1000).is_err());
        let mut tl = TimelineState::new(64.0, 64 * 300).unwrap();
        assert_eq!(tl.block_count(), 3);
        assert_eq!(tl.build_timestamps_group().items.len(), 3);
        assert_eq!(tl.vertical_line_positions().len(), 4);
        assert!(tl.apply_wheel_zoom(-100.0, 120.0, 0.0, 300.0, tl.timeline_width(300.0), 0.0));
        assert!(tl.scale() > 1.0);
        assert!(tl.on_mouse_down(0, 100.0));
        assert!(tl.on_mouse_move(80.0, 300.0, tl.timeline_width(300.0) * tl.scale()));
        tl.on_mouse_up();
        assert_eq!(tl.tick_at_client_x(120.0, 0.0), (120.0 / tl.scale() / tl.pixels_per_tick()).ceil() as u64);

        let mut toasts = ToastsManager::new();
        let id = toasts.show_toast(ShowToastOptions {
            id: None,
            content: "Saved".to_string(),
            toast_type: Some(ToastType::Success),
            has_on_click: true,
        }, 1000);
        toasts.pause_toast(&id, 3000);
        assert_eq!(toasts.remaining_ms(&id), Some(3000));
        assert!(toasts.tick(9000).is_empty());
        toasts.resume_toast(&id, 10_000);
        assert_eq!(toasts.tick(12_999), Vec::<String>::new());
        assert_eq!(toasts.tick(13_000), vec![id.clone()]);
        let id2 = toasts.show_toast(ShowToastOptions {
            id: Some("x".to_string()),
            content: "Err".to_string(),
            toast_type: Some(ToastType::Error),
            has_on_click: true,
        }, 0);
        assert!(toasts.click_toast(&id2));
        assert!(toasts.toasts().is_empty());
        assert!(ToastsManager::require_provider(None).is_err());

        let players = sample_players();
        let bar = build_performance_timeline_bar(&players[0].rounds[0], Some("d.dem"), Game::CSGO);
        assert_eq!(bar.regular_kill_count, 1);
        assert_eq!(bar.headshot_kill_count, 2);
        assert_eq!(bar.hidden_slot_count, 2);
        assert!(bar.can_open_context_menu);
        assert!(bar.win_background_gradient.is_some());
        assert_eq!(build_round_context_menu("d.dem", &players[0].rounds[0]).additional_arguments, vec!["startround:1"]);
        let menu_csgo = build_valve_scoreboard_context_menu(Some("d.dem"), Game::CSGO);
        assert!(menu_csgo.contains(&ValveScoreboardMenuItem::WatchPlayer));
        let menu_cs2 = build_valve_scoreboard_context_menu(Some("d.dem"), Game::CS2);
        assert!(!menu_cs2.contains(&ValveScoreboardMenuItem::WatchPlayer));
        let overview = build_valve_match_overview(
            &ValveMatch {
                demo_checksum: Some("chk".to_string()),
                game: Game::CS2,
                score_team_started_ct: 13,
                team_name_started_ct: "CT".to_string(),
                score_team_started_t: 9,
                team_name_started_t: "T".to_string(),
                players: players.clone(),
            },
            Some("d.dem"),
            &players[0],
            &["chk".to_string()],
        );
        assert!(overview.show_analysis_in_progress);
        assert_eq!(overview.ct_section.players.len(), 2);
        assert_eq!(overview.t_section.players.len(), 1);
        let sb = create_valve_scoreboard_table(players, 32);
        assert_eq!(sb.get_row_ids(), vec!["2", "1", "3"]);
        assert_eq!(build_weapons_icons_map().len(), WeaponName::ALL.len());
        assert_eq!(get_weapon_icon_name(WeaponName::AK47), "AK47Icon");
        assert_eq!(build_valve_avatar_cell(&sample_players()[0], "def.png").src, "https://example.com/a.png");

        // Verify JSON serialization/deserialization round-trip for key models
        let focus_json = serde_json::to_string(&MatchesFocus::PinnedPlayer {
            steam_id: "7656119".to_string(),
        }).unwrap();
        assert!(focus_json.contains("\"pinned-player\""));
        let decoded_focus: MatchesFocus = serde_json::from_str(&focus_json).unwrap();
        assert_eq!(decoded_focus, MatchesFocus::PinnedPlayer { steam_id: "7656119".to_string() });

        let overview_json = serde_json::to_string(&overview).unwrap();
        let decoded_overview: ValveMatchOverviewModel = serde_json::from_str(&overview_json).unwrap();
        assert_eq!(decoded_overview, overview);

        let links_json = serde_json::to_string(&links).unwrap();
        let decoded_links: TabLinksModel = serde_json::from_str(&links_json).unwrap();
        assert_eq!(decoded_links, links);
    }
}
