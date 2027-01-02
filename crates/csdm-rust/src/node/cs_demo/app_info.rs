// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/get-app-information.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/logger.ts

use crate::node::cs_demo::types::Platform;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// Runtime platform/version diagnostics (`get-app-information.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInformation {
    pub platform: String,
    pub arch: String,
    pub os_version: String,
    pub electron_version: String,
    pub chrome_version: String,
}

/// Returns current runtime platform/arch/OS information (`get-app-information.ts`).
pub fn get_app_information() -> AppInformation {
    let arch = match std::env::consts::ARCH {
        "x86_64" => "x64",
        "x86" => "ia32",
        "aarch64" => "arm64",
        other => other,
    };
    AppInformation {
        platform: Platform::current().node_platform_str().to_string(),
        arch: arch.to_string(),
        os_version: format!("{}-{}", std::env::consts::OS, std::env::consts::FAMILY),
        electron_version: String::from("rust-native"),
        chrome_version: String::from("rust-native"),
    }
}

/// Maximum log file size (1 MiB) before `csdm.log` is truncated (`logger.ts`).
pub const MAX_LOG_FILE_SIZE_BYTES: u64 = 1024 * 1024;

/// Log severity level matching `logger.ts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LogLevel {
    Debug,
    Log,
    Warn,
    Error,
}

impl LogLevel {
    pub const fn as_upper_str(self) -> &'static str {
        match self {
            Self::Debug => "DEBUG",
            Self::Log => "LOG",
            Self::Warn => "WARN",
            Self::Error => "ERROR",
        }
    }
}

/// Formats a structured log line matching `logger.ts`:
/// `<ISO-8601> | <LEVEL> | <PROCESS_NAME> | <message>\n`
pub fn format_log_line(
    timestamp: DateTime<Utc>,
    level: LogLevel,
    process_name: &str,
    message: &str,
) -> String {
    format!(
        "{} | {} | {} | {}\n",
        timestamp.format("%Y-%m-%dT%H:%M:%S%.3fZ"),
        level.as_upper_str(),
        process_name,
        message
    )
}

/// File-backed logger mirroring `Logger` in `src/node/logger.ts`.
#[derive(Debug, Clone)]
pub struct Logger {
    log_file_path: PathBuf,
    process_name: String,
    is_verbose: bool,
    max_file_size_bytes: u64,
}

impl Logger {
    pub fn new(log_folder_path: &Path, process_name: impl Into<String>, is_verbose: bool) -> Self {
        Self {
            log_file_path: log_folder_path.join("csdm.log"),
            process_name: process_name.into(),
            is_verbose,
            max_file_size_bytes: MAX_LOG_FILE_SIZE_BYTES,
        }
    }

    pub fn with_max_size_bytes(mut self, max_bytes: u64) -> Self {
        self.max_file_size_bytes = max_bytes;
        self
    }

    pub fn get_log_file_path(&self) -> &Path {
        &self.log_file_path
    }

    pub fn is_verbose(&self) -> bool {
        self.is_verbose
    }

    pub fn clear(&self) -> io::Result<()> {
        if !self.log_file_path.exists() {
            return Ok(());
        }
        fs::write(&self.log_file_path, "")
    }

    pub fn write_entry(&self, level: LogLevel, message: &str) -> io::Result<()> {
        if level == LogLevel::Debug && !self.is_verbose {
            return Ok(());
        }
        if let Some(parent) = self.log_file_path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)?;
            }
        }
        if let Ok(meta) = fs::metadata(&self.log_file_path) {
            if meta.len() > self.max_file_size_bytes {
                self.clear()?;
            }
        }

        let line = format_log_line(Utc::now(), level, &self.process_name, message);
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.log_file_path)?;
        file.write_all(line.as_bytes())
    }

    pub fn debug(&self, message: &str) -> io::Result<()> {
        self.write_entry(LogLevel::Debug, message)
    }

    pub fn log(&self, message: &str) -> io::Result<()> {
        self.write_entry(LogLevel::Log, message)
    }

    pub fn warn(&self, message: &str) -> io::Result<()> {
        self.write_entry(LogLevel::Warn, message)
    }

    pub fn error(&self, message: &str) -> io::Result<()> {
        self.write_entry(LogLevel::Error, message)
    }
}
