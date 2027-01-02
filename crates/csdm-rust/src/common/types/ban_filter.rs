// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/ban-filter.ts
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BanFilter {
    #[serde(rename = "none")]
    None,
    #[serde(rename = "vacBanned")]
    VacBanned,
    #[serde(rename = "gameBanned")]
    GameBanned,
    #[serde(rename = "communityBanned")]
    CommunityBanned,
}
