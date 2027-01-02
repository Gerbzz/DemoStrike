// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/player-economies/player-economy-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/player-economies/player-economy-row-to-player-economy.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/player-economies/fetch-player-economies.ts
//! Table row DTO, mapper, and query builder for `player_economies`.

use serde::{Deserialize, Serialize};

use super::sql::{DbError, DbRow, QueryBuilder, SqlExecutor, SqlQuery};
use super::types::{ColumnId, EconomyType, PlayerEconomy, TeamNumber};

pub const PLAYER_ECONOMIES_TABLE: &str = "player_economies";

/// Selectable row mirroring `PlayerEconomyRow` (`player-economy-table.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerEconomyRow {
    pub id: ColumnId,
    pub match_checksum: String,
    pub round_number: i32,
    pub player_steam_id: String,
    pub player_name: String,
    pub player_side: TeamNumber,
    pub start_money: i32,
    pub money_spent: i32,
    pub equipment_value: i32,
    #[serde(rename = "type")]
    pub economy_type: EconomyType,
}

impl PlayerEconomyRow {
    pub fn from_db_row(row: &DbRow) -> Result<Self, DbError> {
        let id = row.get_column_id("id")?;
        let raw_type = row.get_string("type")?;
        let economy_type = EconomyType::from_db_str(&raw_type).ok_or(DbError::InvalidEnumValue {
            column: "type".to_owned(),
            value: raw_type,
        })?;
        Ok(Self {
            id,
            match_checksum: row.get_string("match_checksum")?,
            round_number: row.get_i32("round_number")?,
            player_steam_id: row.get_string("player_steam_id")?,
            player_name: row.get_string("player_name")?,
            player_side: TeamNumber::from_i64(row.get_i64("player_side")?),
            start_money: row.get_i32("start_money")?,
            money_spent: row.get_i32("money_spent")?,
            equipment_value: row.get_i32("equipment_value")?,
            economy_type,
        })
    }
}

/// Maps a `PlayerEconomyRow` into a `PlayerEconomy` DTO (`player-economy-row-to-player-economy.ts`).
pub fn player_economy_row_to_player_economy(row: PlayerEconomyRow) -> PlayerEconomy {
    PlayerEconomy {
        id: row.id,
        match_checksum: row.match_checksum,
        round_number: row.round_number,
        player_steam_id: row.player_steam_id,
        player_side: row.player_side,
        equipment_value: row.equipment_value,
        money_spent: row.money_spent,
        player_name: row.player_name,
        start_money: row.start_money,
        economy_type: row.economy_type,
    }
}

/// Builds `SELECT * FROM player_economies WHERE match_checksum = $1 ORDER BY round_number ASC`.
pub fn build_fetch_players_economies_query(checksum: &str) -> SqlQuery {
    let mut qb = QueryBuilder::new("SELECT * FROM player_economies");
    qb.where_eq("match_checksum", checksum);
    qb.add_order_by("round_number ASC");
    qb.build()
}

/// Fetches and maps player economy rows for a match (`fetch-player-economies.ts`).
pub fn fetch_players_economies<E: SqlExecutor>(executor: &E, checksum: &str) -> Result<Vec<PlayerEconomy>, DbError> {
    let query = build_fetch_players_economies_query(checksum);
    let rows = executor.query_all(&query)?;
    rows.into_iter()
        .map(|row| PlayerEconomyRow::from_db_row(&row).map(player_economy_row_to_player_economy))
        .collect()
}
