// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/search/map-names-filter.ts
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MapNamesFilter {
    pub name: String,
    pub ignored_names: Vec<String>,
}
