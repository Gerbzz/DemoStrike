//! Pure-Rust port of `ui/match` shard `ui_match_part_2` (91 source files).

pub mod match_selectors;
pub mod overview_scoreboard;
pub mod players_stats;
pub mod players_view;
pub mod rounds_detail;
pub mod rounds_overview;
pub mod types;
pub mod video_controls;
pub mod video_ffmpeg;
pub mod video_hlae;

#[cfg(test)]
mod tests;

pub use match_selectors::*;
pub use overview_scoreboard::*;
pub use players_stats::*;
pub use players_view::*;
pub use rounds_detail::*;
pub use rounds_overview::*;
pub use types::*;
pub use video_controls::*;
pub use video_ffmpeg::*;
pub use video_hlae::*;

/// Exact manifest list of all 91 upstream `.ts`/`.tsx` files ported in `part_2`.
pub const PORTED_SOURCE_FILES: &[&str] = &[
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/overview/scoreboard/context-menu/copy-crosshair-config-item.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/overview/scoreboard/context-menu/copy-crosshair-share-code-item.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/overview/scoreboard/context-menu/copy-player-data-item.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/overview/scoreboard/context-menu/generate-player-deaths-video-item.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/overview/scoreboard/context-menu/generate-player-events-dialog.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/overview/scoreboard/context-menu/generate-player-kills-video-item.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/overview/scoreboard/context-menu/generate-player-rounds-video-item.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/overview/scoreboard/context-menu/generate-player-video-item.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/overview/scoreboard/context-menu/scoreboard-context-menu.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/overview/scoreboard/match-information.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/overview/scoreboard/rounds-timeline.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/overview/scoreboard/scoreboard-avatar-cell.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/overview/scoreboard/scoreboard.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/overview/scoreboard/use-scoreboard-columns.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/overview/use-match-overview.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/players/build-player-rounds.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/players/get-match-stat-averages.test.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/players/get-match-stat-averages.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/players/match-players-loader.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/players/match-players.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/players/player-action-bar.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/players/player-rounds.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/players/player-stats-panels.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/players/player-stats.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/players/player-switcher.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/players/rating-panel.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/players/round-detail.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/players/round-summary.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/players/sprays-section.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/players/use-match-comparisons.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/players/weapons-table.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/rounds/overview/round-entry.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/rounds/overview/rounds-entries.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/rounds/overview/rounds-history.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/rounds/overview/rounds.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/rounds/play-demo-at-tick-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/rounds/round/clutches.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/rounds/round/end-reason.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/rounds/round/kill-feed.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/rounds/round/players-economy-chart.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/rounds/round/players-information.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/rounds/round/round-actions.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/rounds/round/round-comment-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/rounds/round/round-comment-input.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/rounds/round/round-tags.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/rounds/round/round-top-bar.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/rounds/round/round.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/rounds/round/use-current-round.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/rounds/round/use-update-round-comment.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/rounds/rounds-navigation-bar.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/use-current-match-checksum.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/use-current-match-map.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/use-current-match.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/use-unsafe-current-match.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/add-video-to-queue-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/add-video-to-queue-error-dialog.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/assists-checkbox.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/cfg-input.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/close-game-after-recording-checkbox.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/concatenate-sequences-checkbox.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/death-notices-duration-input.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/encoder-software-select.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/ffmpeg/audio-codec-input.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/ffmpeg/constant-rate-factor-input.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/ffmpeg/ffmpeg-actions.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/ffmpeg/ffmpeg-audio-bitrate-select.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/ffmpeg/ffmpeg-browse-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/ffmpeg/ffmpeg-input-parameters-input.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/ffmpeg/ffmpeg-install-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/ffmpeg/ffmpeg-output-parameters-input.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/ffmpeg/ffmpeg-reducer.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/ffmpeg/ffmpeg-update-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/ffmpeg/ffmpeg.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/ffmpeg/use-ffmpeg-state.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/ffmpeg/use-installed-ffmpeg-version.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/ffmpeg/use-is-ffmpeg-installed.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/ffmpeg/use-is-ffmpeg-update-available.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/ffmpeg/video-codec-input.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/ffmpeg/video-container-select.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/focus-camera-player-select.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/framerate-input.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/generate-player-sequences-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/height-resolution-input.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/hlae/hlae-actions.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/hlae/hlae-browse-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/hlae/hlae-config-folder-path.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/hlae/hlae-install-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/hlae/hlae-parameters.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/hlae/hlae-reducer.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/hlae/hlae-update-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/hlae/hlae.tsx",
];
