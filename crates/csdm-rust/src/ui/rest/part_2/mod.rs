//! Pure-Rust port of `ui/demos`, `ui/title-bar`, `ui/maps`, and `ui/changelog`
//! (shard `ui_rest_part_2`, 68 source files).
//!
//! All submodules use `super::` relative imports only and depend exclusively on
//! `std`, `serde`, `serde_json`, `thiserror`, and `chrono`.

pub mod changelog;
pub mod demos_action_bar;
pub mod demos_state;
pub mod demos_table;
pub mod maps;
pub mod title_bar;
pub mod types;

#[cfg(test)]
mod tests;

pub use changelog::*;
pub use demos_action_bar::*;
pub use demos_state::*;
pub use demos_table::*;
pub use maps::*;
pub use title_bar::*;
pub use types::*;

/// Exact manifest list of all 68 upstream TypeScript/TSX files ported in `ui_rest_part_2`.
pub const PORTED_SOURCE_FILES: &[&str] = &[
    "rust-candidate/upstream/cs-demo-manager/src/ui/demos/action-bar/action-bar.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/demos/action-bar/analyze-demos-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/demos/action-bar/analyze-not-analyzed-demos-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/demos/action-bar/demo-details-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/demos/action-bar/demos-filter-dropdown.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/demos/action-bar/fuzzy-search-text-input.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/demos/action-bar/refresh-demos-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/demos/action-bar/reveal-demos-in-explorer-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/demos/action-bar/watch-demo-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/demos/current-folder-select.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/demos/demos-actions.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/demos/demos-reducer.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/demos/demos.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/demos/table/demo-comment-widget.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/demos/table/demo-context-menu.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/demos/table/demo-status-cell.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/demos/table/demos-columns-visibility.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/demos/table/demos-count.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/demos/table/demos-table-context.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/demos/table/demos-table-provider.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/demos/table/demos-table-status-bar.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/demos/table/demos-table.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/demos/table/export-demos-items.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/demos/table/loading-demos-message.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/demos/table/no-demos.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/demos/table/rename-demo-dialog.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/demos/table/selected-demo-count.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/demos/table/tags-dialog.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/demos/table/update-demos-type-item.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/demos/table/use-demos-columns.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/demos/table/use-demos-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/demos/use-active-demos-filters.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/demos/use-demo-sources.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/demos/use-demos-loaded.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/demos/use-demos-state.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/demos/use-demos-status.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/demos/use-demos.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/demos/use-fetch-demos.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/demos/use-fuzzy-search-text.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/demos/use-selected-demos-paths.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/demos/use-selected-demos.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/title-bar/history/history-back-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/title-bar/history/history-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/title-bar/history/history-forward-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/title-bar/history/history-navigation.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/title-bar/menu-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/title-bar/title-bar.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/title-bar/update-available-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/title-bar/window-controls/close-control.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/title-bar/window-controls/close-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/title-bar/window-controls/control.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/title-bar/window-controls/maximize-control.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/title-bar/window-controls/maximize-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/title-bar/window-controls/minimize-control.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/title-bar/window-controls/minimize-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/title-bar/window-controls/unmaximize-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/title-bar/window-controls/window-controls.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/maps/get-scaled-coordinate-x.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/maps/get-scaled-coordinate-y.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/maps/maps-actions.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/maps/maps-reducer.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/maps/radar-level.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/maps/use-game-maps.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/maps/use-get-map-radar-src.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/maps/use-get-map-thumbnail-src.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/maps/use-maps-state.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/maps/use-maps.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/changelog/changelog-dialog.tsx",
];
