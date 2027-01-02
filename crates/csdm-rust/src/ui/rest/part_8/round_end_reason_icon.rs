// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/icons/round-end-reason-icon.tsx

use super::general_icons_a::{CLOCK_ICON, ELIMINATION_ICON, EXPLOSION_ICON, FLAG_ICON};
use super::types::{
    CompositeIconDescriptor, IconCategory, IconDescriptor, RoundEndReason,
    RoundEndReasonIconRender, RoundIconInput, get_team_color,
};
use super::weapon_icons_a::DEFUSER_ICON;

/// Composite descriptor for `RoundEndReasonIcon`.
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/icons/round-end-reason-icon.tsx
pub const ROUND_END_REASON_ICON_COMPONENT: CompositeIconDescriptor = CompositeIconDescriptor {
    name: "round-end-reason-icon",
    component_name: "RoundEndReasonIcon",
    source_path: "rust-candidate/upstream/cs-demo-manager/src/ui/icons/round-end-reason-icon.tsx",
    category: IconCategory::Composite,
    delegated_icons: &[
        "explosion-icon",
        "weapons/defuser-icon",
        "elimination-icon",
        "clock-icon",
        "flag-icon",
    ],
};

/// Selects the child icon for a given `RoundEndReason`.
///
/// Mirrors `getRoundEndReasonIcon(roundEndReason)` from `round-end-reason-icon.tsx`.
pub const fn get_round_end_reason_icon(
    round_end_reason: RoundEndReason,
) -> Option<&'static IconDescriptor> {
    match round_end_reason {
        RoundEndReason::TargetBombed => Some(&EXPLOSION_ICON),
        RoundEndReason::BombDefused => Some(&DEFUSER_ICON),
        RoundEndReason::CtWin
        | RoundEndReason::TerroristWin
        | RoundEndReason::TerroristsStopped
        | RoundEndReason::TerroristsEscaped => Some(&ELIMINATION_ICON),
        RoundEndReason::TargetSaved => Some(&CLOCK_ICON),
        RoundEndReason::CounterTerroristsSurrender | RoundEndReason::TerroristsSurrender => {
            Some(&FLAG_ICON)
        }
        RoundEndReason::StillInProgress
        | RoundEndReason::VipEscaped
        | RoundEndReason::VipKilled
        | RoundEndReason::CounterTerroristsStoppedEscape
        | RoundEndReason::Draw
        | RoundEndReason::HostagesRescued
        | RoundEndReason::HostagesNotRescued
        | RoundEndReason::TerroristsNotEscaped
        | RoundEndReason::VipNotEscaped
        | RoundEndReason::GameStart
        | RoundEndReason::TerroristsPlanted
        | RoundEndReason::CounterTerroristsReachedHostage => None,
    }
}

/// Renders `RoundEndReasonIcon({ round })` into its wrapper metadata and selected child icon.
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/icons/round-end-reason-icon.tsx
pub const fn render_round_end_reason_icon(round: &RoundIconInput) -> RoundEndReasonIconRender {
    RoundEndReasonIconRender {
        wrapper_class: "w-20",
        color: get_team_color(round.winner_side),
        icon: get_round_end_reason_icon(round.end_reason),
    }
}
