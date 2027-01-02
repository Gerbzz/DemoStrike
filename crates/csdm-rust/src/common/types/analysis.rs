// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/analysis.ts
use serde::{Deserialize, Serialize};

use super::analysis_status::AnalysisStatus;
use super::counter_strike::DemoSource;
use super::external_types::ErrorCode;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Analysis {
    pub demo_path: String,
    pub demo_checksum: String,
    pub map_name: String,
    pub source: DemoSource,
    pub added_at: String,
    pub status: AnalysisStatus,
    pub output: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error_code: Option<ErrorCode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub analyze_positions: Option<bool>,
}
