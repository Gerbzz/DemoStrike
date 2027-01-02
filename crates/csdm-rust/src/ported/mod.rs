// Pure-Rust 100% file-by-file port of DemoStrike's `rust-candidate/ported/` frontend (78/78 TS/TSX files).
// Spotify Matte Neutral Charcoal (#000000 / #121212 / #181818 / #242424 / #282828, #FFFFFF, #B3B3B3)
// + PWDS Strike Orange (#F97316, #FB923C, #EA580C) design system and offline CS2 demo studio state models.

pub mod bridge;
pub mod dcn_capture;
pub mod grenades_finder;
pub mod heatmap;
pub mod library_import;
pub mod match_analytics;
pub mod match_loader;
pub mod matches_table;
pub mod players_teams;
pub mod radar;
pub mod settings;
pub mod theme;
pub mod types;
pub mod viewer_2d;

pub use bridge::*;
pub use dcn_capture::*;
pub use grenades_finder::*;
pub use heatmap::*;
pub use library_import::*;
pub use match_analytics::*;
pub use match_loader::*;
pub use matches_table::*;
pub use players_teams::*;
pub use radar::*;
pub use settings::*;
pub use theme::*;
pub use types::*;
pub use viewer_2d::*;

/// Complete manifest of all 78 exact TypeScript/TSX source files under `rust-candidate/ported/`
/// faithfully ported into pure Rust in `crates/csdm-rust/src/ported/`.
pub const PORTED_SOURCE_FILES: &[&str] = &[
    "rust-candidate/ported/brand-about.tsx",
    "rust-candidate/ported/brand-title-bar.tsx",
    "rust-candidate/ported/capture-settings.tsx",
    "rust-candidate/ported/capture-videos.tsx",
    "rust-candidate/ported/components/TeamScore.tsx",
    "rust-candidate/ported/components/get-team-score-class-name.ts",
    "rust-candidate/ported/csdm-partial-overview.tsx",
    "rust-candidate/ported/csdm-partial-rounds.tsx",
    "rust-candidate/ported/csdm-types.ts",
    "rust-candidate/ported/database-settings.tsx",
    "rust-candidate/ported/dcn-studio.tsx",
    "rust-candidate/ported/demo-import.tsx",
    "rust-candidate/ported/demos.tsx",
    "rust-candidate/ported/drop-zone.tsx",
    "rust-candidate/ported/ds-icons.tsx",
    "rust-candidate/ported/entry.ts",
    "rust-candidate/ported/error-boundary.tsx",
    "rust-candidate/ported/export-heatmap-button.tsx",
    "rust-candidate/ported/folders-settings.tsx",
    "rust-candidate/ported/import-queue-view.tsx",
    "rust-candidate/ported/left-bar.tsx",
    "rust-candidate/ported/local-library.tsx",
    "rust-candidate/ported/match-chat.tsx",
    "rust-candidate/ported/match-data.ts",
    "rust-candidate/ported/match-economy.tsx",
    "rust-candidate/ported/match-heatmap.tsx",
    "rust-candidate/ported/match-loader.tsx",
    "rust-candidate/ported/match-opening-duels.tsx",
    "rust-candidate/ported/match-overview.tsx",
    "rust-candidate/ported/match-players.tsx",
    "rust-candidate/ported/match-rounds.tsx",
    "rust-candidate/ported/match-utility.tsx",
    "rust-candidate/ported/match-weapons.tsx",
    "rust-candidate/ported/matches-table.tsx",
    "rust-candidate/ported/matches.tsx",
    "rust-candidate/ported/native-grenades-finder.tsx",
    "rust-candidate/ported/native-load-image.ts",
    "rust-candidate/ported/native-map-thumbnail-src.ts",
    "rust-candidate/ported/native-original-draw-players.ts",
    "rust-candidate/ported/native-original-event-list.tsx",
    "rust-candidate/ported/native-original-team-panel.tsx",
    "rust-candidate/ported/native-original-viewer-2d.tsx",
    "rust-candidate/ported/native-original-viewer-events.ts",
    "rust-candidate/ported/native-original-viewer-match.ts",
    "rust-candidate/ported/native-original-viewer-radar.tsx",
    "rust-candidate/ported/native-radar-src.ts",
    "rust-candidate/ported/native-selected-radar.ts",
    "rust-candidate/ported/native-viewer-2d.tsx",
    "rust-candidate/ported/native-viewer-no-audio.tsx",
    "rust-candidate/ported/observed-duels.tsx",
    "rust-candidate/ported/online-not-available.tsx",
    "rust-candidate/ported/player-action-bar.tsx",
    "rust-candidate/ported/player-charts.tsx",
    "rust-candidate/ported/player-context-menu.tsx",
    "rust-candidate/ported/player-filter-dropdown.tsx",
    "rust-candidate/ported/player-matches-table.tsx",
    "rust-candidate/ported/player-overview.tsx",
    "rust-candidate/ported/player-tabs.tsx",
    "rust-candidate/ported/players-filter-dropdown.tsx",
    "rust-candidate/ported/players-table-status-bar.tsx",
    "rust-candidate/ported/preload-bridge.ts",
    "rust-candidate/ported/reset-settings-button.tsx",
    "rust-candidate/ported/settings-tabs.tsx",
    "rust-candidate/ported/shortcuts-dialog.tsx",
    "rust-candidate/ported/source-cell.tsx",
    "rust-candidate/ported/team-filter-dropdown.tsx",
    "rust-candidate/ported/team-matches-table.tsx",
    "rust-candidate/ported/team-overview.tsx",
    "rust-candidate/ported/ui-settings.tsx",
    "rust-candidate/ported/unsupported-map.tsx",
    "rust-candidate/ported/unsupported-match-view.tsx",
    "rust-candidate/ported/use-charts-colors.ts",
    "rust-candidate/ported/use-matches-columns.tsx",
    "rust-candidate/ported/use-player-chart-options.ts",
    "rust-candidate/ported/use-players-columns.ts",
    "rust-candidate/ported/viewer-2d-drawing-button.tsx",
    "rust-candidate/ported/viewer-2d-playback-bar.tsx",
    "rust-candidate/ported/web-socket-client.ts",
];

