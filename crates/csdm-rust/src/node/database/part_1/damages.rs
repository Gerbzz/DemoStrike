// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/damages/damage-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/damages/damage-row-to-damage.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/damages/fetch-damages.ts

use super::types::{ColumnId, SqlQuery, SqlValue, TeamNumber, WeaponName, WeaponType};
use serde::{Deserialize, Serialize};

pub const TABLE_NAME: &str = "damages";

/// Row schema matching `DamageTable` / `DamageRow`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DamageRow {
    pub id: ColumnId,
    pub match_checksum: String,
    pub round_number: i32,
    pub tick: i32,
    pub health_damage: i32,
    pub armor_damage: i32,
    pub victim_damage: i32,
    pub victim_health: i32,
    pub victim_new_health: i32,
    pub victim_armor: i32,
    pub victim_new_armor: i32,
    pub is_victim_controlling_bot: bool,
    pub attacker_steam_id: String,
    pub attacker_side: TeamNumber,
    pub attacker_team_name: String,
    pub is_attacker_controlling_bot: bool,
    pub victim_steam_id: String,
    pub victim_side: TeamNumber,
    pub victim_team_name: String,
    pub hitgroup: i32,
    pub weapon_name: WeaponName,
    pub weapon_type: WeaponType,
    pub weapon_unique_id: String,
    /// Milliseconds; `-1` when not available.
    pub time_to_damage: i32,
}

/// Domain DTO matching `Damage`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Damage {
    pub id: ColumnId,
    pub match_checksum: String,
    pub tick: i32,
    pub round_number: i32,
    pub armor_damage: i32,
    pub health_damage: i32,
    pub attacker_steam_id: String,
    pub attacker_side: TeamNumber,
    pub attacker_team_name: String,
    pub is_attacker_controlling_bot: bool,
    pub victim_steam_id: String,
    pub victim_side: TeamNumber,
    pub victim_team_name: String,
    pub victim_armor: i32,
    pub victim_new_armor: i32,
    pub victim_health: i32,
    pub victim_new_health: i32,
    pub is_victim_controlling_bot: bool,
    pub weapon_name: WeaponName,
    pub weapon_type: WeaponType,
    pub hitgroup: i32,
    pub weapon_unique_id: String,
    pub time_to_damage: Option<i32>,
}

/// Port of `damageRowToDamage`.
/// Converts negative `time_to_damage` sentinel values (e.g. `-1`) to `None`.
pub fn damage_row_to_damage(row: &DamageRow) -> Damage {
    Damage {
        id: row.id.clone(),
        match_checksum: row.match_checksum.clone(),
        tick: row.tick,
        round_number: row.round_number,
        armor_damage: row.armor_damage,
        health_damage: row.health_damage,
        attacker_steam_id: row.attacker_steam_id.clone(),
        attacker_side: row.attacker_side,
        attacker_team_name: row.attacker_team_name.clone(),
        is_attacker_controlling_bot: row.is_attacker_controlling_bot,
        victim_steam_id: row.victim_steam_id.clone(),
        victim_side: row.victim_side,
        victim_team_name: row.victim_team_name.clone(),
        victim_armor: row.victim_armor,
        victim_new_armor: row.victim_new_armor,
        victim_health: row.victim_health,
        victim_new_health: row.victim_new_health,
        is_victim_controlling_bot: row.is_victim_controlling_bot,
        weapon_name: row.weapon_name.clone(),
        weapon_type: row.weapon_type,
        hitgroup: row.hitgroup,
        weapon_unique_id: row.weapon_unique_id.clone(),
        time_to_damage: if row.time_to_damage >= 0 {
            Some(row.time_to_damage)
        } else {
            None
        },
    }
}

/// SQL builder for `fetchDamages`.
pub fn build_fetch_damages_query(checksum: &str) -> SqlQuery {
    SqlQuery::new(
        "SELECT * FROM \"damages\" WHERE \"match_checksum\" = $1",
        vec![SqlValue::from(checksum)],
    )
}
