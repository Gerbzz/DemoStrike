// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/timeline-position.ts
use serde::{Deserialize, Serialize};

/// Position of an entity (grenade, chicken...) stored only when it changes.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TimelinePosition {
    pub tick: i64,
    pub x: f64,
    pub y: f64,
    pub z: f64,
}