#[cfg(test)]
mod tests {
    use std::collections::{HashMap, HashSet};

    use super::*;

    fn sample_match_summary(id: i64, file_name: &str, map_name: &str, score_ct: i32, score_t: i32, imported_at: &str) -> MatchSummary {
        MatchSummary {
            id,
            file_name: file_name.to_string(),
            demo_file_path: Some(format!("C:\\demos\\{file_name}")),
            map_name: map_name.to_string(),
            score_ct,
            score_t,
            imported_at: imported_at.to_string(),
            parser_capability: "native-cs2-v10".to_string(),
            source_sha256: Some(format!("sha256-{id}")),
            tick_rate: Some(64.0),
            duration_ticks: Some(64 * 1800),
            player_count: 10,
            round_count: (score_ct + score_t) as usize,
            utility_count: (id as usize) * 12,
        }
    }

    #[test]
    fn ported_source_files_has_exact_78_unique_entries() {
        assert_eq!(PORTED_SOURCE_FILES.len(), 78);
        let unique: HashSet<&str> = PORTED_SOURCE_FILES.iter().copied().collect();
        assert_eq!(unique.len(), 78);
        assert!(PORTED_SOURCE_FILES.iter().all(|p| p.starts_with("rust-candidate/ported/")));
    }

    #[test]
    fn spotify_dark_and_pwds_strike_orange_theme_tokens() {
        assert_eq!(SPOTIFY_DARK_THEME.bg_frame, "#000000");
        assert_eq!(SPOTIFY_DARK_THEME.bg_canvas, "#121212");
        assert_eq!(SPOTIFY_DARK_THEME.bg_surface, "#181818");
        assert_eq!(SPOTIFY_DARK_THEME.bg_rail, "#181818");
        assert_eq!(SPOTIFY_DARK_THEME.bg_control, "#242424");
        assert_eq!(SPOTIFY_DARK_THEME.bg_hover, "#282828");
        assert_eq!(SPOTIFY_DARK_THEME.text_primary, "#FFFFFF");
        assert_eq!(SPOTIFY_DARK_THEME.text_muted, "#B3B3B3");
        assert_eq!(SPOTIFY_DARK_THEME.accent, "#F97316");
        assert_eq!(SPOTIFY_DARK_THEME.accent_hover, "#FB923C");
        assert_eq!(SPOTIFY_DARK_THEME.accent_active, "#EA580C");

        let dark_charts = ChartColors::for_theme(ThemeMode::Dark);
        assert_eq!(dark_charts.accent_color, "#F97316");
        assert_eq!(dark_charts.team_b, "#F97316");
        assert_eq!(dark_charts.tooltip_background_color, "#181818");

        let light_charts = ChartColors::for_theme(ThemeMode::Light);
        assert_eq!(light_charts.accent_color, "#C2410C");
        assert_eq!(DS_ICONS.len(), 26);
        assert_eq!(icon_descriptor(DsIconId::Radar).default_size, 15);
    }

