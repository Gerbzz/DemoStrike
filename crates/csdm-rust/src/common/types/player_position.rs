// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/player-position.ts
use serde::{Deserialize, Serialize};

use super::counter_strike::{TeamNumber, WeaponName};
use super::player_movement::PlayerMovement;
use super::player_state::PlayerState;

/// Combined snapshot of `PlayerMovement` and `Omit<PlayerState, 'tick'>` with deduplicated
/// `playerSteamId` and `playerName` fields for lossless JSON serialization.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerPosition {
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

impl PlayerPosition {
    pub fn to_movement(&self) -> PlayerMovement {
        PlayerMovement {
            tick: self.tick,
            player_steam_id: self.player_steam_id.clone(),
            player_name: self.player_name.clone(),
            x: self.x,
            y: self.y,
            z: self.z,
            yaw: self.yaw,
            flash_duration_remaining: self.flash_duration_remaining,
            is_ducking: self.is_ducking,
            is_airborne: self.is_airborne,
        }
    }

    pub fn to_state(&self) -> PlayerState {
        PlayerState {
            tick: self.tick,
            player_steam_id: self.player_steam_id.clone(),
            player_name: self.player_name.clone(),
            is_alive: self.is_alive,
            side: self.side,
            money: self.money,
            health: self.health,
            armor: self.armor,
            has_helmet: self.has_helmet,
            has_bomb: self.has_bomb,
            has_defuse_kit: self.has_defuse_kit,
            is_scoping: self.is_scoping,
            is_defusing: self.is_defusing,
            is_planting: self.is_planting,
            is_grabbing_hostage: self.is_grabbing_hostage,
            active_weapon_name: self.active_weapon_name,
            equipments: self.equipments.clone(),
            grenades: self.grenades.clone(),
            pistols: self.pistols.clone(),
            smgs: self.smgs.clone(),
            rifles: self.rifles.clone(),
            heavy: self.heavy.clone(),
        }
    }
}
