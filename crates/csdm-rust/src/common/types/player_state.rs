// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/player-state.ts
use serde::{Deserialize, Serialize};

use super::counter_strike::{TeamNumber, WeaponName};

/// State of a player at a given tick; it's stored only when it changes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerState {
    pub tick: i64,
    pub player_steam_id: String,
    pub player_name: String,
    pub is_alive: bool,
    pub side: TeamNumber,
    pub money: i32,
    pub health: i32,
    pub armor: i32,
    pub has_helmet: bool,
    pub has_bomb: bool,
    pub has_defuse_kit: bool,
    pub is_scoping: bool,
    pub is_defusing: bool,
    pub is_planting: bool,
    pub is_grabbing_hostage: bool,
    pub active_weapon_name: WeaponName,
    pub equipments: String,
    pub grenades: String,
    pub pistols: String,
    pub smgs: String,
    pub rifles: String,
    pub heavy: String,
}
