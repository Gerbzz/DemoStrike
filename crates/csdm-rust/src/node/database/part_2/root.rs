use serde::{Deserialize, Serialize};

use super::sql::SqlQuery;

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/get-database-size.ts
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DatabaseSizeRow {
    pub size: String,
}

pub fn build_get_database_size_query() -> SqlQuery {
    SqlQuery::static_sql("select pg_size_pretty(pg_database_size(current_database())) as size")
}

pub fn map_database_size_rows(rows: &[DatabaseSizeRow]) -> String {
    rows.first()
        .map(|row| row.size.clone())
        .unwrap_or_else(|| "0 MB".to_owned())
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/get-postgresql-version.ts
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PostgreSqlVersionRow {
    pub server_version: String,
}

pub fn build_get_postgresql_version_query() -> SqlQuery {
    SqlQuery::static_sql("SHOW server_version")
}

pub fn map_postgresql_version_row(rows: &[PostgreSqlVersionRow]) -> Option<String> {
    rows.first().map(|row| row.server_version.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn database_size_query_and_mapper() {
        let q = build_get_database_size_query();
        assert_eq!(
            q.sql,
            "select pg_size_pretty(pg_database_size(current_database())) as size"
        );
        assert_eq!(map_database_size_rows(&[]), "0 MB");
        assert_eq!(
            map_database_size_rows(&[DatabaseSizeRow {
                size: "42 MB".to_owned()
            }]),
            "42 MB"
        );
    }

    #[test]
    fn postgresql_version_query_and_mapper() {
        let q = build_get_postgresql_version_query();
        assert_eq!(q.sql, "SHOW server_version");
        assert_eq!(map_postgresql_version_row(&[]), None);
        assert_eq!(
            map_postgresql_version_row(&[PostgreSqlVersionRow {
                server_version: "16.4".to_owned()
            }]),
            Some("16.4".to_owned())
        );
    }
}
