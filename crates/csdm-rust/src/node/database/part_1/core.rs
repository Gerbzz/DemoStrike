// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/connect-database.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/copy-csv-into-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/create-database-if-not-exists.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/database-schema-version-mismatch-error.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/database.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/delete-positions.ts

use super::types::{
    escape_identifier, DatabaseConnectionSettings, DatabaseError, DatabaseMode, DatabaseSettings,
    PostgresqlErrorCode, SqlQuery, SqlValue,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

pub const DEFAULT_CONNECTION_TIMEOUT_MS: u64 = 10_000;
pub const INGESTION_POOL_MAX_CONNECTIONS: usize = 8;
pub const INGESTION_POOL_OPTIONS: &str = "-c synchronous_commit=off";
pub const MAINTENANCE_DATABASE: &str = "postgres";

/// Options for `copyCsvIntoTable`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CopyCsvOptions {
    pub csv_file_path: String,
    pub table_name: String,
    pub columns: Vec<String>,
}

/// Builds the PostgreSQL `COPY ... FROM STDIN` SQL statement matching `copy-csv-into-table.ts`.
pub fn build_copy_csv_sql(table_name: &str, columns: &[&str]) -> String {
    let column_names = columns
        .iter()
        .map(|col| escape_identifier(col))
        .collect::<Vec<_>>()
        .join(",");
    format!(
        "COPY {}({}) FROM STDIN WITH (FORMAT csv, DELIMITER ',', ENCODING 'UTF8')",
        escape_identifier(table_name),
        column_names
    )
}

/// SQL builder for checking database existence inside `create-database-if-not-exists.ts`.
pub fn build_check_database_exists_query(database_name: &str) -> SqlQuery {
    SqlQuery::new(
        "SELECT 1 FROM pg_database WHERE datname = $1",
        vec![SqlValue::from(database_name)],
    )
}

/// SQL builder for creating the app database with UTF-8 encoding (`create-database-if-not-exists.ts`).
pub fn build_create_database_sql(database_name: &str) -> String {
    format!(
        "CREATE DATABASE {} WITH ENCODING 'UTF8'",
        escape_identifier(database_name)
    )
}

/// Returns true when the PostgreSQL SQLSTATE indicates another process already created the database.
pub fn is_duplicate_database_error(sqlstate: Option<&str>) -> bool {
    sqlstate
        .and_then(PostgresqlErrorCode::from_code)
        == Some(PostgresqlErrorCode::DuplicateDatabase)
}

/// Port of `DatabaseSchemaVersionMismatch`.
pub fn database_schema_version_mismatch_error(
    database_schema_version: i64,
    app_schema_version: i64,
) -> DatabaseError {
    DatabaseError::DatabaseSchemaVersionMismatch {
        database_schema_version,
        app_schema_version,
    }
}

/// Action chosen by `connectDatabase` based on `DatabaseSettings`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConnectDatabasePlan {
    StartEmbeddedThenConnect,
    ConnectExternal(DatabaseConnectionSettings),
}

/// Resolves whether `connectDatabase` starts the embedded server or uses external connection settings.
pub fn resolve_connect_database_plan(settings: &DatabaseSettings) -> ConnectDatabasePlan {
    match settings.effective_mode() {
        DatabaseMode::Embedded => ConnectDatabasePlan::StartEmbeddedThenConnect,
        DatabaseMode::External => ConnectDatabasePlan::ConnectExternal(settings.as_connection_settings()),
    }
}

/// Configuration snapshot mirroring the primary and ingestion pools in `database.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PoolConfiguration {
    pub settings: DatabaseConnectionSettings,
    pub primary_connection_timeout_ms: u64,
    pub ingestion_max_connections: usize,
    pub ingestion_connection_timeout_ms: u64,
    pub ingestion_options: String,
    pub log_database_queries: bool,
}

impl PoolConfiguration {
    pub fn from_settings(settings: DatabaseConnectionSettings, log_database_queries: bool) -> Self {
        Self {
            settings,
            primary_connection_timeout_ms: DEFAULT_CONNECTION_TIMEOUT_MS,
            ingestion_max_connections: INGESTION_POOL_MAX_CONNECTIONS,
            ingestion_connection_timeout_ms: 0,
            ingestion_options: INGESTION_POOL_OPTIONS.to_owned(),
            log_database_queries,
        }
    }
}

