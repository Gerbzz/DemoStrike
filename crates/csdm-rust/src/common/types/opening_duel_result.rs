// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/opening-duel-result.ts
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum OpeningDuelResult {
    #[serde(rename = "won")]
    Won,
    #[serde(rename = "lost")]
    Lost,
}
