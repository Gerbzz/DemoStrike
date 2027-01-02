// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/ensure-database-connection.ts

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use super::types::{DatabaseSettings, ServerError};

/// Backend trait encapsulating database connectivity checks and connection/migration execution.
pub trait DatabaseConnector: Send + Sync {
    fn is_database_connected(&self) -> bool;
    fn connect_database(&self, settings: Option<&DatabaseSettings>) -> Result<(), ServerError>;
}

/// Serializes database connection attempts so concurrent callers never overlap pool
/// creation or migrations, mirroring `ensure-database-connection.ts`.
#[derive(Default)]
pub struct DatabaseConnectionCoordinator {
    pending_count: AtomicUsize,
    connection_lock: Mutex<()>,
    last_error: Mutex<Option<String>>,
}

impl DatabaseConnectionCoordinator {
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns `true` while a database connection/migration is actively in progress.
    pub fn is_database_connection_pending(&self) -> bool {
        self.pending_count.load(Ordering::SeqCst) > 0
    }

    /// Connects to the database once any in-progress connection attempt has settled.
    /// Previous attempt failures do not block this independent attempt.
    pub fn start_database_connection(
        &self,
        connector: &dyn DatabaseConnector,
        database_settings: Option<&DatabaseSettings>,
    ) -> Result<(), ServerError> {
        self.pending_count.fetch_add(1, Ordering::SeqCst);
        let _guard = self
            .connection_lock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());

        let result = connector.connect_database(database_settings);
        if let Ok(mut err_slot) = self.last_error.lock() {
            *err_slot = result.as_ref().err().map(ToString::to_string);
        }

        self.pending_count.fetch_sub(1, Ordering::SeqCst);
        result
    }

    /// Ensures a usable database connection exists:
    /// 1. If a connection is already pending, waits for it to finish (and returns its outcome).
    /// 2. Otherwise if `is_database_connected()` is true, returns immediately.
    /// 3. Otherwise initiates a new connection with default settings.
    pub fn ensure_database_connection(
        &self,
        connector: &dyn DatabaseConnector,
    ) -> Result<(), ServerError> {
        if self.is_database_connection_pending() {
            let _guard = self
                .connection_lock
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            if let Ok(err_slot) = self.last_error.lock()
                && let Some(msg) = err_slot.as_ref()
            {
                return Err(ServerError::Unknown(msg.clone()));
            }
            return Ok(());
        }

        if connector.is_database_connected() {
            return Ok(());
        }

        self.start_database_connection(connector, None)
    }
}
