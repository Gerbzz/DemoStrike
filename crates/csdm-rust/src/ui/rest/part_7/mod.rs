//! Wave 3 shard `ui_rest_part_7`: pure-Rust port of CS Demo Manager
//! `ui/team`, `ui/search`, `ui/dialogs`, `ui/cache`, and `ui/tags` (70 source files).

pub mod cache;
pub mod dialogs;
pub mod search;
pub mod tags;
pub mod team_state;
pub mod team_views;
pub mod types;

#[cfg(test)]
mod tests;

pub use cache::*;
pub use dialogs::*;
pub use search::*;
pub use tags::*;
pub use team_state::*;
pub use team_views::*;
pub use types::*;

/// Exact manifest list of all 70 upstream `.ts`/`.tsx` source files ported in `part_7`.
pub const PORTED_SOURCE_FILES: &[&str] = &[
    "rust-candidate/upstream/cs-demo-manager/src/ui/team/economy/teams-round-outcomes-by-economy-type-chart.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/team/heatmap/team-heatmap-actions.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/team/heatmap/team-heatmap-filters.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/team/heatmap/team-heatmap.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/team/heatmap/use-heatmap-state.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/team/load-team-error.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/team/maps/team-maps.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/team/matches/team-delete-matches-dialog.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/team/matches/team-match-context-menu.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/team/matches/team-matches-table.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/team/matches/use-selected-match-checksums.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/team/overview/team-clutches.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/team/overview/team-last-matches.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/team/overview/team-multi-kills-panel.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/team/overview/team-objectives-panel.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/team/overview/team-overview.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/team/overview/team-win-rate-panel.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/team/performance/bombs/team-bomb-plant-chart.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/team/performance/bombs/team-bomb-round-outcome-chart.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/team/performance/bombs/team-bombs-stats.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/team/performance/side/team-match-result-ct-chart.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/team/performance/side/team-match-result-terro-chart.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/team/performance/side/team-side-match-stats.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/team/performance/side/team-side-stats.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/team/performance/team-chart-panel.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/team/performance/team-performance.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/team/team-action-bar.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/team/team-actions.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/team/team-filter-dropdown.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/team/team-loader.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/team/team-name.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/team/team-reducer.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/team/team-tabs.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/team/team.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/team/use-active-team-filters.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/team/use-current-team-name.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/team/use-fetch-team.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/team/use-team-state.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/team/use-team.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/team/use-unsafe-team.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/search/filters/kills-filter.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/search/filters/search-event-input.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/search/filters/search-maps-input.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/search/filters/search-players-input.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/search/results/clutches-results.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/search/results/dot-separator.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/search/results/kills-results.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/search/results/multi-kills-results.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/search/results/ninja-defuse-results.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/search/results/result-row.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/search/results/rounds-result.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/search/results/virtual-list-results.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/search/search-actions.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/search/search-reducer.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/search/search-results.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/search/search.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/search/use-search-state.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/dialogs/checksums-tags-dialog.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/dialogs/confirm-dialog.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/dialogs/dialog.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/dialogs/full-screen-dialog.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/dialogs/tags-dialog.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/dialogs/update-demo-location-dialog.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/dialogs/update-player-name-dialog.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/cache/cache-reducer.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/cache/use-cache.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/cache/use-match-checksums.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/tags/tags-actions.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/tags/tags-reducer.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/tags/use-tags.ts",
];
