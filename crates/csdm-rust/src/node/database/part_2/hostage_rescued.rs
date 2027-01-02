use serde::{Deserialize, Serialize};

use super::sql::{ParamCollector, SqlQuery};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/hostage-rescued/hostage-rescued-table.ts
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HostageRescuedRow {
    pub id: String,
    pub match_checksum: String,
    pub round_number: i32,
    pub tick: i32,
    pub hostage_entity_id: i32,
    pub player_steam_id: String,
    pub is_player_controlling_bot: bool,
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HostageRescued {
    pub id: String,
    pub match_checksum: String,
    pub round_number: i32,
    pub player_steam_id: String,
    pub is_player_controlling_bot: bool,
    pub hostage_entity_id: i32,
    pub tick: i32,
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/hostage-rescued/hostage-rescued-row-to-hostage-rescued.ts
pub fn hostage_rescued_row_to_hostage_rescued(row: HostageRescuedRow) -> HostageRescued {
    HostageRescued {
        id: row.id,
        match_checksum: row.match_checksum,
        round_number: row.round_number,
        player_steam_id: row.player_steam_id,
        is_player_controlling_bot: row.is_player_controlling_bot,
        hostage_entity_id: row.hostage_entity_id,
        tick: row.tick,
        x: row.x,
        y: row.y,
        z: row.z,
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/hostage-rescued/fetch-hostages-rescued.ts
pub fn build_fetch_hostages_rescued_query(checksum: &str) -> SqlQuery {
    let mut p = ParamCollector::new();
    let c = p.bind(checksum);
    p.finish(format!(
        "SELECT * FROM \"hostage_rescued\" WHERE \"match_checksum\" = {c} ORDER BY \"tick\""
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hostage_rescued_query_and_mapper() {
        let q = build_fetch_hostages_rescued_query("chk");
        assert_eq!(
            q.sql,
            "SELECT * FROM \"hostage_rescued\" WHERE \"match_checksum\" = $1 ORDER BY \"tick\""
        );
        let dto = hostage_rescued_row_to_hostage_rescued(HostageRescuedRow {
            id: "5".to_owned(),
            match_checksum: "chk".to_owned(),
            round_number: 6,
            tick: 888,
            hostage_entity_id: 3,
            player_steam_id: "7656".to_owned(),
            is_player_controlling_bot: false,
            x: 10.0,
            y: 20.0,
            z: 30.0,
        });
        assert_eq!(dto.tick, 888);
    }
}
