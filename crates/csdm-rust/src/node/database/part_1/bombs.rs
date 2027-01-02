// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/bomb-defuse-start/bomb-defuse-start-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/bomb-defuse-start/bomb-defuse-start-row-to-bomb-defuse-start.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/bomb-defuse-start/fetch-bombs-defuse-start.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/bomb-defused/bomb-defused-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/bomb-defused/bomb-defused-row-to-bomb-defused.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/bomb-defused/fetch-bomb-defused.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/bomb-defused/fetch-bombs-defused.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/bomb-exploded/bomb-exploded-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/bomb-exploded/bomb-exploded-row-to-bomb-exploded.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/bomb-exploded/fetch-bomb-exploded.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/bomb-exploded/fetch-bombs-exploded.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/bomb-plant-start/bomb-plant-start-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/bomb-plant-start/bomb-plant-start-row-to-bomb-plant-start.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/bomb-plant-start/fetch-bombs-plant-start.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/bomb-planted/bomb-planted-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/bomb-planted/bomb-planted-row-to-bomb-planted.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/bomb-planted/fetch-bomb-planted.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/bomb-planted/fetch-bombs-planted.ts

use super::types::{ColumnId, SqlQuery, SqlValue};
use serde::{Deserialize, Serialize};

pub const BOMBS_DEFUSE_START_TABLE: &str = "bombs_defuse_start";
pub const BOMBS_DEFUSED_TABLE: &str = "bombs_defused";
pub const BOMBS_EXPLODED_TABLE: &str = "bombs_exploded";
pub const BOMBS_PLANT_START_TABLE: &str = "bombs_plant_start";
pub const BOMBS_PLANTED_TABLE: &str = "bombs_planted";

