// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/analysis-status-filter.ts
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AnalysisStatusFilter {
    #[serde(rename = "all")]
    All,
    #[serde(rename = "not-in-database")]
    NotInDatabase,
    #[serde(rename = "pending")]
    Pending,
    #[serde(rename = "in-progress")]
    InProgress,
    #[serde(rename = "in-database")]
    InDatabase,
    #[serde(rename = "error")]
    Error,
}
