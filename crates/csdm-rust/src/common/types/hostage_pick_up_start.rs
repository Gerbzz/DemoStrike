// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/hostage-pick-up-start.ts
use serde::{Deserialize, Serialize};

use super::base_event::BaseEvent;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HostagePickUpStart {
    #[serde(flatten)]
    pub base: BaseEvent,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub player_steam_id: String,
    pub is_player_controlling_bot: bool,
    pub hostage_entity_id: i32,
}
