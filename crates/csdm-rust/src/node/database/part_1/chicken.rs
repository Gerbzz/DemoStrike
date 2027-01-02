// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/chicken-death/chicken-death-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/chicken-death/chicken-death-row-to-chicken-death.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/chicken-death/fetch-chicken-deaths.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/chicken-position/chicken-position-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/chicken-position/fetch-chicken-timelines.ts

use super::positions::{decode_packed_positions, PackedPositions};
use super::types::{ColumnId, DatabaseError, SqlQuery, SqlValue, TimelinePosition};
use serde::{Deserialize, Serialize};

pub const CHICKEN_DEATHS_TABLE: &str = "chicken_deaths";
pub const CHICKEN_POSITIONS_TABLE: &str = "chicken_positions";

/// Row schema matching `ChickenDeathTable` / `ChickenDeathRow`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChickenDeathRow {
    pub id: ColumnId,
    pub match_checksum: String,
    pub tick: i32,
    pub round_number: i32,
    pub weapon_name: String,
    pub killer_steam_id: String,
}

/// Domain DTO matching `ChickenDeath`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChickenDeath {
    pub id: ColumnId,
    pub tick: i32,
    pub match_checksum: String,
    pub round_number: i32,
    pub killer_steam_id: String,
    pub weapon_name: String,
}

/// Row schema matching `ChickenPositionTable`.
/// Columns are parallel big-endian binary arrays storing positions only when they change.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChickenPositionRow {
    pub match_checksum: String,
    pub round_number: i32,
    pub ticks: Vec<u8>,
    pub x: Vec<u8>,
    pub y: Vec<u8>,
    pub z: Vec<u8>,
}

/// Domain DTO matching `ChickenTimeline`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChickenTimeline {
    pub positions: Vec<TimelinePosition>,
}

/// Port of `chickenDeathRowToChickenDeath`.
pub fn chicken_death_row_to_chicken_death(row: &ChickenDeathRow) -> ChickenDeath {
    ChickenDeath {
        id: row.id.clone(),
        tick: row.tick,
        match_checksum: row.match_checksum.clone(),
        round_number: row.round_number,
        killer_steam_id: row.killer_steam_id.clone(),
        weapon_name: row.weapon_name.clone(),
    }
}

/// SQL builder for `fetchChickenDeaths`.
pub fn build_fetch_chicken_deaths_query(checksum: &str) -> SqlQuery {
    SqlQuery::new(
        "SELECT * FROM \"chicken_deaths\" WHERE \"match_checksum\" = $1",
        vec![SqlValue::from(checksum)],
    )
}

/// SQL builder for `fetchChickenTimelines`.
pub fn build_fetch_chicken_timelines_query(checksum: &str, round_number: i32) -> SqlQuery {
    SqlQuery::new(
        "SELECT \"ticks\", \"x\", \"y\", \"z\" FROM \"chicken_positions\" WHERE \"match_checksum\" = $1 AND \"round_number\" = $2",
        vec![SqlValue::from(checksum), SqlValue::from(round_number)],
    )
}

/// Decodes a `ChickenPositionRow` into a `ChickenTimeline`.
pub fn decode_chicken_timeline(row: &ChickenPositionRow) -> Result<ChickenTimeline, DatabaseError> {
    let packed = PackedPositions {
        ticks: &row.ticks,
        x: &row.x,
        y: &row.y,
        z: &row.z,
    };
    Ok(ChickenTimeline {
        positions: decode_packed_positions(&packed)?,
    })
}