/// Tracks active connection state, checked-out ingestion clients, and pending acquisitions,
/// faithfully modeling the lifecycle invariants in `database.ts`.
#[derive(Debug, Default)]
pub struct DatabasePoolState {
    pool_generation: u64,
    connected: bool,
    connection_settings: Option<DatabaseConnectionSettings>,
    pool_config: Option<PoolConfiguration>,
    next_client_id: u64,
    active_ingestion_clients: BTreeSet<u64>,
    pending_acquisitions: BTreeSet<u64>,
    aborted_client_ids: Vec<u64>,
    rejected_acquisition_ids: Vec<u64>,
}

impl DatabasePoolState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn create_connection(
        &mut self,
        settings: DatabaseConnectionSettings,
        log_database_queries: bool,
    ) {
        self.discard_ingestion_pool();
        self.pool_generation += 1;
        self.connected = true;
        self.pool_config = Some(PoolConfiguration::from_settings(
            settings.clone(),
            log_database_queries,
        ));
        self.connection_settings = Some(settings);
    }

    pub fn is_connected(&self) -> bool {
        self.connected && self.pool_config.is_some()
    }

    pub fn connection_settings(&self) -> Result<&DatabaseConnectionSettings, DatabaseError> {
        self.connection_settings
            .as_ref()
            .ok_or(DatabaseError::NotConnected)
    }

    pub fn pool_generation(&self) -> u64 {
        self.pool_generation
    }

    pub fn active_ingestion_count(&self) -> usize {
        self.active_ingestion_clients.len()
    }

    pub fn pending_acquisition_count(&self) -> usize {
        self.pending_acquisitions.len()
    }

    pub fn aborted_clients(&self) -> &[u64] {
        &self.aborted_client_ids
    }

    pub fn rejected_acquisitions(&self) -> &[u64] {
        &self.rejected_acquisition_ids
    }

    pub fn begin_acquisition(&mut self) -> Result<(u64, u64), DatabaseError> {
        if !self.is_connected() {
            return Err(DatabaseError::NotConnected);
        }
        self.next_client_id += 1;
        let id = self.next_client_id;
        self.pending_acquisitions.insert(id);
        Ok((id, self.pool_generation))
    }

    pub fn complete_acquisition(
        &mut self,
        acquisition_id: u64,
        acquired_generation: u64,
    ) -> Result<u64, DatabaseError> {
        let was_pending = self.pending_acquisitions.remove(&acquisition_id);
        if !was_pending || acquired_generation != self.pool_generation || !self.is_connected() {
            self.aborted_client_ids.push(acquisition_id);
            return Err(DatabaseError::ConnectionClosed);
        }
        self.active_ingestion_clients.insert(acquisition_id);
        Ok(acquisition_id)
    }

    pub fn release_ingestion_client(&mut self, client_id: u64) -> bool {
        self.active_ingestion_clients.remove(&client_id)
    }

    pub fn discard_ingestion_pool(&mut self) {
        self.connected = false;
        self.pool_config = None;
        let active: Vec<u64> = self.active_ingestion_clients.iter().copied().collect();
        self.active_ingestion_clients.clear();
        self.aborted_client_ids.extend(active);

        let pending: Vec<u64> = self.pending_acquisitions.iter().copied().collect();
        self.pending_acquisitions.clear();
        self.rejected_acquisition_ids.extend(pending);
    }

    pub fn destroy_connection(&mut self) {
        self.connection_settings = None;
        self.discard_ingestion_pool();
    }
}

/// Parses numeric PostgreSQL values according to `node-pg` type parsers installed in `database.ts`.
pub fn parse_pg_numeric(raw: &str) -> Option<f64> {
    raw.trim().parse::<f64>().ok()
}

/// Parses `int2`/`int4` strings into `i32`.
pub fn parse_pg_int(raw: &str) -> Option<i32> {
    raw.trim().parse::<i32>().ok()
}

/// Transactional SQL statements for `deletePositions` (`delete-positions.ts`).
pub fn build_delete_positions_queries() -> [SqlQuery; 5] {
    [
        SqlQuery::simple("DELETE FROM \"player_positions\""),
        SqlQuery::simple("DELETE FROM \"grenade_positions\""),
        SqlQuery::simple("DELETE FROM \"inferno_positions\""),
        SqlQuery::simple("DELETE FROM \"hostage_positions\""),
        SqlQuery::simple("DELETE FROM \"chicken_positions\""),
    ]
}
