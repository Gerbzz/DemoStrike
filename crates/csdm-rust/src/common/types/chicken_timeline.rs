// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/chicken-timeline.ts
use serde::{Deserialize, Serialize};

use super::timeline_position::TimelinePosition;

/// Positions of a chicken during a round sorted by tick.
/// A position is stored only when it changes; the last one is when the chicken disappeared or when the round ended.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChickenTimeline {
    pub positions: Vec<TimelinePosition>,
}
