// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/tri-state-filter.ts
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TriStateFilter {
    #[serde(rename = "all")]
    All,
    #[serde(rename = "yes")]
    Yes,
    #[serde(rename = "no")]
    No,
}
