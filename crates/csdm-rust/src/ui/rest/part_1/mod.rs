//! Pure-Rust port of `ui/player`, `ui/videos`, and `ui/xlsx` shard `ui_rest_part_1`
//! (68 upstream `.ts`/`.tsx` files).

pub mod player_aim;
pub mod player_charts;
pub mod player_core;
pub mod player_heatmap;
pub mod player_matches;
pub mod player_overview;
pub mod player_rank;
pub mod types;
pub mod videos;
pub mod xlsx;

#[cfg(test)]
mod tests;

/// Exact manifest paths of all 68 upstream `.ts`/`.tsx` files ported in `part_1`.
pub const PORTED_SOURCE_FILES: &[&str] = &[
    "rust-candidate/upstream/cs-demo-manager/src/ui/player/aim/player-aim.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/player/aim/weapon-spray-card.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/player/charts/average-damage-per-round-chart.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/player/charts/build-average-player-chart-data.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/player/charts/clutch-won-percentage-chart.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/player/charts/competitive-rank-repartition-chart.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/player/charts/headshot-percentage-chart.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/player/charts/kill-death-ratio-chart.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/player/charts/match-count-chart.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/player/charts/player-charts.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/player/charts/premier-rank-repartition-chart.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/player/charts/use-player-chart-options.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/player/charts/x-axis.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/player/export-player-as-xlsx-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/player/heatmap/player-heatmap-actions.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/player/heatmap/player-heatmap-filters.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/player/heatmap/player-heatmap.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/player/heatmap/use-heatmap-state.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/player/load-player-error.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/player/maps/player-maps.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/player/matches/player-delete-matches-dialog.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/player/matches/player-match-context-menu.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/player/matches/player-matches-table.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/player/matches/use-selected-match-checksums.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/player/overview/matchmaking-panel.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/player/overview/player-clutches.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/player/overview/player-comment-input.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/player/overview/player-last-matches.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/player/overview/player-multi-kills-panel.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/player/overview/player-objectives-panel.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/player/overview/player-opening-duels-panel.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/player/overview/player-overview.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/player/overview/player-utilities-panel.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/player/overview/player-weapon-inspections.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/player/overview/player-win-rate-panel.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/player/overview/vac-panel.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/player/pinned-player.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/player/player-action-bar.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/player/player-actions.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/player/player-filter-dropdown.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/player/player-loader.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/player/player-reducer.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/player/player-steam-link.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/player/player-tabs.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/player/player.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/player/rank/player-competitive-rank-history.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/player/rank/player-premier-rank-history.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/player/rank/player-rank.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/player/rank/use-get-win-count-translation.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/player/use-active-player-filters.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/player/use-current-player-steam-id.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/player/use-fetch-player.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/player/use-player-state.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/player/use-player.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/player/use-unsafe-player.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/player/use-update-player-comment.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/videos/remove-all-videos-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/videos/remove-completed-videos-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/videos/resume-or-pause-video-queue-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/videos/use-is-video-queue-paused.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/videos/use-remove-videos.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/videos/use-videos-state.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/videos/use-videos.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/videos/video-entry.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/videos/videos-actions.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/videos/videos-reducer.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/videos/videos.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/xlsx/xlsx-sheet-translations.ts",
];
