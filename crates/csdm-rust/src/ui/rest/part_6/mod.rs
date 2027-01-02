//! Pure-Rust port of `src/ui/hooks/`, `src/ui/left-bar/`, and `src/ui/shared/`
//! (shard `ui_rest_part_6`, 69 upstream TypeScript/TSX files).
//!
//! All submodules use `super::` relative imports only and depend exclusively on
//! `std`, `serde`, `serde_json`, `thiserror`, and `chrono`.

pub mod hooks_actions;
pub mod hooks_canvas;
pub mod hooks_chart;
pub mod hooks_format;
pub mod hooks_navigation;
pub mod left_bar;
pub mod shared;
pub mod types;

#[cfg(test)]
mod tests;

pub use hooks_actions::*;
pub use hooks_canvas::*;
pub use hooks_chart::*;
pub use hooks_format::*;
pub use hooks_navigation::*;
pub use left_bar::*;
pub use shared::*;
pub use types::*;

/// Exact manifest list of all 69 upstream TypeScript/TSX files ported in `ui_rest_part_6`.
pub const PORTED_SOURCE_FILES: &[&str] = &[
    "rust-candidate/upstream/cs-demo-manager/src/ui/hooks/chart/use-match-result-pie.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/hooks/chart/use-team-side-pie.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/hooks/drawing/use-draw-player-death.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/hooks/navigation/use-navigate-to-match-player.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/hooks/use-add-demos-to-analyses.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/hooks/use-block-navigation.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/hooks/use-boolean-to-human.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/hooks/use-chart.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/hooks/use-charts-colors.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/hooks/use-clipboard.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/hooks/use-counter-strike.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/hooks/use-css-variable-value.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/hooks/use-export-match-chat-messages.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/hooks/use-focus-last-active-element.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/hooks/use-format-date.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/hooks/use-format-money.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/hooks/use-format-time-to-damage.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/hooks/use-game-options.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/hooks/use-get-game-mode-translation.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/hooks/use-get-rank-name.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/hooks/use-get-rank-tier-name.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/hooks/use-interactive-map-canvas.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/hooks/use-is-cs-running.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/hooks/use-map-canvas.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/hooks/use-navigate-to-demo.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/hooks/use-navigate-to-match.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/hooks/use-navigate-to-player.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/hooks/use-navigate-to-team.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/hooks/use-outside-click.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/hooks/use-path-exists.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/hooks/use-process-demos-to-analyze.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/hooks/use-seconds-to-formatted-minutes.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/hooks/use-translate-economy-ban.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/hooks/use-translate-team-number.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/hooks/use-unix-timestamp-to-humanized-date.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/hooks/use-update-demo-location.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/hooks/use-web-socket-client.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/left-bar/analyses-link.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/left-bar/bans-link.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/left-bar/demos-link.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/left-bar/downloads-link.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/left-bar/left-bar-badge.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/left-bar/left-bar-link.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/left-bar/left-bar-tooltip.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/left-bar/left-bar.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/left-bar/matches-link.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/left-bar/pending-analyses-badge.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/left-bar/pending-downloads-badge.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/left-bar/pending-videos-badge.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/left-bar/pinned-player-link.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/left-bar/players-link.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/left-bar/search-link.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/left-bar/settings-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/left-bar/teams-link.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/left-bar/video-queue-link.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/shared/build-player-steam-profile-url.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/shared/colors.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/shared/element-ids.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/shared/format-milliseconds-to-timer.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/shared/get-css-variable-value.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/shared/get-game-name.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/shared/get-playback-error-from-error-code.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/shared/get-player-initials.test.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/shared/get-player-initials.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/shared/get-premier-rank-tier.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/shared/heatmap-renderer.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/shared/inert.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/shared/load-image-from-file-path.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/shared/resize-image.ts",
];

/// Returns the number of upstream source files ported by this shard.
pub const fn ported_source_count() -> usize {
    PORTED_SOURCE_FILES.len()
}