    #[test]
    fn match_table_filtering_and_sorting() {
        let matches = vec![
            sample_match_summary(1, "faceit_mirage_finals.dem", "de_mirage", 13, 9, "2026-01-10T10:00:00Z"),
            sample_match_summary(2, "premier_ancient_bo1.dem", "de_ancient", 8, 13, "2026-01-12T18:30:00Z"),
            sample_match_summary(3, "scrim_mirage_prac.dem", "de_mirage", 16, 14, "2026-01-11T14:15:00Z"),
        ];

        // Default sort: importedAt descending
        let default_sorted = filter_and_sort_matches(&matches, &MatchesTableQuery::default());
        assert_eq!(default_sorted.iter().map(|m| m.id).collect::<Vec<_>>(), vec![2, 3, 1]);

        // Fuzzy filter for mirage sorted by scoreCt desc
        let query = MatchesTableQuery {
            fuzzy_search: "MIRAGE".to_string(),
            sort_column: MatchSortColumn::ScoreCt,
            sort_direction: SortDirection::Desc,
        };
        let filtered = filter_and_sort_matches(&matches, &query);
        assert_eq!(filtered.iter().map(|m| m.id).collect::<Vec<_>>(), vec![3, 1]);

        // Offline column filtering strips tags/bans
        let cols = filter_offline_match_columns(&["map", "tags", "score", "bans", "date"]);
        assert_eq!(cols, vec!["map", "score", "date"]);
        assert_eq!(MATCHES_TABLE_COLUMNS.len(), 9);
    }

    #[test]
    fn viewer_2d_playback_state_and_drawing_swatches() {
        let mut viewer = Viewer2DPlaybackState::new(3, 24, 1000, 3000, Some(1200), Some(1100), Some(64.0));
        assert_eq!(viewer.current_tick, 1200);
        assert!(!viewer.is_playing);
        assert_eq!(viewer.play_pause_aria_label(), "Play replay");

        // Advance 250ms at 64 tickrate * 2.0x = 32 ticks
        viewer.speed = 2.0;
        viewer.play(None);
        assert!(viewer.is_playing);
        let next_tick = viewer.advance_frame(250.0);
        assert_eq!(next_tick, 1232);

        // Clamp to end tick auto-pauses
        viewer.set_current_tick(9999);
        assert_eq!(viewer.current_tick, 3000);
        assert!(!viewer.is_playing);
        assert_eq!(viewer.time_remaining_ms(), 0.0);

        // Drawing mode & swatches
        viewer.toggle_mode();
        assert!(viewer.is_drawing_mode());
        assert_eq!(DRAWING_SWATCHES.len(), 7);
        assert_eq!(DRAWING_SWATCHES[0].hex, "#f97316");
        viewer.drawing.set_size(25);
        assert_eq!(viewer.drawing.size, 10);
        viewer.drawing.push_stroke(vec![(10.0, 20.0), (30.0, 40.0)]);
        assert_eq!(viewer.drawing.strokes.len(), 1);
        assert!(viewer.drawing.undo());
        assert_eq!(viewer.drawing.strokes.len(), 0);
        assert!(viewer.drawing.redo());
        assert_eq!(viewer.drawing.strokes.len(), 1);
    }

