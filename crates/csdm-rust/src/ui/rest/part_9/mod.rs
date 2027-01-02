//! Pure-Rust port of `cs-demo-manager/src/ui/downloads/**` (Wave 3 shard `ui_rest_part_9`, 120 files).

pub mod actions;
pub mod components;
pub mod errors;
pub mod faceit;
pub mod five_eplay;
pub mod pending;
pub mod renown;
pub mod store;
pub mod types;
pub mod valve;

#[cfg(test)]
mod tests;

pub use actions::*;
pub use components::*;
pub use errors::*;
pub use faceit::*;
pub use five_eplay::*;
pub use pending::*;
pub use renown::*;
pub use store::*;
pub use types::*;
pub use valve::*;

/// Exact manifest of all 120 upstream TypeScript/TSX source files ported into `ui::rest::part_9`.
pub const PORTED_SOURCE_FILES: &[&str] = &[
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/dowload-required-tooltip.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/download-demo-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/download-demo-from-share-code-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/download-demos-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/downloads-actions.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/downloads-folder-required.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/downloads-reducer.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/downloads.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/faceit/action-bar.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/faceit/avatar-cell.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/faceit/current-match.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/faceit/faceit-actions.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/faceit/faceit-reducer.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/faceit/faceit-scoreboard-context-menu.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/faceit/last-matches-loader.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/faceit/last-matches.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/faceit/match.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/faceit/no-faceit-account.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/faceit/scoreboard.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/faceit/sidebar.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/faceit/use-current-faceit-account.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/faceit/use-current-match.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/faceit/use-faceit-accounts.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/faceit/use-faceit-matches.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/faceit/use-faceit-scoreboard-columns.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/faceit/use-faceit-state.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/faceit/use-faceit-status.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/faceit/use-fetch-last-faceit-matches.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/faceit/use-selected-match-id.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/faceit/use-update-current-faceit-account.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/five-eplay/5eplay-action-bar.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/five-eplay/5eplay-actions.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/five-eplay/5eplay-avatar-cell.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/five-eplay/5eplay-current-match.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/five-eplay/5eplay-download-sidebar.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/five-eplay/5eplay-last-matches-loader.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/five-eplay/5eplay-last-matches.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/five-eplay/5eplay-match.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/five-eplay/5eplay-reducer.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/five-eplay/5eplay-scoreboard-context-menu.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/five-eplay/5eplay-scoreboard.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/five-eplay/five-eplay-account-instructions.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/five-eplay/no-5eplay-account.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/five-eplay/use-5eplay-accounts.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/five-eplay/use-5eplay-scoreboard-columns.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/five-eplay/use-5eplay-state.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/five-eplay/use-current-5eplay-account.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/five-eplay/use-current-5eplay-match.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/five-eplay/use-fetch-last-5eplay-matches.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/five-eplay/use-update-current-5eplay-account.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/match-result.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/pending-downloads-link.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/pending/action-bar.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/pending/download-actions.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/pending/download-entry.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/pending/pending-actions.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/pending/pending-downloads-list.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/pending/pending-downloads-reducer.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/pending/pending-downloads.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/pending/remove-download-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/pending/remove-downloads-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/pending/use-download-progress.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/pending/use-download-status.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/pending/use-downloads.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/pending/use-pending-download-count.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/pending/use-pending-downloads-state.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/renown/action-bar.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/renown/avatar-cell.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/renown/current-match.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/renown/last-matches-loader.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/renown/last-matches.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/renown/match.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/renown/no-renown-account.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/renown/renown-actions.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/renown/renown-reducer.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/renown/renown-scoreboard-context-menu.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/renown/scoreboard.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/renown/sidebar.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/renown/use-current-match.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/renown/use-current-renown-account.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/renown/use-fetch-last-renown-matches.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/renown/use-renown-accounts.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/renown/use-renown-matches.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/renown/use-renown-scoreboard-columns.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/renown/use-renown-state.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/renown/use-renown-status.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/renown/use-selected-match-id.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/renown/use-update-current-renown-account.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/reveal-demo-in-explorer-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/reveal-download-folder-in-explorer-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/see-demo-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/sidebar/match-date.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/sidebar/match-download-status.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/sidebar/match-entry.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/sidebar/match-result-text.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/sidebar/match-score.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/use-downloads-state.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/use-get-boiler-error-message-from-error-code.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/use-get-downloaded-demo-path.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/valve/action-bar.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/valve/current-match.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/valve/download-demo-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/valve/fetch-matches-confirmation.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/valve/fetch-matches-error.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/valve/last-matches-loader.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/valve/last-matches.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/valve/no-matches-found.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/valve/sidebar.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/valve/use-current-steamid.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/valve/use-error-code.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/valve/use-matches.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/valve/use-selected-match-id.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/valve/use-selected-match.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/valve/use-selected-player.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/valve/use-selected-steam-id.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/valve/use-status.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/valve/use-valve-state.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/valve/valve-actions.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/valve/valve-reducer.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/downloads/watch-demo-button.tsx",
];
