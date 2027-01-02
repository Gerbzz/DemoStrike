//! Pure-Rust port of `ui/match/video/*` (shard `ui_match_part_3`, 91 files).

pub mod hlae;
pub mod match_timeline;
pub mod sequence_cameras;
pub mod sequence_form;
pub mod sequences;
pub mod types;
pub mod video_settings;

#[cfg(test)]
mod tests;

pub use hlae::*;
pub use match_timeline::*;
pub use sequence_cameras::*;
pub use sequence_form::*;
pub use sequences::*;
pub use types::*;
pub use video_settings::*;

/// Exact manifest list of all 91 upstream source files ported into `part_3`.
pub const PORTED_SOURCE_FILES: &[&str] = &[
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/hlae/use-hlae-state.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/hlae/use-installed-hlae-version.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/hlae/use-is-hlae-enabled.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/hlae/use-is-hlae-installed.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/hlae/use-is-hlae-update-available.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/keep-raw-files-on-game-error-checkbox.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/output-file-name-input.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/output-folder-path.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/player-voices-checkbox.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/record-audio-checkbox.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/recording-output-select.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/recording-output.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/recording-system-select.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/cameras/focus-camera-kill-pov-input.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/cameras/generate-cameras-dialog.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/cameras/generate-cameras-form.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/cameras/manage-custom-cameras-buttons.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/cameras/manage-player-cameras-buttons.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/cameras/sequence-custom-cameras-table.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/cameras/sequence-player-cameras-table.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/copy-steamid-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/edit-sequence-dialog.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/enable-player-voices-checkbox.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/end-tick-input.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/get-sequence-player-color.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/highlight-player-kills-checkbox.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/match-timeline/bomb-defused-item.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/match-timeline/bomb-exploded-item.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/match-timeline/bomb-planted-item.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/match-timeline/camera-item.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/match-timeline/camera-marker.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/match-timeline/custom-camera-item.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/match-timeline/focus-camera-on-event-sub-context-menu.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/match-timeline/kill-item.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/match-timeline/match-timeline.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/match-timeline/round-item.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/match-timeline/select-seconds-dialog.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/match-timeline/tick-context-menu.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/match-timeline/tick.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/match-timeline/time-marker.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/player-name-input.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/players-colors.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/save-sequence-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/sequence-assists-checkbox.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/sequence-cfg-input.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/sequence-death-notices-duration-input.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/sequence-dialog.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/sequence-disk-space.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/sequence-duration.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/sequence-form-provider.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/sequence-form.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/sequence-number-input.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/sequence-player-voices-checkbox.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/sequence-players.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/sequence-record-audio-checkbox.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/sequence-x-ray-checkbox.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/show-only-death-notices-checkbox.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/show-player-kills-checkbox.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/start-tick-input.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/use-sequence-form.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequences-summary.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequences/add-new-sequence-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequences/add-sequence-dialog.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequences/edit-sequences/edit-sequences-settings-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequences/edit-sequences/edit-sequences-settings-dialog.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequences/edit-sequences/player-options/enable-player-voices-checkbox.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequences/edit-sequences/player-options/highlight-player-kills-checkbox.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequences/edit-sequences/player-options/player-name-input.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequences/edit-sequences/player-options/players-options-provider.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequences/edit-sequences/player-options/sequence-players-options.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequences/edit-sequences/player-options/show-player-kills-checkbox.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequences/edit-sequences/player-options/use-players-options.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequences/get-sequences-duration.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequences/player-sequences-options-reducer.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequences/required-disk-space.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequences/sequences-actions.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequences/sequences-disk-space.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequences/sequences-duration.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequences/sequences-reducer.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequences/sequences-timelines/sequence-item.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequences/sequences-timelines/sequences-timeline.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequences/use-compute-require-bytes.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequences/use-current-match-sequences.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequences/use-get-sequences-required-disk-space.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequences/use-sequences-by-demo-file-path.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequences/use-sequences-required-disk-space.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/show-only-death-notices-checkbox.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/software-browse-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/software.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/toggle-true-view.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/match/video/update-demo-location.tsx",
];
