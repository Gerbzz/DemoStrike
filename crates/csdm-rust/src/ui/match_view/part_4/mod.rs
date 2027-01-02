//! Pure-Rust port of `ui_match_part_4` (91 files across `ui/match/video`, `ui/match/viewer-2d`,
//! and `ui/match/weapons`).

pub mod audio;
pub mod bomb_damage;
pub mod drawing;
pub mod panels;
pub mod playback_bar;
pub mod timelines;
pub mod types;
pub mod video;
pub mod viewer_state;
pub mod virtualdub;
pub mod weapons;

/// Exact manifest list of all 91 upstream TypeScript/TSX source files ported in `part_4`.
pub const PORTED_SOURCE_FILES: &[&str] = &[
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/use-can-edit-video-players-options.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/use-video-state.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/video-actions-menu.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/video-actions.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/video-loader.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/video-reducer.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/video.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/virtualdub/use-is-virtual-dub-installed.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/virtualdub/use-virtual-dub-state.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/virtualdub/virtual-dub-actions.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/virtualdub/virtual-dub-browse-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/virtualdub/virtual-dub-install-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/virtualdub/virtual-dub-reducer.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/virtualdub/virtual-dub.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/watch-sequences-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/width-resolution-input.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/x-ray-checkbox.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/audio/audio-offset.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/audio/load-audio.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/bomb-damage/bomb-damage-colors.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/bomb-damage/decode-map-bomb-damage.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/bomb-damage/estimate-bomb-damage.test.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/bomb-damage/estimate-bomb-damage.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/bomb-damage/find-bomb-site-index.test.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/bomb-damage/find-bomb-site-index.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/bomb-damage/legacy-bomb-damage.test.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/bomb-damage/legacy-bomb-damage.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/build-player-id.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/drawing/degrees-to-radians.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/drawing/get-bomb-image.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/drawing/get-grenade-color.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/drawing/use-draw-bomb-damage.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/drawing/use-draw-bombs.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/drawing/use-draw-chickens.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/drawing/use-draw-deaths.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/drawing/use-draw-grenades.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/drawing/use-draw-hostages.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/drawing/use-draw-infernos.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/drawing/use-draw-map-radar.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/drawing/use-draw-players.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/drawing/use-draw-shots.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/drawing/use-drawable-canvas.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/find-timeline-index-at-tick.test.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/find-timeline-index-at-tick.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/fullscreen-provider.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/kills-feed.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/no-positions-found.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/playback-bar/audio-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/playback-bar/audio-selector-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/playback-bar/bomb-damage-settings.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/playback-bar/bomb-exploded-indicator.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/playback-bar/bomb-planted-indicator.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/playback-bar/drawing-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/playback-bar/freezetime-end-indicator.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/playback-bar/fullscreen-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/playback-bar/indicator.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/playback-bar/kill-indicator.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/playback-bar/lower-radar-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/playback-bar/next-round-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/playback-bar/play-pause-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/playback-bar/playback-bar-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/playback-bar/playback-bar.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/playback-bar/previous-round-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/playback-bar/setting-switch.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/playback-bar/settings-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/playback-bar/speed-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/playback-bar/timeline.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/playback-bar/vertical-slider.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/players-timelines.test.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/players-timelines.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/rounds-bar/round-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/rounds-bar/rounds-bar.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/teams-panel/armor-indicator.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/teams-panel/bomb-indicator.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/teams-panel/current-weapon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/teams-panel/health-armor-state.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/teams-panel/player-row.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/teams-panel/team-panel.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/teams-panel/weapons.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/timer.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/use-fullscreen.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/use-viewer-context.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/use-viewer-state.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/viewer-2d-loader.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/viewer-2d-reducer.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/viewer-2d.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/viewer-actions.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/viewer-context.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/weapons/body.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/weapons/weapons-accuracy.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/weapons/weapons.tsx",
];

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn manifest_contains_91_unique_paths() {
        assert_eq!(PORTED_SOURCE_FILES.len(), 91);
        let unique: BTreeSet<&str> = PORTED_SOURCE_FILES.iter().copied().collect();
        assert_eq!(unique.len(), 91);
    }

    #[test]
    fn view_models_round_trip_serde_json() {
        let menu = video::build_video_actions_menu_model(3);
        let menu_rt: video::VideoActionsMenuModel =
            serde_json::from_str(&serde_json::to_string(&menu).unwrap()).unwrap();
        assert_eq!(menu_rt, menu);

        let vd = virtualdub::build_virtual_dub_panel_model(
            &virtualdub::VirtualDubState {
                version: Some("1.10.4".to_string()),
            },
            types::EncoderSoftware::VirtualDub,
            types::RecordingOutput::Video,
            false,
        )
        .unwrap();
        let vd_rt: virtualdub::VirtualDubPanelModel =
            serde_json::from_str(&serde_json::to_string(&vd).unwrap()).unwrap();
        assert_eq!(vd_rt, vd);

        let bar = playback_bar::build_playback_bar_view_model(
            42,
            2.0,
            false,
            3,
            16,
            viewer_state::ViewerMode::Playback,
            true,
        );
        let bar_rt: playback_bar::PlaybackBarViewModel =
            serde_json::from_str(&serde_json::to_string(&bar).unwrap()).unwrap();
        assert_eq!(bar_rt, bar);

        let round = types::Round {
            number: 1,
            start_tick: 0,
            freezetime_end_tick: 128,
            end_officially_tick: 1024,
            team_a_side: types::TeamNumber::CT,
            team_b_side: types::TeamNumber::T,
            team_a_score: 0,
            team_b_score: 0,
            winner_side: None,
        };
        let ctx = viewer_state::ViewerContextState::from_round(
            types::Game::Cs2,
            "de_mirage",
            &round,
            None,
            &types::LocalStorageMap::default(),
        );
        let ctx_rt: viewer_state::ViewerContextState =
            serde_json::from_str(&serde_json::to_string(&ctx).unwrap()).unwrap();
        assert_eq!(ctx_rt, ctx);
    }
}
