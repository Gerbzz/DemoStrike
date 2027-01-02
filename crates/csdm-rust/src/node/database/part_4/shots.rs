// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/shots/fetch-shots.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/shots/shot-row-to-shot.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/shots/shot-table.ts

use serde::{Deserialize, Serialize};
use super::sql_builder::{BuiltQuery, SelectQueryBuilder};
use super::types::{ColumnId, TeamNumber};

/// Database row DTO for `shots` (`shot-table.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ShotRow {
    pub id: ColumnId,
    pub tick: i32,
    pub round_number: i32,
    pub weapon_name: String,
    pub weapon_id: String,
    pub projectile_id: String,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub player_name: String,
    pub player_steam_id: String,
    pub player_team_name: String,
    pub player_side: TeamNumber,
    pub is_player_controlling_bot: bool,
    pub player_velocity_x: f64,
    pub player_velocity_y: f64,
    pub player_velocity_z: f64,
    pub player_yaw: f64,
    pub player_pitch: f64,
    pub recoil_index: f64,
    /// 1 when silencer is on, burst mode or scoped; 0 otherwise; -1 for legacy demos.
    pub fire_mode: i32,
    pub aim_punch_angle_x: f64,
    pub aim_punch_angle_y: f64,
    pub view_punch_angle_x: f64,
    pub view_punch_angle_y: f64,
    pub match_checksum: String,
}

/// Domain shot DTO (`common/types/shot.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Shot {
    pub id: ColumnId,
    pub tick: i32,
    pub round_number: i32,
    pub weapon_name: String,
    pub weapon_id: String,
    pub projectile_id: String,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub player_name: String,
    pub player_steam_id: String,
    pub player_team_name: String,
    pub player_side: TeamNumber,
    pub is_player_controlling_bot: bool,
    pub player_velocity_x: f64,
    pub player_velocity_y: f64,
    pub player_velocity_z: f64,
    pub player_yaw: f64,
    pub player_pitch: f64,
    pub recoil_index: f64,
    pub fire_mode: i32,
    pub match_checksum: String,
}

/// Query filter parameters for `fetchShots` (`fetch-shots.ts`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FetchShotsParameters {
    pub checksum: String,
    pub round_number: Option<i32>,
    pub weapon_names: Option<Vec<String>>,
}

/// Converts a `ShotRow` into a domain `Shot` (`shot-row-to-shot.ts`).
pub fn shot_row_to_shot(row: ShotRow) -> Shot {
    Shot {
        id: row.id,
        tick: row.tick,
        round_number: row.round_number,
        weapon_name: row.weapon_name,
        weapon_id: row.weapon_id,
        projectile_id: row.projectile_id,
        x: row.x,
        y: row.y,
        z: row.z,
        player_name: row.player_name,
        player_steam_id: row.player_steam_id,
        player_team_name: row.player_team_name,
        player_side: row.player_side,
        is_player_controlling_bot: row.is_player_controlling_bot,
        player_velocity_y: row.player_velocity_y,
        player_velocity_z: row.player_velocity_z,
        player_velocity_x: row.player_velocity_x,
        player_yaw: row.player_yaw,
        player_pitch: row.player_pitch,
        recoil_index: row.recoil_index,
        fire_mode: row.fire_mode,
        match_checksum: row.match_checksum,
    }
}

/// Builds SQL query matching `fetchShots` (`fetch-shots.ts`).
pub fn build_fetch_shots_query(params: &FetchShotsParameters) -> BuiltQuery {
    let mut query = SelectQueryBuilder::new("shots")
        .select("*")
        .select("COALESCE(steam_account_overrides.name, shots.player_name) AS player_name")
        .left_join(
            "steam_account_overrides",
            "shots.player_steam_id = steam_account_overrides.steam_id",
        )
        .where_eq("match_checksum", params.checksum.clone());

    if let Some(round_number) = params.round_number {
        query = query.where_eq("round_number", round_number);
    }

    if let Some(ref weapon_names) = params.weapon_names
        && !weapon_names.is_empty()
    {
        query = query.where_in_strings("weapon_name", weapon_names);
    }

    query.build()
}

/// Maps `ShotRow` records to domain `Shot` values.
pub fn map_shot_rows(rows: Vec<ShotRow>) -> Vec<Shot> {
    rows.into_iter().map(shot_row_to_shot).collect()
}
