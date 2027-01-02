// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/grenade-projectile-destroy.ts
use serde::{Deserialize, Serialize};

use super::base_event::BaseEvent;
use super::counter_strike::{GrenadeName, TeamNumber};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GrenadeProjectileDestroy {
    #[serde(flatten)]
    pub base: BaseEvent,
    pub grenade_id: String,
    pub projectile_id: String,
    pub grenade_name: GrenadeName,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub thrower_steam_id: String,
    pub thrower_name: String,
    pub thrower_team_name: String,
    pub thrower_velocity_x: f64,
    pub thrower_velocity_y: f64,
    pub thrower_velocity_z: f64,
    pub thrower_yaw: f64,
    pub thrower_pitch: f64,
    pub thrower_side: TeamNumber,
}
