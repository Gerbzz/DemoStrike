use serde::{Deserialize, Serialize};

use super::sql::{ParamCollector, SqlQuery};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/hostage-pick-up-start/hostage-pick-up-start-table.ts
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HostagePickUpStartRow {
    pub id: String,
    pub match_checksum: String,
    pub round_number: i32,
    pub tick: i32,
    pub player_steam_id: String,
    pub is_player_controlling_bot: bool,
    pub hostage_entity_id: i32,
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HostagePickUpStart {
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

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/hostage-pick-up-start/hostage-pick-up-start-row-to-hostage-pick-up-start.ts
pub fn hostage_pick_up_start_row_to_hostage_pick_up_start(
    row: HostagePickUpStartRow,
) -> HostagePickUpStart {
    HostagePickUpStart {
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

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/hostage-pick-up-start/fetch-hostages-pick-up-start.ts
pub fn build_fetch_hostages_pick_up_start_query(checksum: &str, round_number: i32) -> SqlQuery {
    let mut p = ParamCollector::new();
    let c = p.bind(checksum);
    let r = p.bind(round_number);
    p.finish(format!(
        "SELECT * FROM \"hostage_pick_up_start\" WHERE \"match_checksum\" = {c} AND \"round_number\" = {r} ORDER BY \"tick\""
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hostage_pick_up_start_query_and_mapper() {
        let q = build_fetch_hostages_pick_up_start_query("chk", 2);
        assert!(q.sql.ends_with("ORDER BY \"tick\""));
        let dto = hostage_pick_up_start_row_to_hostage_pick_up_start(HostagePickUpStartRow {
            id: "1".to_owned(),
            match_checksum: "chk".to_owned(),
            round_number: 2,
            tick: 300,
            player_steam_id: "7656".to_owned(),
            is_player_controlling_bot: false,
            hostage_entity_id: 42,
            x: 1.0,
            y: 2.0,
            z: 3.0,
        });
        assert_eq!(dto.hostage_entity_id, 42);
    }
}
