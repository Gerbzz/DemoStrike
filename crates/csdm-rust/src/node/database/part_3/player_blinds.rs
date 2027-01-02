// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/player-blinds/player-blind-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/player-blinds/player-blind-row-to-player-blind.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/player-blinds/fetch-player-blinds.ts
//! Table row DTO, mapper, and query builder for `player_blinds`.

use serde::{Deserialize, Serialize};

use super::sql::{DbError, DbRow, QueryBuilder, SqlExecutor, SqlQuery};
use super::types::{ColumnId, PlayerBlind, TeamNumber};

pub const PLAYER_BLINDS_TABLE: &str = "player_blinds";

/// Selectable row mirroring `PlayerBlindRow` (`player-blind-table.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlayerBlindRow {
    pub id: ColumnId,
    pub match_checksum: String,
    pub round_number: i32,
    pub tick: i32,
    pub duration: f64,
    pub flasher_steam_id: String,
    pub flasher_name: String,
    pub flasher_side: TeamNumber,
    pub is_flasher_controlling_bot: bool,
    pub flashed_steam_id: String,
    pub flashed_name: String,
    pub flashed_side: TeamNumber,
    pub is_flashed_controlling_bot: bool,
    pub is_flashed_facing_flashbang: bool,
}

impl PlayerBlindRow {
    pub fn from_db_row(row: &DbRow) -> Result<Self, DbError> {
        Ok(Self {
            id: row.get_column_id("id")?,
            match_checksum: row.get_string("match_checksum")?,
            round_number: row.get_i32("round_number")?,
            tick: row.get_i32("tick")?,
            duration: row.get_f64("duration")?,
            flasher_steam_id: row.get_string("flasher_steam_id")?,
            flasher_name: row.get_string("flasher_name")?,
            flasher_side: TeamNumber::from_i64(row.get_i64("flasher_side")?),
            is_flasher_controlling_bot: row.get_bool("is_flasher_controlling_bot")?,
            flashed_steam_id: row.get_string("flashed_steam_id")?,
            flashed_name: row.get_string("flashed_name")?,
            flashed_side: TeamNumber::from_i64(row.get_i64("flashed_side")?),
            is_flashed_controlling_bot: row.get_bool("is_flashed_controlling_bot")?,
            is_flashed_facing_flashbang: row.get_bool("is_flashed_facing_flashbang")?,
        })
    }
}

/// Maps a `PlayerBlindRow` into a camelCase `PlayerBlind` DTO (`player-blind-row-to-player-blind.ts`).
pub fn player_blind_row_to_player_blind(row: PlayerBlindRow) -> PlayerBlind {
    PlayerBlind {
        id: row.id,
        match_checksum: row.match_checksum,
        tick: row.tick,
        round_number: row.round_number,
        duration: row.duration,
        flashed_name: row.flashed_name,
        flashed_steam_id: row.flashed_steam_id,
        flashed_side: row.flashed_side,
        is_flashed_controlling_bot: row.is_flashed_controlling_bot,
        flasher_name: row.flasher_name,
        flasher_steam_id: row.flasher_steam_id,
        flasher_side: row.flasher_side,
        is_flasher_controlling_bot: row.is_flasher_controlling_bot,
    }
}

/// Builds `SELECT * FROM player_blinds WHERE match_checksum = $1`.
pub fn build_fetch_player_blinds_query(checksum: &str) -> SqlQuery {
    let mut qb = QueryBuilder::new("SELECT * FROM player_blinds");
    qb.where_eq("match_checksum", checksum);
    qb.build()
}

/// Fetches and maps all player blind events for a match (`fetch-player-blinds.ts`).
pub fn fetch_player_blinds<E: SqlExecutor>(executor: &E, checksum: &str) -> Result<Vec<PlayerBlind>, DbError> {
    let query = build_fetch_player_blinds_query(checksum);
    let rows = executor.query_all(&query)?;
    rows.into_iter()
        .map(|row| PlayerBlindRow::from_db_row(&row).map(player_blind_row_to_player_blind))
        .collect()
}
