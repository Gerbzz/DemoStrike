use serde::{Deserialize, Serialize};

use super::sql::{ParamCollector, SqlQuery};
use super::types::{GrenadeName, TeamNumber};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/grenade-bounce/grenade-bounce-table.ts
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GrenadeBounceRow {
    pub id: String,
    pub tick: i32,
    pub round_number: i32,
    pub grenade_id: String,
    pub projectile_id: String,
    pub grenade_name: GrenadeName,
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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GrenadeBounce {
    pub id: String,
    pub tick: i32,
    pub round_number: i32,
    pub grenade_id: String,
    pub projectile_id: String,
    pub grenade_name: GrenadeName,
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

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/grenade-bounce/grenade-bounce-row-to-grenade-bounce.ts
pub fn grenade_bounce_row_to_grenade_bounce(row: GrenadeBounceRow) -> GrenadeBounce {
    GrenadeBounce {
        id: row.id,
        tick: row.tick,
        round_number: row.round_number,
        grenade_id: row.grenade_id,
        projectile_id: row.projectile_id,
        grenade_name: row.grenade_name,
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

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/grenade-bounce/fetch-grenade-bounces.ts
pub fn build_fetch_grenade_bounces_query(checksum: &str) -> SqlQuery {
    let mut p = ParamCollector::new();
    let c = p.bind(checksum);
    p.finish(format!(
        "SELECT * FROM \"grenade_bounces\" WHERE \"match_checksum\" = {c}"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grenade_bounce_query_and_mapper() {
        let q = build_fetch_grenade_bounces_query("abc");
        assert_eq!(
            q.sql,
            "SELECT * FROM \"grenade_bounces\" WHERE \"match_checksum\" = $1"
        );
        let row = GrenadeBounceRow {
            id: "9".to_owned(),
            tick: 200,
            round_number: 2,
            grenade_id: "g9".to_owned(),
            projectile_id: "p9".to_owned(),
            grenade_name: GrenadeName::Smoke,
            x: 10.0,
            y: 20.0,
            z: 30.0,
            thrower_steam_id: "123".to_owned(),
            thrower_name: "Niko".to_owned(),
            thrower_side: TeamNumber::T,
            thrower_team_name: "Team".to_owned(),
            thrower_velocity_x: 0.0,
            thrower_velocity_y: 0.0,
            thrower_velocity_z: 0.0,
            thrower_yaw: 90.0,
            thrower_pitch: 0.0,
            match_checksum: "abc".to_owned(),
        };
        let dto = grenade_bounce_row_to_grenade_bounce(row);
        assert_eq!(dto.grenade_name, GrenadeName::Smoke);
        let v = serde_json::to_value(&dto).unwrap();
        assert_eq!(v["grenadeName"], "Smoke Grenade");
    }
}
