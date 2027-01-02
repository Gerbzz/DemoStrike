// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/hostage-picked-up.ts
use serde::{Deserialize, Serialize};

use super::base_event::BaseEvent;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HostagePickedUp {
    #[serde(flatten)]
    pub base: BaseEvent,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub hostage_entity_id: i32,
    pub player_steam_id: String,
    pub is_player_controlling_bot: bool,
}