    #[test]
    fn economy_series_and_buy_tiers() {
        let csdm_match = CsdmMatch {
            economy_recorded: true,
            team_a: CsdmTeam { name: "Alpha".to_string(), score: 13, ..CsdmTeam::default() },
            team_b: CsdmTeam { name: "Bravo".to_string(), score: 10, ..CsdmTeam::default() },
            rounds: vec![
                CsdmRound {
                    number: 1,
                    team_a_side: 3,
                    team_b_side: 2,
                    team_a_equipment_value: 4200,
                    team_b_equipment_value: 3900,
                    team_a_economy_type: "pistol".to_string(),
                    team_b_economy_type: "pistol".to_string(),
                    winner_team_name: "Alpha".to_string(),
                    ..CsdmRound::default()
                },
                CsdmRound {
                    number: 4,
                    team_a_side: 3,
                    team_b_side: 2,
                    team_a_equipment_value: 26000,
                    team_b_equipment_value: 16000,
                    team_a_economy_type: "full".to_string(),
                    team_b_economy_type: "force_buy".to_string(),
                    winner_team_name: "Alpha".to_string(),
                    ..CsdmRound::default()
                },
            ],
            teams_economy_stats: vec![CsdmTeamEconomyStats {
                team_name: "Alpha".to_string(),
                pistol_count: 2,
                pistol_won_count: 2,
                pistol_lost_count: 0,
                full_count: 10,
                full_won_count: 7,
                full_lost_count: 3,
                ..CsdmTeamEconomyStats::default()
            }],
            grenade_buys: vec![CsdmGrenadeBuySummary {
                round_number: 4,
                player_name: "s1mple".to_string(),
                steam_id: "76561198034202275".to_string(),
                utility_type: "smoke".to_string(),
                bought_count: 2,
                thrown_count: 1,
            }],
            ..CsdmMatch::default()
        };

        let model = build_match_economy_model(&csdm_match);
        assert!(model.economy_recorded);
        assert_eq!(model.max_equip, 26000);
        assert_eq!(model.max_delta, 10000);
        assert_eq!(model.round_series.len(), 2);
        assert_eq!(model.round_series[1].team_a_bar_pct, 100);
        assert_eq!(model.round_series[1].delta, 10000);
        assert_eq!(model.round_series[1].delta_bar_pct, 50);
        assert_eq!(model.round_series[1].advantage_label, "+$10000 Alpha");
        assert_eq!(model.team_tiers[0].tiers[0].win_pct, Some(100));
        assert_eq!(model.team_tiers[0].tiers[4].win_pct, Some(70));
        assert_eq!(model.utility_buys[0].unused_count, 1);
    }

