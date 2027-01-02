// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/bomb-defused.ts
use serde::{Deserialize, Serialize};

use super::base_event::BaseEvent;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BombDefused {
    #[serde(flatten)]
    pub base: BaseEvent,
    pub site: String,
    pub defuser_steam_id: String,
    pub defuser_name: String,
    pub is_defuser_controlling_bot: bool,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub ct_alive_count: u32,
    pub t_alive_count: u32,
}
