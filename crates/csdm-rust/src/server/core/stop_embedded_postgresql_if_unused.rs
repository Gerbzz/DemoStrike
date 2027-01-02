// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/stop-embedded-postgresql-if-unused.ts

use super::server::WebSocketServer;
use super::types::ServerError;

/// Stops the embedded database server unless CLI clients are still connected to the daemon.
///
/// CLI commands open their own database connection using the settings handed to them by the
/// daemon and rely on the embedded PostgreSQL instance remaining alive while connected.
/// Returns `Ok(true)` if the embedded database was stopped, or `Ok(false)` if kept running.
pub fn stop_embedded_postgresql_if_unused<F>(
    server: &WebSocketServer,
    stop_embedded_postgresql: F,
) -> Result<bool, ServerError>
where
    F: FnOnce() -> Result<(), ServerError>,
{
    let cli_client_count = server.get_cli_client_count();
    if cli_client_count > 0 {
        return Ok(false);
    }

    stop_embedded_postgresql()?;
    Ok(true)
}
