// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/smoke-started/fetch-smokes-start.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/smoke-started/smoke-start-row-to-smoke-start.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/smoke-started/smoke-start-table.ts

use serde::{Deserialize, Serialize};
use super::sql_builder::{BuiltQuery, SelectQueryBuilder};
use super::types::{ColumnId, TeamNumber};

/// Database row DTO for `smokes_start` (`smoke-start-table.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SmokeStartRow {
    pub id: ColumnId,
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
    pub match_checksum: String,
}

/// Domain smoke-start DTO (`common/types/smoke-start.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SmokeStart {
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
    pub thrower_team_name: String,
    pub thrower_side: TeamNumber,
    pub thrower_velocity_x: f64,
    pub thrower_velocity_y: f64,
    pub thrower_velocity_z: f64,
    pub thrower_yaw: f64,
    pub thrower_pitch: f64,
    pub match_checksum: String,
}

/// Converts a `SmokeStartRow` into a domain `SmokeStart` (`smoke-start-row-to-smoke-start.ts`).
pub fn smoke_start_row_to_smoke_start(row: SmokeStartRow) -> SmokeStart {
    SmokeStart {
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

/// Builds SQL query matching `fetchSmokesStart` (`fetch-smokes-start.ts`).
pub fn build_fetch_smokes_start_query(checksum: &str, round_number: i32) -> BuiltQuery {
    SelectQueryBuilder::new("smokes_start")
        .where_eq("match_checksum", checksum)
        .where_eq("round_number", round_number)
        .build()
}

/// Maps `SmokeStartRow` records into domain `SmokeStart` values.
pub fn map_smoke_start_rows(rows: Vec<SmokeStartRow>) -> Vec<SmokeStart> {
    rows.into_iter().map(smoke_start_row_to_smoke_start).collect()
}
