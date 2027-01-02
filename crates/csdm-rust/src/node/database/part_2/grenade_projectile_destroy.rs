use serde::{Deserialize, Serialize};

use super::sql::{ParamCollector, SqlQuery};
use super::types::{GrenadeName, TeamNumber};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/grenade-projectile-destroy/grenade-projectile-destroy-table.ts
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GrenadeProjectileDestroyRow {
    pub id: String,
    pub round_number: i32,
    pub tick: i32,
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
pub struct GrenadeProjectileDestroy {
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

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/grenade-projectile-destroy/grenade-projectile-destroy-row-to-grenade-projectile-destroy.ts
pub fn grenade_projectile_destroy_row_to_grenade_projectile_destroy(
    row: GrenadeProjectileDestroyRow,
) -> GrenadeProjectileDestroy {
    GrenadeProjectileDestroy {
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

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/grenade-projectile-destroy/fetch-grenade-projectiles-destroy.ts
pub fn build_fetch_grenade_projectiles_destroy_query(checksum: &str) -> SqlQuery {
    let mut p = ParamCollector::new();
    let c = p.bind(checksum);
    p.finish(format!(
        "SELECT * FROM \"grenade_projectiles_destroy\" WHERE \"match_checksum\" = {c}"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn projectile_destroy_query_and_mapper() {
        let q = build_fetch_grenade_projectiles_destroy_query("deadbeef");
        assert_eq!(
            q.sql,
            "SELECT * FROM \"grenade_projectiles_destroy\" WHERE \"match_checksum\" = $1"
        );
        let row = GrenadeProjectileDestroyRow {
            id: "1".to_owned(),
            round_number: 1,
            tick: 500,
            grenade_id: "g".to_owned(),
            projectile_id: "p".to_owned(),
            grenade_name: GrenadeName::Molotov,
            x: 1.0,
            y: 2.0,
            z: 3.0,
            thrower_steam_id: "7656".to_owned(),
            thrower_name: "P".to_owned(),
            thrower_side: TeamNumber::T,
            thrower_team_name: "T".to_owned(),
            thrower_velocity_x: 0.0,
            thrower_velocity_y: 0.0,
            thrower_velocity_z: 0.0,
            thrower_yaw: 0.0,
            thrower_pitch: 0.0,
            match_checksum: "deadbeef".to_owned(),
        };
        let dto = grenade_projectile_destroy_row_to_grenade_projectile_destroy(row);
        assert_eq!(dto.grenade_name, GrenadeName::Molotov);
        let round_trip: GrenadeProjectileDestroy =
            serde_json::from_str(&serde_json::to_string(&dto).unwrap()).unwrap();
        assert_eq!(round_trip, dto);
    }
}
