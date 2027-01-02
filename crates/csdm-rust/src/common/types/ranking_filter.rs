// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/ranking-filter.ts
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RankingFilter {
    #[serde(rename = "all")]
    All,
    #[serde(rename = "ranked")]
    Ranked,
    #[serde(rename = "unranked")]
    Unranked,
}
