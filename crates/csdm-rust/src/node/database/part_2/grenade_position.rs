use serde::{Deserialize, Serialize};

use super::binary::decode_packed_positions;
use super::sql::{ParamCollector, SqlQuery};
use super::types::{DatabasePart2Error, GrenadeName, TeamNumber, TimelinePosition};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/grenade-position/grenade-position-table.ts
/// 1 row per grenade projectile; positions are packed as big-endian binary (`i32` ticks, `f32` x/y/z).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GrenadePositionTableRow {
    pub match_checksum: String,
    pub round_number: i32,
    pub grenade_id: String,
    pub projectile_id: String,
    pub grenade_name: GrenadeName,
    pub thrower_steam_id: String,
    pub thrower_name: String,
    pub thrower_side: TeamNumber,
    pub thrower_team_name: String,
    pub thrower_velocity_x: f64,
    pub thrower_velocity_y: f64,
    pub thrower_velocity_z: f64,
    pub thrower_yaw: f64,
    pub thrower_pitch: f64,
    pub ticks: Vec<u8>,
    pub x: Vec<u8>,
    pub y: Vec<u8>,
    pub z: Vec<u8>,
}

/// Projection of `grenade_positions` excluding `match_checksum` and `round_number`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PackedGrenadePositions {
    pub grenade_id: String,
    pub projectile_id: String,
    pub grenade_name: GrenadeName,
    pub thrower_steam_id: String,
    pub thrower_name: String,
    pub thrower_side: TeamNumber,
    pub thrower_team_name: String,
    pub thrower_velocity_x: f64,
    pub thrower_velocity_y: f64,
    pub thrower_velocity_z: f64,
    pub thrower_yaw: f64,
    pub thrower_pitch: f64,
    pub ticks: Vec<u8>,
    pub x: Vec<u8>,
    pub y: Vec<u8>,
    pub z: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GrenadeTimeline {
    pub grenade_id: String,
    pub projectile_id: String,
    pub grenade_name: GrenadeName,
    pub thrower_steam_id: String,
    pub thrower_name: String,
    pub thrower_side: TeamNumber,
    pub thrower_team_name: String,
    pub thrower_velocity_x: f64,
    pub thrower_velocity_y: f64,
    pub thrower_velocity_z: f64,
    pub thrower_yaw: f64,
    pub thrower_pitch: f64,
    pub positions: Vec<TimelinePosition>,
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/grenade-position/decode-grenade-positions.ts
pub fn decode_grenade_positions(
    packed: &PackedGrenadePositions,
) -> Result<GrenadeTimeline, DatabasePart2Error> {
    Ok(GrenadeTimeline {
        grenade_id: packed.grenade_id.clone(),
        projectile_id: packed.projectile_id.clone(),
        grenade_name: packed.grenade_name,
        thrower_steam_id: packed.thrower_steam_id.clone(),
        thrower_name: packed.thrower_name.clone(),
        thrower_side: packed.thrower_side,
        thrower_team_name: packed.thrower_team_name.clone(),
        thrower_velocity_x: packed.thrower_velocity_x,
        thrower_velocity_y: packed.thrower_velocity_y,
        thrower_velocity_z: packed.thrower_velocity_z,
        thrower_yaw: packed.thrower_yaw,
        thrower_pitch: packed.thrower_pitch,
        positions: decode_packed_positions(&packed.ticks, &packed.x, &packed.y, &packed.z)?,
    })
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/grenade-position/fetch-grenade-timelines.ts
pub fn build_fetch_grenade_timelines_query(checksum: &str, round_number: i32) -> SqlQuery {
    let mut p = ParamCollector::new();
    let c = p.bind(checksum);
    let r = p.bind(round_number);
    p.finish(format!(
        "SELECT \"grenade_id\", \"projectile_id\", \"grenade_name\", \"thrower_steam_id\", \"thrower_name\", \"thrower_side\", \"thrower_team_name\", \"thrower_velocity_x\", \"thrower_velocity_y\", \"thrower_velocity_z\", \"thrower_yaw\", \"thrower_pitch\", \"ticks\", \"x\", \"y\", \"z\" FROM \"grenade_positions\" WHERE \"match_checksum\" = {c} AND \"round_number\" = {r}"
    ))
}

pub fn decode_grenade_timelines(
    rows: &[PackedGrenadePositions],
) -> Result<Vec<GrenadeTimeline>, DatabasePart2Error> {
    rows.iter().map(decode_grenade_positions).collect()
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/grenade-position/decode-grenade-positions.test.ts
#[cfg(test)]
mod tests {
    use super::super::binary::{pack_float32, pack_int32, unaligned_slice};
    use super::*;

    fn thrower_base(
        ticks: Vec<u8>,
        x: Vec<u8>,
        y: Vec<u8>,
        z: Vec<u8>,
    ) -> PackedGrenadePositions {
        PackedGrenadePositions {
            grenade_id: "10".to_owned(),
            projectile_id: "20".to_owned(),
            grenade_name: GrenadeName::Smoke,
            thrower_steam_id: "76561198000000000".to_owned(),
            thrower_name: "Player".to_owned(),
            thrower_side: TeamNumber::Ct,
            thrower_team_name: "Team".to_owned(),
            thrower_velocity_x: 1.5,
            thrower_velocity_y: -2.5,
            thrower_velocity_z: 0.0,
            thrower_yaw: 90.0,
            thrower_pitch: -10.0,
            ticks,
            x,
            y,
            z,
        }
    }

    #[test]
    fn decodes_big_endian_packed_positions() {
        let packed = thrower_base(
            pack_int32(&[100, 101, 160]),
            pack_float32(&[450.0, 470.5, 470.5]),
            pack_float32(&[-120.0, -110.25, -110.25]),
            pack_float32(&[64.0, 70.0, 70.0]),
        );
        let timeline = decode_grenade_positions(&packed).unwrap();
        assert_eq!(
            timeline,
            GrenadeTimeline {
                grenade_id: "10".to_owned(),
                projectile_id: "20".to_owned(),
                grenade_name: GrenadeName::Smoke,
                thrower_steam_id: "76561198000000000".to_owned(),
                thrower_name: "Player".to_owned(),
                thrower_side: TeamNumber::Ct,
                thrower_team_name: "Team".to_owned(),
                thrower_velocity_x: 1.5,
                thrower_velocity_y: -2.5,
                thrower_velocity_z: 0.0,
                thrower_yaw: 90.0,
                thrower_pitch: -10.0,
                positions: vec![
                    TimelinePosition { tick: 100, x: 450.0, y: -120.0, z: 64.0 },
                    TimelinePosition { tick: 101, x: 470.5, y: -110.25, z: 70.0 },
                    TimelinePosition { tick: 160, x: 470.5, y: -110.25, z: 70.0 },
                ],
            }
        );
    }

    #[test]
    fn decodes_buffers_not_aligned_on_4_bytes() {
        let t = unaligned_slice(&pack_int32(&[42]));
        let x = unaligned_slice(&pack_float32(&[1.5]));
        let y = unaligned_slice(&pack_float32(&[2.5]));
        let z = unaligned_slice(&pack_float32(&[3.5]));
        let packed = thrower_base(
            t[1..].to_vec(),
            x[1..].to_vec(),
            y[1..].to_vec(),
            z[1..].to_vec(),
        );
        let timeline = decode_grenade_positions(&packed).unwrap();
        assert_eq!(
            timeline.positions,
            vec![TimelinePosition { tick: 42, x: 1.5, y: 2.5, z: 3.5 }]
        );
    }

    #[test]
    fn fetch_grenade_timelines_query_has_expected_columns() {
        let q = build_fetch_grenade_timelines_query("chk", 3);
        assert!(q.sql.contains("FROM \"grenade_positions\""));
        assert!(q.sql.contains("\"match_checksum\" = $1 AND \"round_number\" = $2"));
        assert_eq!(q.params.len(), 2);
    }
}
