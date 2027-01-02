// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/clutches/clutch-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/clutches/clutch-row-to-clutch.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/clutches/fetch-cluches.ts

use super::types::{ColumnId, SqlQuery, SqlValue, TeamNumber};
use serde::{Deserialize, Serialize};

pub const TABLE_NAME: &str = "clutches";

/// Row schema matching `ClutchTable` / `ClutchRow`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClutchRow {
    pub id: ColumnId,
    pub match_checksum: String,
    pub round_number: i32,
    pub tick: i32,
    pub opponent_count: i32,
    pub side: TeamNumber,
    pub won: bool,
    pub clutcher_steam_id: String,
    pub clutcher_name: String,
    pub has_clutcher_survived: bool,
    pub clutcher_kill_count: i32,
}

/// Domain DTO matching `Clutch`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Clutch {
    pub id: ColumnId,
    pub match_checksum: String,
    pub round_number: i32,
    pub tick: i32,
    pub clutcher_name: String,
    pub clutcher_steam_id: String,
    pub won: bool,
    pub opponent_count: i32,
    pub side: TeamNumber,
    pub has_clutcher_survived: bool,
    pub clutcher_kill_count: i32,
}

/// Port of `clutchRowToClutch`.
pub fn clutch_row_to_clutch(row: &ClutchRow) -> Clutch {
    Clutch {
        id: row.id.clone(),
        match_checksum: row.match_checksum.clone(),
        round_number: row.round_number,
        tick: row.tick,
        clutcher_name: row.clutcher_name.clone(),
        clutcher_steam_id: row.clutcher_steam_id.clone(),
        won: row.won,
        opponent_count: row.opponent_count,
        side: row.side,
        has_clutcher_survived: row.has_clutcher_survived,
        clutcher_kill_count: row.clutcher_kill_count,
    }
}

/// SQL builder for `fetchClutches` (`fetch-cluches.ts`).
pub fn build_fetch_clutches_query(checksum: &str) -> SqlQuery {
    SqlQuery::new(
        "SELECT * FROM \"clutches\" WHERE \"match_checksum\" = $1",
        vec![SqlValue::from(checksum)],
    )
}
