// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/damage.ts
use serde::{Deserialize, Serialize};

use super::base_event::BaseEvent;
use super::counter_strike::{TeamNumber, WeaponName, WeaponType};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Damage {
    #[serde(flatten)]
    pub base: BaseEvent,
    pub health_damage: i32,
    pub armor_damage: i32,
    pub victim_health: i32,
    pub victim_new_health: i32,
    pub victim_armor: i32,
    pub victim_new_armor: i32,
    pub is_victim_controlling_bot: bool,
    pub hitgroup: i32,
    pub weapon_name: WeaponName,
    pub weapon_type: WeaponType,
    pub attacker_steam_id: String,
    pub attacker_side: TeamNumber,
    pub attacker_team_name: String,
    pub is_attacker_controlling_bot: bool,
    pub victim_steam_id: String,
    pub victim_side: TeamNumber,
    pub victim_team_name: String,
    pub weapon_unique_id: String,
    /// Milliseconds between the moment the attacker saw the victim and this damage, set only on the
    /// first damage of an engagement, `None` otherwise or when not available.
    pub time_to_damage: Option<f64>,
}
