// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/inferno-timeline.ts
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InfernoConvexHull {
    pub tick: i64,
    /// Points of the 2D convex hull `[x1, y1, x2, y2...]`, empty when the inferno has no active fires.
    pub points: Vec<f64>,
}

/// The position of an inferno never changes, only its convex hull changes when fires ignite or extinguish.
/// A convex hull is stored only when it changes; the last one is when the inferno disappeared.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InfernoTimeline {
    pub unique_id: String,
    pub thrower_steam_id: String,
    pub thrower_name: String,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub convex_hulls: Vec<InfernoConvexHull>,
}