// ---------------------------------------------------------------------------
// bomb-defuse-start
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BombDefuseStartRow {
    pub id: ColumnId,
    pub match_checksum: String,
    pub round_number: i32,
    pub tick: i32,
    pub defuser_steam_id: String,
    pub defuser_name: String,
    pub is_defuser_controlling_bot: bool,
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BombDefuseStart {
    pub id: ColumnId,
    pub match_checksum: String,
    pub tick: i32,
    pub round_number: i32,
    pub is_defuser_controlling_bot: bool,
    pub defuser_name: String,
    pub defuser_steam_id: String,
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

pub fn bomb_defuse_start_row_to_bomb_defuse_start(row: &BombDefuseStartRow) -> BombDefuseStart {
    BombDefuseStart {
        id: row.id.clone(),
        match_checksum: row.match_checksum.clone(),
        tick: row.tick,
        round_number: row.round_number,
        is_defuser_controlling_bot: row.is_defuser_controlling_bot,
        defuser_name: row.defuser_name.clone(),
        defuser_steam_id: row.defuser_steam_id.clone(),
        x: row.x,
        y: row.y,
        z: row.z,
    }
}

pub fn build_fetch_bombs_defuse_start_query(checksum: &str, round_number: i32) -> SqlQuery {
    SqlQuery::new(
        "SELECT * FROM \"bombs_defuse_start\" WHERE \"match_checksum\" = $1 AND \"round_number\" = $2",
        vec![SqlValue::from(checksum), SqlValue::from(round_number)],
    )
}

// ---------------------------------------------------------------------------
// bomb-defused
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BombDefusedRow {
    pub id: ColumnId,
    pub match_checksum: String,
    pub round_number: i32,
    pub tick: i32,
    pub site: String,
    pub defuser_steam_id: String,
    pub defuser_name: String,
    pub is_defuser_controlling_bot: bool,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub ct_alive_count: i32,
    pub t_alive_count: i32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BombDefused {
    pub id: ColumnId,
    pub match_checksum: String,
    pub tick: i32,
    pub round_number: i32,
    pub is_defuser_controlling_bot: bool,
    pub defuser_name: String,
    pub defuser_steam_id: String,
    pub site: String,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub ct_alive_count: i32,
    pub t_alive_count: i32,
}

pub fn bomb_defused_row_to_bomb_defused(row: &BombDefusedRow) -> BombDefused {
    BombDefused {
        id: row.id.clone(),
        match_checksum: row.match_checksum.clone(),
        tick: row.tick,
        round_number: row.round_number,
        is_defuser_controlling_bot: row.is_defuser_controlling_bot,
        defuser_name: row.defuser_name.clone(),
        defuser_steam_id: row.defuser_steam_id.clone(),
        site: row.site.clone(),
        x: row.x,
        y: row.y,
        z: row.z,
        ct_alive_count: row.ct_alive_count,
        t_alive_count: row.t_alive_count,
    }
}

pub fn build_fetch_bomb_defused_query(checksum: &str, round_number: i32) -> SqlQuery {
    SqlQuery::new(
        "SELECT \"bombs_defused\".*, COALESCE(\"steam_account_overrides\".\"name\", \"bombs_defused\".\"defuser_name\") AS \"defuser_name\" FROM \"bombs_defused\" LEFT JOIN \"steam_account_overrides\" ON \"bombs_defused\".\"defuser_steam_id\" = \"steam_account_overrides\".\"steam_id\" WHERE \"match_checksum\" = $1 AND \"round_number\" = $2 ORDER BY \"tick\" LIMIT 1",
        vec![SqlValue::from(checksum), SqlValue::from(round_number)],
    )
}

pub fn build_fetch_bombs_defused_query(checksum: &str) -> SqlQuery {
    SqlQuery::new(
        "SELECT * FROM \"bombs_defused\" WHERE \"match_checksum\" = $1",
        vec![SqlValue::from(checksum)],
    )
}

// ---------------------------------------------------------------------------
// bomb-exploded
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BombExplodedRow {
    pub id: ColumnId,
    pub match_checksum: String,
    pub round_number: i32,
    pub tick: i32,
    pub site: String,
    pub planter_steam_id: String,
    pub planter_name: String,
    pub is_planter_controlling_bot: bool,
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BombExploded {
    pub id: ColumnId,
    pub match_checksum: String,
    pub tick: i32,
    pub round_number: i32,
    pub is_planter_controlling_bot: bool,
    pub planter_name: String,
    pub planter_steam_id: String,
    pub site: String,
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

pub fn bomb_exploded_row_to_bomb_exploded(row: &BombExplodedRow) -> BombExploded {
    BombExploded {
        id: row.id.clone(),
        match_checksum: row.match_checksum.clone(),
        tick: row.tick,
        round_number: row.round_number,
        is_planter_controlling_bot: row.is_planter_controlling_bot,
        planter_name: row.planter_name.clone(),
        planter_steam_id: row.planter_steam_id.clone(),
        site: row.site.clone(),
        x: row.x,
        y: row.y,
        z: row.z,
    }
}

pub fn build_fetch_bomb_exploded_query(checksum: &str, round_number: i32) -> SqlQuery {
    SqlQuery::new(
        "SELECT \"bombs_exploded\".*, COALESCE(\"steam_account_overrides\".\"name\", \"bombs_exploded\".\"planter_name\") AS \"planter_name\" FROM \"bombs_exploded\" LEFT JOIN \"steam_account_overrides\" ON \"bombs_exploded\".\"planter_steam_id\" = \"steam_account_overrides\".\"steam_id\" WHERE \"match_checksum\" = $1 AND \"round_number\" = $2 ORDER BY \"tick\" LIMIT 1",
        vec![SqlValue::from(checksum), SqlValue::from(round_number)],
    )
}

pub fn build_fetch_bombs_exploded_query(checksum: &str) -> SqlQuery {
    SqlQuery::new(
        "SELECT * FROM \"bombs_exploded\" WHERE \"match_checksum\" = $1",
        vec![SqlValue::from(checksum)],
    )
}

// ---------------------------------------------------------------------------
// bomb-plant-start
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BombPlantStartRow {
    pub id: ColumnId,
    pub match_checksum: String,
    pub round_number: i32,
    pub tick: i32,
    pub site: String,
    pub planter_steam_id: String,
    pub planter_name: String,
    pub is_planter_controlling_bot: bool,
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BombPlantStart {
    pub id: ColumnId,
    pub match_checksum: String,
    pub tick: i32,
    pub round_number: i32,
    pub is_planter_controlling_bot: bool,
    pub planter_name: String,
    pub planter_steam_id: String,
    pub site: String,
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

pub fn bomb_plant_start_row_to_bomb_plant_start(row: &BombPlantStartRow) -> BombPlantStart {
    BombPlantStart {
        id: row.id.clone(),
        match_checksum: row.match_checksum.clone(),
        tick: row.tick,
        round_number: row.round_number,
        is_planter_controlling_bot: row.is_planter_controlling_bot,
        planter_name: row.planter_name.clone(),
        planter_steam_id: row.planter_steam_id.clone(),
        site: row.site.clone(),
        x: row.x,
        y: row.y,
        z: row.z,
    }
}

pub fn build_fetch_bombs_plant_start_query(checksum: &str, round_number: i32) -> SqlQuery {
    SqlQuery::new(
        "SELECT * FROM \"bombs_plant_start\" WHERE \"match_checksum\" = $1 AND \"round_number\" = $2",
        vec![SqlValue::from(checksum), SqlValue::from(round_number)],
    )
}

// ---------------------------------------------------------------------------
// bomb-planted
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BombPlantedRow {
    pub id: ColumnId,
    pub match_checksum: String,
    pub round_number: i32,
    pub tick: i32,
    pub site: String,
    pub planter_steam_id: String,
    pub planter_name: String,
    pub is_planter_controlling_bot: bool,
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BombPlanted {
    pub id: ColumnId,
    pub match_checksum: String,
    pub tick: i32,
    pub round_number: i32,
    pub is_planter_controlling_bot: bool,
    pub planter_name: String,
    pub planter_steam_id: String,
    pub site: String,
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

pub fn bomb_planted_row_to_bomb_planted(row: &BombPlantedRow) -> BombPlanted {
    BombPlanted {
        id: row.id.clone(),
        match_checksum: row.match_checksum.clone(),
        tick: row.tick,
        round_number: row.round_number,
        is_planter_controlling_bot: row.is_planter_controlling_bot,
        planter_name: row.planter_name.clone(),
        planter_steam_id: row.planter_steam_id.clone(),
        site: row.site.clone(),
        x: row.x,
        y: row.y,
        z: row.z,
    }
}

pub fn build_fetch_bomb_planted_query(checksum: &str, round_number: i32) -> SqlQuery {
    SqlQuery::new(
        "SELECT \"bombs_planted\".*, COALESCE(\"steam_account_overrides\".\"name\", \"bombs_planted\".\"planter_name\") AS \"planter_name\" FROM \"bombs_planted\" LEFT JOIN \"steam_account_overrides\" ON \"bombs_planted\".\"planter_steam_id\" = \"steam_account_overrides\".\"steam_id\" WHERE \"match_checksum\" = $1 AND \"round_number\" = $2 LIMIT 1",
        vec![SqlValue::from(checksum), SqlValue::from(round_number)],
    )
}

pub fn build_fetch_bombs_planted_query(checksum: &str) -> SqlQuery {
    SqlQuery::new(
        "SELECT * FROM \"bombs_planted\" WHERE \"match_checksum\" = $1",
        vec![SqlValue::from(checksum)],
    )
}
