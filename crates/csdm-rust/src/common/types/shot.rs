// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/shot.ts
use serde::{Deserialize, Serialize};

use super::base_event::BaseEvent;
use super::counter_strike::{TeamNumber, WeaponName};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Shot {
    #[serde(flatten)]
    pub base: BaseEvent,
    pub weapon_name: WeaponName,
    pub weapon_id: String,
    /// Available only for grenades.
    pub projectile_id: String,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub player_name: String,
    pub player_steam_id: String,
    pub player_team_name: String,
    pub player_side: TeamNumber,
    pub is_player_controlling_bot: bool,
    pub player_velocity_x: f64,
    pub player_velocity_y: f64,
    pub player_velocity_z: f64,
    pub player_yaw: f64,
    pub player_pitch: f64,
    pub recoil_index: f64,
    /// `-1` when the demo was analyzed before the analyzer recorded it.
    pub fire_mode: i32,
}
