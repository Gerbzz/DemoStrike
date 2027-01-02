//! Pure-Rust port of `src/ui/components/` (shard `ui_components_part_1`, 93 source files).
//!
//! All submodules use `super::` relative imports only and depend exclusively on
//! `std`, `serde`, `serde_json`, `thiserror`, and `chrono`.

pub mod buttons;
pub mod context_menu;
pub mod context_menu_items;
pub mod date_picker;
pub mod dialogs;
pub mod layout;
pub mod types;

#[cfg(test)]
mod tests;

pub use buttons::*;
pub use context_menu::*;
pub use context_menu_items::*;
pub use date_picker::*;
pub use dialogs::*;
pub use layout::*;
pub use types::*;

/// Exact manifest list of all 93 upstream TypeScript/TSX files ported in `ui_components_part_1`.
pub const PORTED_SOURCE_FILES: &[&str] = &[
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/action-bar.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/avatar.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/buttons/analyze-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/buttons/apply-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/buttons/button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/buttons/cancel-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/buttons/change-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/buttons/close-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/buttons/confirm-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/buttons/copy-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/buttons/copy-demo-link-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/buttons/copy-share-code-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/buttons/copy-steamid-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/buttons/delete-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/buttons/details-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/buttons/export-html-element-as-image-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/buttons/install-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/buttons/open-link-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/buttons/refresh-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/buttons/remove-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/buttons/reset-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/buttons/retry-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/buttons/reveal-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/buttons/reveal-demo-in-explorer-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/buttons/reveal-file-in-explorer-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/buttons/reveal-folder-in-explorer-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/buttons/reveal-log-file-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/buttons/save-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/buttons/see-demo-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/buttons/see-match-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/buttons/spinnable-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/buttons/update-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/buttons/watch-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/buttons/xlsx-export-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/card.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/collapse-panel/collapse-panel.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/content.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/context-menu-item.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/context-menu-provider.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/context-menu.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/add-to-video-sequences-item.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/analyze-item.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/change-matches-type-item.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/change-source-item.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/comment-item.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/copy-checksums-item.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/copy-filepath-item.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/copy-item.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/copy-name-item.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/copy-sharecode-item.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/copy-steamid-item.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/delete-item.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/details-item.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/export-chat-messages-item.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/export-matches-item.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/export-matches-to-json-item.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/export-players-voice-item.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/export-to-xlsx-item.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/ignore-steam-account-ban-item.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/navigate-to-demo-item.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/navigate-to-match-item.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/navigate-to-matches-demo-item.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/navigate-to-player-item.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/navigate-to-team-item.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/open-faceit-profile-item.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/open-leetify-profile-item.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/open-renown-profile-item.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/open-steam-profile-item.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/pin-player-item.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/rename-item.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/reveal-demo-in-explorer-item.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/reveal-file-in-explorer-item.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/see-player-profile-item.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/show-player-matches-item.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/tags-item.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/update-match-demo-location-item.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/update-name-item.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/watch-item.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/watch-player-as-suspect-item.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/watch-player-highlights-item.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/watch-player-item.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/watch-player-lowlights-item.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/watch-player-rounds-item.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/separator.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/sub-context-menu.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/use-context-menu.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/date-picker.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/dialogs/analyze-demos-dialog.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/dialogs/change-demos-source-dialog.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/dialogs/counter-strike-running-dialog.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/dialogs/delete-demos-dialog.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/dialogs/delete-matches-dialog.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/dialogs/demo-not-found-dialog.tsx",
];

/// Returns the number of upstream source files ported by this shard.
pub const fn ported_source_count() -> usize {
    PORTED_SOURCE_FILES.len()
}
