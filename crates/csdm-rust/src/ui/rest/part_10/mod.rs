//! Pure-Rust port of `src/ui/settings/` (shard `ui_rest_part_10`, 188 source files).
//!
//! All submodules use `super::` relative imports only and depend exclusively on
//! `std`, `serde`, `serde_json`, `thiserror`, and `chrono`.

pub mod about;
pub mod analyze;
pub mod bans;
pub mod cameras;
pub mod core;
pub mod database;
pub mod downloads;
pub mod folders;
pub mod integrations;
pub mod maps;
pub mod playback;
pub mod shared;
pub mod tags;
pub mod types;
pub mod ui_settings;
pub mod video;

#[cfg(test)]
mod tests;

pub use about::*;
pub use analyze::*;
pub use bans::*;
pub use cameras::*;
pub use core::*;
pub use database::*;
pub use downloads::*;
pub use folders::*;
pub use integrations::*;
pub use maps::*;
pub use playback::*;
pub use shared::*;
pub use tags::*;
pub use types::*;
pub use ui_settings::*;
pub use video::*;

/// Exact manifest list of all 188 upstream TypeScript/TSX files ported in `ui_rest_part_10`.
pub const PORTED_SOURCE_FILES: &[&str] = &[
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/about/about.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/about/clear-logs-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/about/reset-settings-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/about/reveal-counter-strike-log-file-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/about/see-changelog-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/analyze/analyze-settings.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/analyze/ignore-ban-before-first-seen.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/analyze/max-concurrent-analyses-select.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/analyze/toggle-analyze-positions.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/analyze/toggle-compute-time-to-damage.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/analyze/use-analyze-settings.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/bans/add-ignored-steam-account-dialog.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/bans/ban-settings.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/bans/ignored-steam-accounts.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/bans/use-ban-settings.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/bans/use-ignored-steam-account.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/cameras/add-camera-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/cameras/add-camera-dialog.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/cameras/camera-entry.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/cameras/cameras-game-input.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/cameras/cameras-map-input.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/cameras/cameras-settings.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/cameras/cameras.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/cameras/delete-camera-dialog.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/cameras/edit-camera-dialog.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/cameras/form/camera-color-input.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/cameras/form/camera-coordinates-input-number.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/cameras/form/camera-form-provider.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/cameras/form/camera-form.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/cameras/form/camera-preview-input.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/cameras/form/coordinate-x-input.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/cameras/form/coordinate-y-input.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/cameras/form/coordinate-z-input.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/cameras/form/extract-coordinates-from-setpos-command.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/cameras/form/name-input.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/cameras/form/pitch-input.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/cameras/form/use-camera-form-field.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/cameras/form/use-camera-form.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/cameras/form/yaw-input.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/close-settings-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/database/database-mode-option-cards.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/database/database-settings.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/database/database-size.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/database/database.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/database/delete-embedded-database-data-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/database/disconnect-database-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/database/import-v2-data-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/database/optimize-database-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/database/reset-database-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/database/use-database-settings.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/downloads/5eplay-settings.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/downloads/account-avatar.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/downloads/analyze-downloaded-demos.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/downloads/auto-download-third-party-demos-background.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/downloads/auto-download-third-party-demos.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/downloads/download-folder-path.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/downloads/download-view.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/downloads/faceit-downloads-warning.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/downloads/faceit-settings.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/downloads/renown-settings.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/downloads/third-party-accounts.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/downloads/third-party-settings.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/downloads/use-add-5eplay-account.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/downloads/use-add-faceit-account.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/downloads/use-add-renown-account.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/downloads/use-download-folder-path-or-throw-error.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/downloads/use-download-folder-path.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/downloads/use-show-download-folder-dialog.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/downloads/valve-settings.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/folders/add-folder-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/folders/demo-archive-extraction-settings.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/folders/folder-actions.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/folders/folder-row.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/folders/folders-list.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/folders/folders-settings.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/folders/include-sub-folders-switch.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/folders/remove-folder-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/folders/use-add-folder.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/folders/use-current-demo-folder.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/folders/use-demos-settings.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/folders/use-folders.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/folders/use-toggle-folder-sub-folders-inclusion.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/integrations/faceit-api-key.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/integrations/integrations-settings.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/integrations/steam-api-key.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/maps/add-map-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/maps/add-map-dialog.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/maps/delete-map-dialog.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/maps/edit-map-dialog.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/maps/map-dialog/coordinate-x-input.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/maps/map-dialog/coordinate-y-input.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/maps/map-dialog/lower-radar-input.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/maps/map-dialog/map-form-dialog.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/maps/map-dialog/map-form-provider.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/maps/map-dialog/name-input.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/maps/map-dialog/radar-input.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/maps/map-dialog/scale-input.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/maps/map-dialog/threshold-z-input.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/maps/map-dialog/thumbnail-input.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/maps/map-dialog/use-map-form-field.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/maps/map-dialog/use-map-form.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/maps/map-entry.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/maps/maps-settings.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/maps/maps.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/maps/reset-default-maps-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/playback/cs2-highlights-warning.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/playback/cs2-location.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/playback/cs2-plugin-select.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/playback/csgo-location.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/playback/custom-highlights.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/playback/custom-lowlights.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/playback/executable-location.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/playback/follow-symbolic-links.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/playback/game-display-mode.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/playback/game-height.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/playback/game-width.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/playback/highlights-include-damages.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/playback/highlights-watch-after-kill-delay.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/playback/highlights-watch-before-kill-delay.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/playback/launch-parameters.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/playback/lowlights-include-damages.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/playback/lowlights-watch-after-kill-delay.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/playback/lowlights-watch-before-kill-delay.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/playback/playback-settings.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/playback/player-voices.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/playback/steam-runtime-script-location.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/playback/use-hlae.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/playback/use-playback-settings.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/playback/watch-before-kill-delay.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/playback/watch-round-after-delay.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/playback/watch-round-before-delay.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/playback/watch-round-wait-round-end.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/settings-actions.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/settings-category-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/settings-category.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/settings-entry.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/settings-overlay-provider.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/settings-overlay.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/settings-reducer.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/settings-tabs.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/settings-view.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/settings.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/shared/game-height-input.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/shared/game-width-input.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/tags/add-tag.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/tags/tag-entry.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/tags/tags-settings.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/tags/use-get-tag-error-message-from-error.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/ui/date-format-input.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/ui/date-timezone-input.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/ui/enable-hardware-acceleration.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/ui/initial-page-select.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/ui/language-select.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/ui/redirect-demo-to-match.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/ui/reset-tables-state.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/ui/system-startup-behavior.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/ui/theme-select.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/ui/ui-settings.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/ui/use-locale.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/ui/use-theme-name.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/ui/use-ui-settings.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/use-demos-settings.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/use-matches-settings.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/use-pinned-player-steamid.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/use-player-profile-settings.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/use-players-settings.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/use-settings-overlay.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/use-settings.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/use-team-profile-settings.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/use-teams-settings.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/use-update-settings.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/video/ffmpeg/ffmpeg-location.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/video/ffmpeg/use-ffmpeg-settings.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/video/hlae/hlae-config-folder-path.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/video/hlae/hlae-location.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/video/hlae/use-hlae-settings.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/video/recording/default-video-recording-settings.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/video/recording/recording-assists.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/video/recording/recording-audio.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/video/recording/recording-death-notices-duration.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/video/recording/recording-game-height.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/video/recording/recording-game-width.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/video/recording/recording-keep-raw-files-on-game-error.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/video/recording/recording-player-voices.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/video/recording/recording-show-only-death-notices.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/video/recording/recording-x-ray.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/video/use-video-settings.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/settings/video/video-settings.tsx",
];

/// Returns the number of upstream source files ported by this shard.
pub const fn ported_source_count() -> usize {
    PORTED_SOURCE_FILES.len()
}
