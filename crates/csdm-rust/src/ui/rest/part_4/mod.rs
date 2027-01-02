//! Pure-Rust port of shard `ui_rest_part_4` (69 source files across
//! `ui/bootstrap`, `ui/teams`, `ui/cameras`, `ui/styles`, and `ui/comment`).
//!
//! All submodules use `super::` relative imports only and depend exclusively on
//! `std`, `serde`, `serde_json`, `thiserror`, and `chrono`.

pub mod bootstrap;
pub mod cameras;
pub mod comment;
pub mod styles;
pub mod teams;
pub mod types;

#[cfg(test)]
mod tests;

pub use bootstrap::*;
pub use cameras::*;
pub use comment::*;
pub use styles::*;
pub use teams::*;
pub use types::*;

/// Exact manifest list of all 69 upstream TypeScript/TSX files ported in `ui_rest_part_4`.
pub const PORTED_SOURCE_FILES: &[&str] = &[
    "rust-candidate/upstream/cs-demo-manager/src/ui/bootstrap/app-content.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/bootstrap/app-loader.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/bootstrap/app-wrapper.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/bootstrap/app.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/bootstrap/arguments-provider.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/bootstrap/bootstrap-actions.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/bootstrap/bootstrap-reducer.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/bootstrap/connect-database/connect-database.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/bootstrap/connect-database/help-link.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/bootstrap/database-loader.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/bootstrap/database-status.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/bootstrap/drop-zone.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/bootstrap/initial-route-redirector.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/bootstrap/loading-error.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/bootstrap/loading.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/bootstrap/locale-provider.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/bootstrap/navigation-listener.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/bootstrap/root.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/bootstrap/settings-provider.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/bootstrap/use-argument.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/bootstrap/use-arguments-context.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/bootstrap/use-bootstrap-state.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/bootstrap/use-database-status.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/bootstrap/use-register-web-socket-listeners.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/bootstrap/web-socket-listeners/use-register-analyses-listeners.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/bootstrap/web-socket-listeners/use-register-ban-listeners.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/bootstrap/web-socket-listeners/use-register-counter-strike-listeners.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/bootstrap/web-socket-listeners/use-register-downloads-listeners.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/bootstrap/web-socket-listeners/use-register-game-video-sequence-listener.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/bootstrap/web-socket-listeners/use-register-settings-listeners.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/bootstrap/web-socket-listeners/use-register-video-queue-listeners.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/bootstrap/web-socket-provider.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/teams/action-bar/fuzzy-search-text-input.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/teams/action-bar/refresh-teams-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/teams/action-bar/team-details-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/teams/action-bar/teams-columns-visibility.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/teams/action-bar/teams-filter-dropdown.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/teams/no-teams.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/teams/table/selected-team-count.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/teams/table/team-context-menu.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/teams/table/team-count.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/teams/table/teams-table-context.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/teams/table/teams-table-provider.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/teams/table/teams-table-status-bar.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/teams/table/use-teams-columns.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/teams/table/use-teams-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/teams/teams-action-bar.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/teams/teams-actions.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/teams/teams-reducer.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/teams/teams-table.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/teams/teams.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/teams/use-active-teams-filters.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/teams/use-fetch-teams.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/teams/use-fuzzy-search-text.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/teams/use-selected-team-names.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/teams/use-teams-state.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/teams/use-teams-status.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/teams/use-teams.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/cameras/cameras-actions.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/cameras/cameras-reducer.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/cameras/use-cameras-state.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/cameras/use-cameras.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/cameras/use-get-camera-image-src.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/styles/get-player-color-border-class-name.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/styles/get-team-color.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/styles/get-team-score-class-name.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/styles/tw.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/comment/comment-actions.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/comment/use-update-comment.tsx",
];

/// Returns the number of upstream source files ported by this shard.
pub const fn ported_source_count() -> usize {
    PORTED_SOURCE_FILES.len()
}
