// Ported from: rust-candidate/upstream/cs-demo-manager/src/cli/cli-setup.ts

use std::collections::BTreeMap;
use std::sync::RwLock;

/// Environment variable name set during CLI bootstrap so loggers know they are running in CLI context.
pub const PROCESS_NAME_ENV_KEY: &str = "PROCESS_NAME";

/// Environment variable value assigned by `cli-setup.ts`.
pub const CLI_PROCESS_NAME: &str = "cli";

static PROCESS_NAME: RwLock<Option<&'static str>> = RwLock::new(None);

/// Records the CLI process context in thread-safe in-process state without mutating
/// global OS environment variables (safe under Rust 2024 edition and multi-threaded tests).
pub fn init_cli_context() {
    if let Ok(mut guard) = PROCESS_NAME.write() {
        *guard = Some(CLI_PROCESS_NAME);
    }
}

/// Returns the active process name configured via `init_cli_context()`, falling back
/// to the `PROCESS_NAME` OS environment variable if present.
pub fn current_process_name() -> Option<String> {
    if let Ok(guard) = PROCESS_NAME.read() {
        if let Some(name) = *guard {
            return Some(name.to_string());
        }
    }
    std::env::var(PROCESS_NAME_ENV_KEY).ok()
}

/// Applies the CLI bootstrap environment variables to a child-process environment map.
pub fn apply_cli_env(env: &mut BTreeMap<String, String>) {
    env.insert(PROCESS_NAME_ENV_KEY.to_string(), CLI_PROCESS_NAME.to_string());
}

/// Sets `PROCESS_NAME=cli` directly on the current OS process environment.
///
/// # Safety
/// Must only be called during single-threaded CLI startup before spawning any worker threads
/// (matches Rust 2024 `std::env::set_var` safety contract).
pub unsafe fn init_cli_process_env() {
    init_cli_context();
    unsafe {
        std::env::set_var(PROCESS_NAME_ENV_KEY, CLI_PROCESS_NAME);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sets_cli_process_context_and_env_map() {
        init_cli_context();
        assert_eq!(current_process_name().as_deref(), Some("cli"));

        let mut env = BTreeMap::new();
        apply_cli_env(&mut env);
        assert_eq!(env.get("PROCESS_NAME").map(String::as_str), Some("cli"));
    }
}
