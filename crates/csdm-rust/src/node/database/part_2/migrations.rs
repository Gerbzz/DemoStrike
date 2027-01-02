use serde::{Deserialize, Serialize};

use super::sql::{ColumnDef, CreateTablePlan, ParamCollector, SqlQuery};
use super::types::{DatabasePart2Error, is_pg_error_code, pg_error_code};

pub const CURRENT_SCHEMA_VERSION: i32 = 18;

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/create-table/create-cameras-table.ts
pub fn build_create_cameras_table_ddl() -> CreateTablePlan {
    CreateTablePlan::new("cameras")
        .if_not_exists()
        .column(
            ColumnDef::new("id", "uuid")
                .primary_key()
                .not_null()
                .default_expr("gen_random_uuid()"),
        )
        .column(ColumnDef::new("game", "varchar").not_null())
        .column(ColumnDef::new("name", "text").not_null())
        .column(ColumnDef::new("map_name", "varchar").not_null())
        .column(ColumnDef::new("x", "float8").not_null())
        .column(ColumnDef::new("y", "float8").not_null())
        .column(ColumnDef::new("z", "float8").not_null())
        .column(ColumnDef::new("pitch", "float8").not_null())
        .column(ColumnDef::new("yaw", "float8").not_null())
        .column(ColumnDef::new("comment", "text").not_null().default_expr("''"))
        .column(ColumnDef::new("color", "varchar").not_null())
        .unique_constraint("cameras_game_name_map_unique", &["game", "name", "map_name"])
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/create-table/create-renown-accounts-table.ts
pub fn build_create_renown_accounts_table_ddl() -> CreateTablePlan {
    CreateTablePlan::new("renown_accounts")
        .if_not_exists()
        .column(ColumnDef::new("steam_id", "varchar").primary_key().not_null())
        .column(ColumnDef::new("nickname", "varchar").not_null())
        .column(ColumnDef::new("avatar_url", "varchar").not_null())
        .column(ColumnDef::new("is_current", "boolean").not_null())
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/create-table/create-round-comments-table.ts
pub fn build_create_round_comments_table_ddl() -> CreateTablePlan {
    CreateTablePlan::new("round_comments")
        .if_not_exists()
        .column(ColumnDef::new("match_checksum", "varchar").not_null())
        .column(ColumnDef::new("number", "integer").not_null())
        .column(ColumnDef::new("comment", "text").not_null().default_expr("''"))
        .primary_key_constraint("round_comments_pkey", &["match_checksum", "number"])
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/ensure-migrations-table-exists.ts
pub fn build_ensure_migrations_table_ddl() -> CreateTablePlan {
    CreateTablePlan::new("migrations")
        .if_not_exists()
        .column(ColumnDef::new("schema_version", "integer").not_null().unique())
        .column(ColumnDef::new("run_at", "timestamptz").not_null())
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/fetch-migrations.ts
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MigrationRecord {
    pub version: i32,
    pub date: String,
}

pub fn build_fetch_migrations_query(limit: i32) -> SqlQuery {
    let mut p = ParamCollector::new();
    let lim = p.bind(limit);
    p.finish(format!(
        "SELECT \"schema_version\" AS \"version\", to_char(run_at, 'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"') AS \"date\" FROM \"migrations\" ORDER BY \"run_at\" DESC LIMIT {lim}"
    ))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/get-all-migrations.ts
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct MigrationDescriptor {
    pub schema_version: i32,
    pub module_path: &'static str,
}

/// Ordered registry matching upstream `getAllMigrations()` import list (v1 tables + v2..v18).
pub const ALL_MIGRATION_MODULES: &[&str] = &[
    "./v1/create-timestamps-table",
    "./v1/create-demos-table",
    "./v1/create-demo-paths-table",
    "./v1/create-matches-table",
    "./v1/create-rounds-table",
    "./v1/create-teams-table",
    "./v1/create-kills-table",
    "./v1/create-players-table",
    "./v1/create-maps-table",
    "./v1/create-shots-table",
    "./v1/create-ignored-steam-accounts-table",
    "./v1/create-player-blinds-table",
    "./v1/create-damages-table",
    "./v1/create-player-positions-table",
    "./v1/create-inferno-positions-table",
    "./v1/create-grenade-positions-table",
    "./v1/create-chat-messages-table",
    "./v1/create-clutches-table",
    "./v1/create-bombs-defuse-start-table",
    "./v1/create-bombs-defused-table",
    "./v1/create-bombs-planted-table",
    "./v1/create-bombs-exploded-table",
    "./v1/create-bombs-plant-start-table",
    "./v1/create-player-economies-table",
    "./v1/create-player-buys-table",
    "./v1/create-hostage-pick-up-start-table",
    "./v1/create-hostage-picked-up-table",
    "./v1/create-hostage-rescued-table",
    "./v1/create-hostage-positions-table",
    "./v1/create-steam-accounts-table",
    "./v1/create-comments-table",
    "./v1/create-tags-table",
    "./v1/create-checksum-tags-table",
    "./v1/create-chicken-deaths-table",
    "./v1/create-chicken-positions-table",
    "./v1/create-he-grenades-explode-table",
    "./v1/create-decoys-start-table",
    "./v1/create-smokes-start-table",
    "./v1/create-flashbangs-explode-table",
    "./v1/create-grenade-bounces-table",
    "./v1/create-grenade-projectiles-destroy-table",
    "./v1/create-faceit-accounts-table",
    "./v1/create-faceit-matches-table",
    "./v1/create-faceit-match-players-table",
    "./v1/create-faceit-match-teams-table",
    "./v1/create-player-comments-table",
    "./v1/create-downloads-history-table",
    "./v2/create-round-tags-table",
    "./v3",
    "./v4",
    "./v5",
    "./v6",
    "./v7",
    "./v8",
    "./v9",
    "./v10",
    "./v11",
    "./v12",
    "./v13",
    "./v14",
    "./v15",
    "./v16",
    "./v17",
    "./v18",
];

pub fn sort_migrations(mut migrations: Vec<MigrationDescriptor>) -> Vec<MigrationDescriptor> {
    migrations.sort_by_key(|m| m.schema_version);
    migrations
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/introspection.ts
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TableSchemaInfo {
    pub name: String,
    pub columns: Vec<String>,
}

pub fn table_has_column(
    tables: &[TableSchemaInfo],
    table_name: &str,
    column_name: &str,
) -> Result<bool, DatabasePart2Error> {
    let table = tables
        .iter()
        .find(|t| t.name == table_name)
        .ok_or_else(|| DatabasePart2Error::TableNotFound(table_name.to_owned()))?;
    Ok(table.columns.iter().any(|c| c == column_name))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/migrate-database.ts
pub fn build_get_current_schema_version_query() -> SqlQuery {
    SqlQuery::static_sql(
        "SELECT \"schema_version\" AS \"schemaVersion\" FROM \"migrations\" ORDER BY \"schema_version\" DESC LIMIT 1",
    )
}

pub fn build_record_migration_version_query(schema_version: i32) -> SqlQuery {
    let mut p = ParamCollector::new();
    let v = p.bind(schema_version);
    p.finish(format!(
        "INSERT INTO \"migrations\" (\"schema_version\", \"run_at\") VALUES ({v}, now())"
    ))
}

pub fn resolve_schema_version_or_zero(
    result: Result<Option<i32>, DatabasePart2Error>,
) -> Result<i32, DatabasePart2Error> {
    match result {
        Ok(Some(version)) => Ok(version),
        Ok(None) => Ok(0),
        Err(ref err) if is_pg_error_code(err, pg_error_code::UNDEFINED_TABLE) => Ok(0),
        Err(err) => Err(err),
    }
}

pub fn assert_database_schema_version_matches(actual: i32) -> Result<(), DatabasePart2Error> {
    if actual != CURRENT_SCHEMA_VERSION {
        return Err(DatabasePart2Error::DatabaseSchemaVersionMismatch {
            actual,
            expected: CURRENT_SCHEMA_VERSION,
        });
    }
    Ok(())
}

pub fn get_migrations_for_upgrade(
    migrations: &[MigrationDescriptor],
    current_schema_version: i32,
) -> Vec<MigrationDescriptor> {
    let mut pending: Vec<MigrationDescriptor> = migrations
        .iter()
        .copied()
        .filter(|m| {
            m.schema_version > current_schema_version && m.schema_version <= CURRENT_SCHEMA_VERSION
        })
        .collect();
    pending.sort_by_key(|m| m.schema_version);
    pending
}

#[derive(Debug, Clone, PartialEq)]
pub struct MigrationExecutionPlan {
    pub should_reset_database: bool,
    pub ensure_migrations_table: CreateTablePlan,
    pub pending_migrations: Vec<MigrationDescriptor>,
    pub record_version_query: Option<SqlQuery>,
}

pub fn plan_database_migration(
    current_schema_version: i32,
    existing_tables_count: usize,
    all_migrations: &[MigrationDescriptor],
) -> Result<MigrationExecutionPlan, DatabasePart2Error> {
    if current_schema_version > CURRENT_SCHEMA_VERSION {
        return Err(DatabasePart2Error::DatabaseSchemaVersionMismatch {
            actual: current_schema_version,
            expected: CURRENT_SCHEMA_VERSION,
        });
    }
    let should_reset_database = current_schema_version == 0 && existing_tables_count > 0;
    let effective_version = if should_reset_database {
        0
    } else {
        current_schema_version
    };
    let ensure_migrations_table = build_ensure_migrations_table_ddl();
    if effective_version >= CURRENT_SCHEMA_VERSION {
        return Ok(MigrationExecutionPlan {
            should_reset_database,
            ensure_migrations_table,
            pending_migrations: Vec::new(),
            record_version_query: None,
        });
    }
    let pending_migrations = get_migrations_for_upgrade(all_migrations, effective_version);
    Ok(MigrationExecutionPlan {
        should_reset_database,
        ensure_migrations_table,
        pending_migrations,
        record_version_query: Some(build_record_migration_version_query(CURRENT_SCHEMA_VERSION)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_table_ddls_match_upstream() {
        assert!(build_create_cameras_table_ddl().to_sql().contains("gen_random_uuid()"));
        assert!(build_create_cameras_table_ddl().to_sql().contains("cameras_game_name_map_unique"));
        assert!(build_create_renown_accounts_table_ddl().to_sql().contains("\"steam_id\" varchar NOT NULL PRIMARY KEY"));
        assert!(build_create_round_comments_table_ddl().to_sql().contains("round_comments_pkey"));
        assert!(build_ensure_migrations_table_ddl().to_sql().contains("\"schema_version\" integer NOT NULL UNIQUE"));
    }

    #[test]
    fn introspection_and_migration_planning() {
        let tables = vec![TableSchemaInfo {
            name: "matches".to_owned(),
            columns: vec!["checksum".to_owned(), "map_geometry_checksum".to_owned()],
        }];
        assert!(table_has_column(&tables, "matches", "map_geometry_checksum").unwrap());
        assert!(!table_has_column(&tables, "matches", "missing").unwrap());
        assert!(matches!(
            table_has_column(&tables, "nope", "col"),
            Err(DatabasePart2Error::TableNotFound(_))
        ));

        let undef = DatabasePart2Error::Database {
            code: Some(pg_error_code::UNDEFINED_TABLE.to_owned()),
            message: "relation migrations does not exist".to_owned(),
        };
        assert_eq!(resolve_schema_version_or_zero(Err(undef)).unwrap(), 0);
        assert!(assert_database_schema_version_matches(CURRENT_SCHEMA_VERSION).is_ok());
        assert!(assert_database_schema_version_matches(17).is_err());

        let all = [
            MigrationDescriptor { schema_version: 18, module_path: "./v18" },
            MigrationDescriptor { schema_version: 16, module_path: "./v16" },
            MigrationDescriptor { schema_version: 19, module_path: "./v19" },
        ];
        let plan = plan_database_migration(15, 10, &all).unwrap();
        assert!(!plan.should_reset_database);
        assert_eq!(plan.pending_migrations.len(), 2);
        assert_eq!(plan.pending_migrations[0].schema_version, 16);
        assert_eq!(plan.pending_migrations[1].schema_version, 18);
        assert!(plan.record_version_query.is_some());

        let reset_plan = plan_database_migration(0, 5, &all).unwrap();
        assert!(reset_plan.should_reset_database);
        assert_eq!(ALL_MIGRATION_MODULES.len(), 64);
        assert_eq!(build_fetch_migrations_query(10).params.len(), 1);
    }
}
