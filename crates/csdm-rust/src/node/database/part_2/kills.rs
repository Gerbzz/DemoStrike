use serde::{Deserialize, Serialize};

use super::sql::{ParamCollector, SqlQuery};
use super::types::{TeamNumber, WeaponType};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/kills/kill-table.ts
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct KillRow {
    pub id: String,
    pub match_checksum: String,
    pub tick: i32,
    pub round_number: i32,
    pub killer_steam_id: String,
    pub killer_name: String,
    pub killer_side: TeamNumber,
    pub killer_team_name: Option<String>,
    pub is_killer_controlling_bot: bool,
    pub is_victim_controlling_bot: bool,
    pub is_assister_controlling_bot: bool,
    pub penetrated_objects: i32,
    pub victim_steam_id: String,
    pub victim_name: String,
    pub victim_side: TeamNumber,
    pub victim_team_name: Option<String>,
    pub assister_steam_id: String,
    pub assister_name: Option<String>,
    pub assister_side: TeamNumber,
    pub assister_team_name: Option<String>,
    pub is_headshot: bool,
    pub is_assisted_flash: bool,
    pub killer_x: f64,
    pub killer_y: f64,
    pub killer_z: f64,
    pub is_killer_airborne: bool,
    pub is_killer_blinded: bool,
    pub victim_x: f64,
    pub victim_y: f64,
    pub victim_z: f64,
    pub is_victim_airborne: bool,
    pub is_victim_blinded: bool,
    pub is_victim_inspecting_weapon: bool,
    pub assister_x: f64,
    pub assister_y: f64,
    pub assister_z: f64,
    pub weapon_name: String,
    pub weapon_type: WeaponType,
    pub is_trade_kill: bool,
    pub is_trade_death: bool,
    pub is_through_smoke: bool,
    pub is_no_scope: bool,
    pub distance: f64,
    /// Milliseconds, `-1` when not available.
    pub time_to_kill: i32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Kill {
    pub id: String,
    pub match_checksum: String,
    pub round_number: i32,
    pub tick: i32,
    pub weapon_name: String,
    pub weapon_type: WeaponType,
    pub is_headshot: bool,
    pub killer_name: String,
    pub killer_side: TeamNumber,
    pub killer_team_name: String,
    pub killer_steam_id: String,
    pub killer_x: f64,
    pub killer_y: f64,
    pub killer_z: f64,
    pub victim_name: String,
    pub victim_side: TeamNumber,
    pub victim_team_name: String,
    pub victim_steam_id: String,
    pub victim_x: f64,
    pub victim_y: f64,
    pub victim_z: f64,
    pub assister_name: String,
    pub assister_side: TeamNumber,
    pub assister_steam_id: String,
    pub assister_team_name: String,
    pub assister_x: f64,
    pub assister_y: f64,
    pub assister_z: f64,
    pub is_killer_controlling_bot: bool,
    pub is_killer_airborne: bool,
    pub is_killer_blinded: bool,
    pub is_victim_controlling_bot: bool,
    pub is_victim_airborne: bool,
    pub is_assister_controlling_bot: bool,
    pub is_victim_blinded: bool,
    pub is_assisted_flash: bool,
    pub is_trade_death: bool,
    pub is_trade_kill: bool,
    pub penetrated_objects: i32,
    pub is_through_smoke: bool,
    pub is_no_scope: bool,
    pub distance: f64,
    pub time_to_kill: Option<i32>,
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/kills/kill-row-to-kill.ts
pub fn kill_row_to_kill(row: KillRow) -> Kill {
    Kill {
        id: row.id,
        match_checksum: row.match_checksum,
        round_number: row.round_number,
        tick: row.tick,
        weapon_name: row.weapon_name,
        weapon_type: row.weapon_type,
        is_headshot: row.is_headshot,
        killer_name: row.killer_name,
        killer_side: row.killer_side,
        killer_team_name: row.killer_team_name.unwrap_or_default(),
        killer_steam_id: row.killer_steam_id,
        killer_x: row.killer_x,
        killer_y: row.killer_y,
        killer_z: row.killer_z,
        victim_name: row.victim_name,
        victim_side: row.victim_side,
        victim_team_name: row.victim_team_name.unwrap_or_default(),
        victim_steam_id: row.victim_steam_id,
        victim_x: row.victim_x,
        victim_y: row.victim_y,
        victim_z: row.victim_z,
        assister_name: row.assister_name.unwrap_or_default(),
        assister_side: row.assister_side,
        assister_steam_id: row.assister_steam_id,
        assister_team_name: row.assister_team_name.unwrap_or_default(),
        assister_x: row.assister_x,
        assister_y: row.assister_y,
        assister_z: row.assister_z,
        is_killer_controlling_bot: row.is_killer_controlling_bot,
        is_killer_airborne: row.is_killer_airborne,
        is_killer_blinded: row.is_killer_blinded,
        is_victim_controlling_bot: row.is_victim_controlling_bot,
        is_victim_airborne: row.is_victim_airborne,
        is_assister_controlling_bot: row.is_assister_controlling_bot,
        is_victim_blinded: row.is_victim_blinded,
        is_assisted_flash: row.is_assisted_flash,
        is_trade_death: row.is_trade_death,
        is_trade_kill: row.is_trade_kill,
        penetrated_objects: row.penetrated_objects,
        is_through_smoke: row.is_through_smoke,
        is_no_scope: row.is_no_scope,
        distance: row.distance,
        time_to_kill: if row.time_to_kill >= 0 {
            Some(row.time_to_kill)
        } else {
            None
        },
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/kills/fetch-kills.ts
pub fn build_fetch_kills_query(checksum: &str, round_number: Option<i32>) -> SqlQuery {
    let mut p = ParamCollector::new();
    let checksum_p = p.bind(checksum);
    let mut wheres = vec![format!("\"match_checksum\" = {checksum_p}")];
    if let Some(rn) = round_number {
        let r_p = p.bind(rn);
        wheres.push(format!("\"round_number\" = {r_p}"));
    }
    p.finish(format!(
        "SELECT \"kills\".*, COALESCE(\"killer\".\"name\", \"kills\".\"killer_name\") AS \"killer_name\", COALESCE(\"victim\".\"name\", \"kills\".\"victim_name\") AS \"victim_name\", COALESCE(\"assister\".\"name\", \"kills\".\"assister_name\") AS \"assister_name\" FROM \"kills\" LEFT JOIN \"steam_account_overrides\" AS \"killer\" ON \"kills\".\"killer_steam_id\" = \"killer\".\"steam_id\" LEFT JOIN \"steam_account_overrides\" AS \"victim\" ON \"kills\".\"victim_steam_id\" = \"victim\".\"steam_id\" LEFT JOIN \"steam_account_overrides\" AS \"assister\" ON \"kills\".\"assister_steam_id\" = \"assister\".\"steam_id\" WHERE {} ORDER BY \"tick\"",
        wheres.join(" AND ")
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kill_row_mapper_normalizes_null_names_and_negative_ttk() {
        let row = KillRow {
            id: "1".to_owned(),
            match_checksum: "chk".to_owned(),
            tick: 1200,
            round_number: 3,
            killer_steam_id: "1".to_owned(),
            killer_name: "Alice".to_owned(),
            killer_side: TeamNumber::T,
            killer_team_name: None,
            is_killer_controlling_bot: false,
            is_victim_controlling_bot: false,
            is_assister_controlling_bot: false,
            penetrated_objects: 1,
            victim_steam_id: "2".to_owned(),
            victim_name: "Bob".to_owned(),
            victim_side: TeamNumber::Ct,
            victim_team_name: None,
            assister_steam_id: "0".to_owned(),
            assister_name: None,
            assister_side: TeamNumber::Unassigned,
            assister_team_name: None,
            is_headshot: true,
            is_assisted_flash: false,
            killer_x: 0.0,
            killer_y: 0.0,
            killer_z: 0.0,
            is_killer_airborne: false,
            is_killer_blinded: false,
            victim_x: 1.0,
            victim_y: 2.0,
            victim_z: 3.0,
            is_victim_airborne: false,
            is_victim_blinded: false,
            is_victim_inspecting_weapon: false,
            assister_x: 0.0,
            assister_y: 0.0,
            assister_z: 0.0,
            weapon_name: "AK-47".to_owned(),
            weapon_type: WeaponType::Rifle,
            is_trade_kill: false,
            is_trade_death: false,
            is_through_smoke: false,
            is_no_scope: false,
            distance: 15.2,
            time_to_kill: -1,
        };
        let kill = kill_row_to_kill(row);
        assert_eq!(kill.killer_team_name, "");
        assert_eq!(kill.victim_team_name, "");
        assert_eq!(kill.assister_name, "");
        assert_eq!(kill.assister_team_name, "");
        assert_eq!(kill.time_to_kill, None);

        let q = build_fetch_kills_query("chk", Some(3));
        assert!(q.sql.contains("COALESCE(\"killer\".\"name\", \"kills\".\"killer_name\")"));
        assert!(q.sql.contains("\"round_number\" = $2"));
        assert!(q.sql.ends_with("ORDER BY \"tick\""));
    }
}
