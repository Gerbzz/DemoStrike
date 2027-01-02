// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/player-buy/player-buy-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/player-buy/fetch-grenade-buys.ts
//! Table row DTO, mapper, and query builder for `player_buys`.

use serde::{Deserialize, Serialize};

use super::sql::{DbError, DbRow, QueryBuilder, SqlExecutor, SqlQuery};
use super::types::{ColumnId, GrenadeBuy, TeamNumber, WeaponName, WeaponType};

pub const PLAYER_BUYS_TABLE: &str = "player_buys";

/// Row DTO mirroring `PlayerBuyTable` (`player-buy-table.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerBuyRow {
    pub id: ColumnId,
    pub match_checksum: String,
    pub round_number: i32,
    pub tick: i32,
    pub player_steam_id: String,
    pub player_name: String,
    pub player_side: TeamNumber,
    pub weapon_name: WeaponName,
    pub weapon_type: WeaponType,
    pub weapon_unique_id: String,
    pub has_refunded: bool,
}

/// Builds the non-refunded grenade buys query (`fetch-grenade-buys.ts`).
pub fn build_fetch_grenade_buys_query(checksum: &str) -> SqlQuery {
    let mut qb = QueryBuilder::new("SELECT player_steam_id, weapon_name, weapon_unique_id FROM player_buys");
    qb.where_eq("match_checksum", checksum);
    qb.where_eq("weapon_type", WeaponType::Grenade.as_str());
    qb.where_eq("has_refunded", false);
    qb.build()
}

/// Maps a projected row into a `GrenadeBuy` DTO.
pub fn row_to_grenade_buy(row: &DbRow) -> Result<GrenadeBuy, DbError> {
    Ok(GrenadeBuy {
        player_steam_id: row.get_string("player_steam_id")?,
        weapon_name: WeaponName::new(row.get_string("weapon_name")?),
        weapon_unique_id: row.get_string("weapon_unique_id")?,
    })
}

/// Fetches non-refunded grenade buys for a match.
pub fn fetch_grenade_buys<E: SqlExecutor>(executor: &E, checksum: &str) -> Result<Vec<GrenadeBuy>, DbError> {
    let query = build_fetch_grenade_buys_query(checksum);
    let rows = executor.query_all(&query)?;
    rows.iter().map(row_to_grenade_buy).collect()
}
