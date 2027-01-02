// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/heatmap-time-range.ts
use serde::{Deserialize, Serialize};

/// Round time window used to filter heatmap points, in seconds relative to the end of the freeze time.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HeatmapTimeRange {
    pub start_seconds: f64,
    /// `None` => until the end of the round.
    pub end_seconds: Option<f64>,
}
