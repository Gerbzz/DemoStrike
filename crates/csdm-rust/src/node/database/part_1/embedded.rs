// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/embedded/embedded-postgresql-paths.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/embedded/embedded-postgresql.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/embedded/errors/embedded-database-binaries-not-found-error.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/embedded/errors/embedded-database-initialization-error.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/embedded/errors/embedded-database-start-error.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/embedded/errors/embedded-database-version-mismatch-error.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/embedded/run-embedded-postgresql-executable.ts

use super::types::{quote_pg_conf, DatabaseConnectionSettings, DatabaseError, EnvMap};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const DATABASE_USERNAME: &str = "csdm";
pub const EMBEDDED_POSTGRESQL_CONFIG_FILE_NAME: &str = "csdm.conf";
pub const EMBEDDED_POSTGRESQL_SOCKET_PORT: u16 = 5432;
pub const EMBEDDED_POSTGRESQL_PREFERRED_TCP_PORT: u16 = 25432;
pub const EMBEDDED_POSTGRESQL_PACKAGE_VERSION: &str = "18.6.0-beta.19";
pub const EMBEDDED_POSTGRESQL_MAJOR_VERSION: i64 = 18;
pub const MAX_UNIX_SOCKET_PATH_LENGTH: usize = 103;
pub const DEFAULT_OUTPUT_FLUSH_TIMEOUT_MS: u64 = 1000;
pub const DEFAULT_START_TIMEOUT_SECONDS: u64 = 60;
pub const MAX_START_ATTEMPTS: usize = 3;

/// Bundled PostgreSQL executable names (`ExecutableName`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ExecutableName {
    #[serde(rename = "initdb")]
    Initdb,
    #[serde(rename = "pg_ctl")]
    PgCtl,
    #[serde(rename = "postgres")]
    Postgres,
}

impl ExecutableName {
    pub const ALL: &'static [Self] = &[Self::PgCtl, Self::Initdb, Self::Postgres];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Initdb => "initdb",
            Self::PgCtl => "pg_ctl",
            Self::Postgres => "postgres",
        }
    }
}

/// Listen transport selected for the embedded PostgreSQL instance.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum EmbeddedPostgreSqlListenMode {
    Socket { folder_path: String },
    Tcp { port: u16 },
}

/// Shutdown escalation mode passed to `pg_ctl stop -m`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum StopMode {
    #[serde(rename = "fast")]
    Fast,
    #[serde(rename = "immediate")]
    Immediate,
}

impl StopMode {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Fast => "fast",
            Self::Immediate => "immediate",
        }
    }
}

/// Output captured from running a bundled PostgreSQL executable (`ExecutableResult`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExecutableResult {
    pub exit_code: Option<i32>,
    pub output: String,
}

/// Error constructors matching the 4 embedded database error classes.
pub fn embedded_database_binaries_not_found_error(binaries_folder_path: &str) -> DatabaseError {
    DatabaseError::EmbeddedDatabaseBinariesNotFound {
        binaries_folder_path: binaries_folder_path.to_owned(),
    }
}

pub fn embedded_database_initialization_error(details: &str) -> DatabaseError {
    DatabaseError::EmbeddedDatabaseInitializationFailed {
        details: details.to_owned(),
    }
}

pub fn embedded_database_start_error(details: &str, cause: Option<String>) -> DatabaseError {
    DatabaseError::EmbeddedDatabaseStartFailed {
        details: details.to_owned(),
        cause,
    }
}

pub fn embedded_database_version_mismatch_error(
    data_folder_version: i64,
    binaries_version: i64,
) -> DatabaseError {
    DatabaseError::EmbeddedDatabaseVersionMismatch {
        data_folder_version,
        binaries_version,
    }
}

// ---------------------------------------------------------------------------
// Path builders (embedded-postgresql-paths.ts)
// ---------------------------------------------------------------------------

pub fn get_embedded_postgresql_binaries_folder_path(static_folder: &Path) -> PathBuf {
    static_folder.join("postgres")
}

pub fn get_embedded_postgresql_executable_path(
    static_folder: &Path,
    name: ExecutableName,
    is_windows: bool,
) -> PathBuf {
    let filename = if is_windows {
        format!("{}.exe", name.as_str())
    } else {
        name.as_str().to_owned()
    };
    get_embedded_postgresql_binaries_folder_path(static_folder)
        .join("bin")
        .join(filename)
}

