// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/search/player-result.ts
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerResult {
    pub steam_id: String,
    pub name: String,
}
