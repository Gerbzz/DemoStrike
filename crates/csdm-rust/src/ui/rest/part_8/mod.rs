//! Pure-Rust port of shard `ui_rest_part_8` (all 113 upstream files under `ui/icons/`).
//!
//! All submodules use `super::` relative imports only and depend exclusively on
//! `std`, `serde`, `serde_json`, `thiserror`, and `chrono`.

pub mod general_icons_a;
pub mod general_icons_b;
pub mod registry;
pub mod round_end_reason_icon;
pub mod types;
pub mod weapon_icons_a;
pub mod weapon_icons_b;

#[cfg(test)]
mod tests;

pub use general_icons_a::*;
pub use general_icons_b::*;
pub use registry::*;
pub use round_end_reason_icon::*;
pub use types::*;
pub use weapon_icons_a::*;
pub use weapon_icons_b::*;

/// Exact manifest list of all 113 upstream TypeScript/TSX files ported in `ui_rest_part_8`.
pub const PORTED_SOURCE_FILES: &[&str] = &[
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/airborne-kill-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/armor-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/armor-with-helmet-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/arrow-down-long-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/arrow-up-long-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/bars-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/blind-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/calendar-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/check-circle-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/check-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/chevron-down-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/clock-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/cogs-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/comment-dots-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/counter-terrorist-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/cross-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/database-search-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/dem-file-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/download-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/drag-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/elimination-headshot-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/elimination-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/ellipsis-vertical-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/eraser-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/exclamation-triangle-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/expired-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/explosion-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/file-corrupted-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/flag-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/flashbang-assist-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/focus-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/folder-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/headshot-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/hostage-rescued-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/jump-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/left-arrow-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/map-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/maximize-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/minimize-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/noscope-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/pause-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/pencil-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/pending-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/penetrate-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/play-circle-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/play-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/player-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/question-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/revenge-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/right-arrow-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/round-end-reason-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/shield-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/sound-cross.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/sound-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/star-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/step-backward-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/step-forward-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/sync-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/tag-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/team-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/terrorist-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/through-smoke-kill-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/times-circle.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/update-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/user-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/video-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/weapons/ak47-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/weapons/aug-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/weapons/awp-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/weapons/bizon-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/weapons/bomb-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/weapons/cz75a-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/weapons/deagle-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/weapons/decoy-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/weapons/defuser-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/weapons/dual-elite-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/weapons/famas-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/weapons/five-seven-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/weapons/flashbang-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/weapons/g3sg1-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/weapons/galilar-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/weapons/glock-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/weapons/he-grenade-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/weapons/helmet-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/weapons/incendiary-grenade-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/weapons/kevlar-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/weapons/knife-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/weapons/m249-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/weapons/m4a1-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/weapons/m4a4-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/weapons/mac10-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/weapons/mag7-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/weapons/molotov-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/weapons/mp5sd-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/weapons/mp7-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/weapons/mp9-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/weapons/negev-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/weapons/nova-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/weapons/p2000-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/weapons/p250-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/weapons/p90-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/weapons/revolver-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/weapons/sawed-off-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/weapons/scar20-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/weapons/sg553-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/weapons/smoke-grenade-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/weapons/ssg08-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/weapons/tec9-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/weapons/ump45-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/weapons/usps-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/weapons/world-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/weapons/xm1014-icon.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/icons/weapons/zeus-icon.tsx",
];

/// Returns the number of upstream source files ported by this shard.
pub const fn ported_source_count() -> usize {
    PORTED_SOURCE_FILES.len()
}
