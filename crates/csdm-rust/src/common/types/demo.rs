// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/demo.ts
use serde::{Deserialize, Serialize};

use super::counter_strike::{DemoSource, DemoType, Game};
use super::valve_match::ValveMatch;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Demo {
    pub checksum: String,
    pub game: Game,
    pub file_path: String,
    pub name: String,
    pub source: DemoSource,
    #[serde(rename = "type")]
    pub demo_type: DemoType,
    pub date: String,
    pub network_protocol: i32,
    /// CS2 only.
    pub build_number: i32,
    pub server_name: String,
    pub client_name: String,
    pub tick_count: i64,
    pub tickrate: f64,
    pub frame_rate: f64,
    pub duration: f64,
    pub map_name: String,
    pub comment: String,
    pub share_code: String,
    pub tag_ids: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub valve_match: Option<ValveMatch>,
    pub analyze_date: Option<String>,
}
