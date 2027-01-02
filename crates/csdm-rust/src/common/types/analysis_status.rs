// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/analysis-status.ts
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AnalysisStatus {
    #[serde(rename = "pending")]
    Pending,
    #[serde(rename = "analyzing")]
    Analyzing,
    #[serde(rename = "analyze-error")]
    AnalyzeError,
    #[serde(rename = "analyze-success")]
    AnalyzeSuccess,
    #[serde(rename = "inserting-match")]
    Inserting,
    #[serde(rename = "insert-error")]
    InsertError,
    #[serde(rename = "insert-success")]
    InsertSuccess,
}
