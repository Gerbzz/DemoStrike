// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/search/search-filter.ts
use serde::{Deserialize, Serialize};

use super::super::counter_strike::{DemoSource, WeaponName};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchFilter {
    pub steam_ids: Vec<String>,
    pub victim_steam_ids: Vec<String>,
    pub map_names: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_date: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,
    pub demo_sources: Vec<DemoSource>,
    pub weapon_names: Vec<WeaponName>,
    pub round_tag_ids: Vec<String>,
    pub match_tag_ids: Vec<String>,
}
