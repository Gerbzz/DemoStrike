//! Pure-Rust port of `ui/rest` shard `ui_rest_part_5` (69 upstream `.ts`/`.tsx` files):
//! - `ui/players/**` (34 files)
//! - `ui/analyses/**` (21 files)
//! - `ui/ban/**` (11 files)
//! - `ui/logos/**` (3 files)

pub mod analyses;
pub mod ban;
pub mod logos;
pub mod players;
pub mod types;

#[cfg(test)]
mod tests;

pub use analyses::*;
pub use ban::*;
pub use logos::*;
pub use players::*;
pub use types::*;

/// Exact manifest paths of all 69 upstream `.ts`/`.tsx` files ported in `part_5`.
pub const PORTED_SOURCE_FILES: &[&str] = &[
    "rust-candidate/upstream/cs-demo-manager/src/ui/players/action-bar.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/players/action-bar/ban-filter.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/players/action-bar/columns-visibility.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/players/action-bar/fuzzy-search-text-input.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/players/action-bar/player-details-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/players/action-bar/players-filter-dropdown.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/players/action-bar/refresh-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/players/no-players.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/players/players-actions.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/players/players-reducer.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/players/players-table.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/players/players-tags-dialogs.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/players/players.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/players/table/bans-cell.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/players/table/bans-indicators.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/players/table/export-players-item.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/players/table/export-players-to-xlsx-dialog.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/players/table/player-avatar-cell.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/players/table/player-comment-widget.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/players/table/player-context-menu.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/players/table/player-count.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/players/table/players-table-context.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/players/table/players-table-provider.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/players/table/players-table-status-bar.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/players/table/selected-player-count.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/players/table/use-players-columns.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/players/table/use-players-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/players/use-active-players-filters.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/players/use-fetch-players.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/players/use-fuzzy-search-text.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/players/use-players-state.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/players/use-players-status.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/players/use-players.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/players/use-selected-players-steamids.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/analyses/action-bar/action-bar.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/analyses/action-bar/remove-all-analyses-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/analyses/action-bar/remove-analyses-succeed-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/analyses/analyses-actions.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/analyses/analyses-reducer.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/analyses/analyses.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/analyses/analysis-logs.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/analyses/analysis-status.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/analyses/no-analysis.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/analyses/table/analyses-table.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/analyses/table/context-menu/analyses-context-menu.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/analyses/table/context-menu/remove-demo-from-analyses-item.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/analyses/table/context-menu/see-demo-item.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/analyses/table/context-menu/see-match-item.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/analyses/table/status-cell.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/analyses/table/use-analyses-columns.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/analyses/use-analyses-state.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/analyses/use-analyses.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/analyses/use-get-demo-analysis-status.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/analyses/use-is-demo-analysis-in-progress.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/analyses/use-selected-analysis-demo-id.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/ban/ban-actions.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/ban/ban-reducer.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/ban/stats/ban-per-competitive-rank-chart.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/ban/stats/ban-per-date-chart.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/ban/stats/ban-per-premier-rank-chart.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/ban/stats/ban-stats.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/ban/stats/last-bans.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/ban/stats/no-ban-message.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/ban/stats/no-stats.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/ban/use-ban-state.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/ban/use-ignored-steam-accounts.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/logos/faceit-logo.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/logos/renown-logo.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/logos/valve-logo.tsx",
];