pub fn get_embedded_database_folder_path(app_folder: &Path) -> PathBuf {
    app_folder.join("postgres")
}

pub fn get_embedded_database_data_folder_path(app_folder: &Path) -> PathBuf {
    get_embedded_database_folder_path(app_folder).join("data")
}

pub fn get_embedded_database_password_file_path(app_folder: &Path) -> PathBuf {
    get_embedded_database_folder_path(app_folder).join("password")
}

pub fn get_embedded_database_log_file_path(app_folder: &Path) -> PathBuf {
    get_embedded_database_folder_path(app_folder).join("postgresql.log")
}

// ---------------------------------------------------------------------------
// Embedded server configuration & validation (embedded-postgresql.ts)
// ---------------------------------------------------------------------------

/// Checks `PG_VERSION` file contents against `EMBEDDED_POSTGRESQL_MAJOR_VERSION`.
pub fn assert_embedded_postgresql_version(pg_version_file_content: &str) -> Result<(), DatabaseError> {
    let content = pg_version_file_content.trim();
    let prefix_chars: String = content
        .chars()
        .take_while(|ch| ch.is_ascii_digit() || *ch == '-')
        .collect();
    let major_version = prefix_chars.parse::<i64>().map_err(|_| {
        let preview: String = content.chars().take(32).collect();
        embedded_database_start_error(
            &format!("the PG_VERSION file of the data folder is unreadable (content: \"{preview}\")"),
            None,
        )
    })?;

    if major_version != EMBEDDED_POSTGRESQL_MAJOR_VERSION {
        return Err(embedded_database_version_mismatch_error(
            major_version,
            EMBEDDED_POSTGRESQL_MAJOR_VERSION,
        ));
    }
    Ok(())
}

/// Generates `csdm.conf` content matching `buildEmbeddedPostgreSqlConfig`.
pub fn build_embedded_postgresql_config(mode: &EmbeddedPostgreSqlListenMode) -> String {
    let mut settings: Vec<(&str, String)> = Vec::new();
    match mode {
        EmbeddedPostgreSqlListenMode::Socket { folder_path } => {
            settings.push(("listen_addresses", quote_pg_conf("")));
            settings.push(("port", EMBEDDED_POSTGRESQL_SOCKET_PORT.to_string()));
            settings.push(("unix_socket_directories", quote_pg_conf(folder_path)));
        }
        EmbeddedPostgreSqlListenMode::Tcp { port } => {
            settings.push(("listen_addresses", quote_pg_conf("127.0.0.1")));
            settings.push(("port", port.to_string()));
            settings.push(("unix_socket_directories", quote_pg_conf("")));
        }
    }

    settings.push(("logging_collector", "off".to_owned()));
    settings.push(("log_destination", quote_pg_conf("stderr")));
    settings.push(("lc_messages", quote_pg_conf("C")));
    settings.push(("jit", "off".to_owned()));

    let mut lines = vec![
        "# Generated by CS Demo Manager every time the server starts, changes will be lost."
            .to_owned(),
        "# Custom settings must go in postgresql.conf instead.".to_owned(),
    ];
    for (name, value) in settings {
        lines.push(format!("{name} = {value}"));
    }
    lines.push(String::new());
    lines.join("\n")
}

pub fn get_unix_socket_path(folder_path: &Path) -> PathBuf {
    folder_path.join(format!(".s.PGSQL.{EMBEDDED_POSTGRESQL_SOCKET_PORT}"))
}

pub fn can_listen_on_unix_socket(folder_path: &Path, is_windows: bool) -> bool {
    if is_windows {
        return false;
    }
    get_unix_socket_path(folder_path)
        .to_string_lossy()
        .len()
        <= MAX_UNIX_SOCKET_PATH_LENGTH
}

pub fn resolve_listen_mode(folder_path: &Path, is_windows: bool) -> EmbeddedPostgreSqlListenMode {
    if can_listen_on_unix_socket(folder_path, is_windows) {
        EmbeddedPostgreSqlListenMode::Socket {
            folder_path: folder_path.to_string_lossy().into_owned(),
        }
    } else {
        EmbeddedPostgreSqlListenMode::Tcp {
            port: EMBEDDED_POSTGRESQL_PREFERRED_TCP_PORT,
        }
    }
}

