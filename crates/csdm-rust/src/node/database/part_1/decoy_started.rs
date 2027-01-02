// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/decoy-started/decoy-start-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/decoy-started/decoy-start-row-to-decoy-start.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/decoy-started/fetch-decoys-start.ts

use super::types::{ColumnId, SqlQuery, SqlValue, TeamNumber};
use serde::{Deserialize, Serialize};

pub const TABLE_NAME: &str = "decoys_start";

/// Row schema matching `DecoyStartTable` / `DecoyStartRow`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DecoyStartRow {
    pub id: ColumnId,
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

/// Domain DTO matching `DecoyStart`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DecoyStart {
    pub id: ColumnId,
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

/// Port of `decoyStartRowToDecoyStart`.
pub fn decoy_start_row_to_decoy_start(row: &DecoyStartRow) -> DecoyStart {
    DecoyStart {
        id: row.id.clone(),
        tick: row.tick,
        round_number: row.round_number,
        grenade_id: row.grenade_id.clone(),
        projectile_id: row.projectile_id.clone(),
        x: row.x,
        y: row.y,
        z: row.z,
        thrower_steam_id: row.thrower_steam_id.clone(),
        thrower_name: row.thrower_name.clone(),
        thrower_side: row.thrower_side,
        thrower_team_name: row.thrower_team_name.clone(),
        thrower_velocity_x: row.thrower_velocity_x,
        thrower_velocity_y: row.thrower_velocity_y,
        thrower_velocity_z: row.thrower_velocity_z,
        thrower_yaw: row.thrower_yaw,
        thrower_pitch: row.thrower_pitch,
        match_checksum: row.match_checksum.clone(),
    }
}

/// SQL builder for `fetchDecoysStart`.
pub fn build_fetch_decoys_start_query(checksum: &str, round_number: i32) -> SqlQuery {
    SqlQuery::new(
        "SELECT * FROM \"decoys_start\" WHERE \"match_checksum\" = $1 AND \"round_number\" = $2",
        vec![SqlValue::from(checksum), SqlValue::from(round_number)],
    )
}
