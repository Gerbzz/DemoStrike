// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/migration-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/migration.ts
//! PostgreSQL schema migrations registry covering v1 through v18 (66 upstream files).

pub mod v1_a;
pub mod v1_b;
pub mod v1_c;
pub mod v2_to_v18;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::sql::{DbError, SqlExecutor, SqlQuery};

pub const MIGRATIONS_TABLE: &str = "migrations";
pub const LATEST_SCHEMA_VERSION: i32 = 18;

/// Row DTO mirroring `MigrationTable` (`migration-table.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MigrationTableRow {
    pub schema_version: i32,
    pub run_at: DateTime<Utc>,
}

/// Ordered DDL/DML migration mirroring `Migration` (`migration.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Migration {
    pub schema_version: i32,
    pub name: String,
    pub statements: Vec<SqlQuery>,
}

impl Migration {
    pub fn new(schema_version: i32, name: impl Into<String>, statements: Vec<SqlQuery>) -> Self {
        Self {
            schema_version,
            name: name.into(),
            statements,
        }
    }

    /// Executes every SQL statement in this migration against an executor.
    pub fn run<E: SqlExecutor>(&self, executor: &mut E) -> Result<(), DbError> {
        for stmt in &self.statements {
            executor.execute(stmt)?;
        }
        Ok(())
    }
}

/// Returns all 47 v1 table creation migrations in deterministic order.
pub fn v1_migrations() -> Vec<Migration> {
    let mut list = v1_a::v1_a_migrations();
    list.extend(v1_b::v1_b_migrations());
    list.extend(v1_c::v1_c_migrations());
    list
}

/// Returns all schema migrations from v1 through v18.
pub fn all_migrations() -> Vec<Migration> {
    let mut list = v1_migrations();
    list.extend(v2_to_v18::v2_to_v18_migrations());
    list
}

/// Returns pending migrations with `schema_version > current_version`.
pub fn pending_migrations(current_version: i32) -> Vec<Migration> {
    all_migrations()
        .into_iter()
        .filter(|m| m.schema_version > current_version)
        .collect()
}
