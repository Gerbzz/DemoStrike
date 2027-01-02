// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/bomb-plant-start.ts
use serde::{Deserialize, Serialize};

use super::base_event::BaseEvent;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BombPlantStart {
    #[serde(flatten)]
    pub base: BaseEvent,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub site: String,
    pub planter_steam_id: String,
    pub planter_name: String,
    pub is_planter_controlling_bot: bool,
}
