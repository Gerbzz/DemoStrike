// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/bomb-planted.ts
use serde::{Deserialize, Serialize};

use super::base_event::BaseEvent;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BombPlanted {
    #[serde(flatten)]
    pub base: BaseEvent,
    pub site: String,
    pub planter_steam_id: String,
    pub planter_name: String,
    pub is_planter_controlling_bot: bool,
    pub x: f64,
    pub y: f64,
    pub z: f64,
}
