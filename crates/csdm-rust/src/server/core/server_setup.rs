// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/server-setup.ts

use std::collections::HashMap;
use std::sync::{OnceLock, RwLock};

/// Environment variable read by the logger to identify which process emitted logs.
pub const PROCESS_NAME_ENV_NAME: &str = "PROCESS_NAME";

/// Value set for `PROCESS_NAME` by the WebSocket daemon process on startup.
pub const SERVER_PROCESS_NAME: &str = "server";

static SERVER_ENV_OVERRIDES: OnceLock<RwLock<HashMap<String, String>>> = OnceLock::new();

fn env_store() -> &'static RwLock<HashMap<String, String>> {
    SERVER_ENV_OVERRIDES.get_or_init(|| RwLock::new(HashMap::new()))
}

/// Sets a process-scoped server environment variable without unsafe global `std::env::set_var`.
pub fn set_server_env(key: impl Into<String>, value: impl Into<String>) {
    if let Ok(mut map) = env_store().write() {
        map.insert(key.into(), value.into());
    }
}

/// Reads a server environment variable, checking in-process overrides first and then OS `std::env::var`.
pub fn get_server_env(key: &str) -> Option<String> {
    if let Ok(map) = env_store().read()
        && let Some(value) = map.get(key)
    {
        return Some(value.clone());
    }
    std::env::var(key).ok()
}

/// Removes an in-process server environment variable override.
pub fn remove_server_env(key: &str) {
    if let Ok(mut map) = env_store().write() {
        map.remove(key);
    }
}

/// Mirrors `server-setup.ts`: guarantees `PROCESS_NAME = "server"` before logger or
/// subsystem initialization runs, even if spawned by the CLI process.
pub fn init_server_setup() {
    set_server_env(PROCESS_NAME_ENV_NAME, SERVER_PROCESS_NAME);
}

/// Returns the active process name configured for the daemon.
pub fn current_process_name() -> Option<String> {
    get_server_env(PROCESS_NAME_ENV_NAME)
}
