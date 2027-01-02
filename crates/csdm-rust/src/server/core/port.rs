// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/port.ts

use super::server_setup::get_server_env;

/// Default port used by the WebSocket server.
/// If already in use by another application, the server falls back to an OS-assigned port
/// exposed via `CSDM_WS_PORT` and the daemon info file.
/// Must be kept in sync with the CS2 and CS:GO plugins.
pub const DEFAULT_WEB_SOCKET_SERVER_PORT: u16 = 4574;

/// Name of the environment variable holding the WebSocket server port resolved by the main process.
pub const WEB_SOCKET_SERVER_PORT_ENV_NAME: &str = "CSDM_WS_PORT";

/// Parses a port string using the exact validation rules from `port.ts`:
/// must be an integer in `1..=65_535`, otherwise falls back to `DEFAULT_WEB_SOCKET_SERVER_PORT`.
pub fn parse_web_socket_server_port(raw: Option<&str>) -> u16 {
    let Some(raw) = raw else {
        return DEFAULT_WEB_SOCKET_SERVER_PORT;
    };
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return DEFAULT_WEB_SOCKET_SERVER_PORT;
    }

    match trimmed.parse::<u32>() {
        Ok(port) if (1..=65_535).contains(&port) => port as u16,
        _ => DEFAULT_WEB_SOCKET_SERVER_PORT,
    }
}

/// Returns the configured WebSocket server port from `CSDM_WS_PORT` (or `4574` by default).
pub fn get_web_socket_server_port() -> u16 {
    let raw = get_server_env(WEB_SOCKET_SERVER_PORT_ENV_NAME);
    parse_web_socket_server_port(raw.as_deref())
}
