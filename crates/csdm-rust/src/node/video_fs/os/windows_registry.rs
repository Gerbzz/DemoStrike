// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/os/windows-registry.ts

//! Windows `HKEY_CURRENT_USER` string registry reader and writer.

use super::platform::TargetPlatform;
use std::io;
use std::process::Command;
use thiserror::Error;

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Options targeting a value under `HKEY_CURRENT_USER`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegistryKeyOptions {
    pub path: String,
    pub name: String,
}

/// Errors produced when writing Windows registry values.
#[derive(Debug, Error)]
pub enum WindowsRegistryError {
    #[error("Windows registry access is only supported on Windows")]
    UnsupportedPlatform,
    #[error("Registry command failed: {0}")]
    CommandFailed(String),
    #[error("I/O error invoking reg.exe: {0}")]
    Io(#[from] io::Error),
}

/// Formats an `HKCU\<path>` key path, normalizing forward slashes to backslashes.
pub fn format_hkcu_key_path(subpath: &str) -> String {
    let normalized = subpath.replace('/', "\\");
    let trimmed = normalized.trim_start_matches('\\');
    format!("HKCU\\{trimmed}")
}

/// Builds `reg.exe` arguments for reading a string key under `HKEY_CURRENT_USER`.
pub fn build_reg_query_args(options: &RegistryKeyOptions) -> Vec<String> {
    vec![
        "query".to_string(),
        format_hkcu_key_path(&options.path),
        "/v".to_string(),
        options.name.clone(),
    ]
}

/// Builds `reg.exe` arguments for writing a `REG_SZ` string key under `HKEY_CURRENT_USER`.
pub fn build_reg_write_args(options: &RegistryKeyOptions, data: &str) -> Vec<String> {
    vec![
        "add".to_string(),
        format_hkcu_key_path(&options.path),
        "/v".to_string(),
        options.name.clone(),
        "/t".to_string(),
        "REG_SZ".to_string(),
        "/d".to_string(),
        data.to_string(),
        "/f".to_string(),
    ]
}

/// Parses `reg query` output for a `REG_SZ` or `REG_EXPAND_SZ` string value matching `value_name`.
pub fn parse_reg_query_stdout(stdout: &str, value_name: &str) -> Option<String> {
    for line in stdout.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        // Format: `<ValueName>    REG_SZ    <ValueData>`
        if let Some(rest) = trimmed.strip_prefix(value_name) {
            let rest_trimmed = rest.trim_start();
            if let Some(after_type) = rest_trimmed
                .strip_prefix("REG_SZ")
                .or_else(|| rest_trimmed.strip_prefix("REG_EXPAND_SZ"))
            {
                return Some(after_type.trim_start().to_string());
            }
        }
    }
    None
}

/// Reads a string value from `HKEY_CURRENT_USER\<path>\<name>`.
///
/// Mirrors `getRegistryStringKey`, returning `None` on non-Windows platforms or missing/non-string entries.
pub fn get_registry_string_key(options: &RegistryKeyOptions) -> Option<String> {
    if !TargetPlatform::current().is_windows() {
        return None;
    }

    let mut cmd = Command::new("reg");
    cmd.args(build_reg_query_args(options));
    #[cfg(target_os = "windows")]
    cmd.creation_flags(CREATE_NO_WINDOW);

    let output = cmd.output().ok()?;
    if !output.status.success() {
        return None;
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    parse_reg_query_stdout(&stdout, &options.name)
}

/// Writes a `REG_SZ` string value to `HKEY_CURRENT_USER\<path>\<name>`.
pub fn write_registry_string_key(
    options: &RegistryKeyOptions,
    data: &str,
) -> Result<(), WindowsRegistryError> {
    if !TargetPlatform::current().is_windows() {
        return Err(WindowsRegistryError::UnsupportedPlatform);
    }

    let mut cmd = Command::new("reg");
    cmd.args(build_reg_write_args(options, data));
    #[cfg(target_os = "windows")]
    cmd.creation_flags(CREATE_NO_WINDOW);

    let output = cmd.output()?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(WindowsRegistryError::CommandFailed(
            stderr.trim().to_string(),
        ));
    }
    Ok(())
}
