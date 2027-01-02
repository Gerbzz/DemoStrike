// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/search/players-filter.ts
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayersFilter {
    pub steam_id_or_name: String,
    pub ignored_steam_ids: Vec<String>,
}
