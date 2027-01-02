// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/player-position-samples/player-position-sample-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/player-position-samples/read-position-sample-points.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/player-position-samples/read-position-sample-points.test.ts
//! Binary packed heatmap position samples table DTO and point reader.

use serde::{Deserialize, Serialize};

use super::pack_values::BigEndianView;
use super::types::{Point, RadarLevel, TeamNumber};

pub const PLAYER_POSITION_SAMPLES_TABLE: &str = "player_position_samples";

/// Row DTO mirroring `PlayerPositionSampleTable` (`player-position-sample-table.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerPositionSampleRow {
    pub match_checksum: String,
    pub round_number: i32,
    pub player_steam_id: String,
    pub side: TeamNumber,
    pub ticks: Vec<u8>,
    pub x: Vec<u8>,
    pub y: Vec<u8>,
    pub z: Vec<u8>,
}

/// Borrowed packed coordinate buffers for `read_position_sample_points`.
#[derive(Debug, Clone, Copy)]
pub struct PackedPositionSamples<'a> {
    pub ticks: &'a [u8],
    pub x: &'a [u8],
    pub y: &'a [u8],
    pub z: &'a [u8],
}

/// Tick-window and radar-level filter options (`read-position-sample-points.ts`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PositionSampleOptions {
    /// Inclusive lower tick bound.
    pub start_tick: i32,
    /// Inclusive upper tick bound (`None` = unbounded).
    pub end_tick: Option<i32>,
    /// Optional Z threshold separating upper and lower radar levels.
    pub threshold_z: Option<f32>,
    pub radar_level: RadarLevel,
}

/// Reads heatmap points from packed big-endian samples for one player in one round.
pub fn read_position_sample_points(packed: PackedPositionSamples<'_>, options: PositionSampleOptions) -> Vec<Point> {
    let ticks = BigEndianView::new(packed.ticks);
    let x = BigEndianView::new(packed.x);
    let y = BigEndianView::new(packed.y);
    let z = BigEndianView::new(packed.z);
    let count = packed.ticks.len() / 4;
    let mut points = Vec::new();

    for index in 0..count {
        let offset = index * 4;
        let tick = ticks.get_i32(offset);
        if tick < options.start_tick {
            continue;
        }
        if let Some(end_tick) = options.end_tick
            && tick > end_tick
        {
            break;
        }
        if let Some(threshold_z) = options.threshold_z {
            let position_z = z.get_f32(offset);
            let is_visible = match options.radar_level {
                RadarLevel::Upper => position_z >= threshold_z,
                RadarLevel::Lower => position_z < threshold_z,
            };
            if !is_visible {
                continue;
            }
        }

        points.push(Point {
            x: x.get_f32(offset),
            y: y.get_f32(offset),
        });
    }

    points
}
