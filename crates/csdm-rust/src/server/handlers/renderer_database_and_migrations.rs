// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/database/connect-database-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/database/delete-embedded-database-data-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/database/disconnect-database-connection-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/database/fetch-postgresql-version-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/database/get-database-size-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/database/import-data-from-v2-backup-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/database/optimize-database-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/database/reset-database-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/migrations/fetch-migrations-handler.ts

use serde::{Deserialize, Serialize};

use super::error::{
    handle_error, throw_error_message, ErrorCode, HandlerError, HandlerResult, RuntimeError,
};
use super::runtime::HandlerRuntime;
use super::types::{
    DatabaseMode, DatabaseSettings, ImportV2BackupOptions, ImportV2BackupResult, Migration,
    ServerPushMessage, ServerPushMessageName,
};

/// Number of recent migrations fetched by `fetchMigrationsHandler`.
pub const DEFAULT_MIGRATIONS_LIMIT: usize = 5;

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/database/connect-database-handler.ts
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConnectDatabaseError {
    pub code: ErrorCode,
    pub message: String,
}

pub fn connect_database_handler(
    runtime: &mut impl HandlerRuntime,
    database_settings: Option<DatabaseSettings>,
) -> HandlerResult<Option<ConnectDatabaseError>> {
    let run = || -> Result<(), RuntimeError> {
        let settings = match database_settings {
            Some(s) => s,
            None => runtime.get_database_settings_from_config()?,
        };
        if settings.mode != DatabaseMode::Embedded {
            runtime.stop_embedded_postgresql_if_unused()?;
        }
        runtime.start_database_connection(&settings)?;
        runtime.start_background_tasks();
        Ok(())
    };

    match run() {
        Ok(()) => Ok(None),
        Err(err) => Ok(Some(ConnectDatabaseError {
            code: err.error_code(),
            message: err.message_or_unknown(),
        })),
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/database/delete-embedded-database-data-handler.ts
pub fn delete_embedded_database_data_handler(
    runtime: &mut impl HandlerRuntime,
) -> HandlerResult<()> {
    let mut run = || -> Result<(), RuntimeError> {
        runtime.destroy_database_connection()?;
        runtime.delete_embedded_database_data()
    };

    run().map_err(|err| throw_error_message(&err, "Error while deleting the embedded database data"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/database/disconnect-database-connection-handler.ts
pub fn disconnect_database_connection_handler(
    runtime: &mut impl HandlerRuntime,
) -> HandlerResult<()> {
    let mut first_error: Option<RuntimeError> = None;

    runtime.stop_background_tasks();

    if let Err(err) = runtime.destroy_database_connection() {
        first_error = Some(err);
    }

    if let Err(err) = runtime.stop_embedded_postgresql_if_unused()
        && first_error.is_none()
    {
        first_error = Some(err);
    }

    if let Some(err) = first_error {
        return Err(HandlerError::Message(err.message_or_unknown()));
    }

    Ok(())
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/database/fetch-postgresql-version-handler.ts
pub fn fetch_postgresql_version_handler(runtime: &impl HandlerRuntime) -> HandlerResult<String> {
    runtime
        .get_postgresql_version()
        .map_err(|err| throw_error_message(&err, "Error while fetching PostgreSQL version"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/database/get-database-size-handler.ts
pub fn get_database_size_handler(runtime: &impl HandlerRuntime) -> HandlerResult<String> {
    runtime
        .get_database_size()
        .map_err(|err| handle_error(&err, "Error while getting database size"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/database/import-data-from-v2-backup-handler.ts
pub fn import_data_from_v2_backup_handler(
    runtime: &mut impl HandlerRuntime,
    options: ImportV2BackupOptions,
) -> HandlerResult<ImportV2BackupResult> {
    runtime
        .import_data_from_v2_backup(&options)
        .map_err(|err| handle_error(&err, "Error while importing data from V2 backup"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/database/optimize-database-handler.ts
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OptimizeDatabasePayload {
    pub clear_positions: bool,
    pub clear_orphan_demos: bool,
    pub clear_demos: bool,
}

pub fn optimize_database_handler(
    runtime: &mut impl HandlerRuntime,
    payload: OptimizeDatabasePayload,
) -> HandlerResult<()> {
    let mut run = || -> Result<(), RuntimeError> {
        if payload.clear_demos {
            runtime.delete_all_demos_from_db()?;
        } else if payload.clear_orphan_demos {
            runtime.delete_orphan_demo_paths()?;
        }

        if payload.clear_positions {
            runtime.delete_positions()?;
            runtime.vacuum_full()?;
        }

        runtime.send_push_message(ServerPushMessage::empty(
            ServerPushMessageName::OptimizeDatabaseSuccess,
        ));
        Ok(())
    };

    run().map_err(|err| throw_error_message(&err, "Error while optimizing database"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/database/reset-database-handler.ts
pub fn reset_database_handler(runtime: &mut impl HandlerRuntime) -> HandlerResult<()> {
    let mut run = || -> Result<(), RuntimeError> {
        runtime.clear_analyses();
        runtime.reset_database()?;
        runtime.destroy_database_connection()
    };

    run().map_err(|err| throw_error_message(&err, "Error while resetting database"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/migrations/fetch-migrations-handler.ts
pub fn fetch_migrations_handler(runtime: &impl HandlerRuntime) -> HandlerResult<Vec<Migration>> {
    runtime
        .fetch_migrations(DEFAULT_MIGRATIONS_LIMIT)
        .map_err(|err| throw_error_message(&err, "Error while fetching migrations"))
}
