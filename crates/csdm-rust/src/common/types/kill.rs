// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/kill.ts
use serde::{Deserialize, Serialize};

use super::base_event::BaseEvent;
use super::counter_strike::{TeamNumber, WeaponName, WeaponType};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Kill {
    #[serde(flatten)]
    pub base: BaseEvent,
    pub killer_steam_id: String,
    pub killer_name: String,
    pub killer_side: TeamNumber,
    pub killer_team_name: String,
    pub killer_x: f64,
    pub killer_y: f64,
    pub killer_z: f64,
    pub is_killer_airborne: bool,
    pub is_killer_blinded: bool,
    pub victim_steam_id: String,
    pub victim_name: String,
    pub victim_side: TeamNumber,
    pub victim_team_name: String,
    pub victim_x: f64,
    pub victim_y: f64,
    pub victim_z: f64,
    pub is_victim_airborne: bool,
    pub is_victim_blinded: bool,
    pub assister_steam_id: String,
    pub assister_name: String,
    pub assister_side: TeamNumber,
    pub assister_team_name: String,
    pub assister_x: f64,
    pub assister_y: f64,
    pub assister_z: f64,
    pub is_headshot: bool,
    pub penetrated_objects: u32,
    pub is_assisted_flash: bool,
    pub is_killer_controlling_bot: bool,
    pub is_victim_controlling_bot: bool,
    pub is_assister_controlling_bot: bool,
    pub is_trade_kill: bool,
    pub is_trade_death: bool,
    pub is_through_smoke: bool,
    pub is_no_scope: bool,
    pub distance: f64,
    /// Milliseconds between the moment the killer saw the victim and the kill, `None` when not available.
    pub time_to_kill: Option<f64>,
    pub weapon_name: WeaponName,
    pub weapon_type: WeaponType,
}