pub fn build_pg_ctl_args(data_folder: &Path, extra_args: &[&str]) -> Vec<String> {
    let mut args = vec![
        "-D".to_owned(),
        data_folder.to_string_lossy().into_owned(),
    ];
    args.extend(extra_args.iter().map(|s| (*s).to_owned()));
    args
}

pub fn build_pg_ctl_stop_args(
    data_folder: &Path,
    mode: StopMode,
    timeout_seconds: u64,
) -> Vec<String> {
    let timeout_str = timeout_seconds.to_string();
    build_pg_ctl_args(
        data_folder,
        &["stop", "-m", mode.as_str(), "-w", "-t", &timeout_str],
    )
}

pub fn build_pg_ctl_start_args(data_folder: &Path, timeout_seconds: u64) -> Vec<String> {
    let timeout_str = timeout_seconds.to_string();
    build_pg_ctl_args(data_folder, &["start", "-w", "-t", &timeout_str])
}

pub fn format_stop_failure(mode: StopMode, result: &ExecutableResult) -> String {
    let code = result
        .exit_code
        .map_or_else(|| "null".to_owned(), |c| c.to_string());
    format!(
        "pg_ctl stop -m {} exited with code {code}: {}",
        mode.as_str(),
        result.output
    )
}

pub fn build_initdb_args(data_folder: &Path, password_file_path: &Path) -> Vec<String> {
    vec![
        "-D".to_owned(),
        data_folder.to_string_lossy().into_owned(),
        "-U".to_owned(),
        DATABASE_USERNAME.to_owned(),
        "--encoding=UTF8".to_owned(),
        "--locale-provider=builtin".to_owned(),
        "--builtin-locale=C.UTF-8".to_owned(),
        "--locale=C".to_owned(),
        "--auth-local=trust".to_owned(),
        "--auth-host=scram-sha-256".to_owned(),
        format!("--pwfile={}", password_file_path.to_string_lossy()),
        "--no-instructions".to_owned(),
    ]
}

pub fn is_port_in_use_failure(start_failure: &str) -> bool {
    start_failure.contains("could not create any TCP/IP sockets")
}

pub fn build_embedded_connection_settings(
    mode: &EmbeddedPostgreSqlListenMode,
    password: &str,
) -> DatabaseConnectionSettings {
    match mode {
        EmbeddedPostgreSqlListenMode::Socket { folder_path } => DatabaseConnectionSettings {
            hostname: folder_path.clone(),
            port: EMBEDDED_POSTGRESQL_SOCKET_PORT,
            username: DATABASE_USERNAME.to_owned(),
            password: password.to_owned(),
            database: "csdm".to_owned(),
        },
        EmbeddedPostgreSqlListenMode::Tcp { port } => DatabaseConnectionSettings {
            hostname: "127.0.0.1".to_owned(),
            port: *port,
            username: DATABASE_USERNAME.to_owned(),
            password: password.to_owned(),
            database: "csdm".to_owned(),
        },
    }
}

pub fn previous_log_file_path(log_file_path: &Path) -> PathBuf {
    let dir = log_file_path.parent().unwrap_or_else(|| Path::new(""));
    let stem = log_file_path
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    match log_file_path.extension() {
        Some(ext) => dir.join(format!("{stem}.previous.{}", ext.to_string_lossy())),
        None => dir.join(format!("{stem}.previous")),
    }
}

pub fn ensure_config_include_line(postgresql_conf_content: &str) -> Option<String> {
    let include_line = format!("include '{EMBEDDED_POSTGRESQL_CONFIG_FILE_NAME}'");
    if postgresql_conf_content.contains(&include_line) {
        None
    } else {
        Some(format!("{postgresql_conf_content}\n{include_line}\n"))
    }
}

/// Strips any `PG*` environment variables (case-insensitive for Windows), matching
/// `buildEnvironment` in `run-embedded-postgresql-executable.ts`.
pub fn build_sanitized_pg_env(env: &EnvMap) -> EnvMap {
    env.iter()
        .filter(|(name, _)| !name.to_ascii_uppercase().starts_with("PG"))
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect()
}
