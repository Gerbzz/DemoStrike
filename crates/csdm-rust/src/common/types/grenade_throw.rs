// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/grenade-throw.ts
use serde::{Deserialize, Serialize};

use super::counter_strike::{GrenadeName, TeamNumber};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Coordinates {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GrenadeThrow {
    pub id: String,
    pub tick: i64,
    pub round_number: i32,
    pub projectile_id: String,
    pub grenade_name: GrenadeName,
    pub positions: Vec<Coordinates>,
    pub thrower_steam_id: String,
    pub thrower_name: String,
    pub thrower_side: TeamNumber,
    pub thrower_velocity_x: f64,
    pub thrower_velocity_y: f64,
    pub thrower_velocity_z: f64,
    pub thrower_yaw: f64,
    pub thrower_pitch: f64,
}
