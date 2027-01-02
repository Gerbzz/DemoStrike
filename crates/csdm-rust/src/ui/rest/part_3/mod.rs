//! Pure-Rust port of `ui/matches`, `ui/demo`, `ui`, `ui/store`, and `ui/keyboard`
//! (shard `ui_rest_part_3`, 69 source files).
//!
//! All submodules use `super::` relative imports only and depend exclusively on
//! `std`, `serde`, `serde_json`, `thiserror`, and `chrono`.

pub mod app_shell;
pub mod demo_state;
pub mod demo_views;
pub mod keyboard;
pub mod matches_controls;
pub mod matches_state;
pub mod matches_table;
pub mod routes;
pub mod store;
pub mod types;
pub mod ws_client;

#[cfg(test)]
mod tests;

pub use app_shell::*;
pub use demo_state::*;
pub use demo_views::*;
pub use keyboard::*;
pub use matches_controls::*;
pub use matches_state::*;
pub use matches_table::*;
pub use routes::*;
pub use store::*;
pub use types::*;
pub use ws_client::*;

/// Exact manifest list of all 69 upstream TypeScript/TSX files ported in `ui_rest_part_3`.
pub const PORTED_SOURCE_FILES: &[&str] = &[
    "rust-candidate/upstream/cs-demo-manager/src/ui/matches/actionbar/action-bar.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/matches/actionbar/fuzzy-search-text-input.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/matches/actionbar/match-details-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/matches/actionbar/matches-columns-visibility.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/matches/actionbar/matches-filter-dropdown.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/matches/actionbar/reveal-matches-in-explorer-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/matches/actionbar/watch-match-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/matches/dialogs/rename-match-dialog.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/matches/dialogs/tags-dialog.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/matches/dialogs/update-team-names-dialog.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/matches/matches-actions.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/matches/matches-reducer.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/matches/matches-table-provider.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/matches/matches.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/matches/table/match-context-menu.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/matches/table/match-count.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/matches/table/match-with-cheater-indicator.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/matches/table/matches-status-bar.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/matches/table/matches-table-context.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/matches/table/matches-table.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/matches/table/no-matches.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/matches/table/selected-match-count.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/matches/table/use-matches-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/matches/use-active-matches-filters.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/matches/use-fetch-matches.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/matches/use-fuzzy-search-text.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/matches/use-matches-loaded.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/matches/use-matches-state.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/matches/use-matches-status.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/matches/use-matches.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/matches/use-selected-match-checksums.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/matches/use-selected-matches.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/demo/demo-actions.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/demo/demo-analyze-date.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/demo/demo-comment-input.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/demo/demo-date.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/demo/demo-duration.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/demo/demo-field.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/demo/demo-information.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/demo/demo-loader.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/demo/demo-map.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/demo/demo-match-status.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/demo/demo-name-input.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/demo/demo-reducer.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/demo/demo-source.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/demo/demo-tags.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/demo/demo-with-valve-match.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/demo/demo-without-valve-match.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/demo/demo.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/demo/next-demo-link.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/demo/previous-demo-link.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/demo/reveal-demo-in-explorer-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/demo/see-match-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/demo/use-current-demo.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/demo/use-demo-state.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/demo/use-is-demo-in-database.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/demo/use-selected-player.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/demo/watch-demo-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/error-boundary.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/renderer.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/router.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/routes-paths.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/web-socket-client.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/store/reducers.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/store/store.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/store/use-dispatch.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/store/use-selector.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/keyboard/keyboard-shortcut.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/keyboard/keyboard.ts",
];

/// Returns the number of upstream source files ported by this shard.
pub const fn ported_source_count() -> usize {
    PORTED_SOURCE_FILES.len()
}
