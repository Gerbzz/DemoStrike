// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/player-movement.ts
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerMovement {
    pub tick: i64,
    pub player_steam_id: String,
    pub player_name: String,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub yaw: f64,
    pub flash_duration_remaining: f64,
    pub is_ducking: bool,
    pub is_airborne: bool,
}
