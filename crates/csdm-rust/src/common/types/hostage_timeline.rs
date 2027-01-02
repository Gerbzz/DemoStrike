// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/hostage-timeline.ts
use serde::{Deserialize, Serialize};

use super::counter_strike::HostageState;
use super::timeline_position::TimelinePosition;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HostageTimelineState {
    pub tick: i64,
    pub state: HostageState,
}

/// Positions and states of a hostage during a round sorted by tick; they are stored only when they change.
/// The last position is when the hostage disappeared or when the round ended.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HostageTimeline {
    pub positions: Vec<TimelinePosition>,
    pub states: Vec<HostageTimelineState>,
}
