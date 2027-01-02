// Ported from: rust-candidate/upstream/cs-demo-manager/src/electron-main/inject-path-variable-into-process.ts

//! Resolves and injects the user's login shell `PATH` environment variable on macOS/Linux GUI launches.

use std::process::Command;

use serde::{Deserialize, Serialize};

use crate::desktop::types::{DesktopError, Platform};

/// Environment variable set when spawning the login shell so Oh My Zsh auto-update does not block.
pub const DISABLE_AUTO_UPDATE_ENV_KEY: &str = "DISABLE_AUTO_UPDATE";
pub const DISABLE_AUTO_UPDATE_ENV_VALUE: &str = "true";

/// Command specification used to probe the user's login shell environment.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShellPathProbeSpec {
    pub shell: String,
    pub args: Vec<String>,
    pub disable_auto_update: bool,
}

impl ShellPathProbeSpec {
    pub fn new(shell: impl Into<String>) -> Self {
        Self {
            shell: shell.into(),
            args: vec!["-ilc".to_string(), "env; exit".to_string()],
            disable_auto_update: true,
        }
    }
}

/// Whether `PATH` injection is needed on the target platform.
///
/// On macOS/Linux, launching a GUI app from the desktop file explorer does not inherit dotfiles
/// variables (such as `PATH` pointing to `ffmpeg`). Windows GUI apps inherit the system/user PATH.
pub const fn should_inject_path(platform: Platform) -> bool {
    !platform.is_windows()
}

/// Extract the `PATH=` value from multi-line `env` command stdout.
pub fn parse_path_from_env_output(stdout: &str) -> Result<String, DesktopError> {
    stdout
        .lines()
        .find_map(|line| line.strip_prefix("PATH=").map(str::to_string))
        .ok_or(DesktopError::PathNotFoundInEnv)
}

/// Resolve `PATH` by invoking `shell -ilc "env; exit"` with `DISABLE_AUTO_UPDATE=true`.
pub fn query_shell_path_variable(shell: Option<&str>) -> Result<String, DesktopError> {
    let shell_path = shell
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or(DesktopError::ShellNotFound)?;

    let spec = ShellPathProbeSpec::new(shell_path);
    let output = Command::new(&spec.shell)
        .args(&spec.args)
        .env_clear()
        .env(DISABLE_AUTO_UPDATE_ENV_KEY, DISABLE_AUTO_UPDATE_ENV_VALUE)
        .output()?;

    if !output.status.success() {
        return Err(DesktopError::PathNotFoundInEnv);
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    parse_path_from_env_output(&stdout)
}

/// Compute the effective `PATH` variable for non-Windows GUI launches.
///
/// Returns `Ok(None)` on Windows (no injection needed) and `Ok(Some(resolved_path))` on
/// macOS/Linux when the login shell probe succeeds.
pub fn resolve_injected_path_for_platform(platform: Platform) -> Result<Option<String>, DesktopError> {
    if !should_inject_path(platform) {
        return Ok(None);
    }
    let shell = std::env::var("SHELL").ok();
    let path_value = query_shell_path_variable(shell.as_deref())?;
    Ok(Some(path_value))
}
