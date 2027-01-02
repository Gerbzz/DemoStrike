// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/bomb-defuse-start.ts
use serde::{Deserialize, Serialize};

use super::base_event::BaseEvent;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BombDefuseStart {
    #[serde(flatten)]
    pub base: BaseEvent,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub defuser_steam_id: String,
    pub defuser_name: String,
    pub is_defuser_controlling_bot: bool,
}
