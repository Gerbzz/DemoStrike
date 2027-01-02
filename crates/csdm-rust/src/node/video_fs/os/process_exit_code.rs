// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/os/get-running-process-exit-code/get-running-process-exit-code.ts

//! Waits for an already-running Windows process to exit and returns its exit code.

use super::platform::TargetPlatform;
use std::process::Command;
use thiserror::Error;

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Errors mirroring the native `get-running-process-exit-code` addon error codes.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum ProcessExitCodeError {
    #[error("ERR_INVALID_ARGUMENT: Process name must be provided.")]
    InvalidArgument,
    #[error("ERR_SNAPSHOT_FAILED: Failed to create process snapshot.")]
    SnapshotFailed,
    #[error("ERR_PROCESS_NOT_FOUND: Process not found: {0}")]
    ProcessNotFound(String),
    #[error("ERR_OPEN_PROCESS: Failed to open process: {0}")]
    OpenProcess(String),
    #[error("ERR_WAIT_PROCESS: Failed to wait for process: {0}")]
    WaitProcess(String),
    #[error("ERR_GET_EXIT_CODE: Failed to get exit code for process: {0}")]
    GetExitCode(String),
    #[error("ERR_UNSUPPORTED_PLATFORM: getRunningProcessExitCode is only supported on Windows")]
    UnsupportedPlatform,
    #[error("ERR_UNKNOWN: {0}")]
    Unknown(String),
}

impl ProcessExitCodeError {
    /// Returns the exact error code identifier documented by the upstream addon.
    pub const fn code(&self) -> &'static str {
        match self {
            Self::InvalidArgument => "ERR_INVALID_ARGUMENT",
            Self::SnapshotFailed => "ERR_SNAPSHOT_FAILED",
            Self::ProcessNotFound(_) => "ERR_PROCESS_NOT_FOUND",
            Self::OpenProcess(_) => "ERR_OPEN_PROCESS",
            Self::WaitProcess(_) => "ERR_WAIT_PROCESS",
            Self::GetExitCode(_) => "ERR_GET_EXIT_CODE",
            Self::UnsupportedPlatform => "ERR_UNSUPPORTED_PLATFORM",
            Self::Unknown(_) => "ERR_UNKNOWN",
        }
    }
}

/// Strips a trailing `.exe` suffix (case-insensitive) for .NET `GetProcessesByName`.
pub fn normalize_windows_process_stem(process_name: &str) -> String {
    let trimmed = process_name.trim();
    if trimmed.len() >= 4 && trimmed[trimmed.len() - 4..].eq_ignore_ascii_case(".exe") {
        trimmed[..trimmed.len() - 4].to_string()
    } else {
        trimmed.to_string()
    }
}

/// Builds the PowerShell command snippet that waits for `process_name` and prints its exit code.
pub fn build_wait_for_process_powershell_script(process_name: &str) -> String {
    let stem = normalize_windows_process_stem(process_name).replace('\'', "''");
    format!(
        "$p = Get-Process -Name '{stem}' -ErrorAction SilentlyContinue | Select-Object -First 1; \
         if (-not $p) {{ Write-Error 'ERR_PROCESS_NOT_FOUND'; exit 2 }}; \
         $p.WaitForExit(); \
         Write-Output $p.ExitCode"
    )
}

/// Waits for an already-running process with `process_name` (e.g. `"cs2.exe"`) to exit
/// and returns its exit code.
pub fn get_running_process_exit_code(process_name: &str) -> Result<i32, ProcessExitCodeError> {
    if process_name.trim().is_empty() {
        return Err(ProcessExitCodeError::InvalidArgument);
    }
    if !TargetPlatform::current().is_windows() {
        return Err(ProcessExitCodeError::UnsupportedPlatform);
    }

    let script = build_wait_for_process_powershell_script(process_name);
    let mut cmd = Command::new("powershell");
    cmd.args(["-NoProfile", "-NonInteractive", "-Command", &script]);
    #[cfg(target_os = "windows")]
    cmd.creation_flags(CREATE_NO_WINDOW);

    let output = cmd
        .output()
        .map_err(|err| ProcessExitCodeError::Unknown(err.to_string()))?;

    let stderr = String::from_utf8_lossy(&output.stderr);
    if stderr.contains("ERR_PROCESS_NOT_FOUND") {
        return Err(ProcessExitCodeError::ProcessNotFound(
            process_name.to_string(),
        ));
    }
    if !output.status.success() {
        return Err(ProcessExitCodeError::WaitProcess(
            stderr.trim().to_string(),
        ));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    stdout
        .trim()
        .parse::<i32>()
        .map_err(|_| ProcessExitCodeError::GetExitCode(process_name.to_string()))
}
