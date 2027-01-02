use super::sql::{ParamCollector, SqlQuery};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/json/fetch-matches-for-json-export.ts
/// Tables queried in parallel per match when assembling JSON export payloads (`MatchJson`).
pub const JSON_EXPORT_CHILD_TABLES: &[&str] = &[
    "players",
    "rounds",
    "kills",
    "clutches",
    "bombs_planted",
    "bombs_defused",
    "bombs_exploded",
    "hostage_rescued",
    "damages",
    "player_blinds",
    "player_economies",
    "shots",
    "chat_messages",
    "chicken_deaths",
    "grenade_projectiles_destroy",
];

#[derive(Debug, Clone, PartialEq)]
pub struct JsonExportQueryPlan {
    pub matches_query: SqlQuery,
    pub child_tables: Vec<String>,
}

pub fn build_fetch_matches_for_json_export_query(checksums: &[String]) -> Option<JsonExportQueryPlan> {
    if checksums.is_empty() {
        return None;
    }
    let mut p = ParamCollector::new();
    let list = p.bind_in(checksums.iter().cloned());
    let matches_query = p.finish(format!(
        "SELECT \"matches\".*, \"demos\".*, \"comments\".\"comment\" FROM \"matches\" INNER JOIN \"demos\" ON \"demos\".\"checksum\" = \"matches\".\"checksum\" LEFT JOIN \"comments\" ON \"comments\".\"checksum\" = \"matches\".\"checksum\" WHERE \"matches\".\"checksum\" IN {list}"
    ));
    Some(JsonExportQueryPlan {
        matches_query,
        child_tables: JSON_EXPORT_CHILD_TABLES
            .iter()
            .map(|t| (*t).to_owned())
            .collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_export_query_plan() {
        assert!(build_fetch_matches_for_json_export_query(&[]).is_none());
        let plan = build_fetch_matches_for_json_export_query(&["c1".to_owned(), "c2".to_owned()]).unwrap();
        assert!(plan.matches_query.sql.contains("LEFT JOIN \"comments\""));
        assert!(plan.matches_query.sql.contains("IN ($1, $2)"));
        assert_eq!(plan.child_tables.len(), 15);
        assert!(plan.child_tables.contains(&"grenade_projectiles_destroy".to_owned()));
    }
}
