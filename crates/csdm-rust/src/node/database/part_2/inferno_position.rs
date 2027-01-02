use serde::{Deserialize, Serialize};

use super::binary::read_i32_be_slice;
use super::sql::{ParamCollector, SqlQuery};
use super::types::DatabasePart2Error;

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/inferno-position/inferno-position-table.ts
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InfernoPositionTableRow {
    pub match_checksum: String,
    pub round_number: i32,
    pub unique_id: String,
    pub thrower_steam_id: String,
    pub thrower_name: String,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub ticks: Vec<u8>,
    pub convex_hulls_2d: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PackedInfernoPositions {
    pub unique_id: String,
    pub thrower_steam_id: String,
    pub thrower_name: String,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub ticks: Vec<u8>,
    pub convex_hulls_2d: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InfernoConvexHull {
    pub tick: i32,
    pub points: Vec<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InfernoTimeline {
    pub unique_id: String,
    pub thrower_steam_id: String,
    pub thrower_name: String,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub convex_hulls: Vec<InfernoConvexHull>,
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/inferno-position/decode-inferno-positions.ts
pub fn decode_inferno_positions(
    packed: &PackedInfernoPositions,
) -> Result<InfernoTimeline, DatabasePart2Error> {
    let ticks = read_i32_be_slice("ticks", &packed.ticks)?;
    if ticks.len() < packed.convex_hulls_2d.len() {
        return Err(DatabasePart2Error::PackedLengthMismatch {
            field: "convex_hulls_2d",
            expected: ticks.len(),
            actual: packed.convex_hulls_2d.len(),
        });
    }
    let mut convex_hulls = Vec::with_capacity(packed.convex_hulls_2d.len());
    for (index, raw_hull) in packed.convex_hulls_2d.iter().enumerate() {
        let points = if raw_hull.is_empty() {
            Vec::new()
        } else {
            raw_hull
                .split(',')
                .map(|part| {
                    part.trim()
                        .parse::<f64>()
                        .map_err(|_| DatabasePart2Error::InvalidConvexHullFloat(part.to_owned()))
                })
                .collect::<Result<Vec<_>, _>>()?
        };
        convex_hulls.push(InfernoConvexHull {
            tick: ticks[index],
            points,
        });
    }

    Ok(InfernoTimeline {
        unique_id: packed.unique_id.clone(),
        thrower_steam_id: packed.thrower_steam_id.clone(),
        thrower_name: packed.thrower_name.clone(),
        x: packed.x,
        y: packed.y,
        z: packed.z,
        convex_hulls,
    })
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/inferno-position/fetch-inferno-timelines.ts
pub fn build_fetch_inferno_timelines_query(checksum: &str, round_number: i32) -> SqlQuery {
    let mut p = ParamCollector::new();
    let c = p.bind(checksum);
    let r = p.bind(round_number);
    p.finish(format!(
        "SELECT \"unique_id\", \"thrower_steam_id\", \"thrower_name\", \"x\", \"y\", \"z\", \"ticks\", \"convex_hulls_2d\" FROM \"inferno_positions\" WHERE \"match_checksum\" = {c} AND \"round_number\" = {r}"
    ))
}

pub fn decode_inferno_timelines(
    rows: &[PackedInfernoPositions],
) -> Result<Vec<InfernoTimeline>, DatabasePart2Error> {
    rows.iter().map(decode_inferno_positions).collect()
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/inferno-position/decode-inferno-positions.test.ts
#[cfg(test)]
mod tests {
    use super::super::binary::{pack_int32, unaligned_slice};
    use super::*;

    #[test]
    fn decodes_convex_hulls_with_ticks() {
        let packed = PackedInfernoPositions {
            unique_id: "129".to_owned(),
            thrower_steam_id: "76561198000000000".to_owned(),
            thrower_name: "Player".to_owned(),
            x: 659.0625,
            y: -133.1875,
            z: -222.0,
            ticks: pack_int32(&[4556, 4564, 5836]),
            convex_hulls_2d: vec![
                "659.057495,-133.197327".to_owned(),
                "695.025574,-192.709869,659.057495,-133.197327".to_owned(),
                String::new(),
            ],
        };
        let timeline = decode_inferno_positions(&packed).unwrap();
        assert_eq!(
            timeline,
            InfernoTimeline {
                unique_id: "129".to_owned(),
                thrower_steam_id: "76561198000000000".to_owned(),
                thrower_name: "Player".to_owned(),
                x: 659.0625,
                y: -133.1875,
                z: -222.0,
                convex_hulls: vec![
                    InfernoConvexHull {
                        tick: 4556,
                        points: vec![659.057495, -133.197327],
                    },
                    InfernoConvexHull {
                        tick: 4564,
                        points: vec![695.025574, -192.709869, 659.057495, -133.197327],
                    },
                    InfernoConvexHull {
                        tick: 5836,
                        points: vec![],
                    },
                ],
            }
        );
    }

    #[test]
    fn decodes_ticks_not_aligned_on_4_bytes() {
        let wrapped = unaligned_slice(&pack_int32(&[42]));
        let packed = PackedInfernoPositions {
            unique_id: "1".to_owned(),
            thrower_steam_id: "1".to_owned(),
            thrower_name: "Player".to_owned(),
            x: 0.0,
            y: 0.0,
            z: 0.0,
            ticks: wrapped[1..].to_vec(),
            convex_hulls_2d: vec![String::new()],
        };
        let timeline = decode_inferno_positions(&packed).unwrap();
        assert_eq!(
            timeline.convex_hulls,
            vec![InfernoConvexHull { tick: 42, points: vec![] }]
        );
    }

    #[test]
    fn fetch_inferno_timelines_query() {
        let q = build_fetch_inferno_timelines_query("chk", 7);
        assert!(q.sql.contains("FROM \"inferno_positions\""));
        assert_eq!(q.params.len(), 2);
    }
}
