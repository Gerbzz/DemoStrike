use serde::{Deserialize, Serialize};

use super::sql::{ParamCollector, SqlQuery};
use super::types::TeamNumber;

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/he-grenade-exploded/he-grenade-explode-table.ts
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HeGrenadeExplodeRow {
    pub id: String,
    pub match_checksum: String,
    pub round_number: i32,
    pub tick: i32,
    pub grenade_id: String,
    pub projectile_id: String,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub thrower_steam_id: String,
    pub thrower_name: String,
    pub thrower_side: TeamNumber,
    pub thrower_team_name: String,
    pub thrower_velocity_x: f64,
    pub thrower_velocity_y: f64,
    pub thrower_velocity_z: f64,
    pub thrower_yaw: f64,
    pub thrower_pitch: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HeGrenadeExplode {
    pub id: String,
    pub tick: i32,
    pub round_number: i32,
    pub grenade_id: String,
    pub projectile_id: String,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub thrower_steam_id: String,
    pub thrower_name: String,
    pub thrower_side: TeamNumber,
    pub thrower_team_name: String,
    pub thrower_velocity_x: f64,
    pub thrower_velocity_y: f64,
    pub thrower_velocity_z: f64,
    pub thrower_yaw: f64,
    pub thrower_pitch: f64,
    pub match_checksum: String,
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/he-grenade-exploded/he-grenade-explode-row-to-he-grenade-explode.ts
pub fn he_grenade_explode_row_to_he_grenade_explode(row: HeGrenadeExplodeRow) -> HeGrenadeExplode {
    HeGrenadeExplode {
        id: row.id,
        tick: row.tick,
        round_number: row.round_number,
        grenade_id: row.grenade_id,
        projectile_id: row.projectile_id,
        x: row.x,
        y: row.y,
        z: row.z,
        thrower_steam_id: row.thrower_steam_id,
        thrower_name: row.thrower_name,
        thrower_side: row.thrower_side,
        thrower_team_name: row.thrower_team_name,
        thrower_velocity_x: row.thrower_velocity_x,
        thrower_velocity_y: row.thrower_velocity_y,
        thrower_velocity_z: row.thrower_velocity_z,
        thrower_yaw: row.thrower_yaw,
        thrower_pitch: row.thrower_pitch,
        match_checksum: row.match_checksum,
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/he-grenade-exploded/fetch-he-grenades-explode.ts
pub fn build_fetch_he_grenades_explode_query(checksum: &str, round_number: i32) -> SqlQuery {
    let mut p = ParamCollector::new();
    let c = p.bind(checksum);
    let r = p.bind(round_number);
    p.finish(format!(
        "SELECT * FROM \"he_grenades_explode\" WHERE \"match_checksum\" = {c} AND \"round_number\" = {r}"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn he_grenade_explode_query_and_mapper() {
        let q = build_fetch_he_grenades_explode_query("chk", 8);
        assert_eq!(
            q.sql,
            "SELECT * FROM \"he_grenades_explode\" WHERE \"match_checksum\" = $1 AND \"round_number\" = $2"
        );
        let row = HeGrenadeExplodeRow {
            id: "7".to_owned(),
            match_checksum: "chk".to_owned(),
            round_number: 8,
            tick: 900,
            grenade_id: "g".to_owned(),
            projectile_id: "p".to_owned(),
            x: 1.0,
            y: 2.0,
            z: 3.0,
            thrower_steam_id: "7656".to_owned(),
            thrower_name: "HE".to_owned(),
            thrower_side: TeamNumber::Ct,
            thrower_team_name: "CT".to_owned(),
            thrower_velocity_x: 0.0,
            thrower_velocity_y: 0.0,
            thrower_velocity_z: 0.0,
            thrower_yaw: 0.0,
            thrower_pitch: 0.0,
        };
        let dto = he_grenade_explode_row_to_he_grenade_explode(row);
        assert_eq!(dto.id, "7");
        assert_eq!(dto.round_number, 8);
    }
}