    #[test]
    fn grenade_finder_queries_and_viewport_fit() {
        let throws = vec![
            FinderThrow {
                id: 101,
                round_number: 5,
                utility_type: "smoke".to_string(),
                thrower_steamid: "111".to_string(),
                thrower_name: "ropz".to_string(),
                thrower_side: "T".to_string(),
                throw_tick: 12000,
                throw_position: [-1200.0, 200.0, 0.0],
                detonate_tick: Some(12240),
                detonate_position: Some([-500.0, -400.0, 0.0]),
                trajectory: vec![
                    [12000.0, -1200.0, 200.0, 0.0],
                    [12120.0, -850.0, -100.0, 120.0],
                    [12240.0, -500.0, -400.0, 0.0],
                ],
            },
            FinderThrow {
                id: 102,
                round_number: 7,
                utility_type: "flash".to_string(),
                thrower_steamid: "222".to_string(),
                thrower_name: "karrigan".to_string(),
                thrower_side: "CT".to_string(),
                throw_tick: 19000,
                throw_position: [-400.0, 600.0, 0.0],
                detonate_tick: Some(19110),
                detonate_position: Some([-300.0, 400.0, 0.0]),
                trajectory: vec![
                    [19000.0, -400.0, 600.0, 0.0],
                    [19110.0, -300.0, 400.0, 0.0],
                ],
            },
        ];

        let mut meta = HashMap::new();
        meta.insert(
            101,
            UtilityEventSummaryRecord {
                id: 101,
                match_id: 1,
                map_name: "de_mirage".to_string(),
                round_number: 5,
                utility_type: "smoke".to_string(),
                thrower_steamid: "111".to_string(),
                thrower_name: "ropz".to_string(),
                thrower_team: "T".to_string(),
                throw_tick: 12000,
                throw_time: 187.5,
                blind_enemy_duration: None,
                damage_enemy: None,
                kills: None,
                effect_attribution_status: "verified".to_string(),
                favorite: true,
                round_winner: Some("T".to_string()),
                has_trajectory: true,
                tags: vec!["window-insta".to_string()],
            },
        );

        let filter = GrenadeFinderFilter {
            search: "window".to_string(),
            utility_type: Some("smoke".to_string()),
            side: Some("T".to_string()),
            favorites_only: true,
            tag: Some("window-insta".to_string()),
            ..GrenadeFinderFilter::default()
        };
        assert_eq!(filter.secondary_filter_count(), 2);

        let results = filter_finder_throws(&throws, &filter, &meta, None, None);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].id, 101);

        let map = build_calibrated_map("de_mirage").expect("mirage calibrated");
        let path = finite_trajectory_points(results[0]);
        let vp = compute_grenade_viewport(&map, &path, None);
        assert!(vp.fit_zoom >= 1.0 && vp.fit_zoom <= 3.5);
        assert!(vp.view_x >= 0.0 && vp.view_y >= 0.0);
        assert!(validate_lineup_hold_ms(1200).is_ok());
        assert!(validate_lineup_hold_ms(100).is_err());
    }

    #[test]
    fn heatmap_bin_grid_and_alpha_crop_bounds() {
        let map = build_calibrated_map("de_dust2").expect("dust2 calibrated");
        let pts = vec![
            HeatmapPoint { x: -200.0, y: 1200.0 },
            HeatmapPoint { x: -195.0, y: 1195.0 },
            HeatmapPoint { x: f64::NAN, y: 0.0 },
        ];
        let grid = HeatmapBinGrid::from_world_points(&map, &pts, 32, 32);
        assert_eq!(grid.total_points, 2);
        assert_eq!(grid.max_bin_count, 2);

        // 4x4 RGBA image with a single opaque pixel at (2, 1)
        let mut rgba = vec![0u8; 4 * 4 * 4];
        rgba[(4 + 2) * 4 + 3] = 255;
        let rect = compute_non_transparent_bounds(&rgba, 4, 4).expect("non-empty crop");
        assert_eq!(
            rect,
            AlphaCropRect { min_x: 2, min_y: 1, width: 1, height: 1 }
        );
    }

    #[test]
    fn player_chart_options_and_bridge_routing() {
        let opts = build_player_chart_options(
            &PlayerChartInput {
                axis: ChartAxis::Match,
                title: "ADR".to_string(),
                min_value: 0.0,
                max_value: 150.0,
                data: vec![("1700000000".to_string(), 92.4), ("1700086400".to_string(), 108.1)],
                name: "ADR".to_string(),
                y_line_parallel_to_x_axis_value: 100.0,
            },
            ThemeMode::Dark,
        );
        assert_eq!(opts.series_color, "#F97316");
        assert_eq!(opts.formatted_labels, vec!["1", "2"]);

        let mut bridge = PreloadBridgeState::default();
        assert!(bridge.update_settings(&serde_json::json!({"database": {}}), false).is_err());
        assert!(bridge.update_settings(&serde_json::json!({"ui": {"theme": "light"}}), false).is_ok());

        let mut ws = WebSocketClientRouter::default();
        ws.set_library_path(Some("C:\\lib\\demostrike.sqlite".to_string()));
        let cmd = ws.route(&WsMessage {
            name: "fetch-matches-table".to_string(),
            payload: None,
        });
        assert!(matches!(cmd, DispatchedCommand::Invoke { ref command, .. } if command == "csdm_fetch_matches_table"));
    }

    #[test]
    fn dcn_catalog_preflight_and_capture_queue_merge() {
        assert_eq!(short_map_slug("de_mirage"), "mirage");
        assert_eq!(short_map_slug("cs_office"), "office");
        assert_eq!(format_runtime_tier("current_live"), "Live CS2");
        assert_eq!(format_fallback_provider("cs2_gdigrab_fallback"), "Single-POV GDI Capture");

        let cfa = CfaDiagnosticReport {
            read_only_check: true,
            mode: ControlledFolderAccessMode::Enabled,
            raw_mode_value: Some("1".to_string()),
            protected_folders: vec!["C:\\Users\\Demo\\Documents".to_string()],
            allowed_applications: None,
            access_denied_reading_exclusions: false,
            target_checks: vec![],
            suspected_cfa_interference: false,
            summary: "CFA enabled".to_string(),
            remediation_steps: vec![],
        };
        let snap = compute_preflight_snapshot(None, Some(cfa), None);
        assert_eq!(snap.state, PreflightOverallState::Advisory);
        assert_eq!(snap.pill_model(true).dot_color, "#f59e0b");

        let mut queue = CaptureQueueViewState::default();
        queue.batch_jobs.push(BatchCaptureJobRecord {
            id: 7,
            match_id: 1,
            demo_path: "C:\\demos\\m1.dem".to_string(),
            demo_sha256: "abc".to_string(),
            thrower_steamid64: "111".to_string(),
            thrower_name: "ropz".to_string(),
            observer_slot_candidate: 2,
            runtime_tier: "current_live".to_string(),
            cs2_patch_target: None,
            hlae_version_target: None,
            crosshair_mode: "default".to_string(),
            third_person_preset: "wide".to_string(),
            job_root: "C:\\captures\\job-7".to_string(),
            status: BatchCaptureJobStatus::Running,
            launch_count: 1,
            attempt_count: 1,
            keep_raw_on_crash: true,
            timeout_seconds: 120,
            console_log_limit_bytes: 1024,
            last_error: None,
            created_at: "2026-01-01T00:00:00Z".to_string(),
            updated_at: "2026-01-01T00:00:00Z".to_string(),
            total_items: 4,
            finished_items: 2,
        });
        queue.staged_jobs.push(RenderJobRecord {
            id: 99,
            status: "queued".to_string(),
            progress: 0.0,
            event_ids: vec![101],
            output_dir: "C:\\captures\\legacy-99".to_string(),
            error: None,
            created_at: "2026-01-01T00:00:00Z".to_string(),
        });
        assert!(queue.has_active_jobs());
        let rows = queue.merged_rows();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].progress_percent, Some(50));
        assert!(rows[1].is_legacy_staged);
    }

    #[test]
    fn shortcuts_weapons_and_observed_fire_subtypes() {
        assert_eq!(
            resolve_title_bar_shortcut(KeyEventInput {
                key: "1",
                ctrl: true,
                ..KeyEventInput::default()
            }),
            Some(TitleBarShortcutAction::Navigate("/matches"))
        );
        assert_eq!(
            resolve_title_bar_shortcut(KeyEventInput {
                key: "?",
                target_is_editable: true,
                ..KeyEventInput::default()
            }),
            None
        );
        assert_eq!(classify_weapon("weapon_ak47"), WeaponCategory::Rifle);
        assert_eq!(classify_weapon("weapon_awp"), WeaponCategory::Sniper);
        assert_eq!(classify_weapon("weapon_incgrenade"), WeaponCategory::Utility);

        let meta = ViewerRoundMeta {
            observed_bomb_selection: None,
            round_number: 2,
            start_tick: Some(1000),
            end_tick: Some(5000),
            tick_rate: Some(64.0),
            map_name: "de_mirage".to_string(),
            positions_available: true,
            player_sample_count: 100,
            grenade_sample_count: 10,
            utility_events: vec![ViewerUtilityEvent {
                id: 50,
                utility_type: "incendiary".to_string(),
                throw_tick: 2000,
                detonate_tick: Some(2120),
                detonate_x: Some(10.0),
                detonate_y: Some(20.0),
                detonate_z: Some(30.0),
                projectile_entity_id: Some(77),
                observed_trajectory_index: Some(3),
                thrower_steamid: "111".to_string(),
                thrower_name: "ropz".to_string(),
                thrower_side: "CT".to_string(),
            }],
            bomb_events: vec![],
            bomb_events_available: true,
        };
        let frames = vec![
            ViewerGrenadeFrame {
                tick: 2005,
                trajectory_index: 3,
                entity_id: 77,
                grenade_type: Some("CMolotovProjectile".to_string()),
                thrower_steamid: Some("111".to_string()),
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            ViewerGrenadeFrame {
                tick: 2115,
                trajectory_index: 3,
                entity_id: 77,
                grenade_type: Some("CMolotovProjectile".to_string()),
                thrower_steamid: Some("111".to_string()),
                x: 10.0,
                y: 20.0,
                z: 30.0,
            },
        ];
        let subtypes = observed_fire_subtypes(&meta, &frames);
        assert_eq!(subtypes.get(&3), Some(&FireSubtype::Incendiary));
        assert_eq!(
            grenade_name_from_kind(Some("CMolotovProjectile"), subtypes.get(&3).copied()),
            Some(GrenadeName::Incendiary)
        );
    }
}
