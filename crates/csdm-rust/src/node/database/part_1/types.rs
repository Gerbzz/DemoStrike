//! Self-contained shared types, SQL query builder primitives, errors, and helper
//! functions for `node::database::part_1`.
//!
//! Uses only `std`, `serde`, `serde_json`, `thiserror`, and `chrono` so this module
//! compiles independently without cross-crate dependencies.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;
use thiserror::Error;

/// Primary key column ID (`BIGSERIAL` / `int8` in PostgreSQL).
/// May be serialized as either a JSON integer (when within JS safe integer bounds)
/// or a string (when exceeding `2^53 - 1`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ColumnId {
    Number(i64),
    Text(String),
}

impl ColumnId {
    /// Parses a PostgreSQL `int8` string according to `database.ts`:
    /// safe JavaScript integers (`|v| <= 2^53 - 1`) become `ColumnId::Number`,
    /// otherwise `ColumnId::Text`.
    pub fn parse_pg_int8(raw: &str) -> Self {
        const MAX_SAFE_INT: i128 = 9_007_199_254_740_991;
        if let Ok(parsed) = raw.trim().parse::<i64>() {
            let widened = i128::from(parsed);
            if (-MAX_SAFE_INT..=MAX_SAFE_INT).contains(&widened) {
                return Self::Number(parsed);
            }
        }
        Self::Text(raw.to_owned())
    }

    /// Converts the ID into its canonical string representation.
    pub fn as_string_value(&self) -> String {
        match self {
            Self::Number(n) => n.to_string(),
            Self::Text(s) => s.clone(),
        }
    }
}

impl fmt::Display for ColumnId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Number(n) => write!(f, "{n}"),
            Self::Text(s) => f.write_str(s),
        }
    }
}

impl From<i64> for ColumnId {
    fn from(value: i64) -> Self {
        Self::Number(value)
    }
}

impl From<String> for ColumnId {
    fn from(value: String) -> Self {
        Self::Text(value)
    }
}

impl From<&str> for ColumnId {
    fn from(value: &str) -> Self {
        Self::Text(value.to_owned())
    }
}

/// Canonical CS Demo Manager numeric error codes relevant to `node::database::part_1`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u32)]
pub enum ErrorCode {
    UnknownError = 1,
    DatabaseSchemaVersionMismatch = 701,
    EmbeddedDatabaseBinariesNotFound = 702,
    EmbeddedDatabaseInitializationFailed = 703,
    EmbeddedDatabaseStartFailed = 704,
    EmbeddedDatabaseVersionMismatch = 705,
    TagNotFound = 3004,
    CameraAlreadyExists = 3010,
    InvalidDemoName = 3100,
    InvalidBackupFile = 4100,
}

impl ErrorCode {
    pub const fn as_u32(self) -> u32 {
        self as u32
    }
}

/// PostgreSQL SQLSTATE error codes referenced by `node::database::part_1`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PostgresqlErrorCode {
    /// `23505` - unique_violation
    #[serde(rename = "23505")]
    UniqueViolation,
    /// `42P01` - undefined_table
    #[serde(rename = "42P01")]
    UndefinedTable,
    /// `42P04` - duplicate_database
    #[serde(rename = "42P04")]
    DuplicateDatabase,
}

impl PostgresqlErrorCode {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::UniqueViolation => "23505",
            Self::UndefinedTable => "42P01",
            Self::DuplicateDatabase => "42P04",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        match code {
            "23505" => Some(Self::UniqueViolation),
            "42P01" => Some(Self::UndefinedTable),
            "42P04" => Some(Self::DuplicateDatabase),
            _ => None,
        }
    }
}

/// Error type covering database, validation, backup, and embedded PostgreSQL failures.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum DatabaseError {
    #[error("Camera already exists")]
    CameraAlreadyExists,

    #[error("Invalid demo name")]
    InvalidDemoName,

    #[error("Invalid backup file")]
    InvalidBackupFile,

    #[error("Tag not found")]
    TagNotFound,

    #[error(
        "Database schema version mismatch. Database schema version is {database_schema_version}, app schema version is {app_schema_version}."
    )]
    DatabaseSchemaVersionMismatch {
        database_schema_version: i64,
        app_schema_version: i64,
    },

    #[error("PostgreSQL binaries not found in {binaries_folder_path}.")]
    EmbeddedDatabaseBinariesNotFound { binaries_folder_path: String },

    #[error("Failed to initialize the embedded database: {details}")]
    EmbeddedDatabaseInitializationFailed { details: String },

    #[error("Failed to start the embedded database: {details}")]
    EmbeddedDatabaseStartFailed {
        details: String,
        cause: Option<String>,
    },

    #[error(
        "The embedded database files were created by PostgreSQL {data_folder_version} but the bundled server is PostgreSQL {binaries_version}."
    )]
    EmbeddedDatabaseVersionMismatch {
        data_folder_version: i64,
        binaries_version: i64,
    },

    #[error("The database is not connected")]
    NotConnected,

    #[error("The database connection has been closed")]
    ConnectionClosed,

    #[error("Failed to insert {entity}")]
    InsertFailed { entity: String },

    #[error("Invalid packed position buffer length: {message}")]
    InvalidPackedPositions { message: String },

    #[error("Database error ({code:?}): {message}")]
    Sql {
        code: Option<String>,
        message: String,
    },

    #[error("IO error: {0}")]
    Io(String),
}

impl DatabaseError {
    pub const fn error_code(&self) -> ErrorCode {
        match self {
            Self::CameraAlreadyExists => ErrorCode::CameraAlreadyExists,
            Self::InvalidDemoName => ErrorCode::InvalidDemoName,
            Self::InvalidBackupFile => ErrorCode::InvalidBackupFile,
            Self::TagNotFound => ErrorCode::TagNotFound,
            Self::DatabaseSchemaVersionMismatch { .. } => ErrorCode::DatabaseSchemaVersionMismatch,
            Self::EmbeddedDatabaseBinariesNotFound { .. } => {
                ErrorCode::EmbeddedDatabaseBinariesNotFound
            }
            Self::EmbeddedDatabaseInitializationFailed { .. } => {
                ErrorCode::EmbeddedDatabaseInitializationFailed
            }
            Self::EmbeddedDatabaseStartFailed { .. } => ErrorCode::EmbeddedDatabaseStartFailed,
            Self::EmbeddedDatabaseVersionMismatch { .. } => {
                ErrorCode::EmbeddedDatabaseVersionMismatch
            }
            Self::NotConnected
            | Self::ConnectionClosed
            | Self::InsertFailed { .. }
            | Self::InvalidPackedPositions { .. }
            | Self::Sql { .. }
            | Self::Io(_) => ErrorCode::UnknownError,
        }
    }
}

/// Parameter value bound to a parameterized PostgreSQL query (`$1`, `$2`, ...).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SqlValue {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    Text(String),
    Bytes(Vec<u8>),
    Json(serde_json::Value),
}

impl From<bool> for SqlValue {
    fn from(value: bool) -> Self {
        Self::Bool(value)
    }
}

impl From<i32> for SqlValue {
    fn from(value: i32) -> Self {
        Self::Int(i64::from(value))
    }
}

impl From<i64> for SqlValue {
    fn from(value: i64) -> Self {
        Self::Int(value)
    }
}

impl From<f32> for SqlValue {
    fn from(value: f32) -> Self {
        Self::Float(f64::from(value))
    }
}

impl From<f64> for SqlValue {
    fn from(value: f64) -> Self {
        Self::Float(value)
    }
}

impl From<String> for SqlValue {
    fn from(value: String) -> Self {
        Self::Text(value)
    }
}

impl From<&str> for SqlValue {
    fn from(value: &str) -> Self {
        Self::Text(value.to_owned())
    }
}

impl From<ColumnId> for SqlValue {
    fn from(value: ColumnId) -> Self {
        match value {
            ColumnId::Number(n) => Self::Int(n),
            ColumnId::Text(s) => Self::Text(s),
        }
    }
}

impl<T: Into<SqlValue>> From<Option<T>> for SqlValue {
    fn from(value: Option<T>) -> Self {
        match value {
            Some(v) => v.into(),
            None => Self::Null,
        }
    }
}

/// Parameterized PostgreSQL statement built by query helpers.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SqlQuery {
    pub sql: String,
    pub params: Vec<SqlValue>,
}

impl SqlQuery {
    pub fn new(sql: impl Into<String>, params: Vec<SqlValue>) -> Self {
        Self {
            sql: sql.into(),
            params,
        }
    }

    pub fn simple(sql: impl Into<String>) -> Self {
        Self {
            sql: sql.into(),
            params: Vec::new(),
        }
    }

    /// Generates placeholders `$start`, `$start+1`, ... for an `IN (...)` clause.
    pub fn push_placeholders(start_index: usize, count: usize) -> String {
        (start_index..start_index + count)
            .map(|idx| format!("${idx}"))
            .collect::<Vec<_>>()
            .join(", ")
    }
}

/// Escapes a PostgreSQL SQL identifier using double quotes (matches `pg.escapeIdentifier`).
pub fn escape_identifier(identifier: &str) -> String {
    format!("\"{}\"", identifier.replace('"', "\"\""))
}

/// Escapes a string literal for `postgresql.conf` using C-style backslash escaping.
pub fn quote_pg_conf(value: &str) -> String {
    let escaped = value.replace('\\', "\\\\").replace('\'', "\\'");
    format!("'{escaped}'")
}

/// Matches `csdm/common/math/round-number.ts`.
pub fn round_number(number: f64, places: Option<u32>) -> f64 {
    if number.is_nan() {
        return 0.0;
    }
    match places {
        None | Some(0) => number.round(),
        Some(p) => {
            let precision = 10_f64.powi(p as i32);
            ((number + f64::EPSILON) * precision).round() / precision
        }
    }
}

/// Matches `csdm/common/string/is-empty-string.ts` (`isBlankString`).
pub fn is_blank_string(value: &str) -> bool {
    !value.chars().any(|ch| !ch.is_whitespace())
}

/// Counter-Strike game variant matching `@akiver/cs-demo-analyzer`'s `Game`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Game {
    #[serde(rename = "CSGO")]
    Csgo,
    #[serde(rename = "CS2")]
    Cs2,
    #[serde(rename = "CS2 LT")]
    Cs2Lt,
}

impl Game {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Csgo => "CSGO",
            Self::Cs2 => "CS2",
            Self::Cs2Lt => "CS2 LT",
        }
    }
}

impl fmt::Display for Game {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Demo source platform matching `@akiver/cs-demo-analyzer`'s `DemoSource`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DemoSource {
    #[serde(rename = "cevo")]
    Cevo,
    #[serde(rename = "challengermode")]
    Challengermode,
    #[serde(rename = "ebot")]
    Ebot,
    #[serde(rename = "esea")]
    Esea,
    #[serde(rename = "esl")]
    Esl,
    #[serde(rename = "esplay")]
    Esplay,
    #[serde(rename = "esportal")]
    Esportal,
    #[serde(rename = "esportligaen")]
    Esportligaen,
    #[serde(rename = "faceit")]
    FaceIt,
    #[serde(rename = "fastcup")]
    Fastcup,
    #[serde(rename = "5eplay")]
    FiveEPlay,
    #[serde(rename = "gamersclub")]
    Gamersclub,
    #[serde(rename = "matchzy")]
    MatchZy,
    #[serde(rename = "perfectworld")]
    PerfectWorld,
    #[serde(rename = "popflash")]
    Popflash,
    #[serde(rename = "pracc")]
    Pracc,
    #[serde(rename = "renown")]
    Renown,
    #[serde(rename = "unknown")]
    Unknown,
    #[serde(rename = "valve")]
    Valve,
    #[serde(rename = "xplay")]
    Xplay,
}

impl DemoSource {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Cevo => "cevo",
            Self::Challengermode => "challengermode",
            Self::Ebot => "ebot",
            Self::Esea => "esea",
            Self::Esl => "esl",
            Self::Esplay => "esplay",
            Self::Esportal => "esportal",
            Self::Esportligaen => "esportligaen",
            Self::FaceIt => "faceit",
            Self::Fastcup => "fastcup",
            Self::FiveEPlay => "5eplay",
            Self::Gamersclub => "gamersclub",
            Self::MatchZy => "matchzy",
            Self::PerfectWorld => "perfectworld",
            Self::Popflash => "popflash",
            Self::Pracc => "pracc",
            Self::Renown => "renown",
            Self::Unknown => "unknown",
            Self::Valve => "valve",
            Self::Xplay => "xplay",
        }
    }
}

/// Demo recording type matching `@akiver/cs-demo-analyzer`'s `DemoType`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DemoType {
    #[serde(rename = "POV")]
    Pov,
    #[serde(rename = "GOTV")]
    Gotv,
}

impl DemoType {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pov => "POV",
            Self::Gotv => "GOTV",
        }
    }
}

/// Numeric team side enum matching `@akiver/cs-demo-analyzer`'s `TeamNumber`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum TeamNumber {
    Unassigned = 0,
    Spectator = 1,
    T = 2,
    Ct = 3,
}

impl TeamNumber {
    pub const fn as_i32(self) -> i32 {
        self as i32
    }

    pub const fn from_i32(value: i32) -> Option<Self> {
        match value {
            0 => Some(Self::Unassigned),
            1 => Some(Self::Spectator),
            2 => Some(Self::T),
            3 => Some(Self::Ct),
            _ => None,
        }
    }
}

impl Serialize for TeamNumber {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_i32(self.as_i32())
    }
}

impl<'de> Deserialize<'de> for TeamNumber {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = i32::deserialize(deserializer)?;
        Self::from_i32(value).ok_or_else(|| serde::de::Error::custom(format!("invalid TeamNumber: {value}")))
    }
}

/// Weapon category matching `@akiver/cs-demo-analyzer`'s `WeaponType`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum WeaponType {
    #[serde(rename = "unknown")]
    Unknown,
    #[serde(rename = "pistol")]
    Pistol,
    #[serde(rename = "smg")]
    Smg,
    #[serde(rename = "shotgun")]
    Shotgun,
    #[serde(rename = "rifle")]
    Rifle,
    #[serde(rename = "sniper")]
    Sniper,
    #[serde(rename = "machine_gun")]
    MachineGun,
    #[serde(rename = "grenade")]
    Grenade,
    #[serde(rename = "equipment")]
    Equipment,
    #[serde(rename = "melee")]
    Melee,
    #[serde(rename = "world")]
    World,
}

/// Weapon name string wrapper preserving exact CS weapon names (`AK-47`, `AWP`, etc.).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct WeaponName(pub String);

impl WeaponName {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl From<&str> for WeaponName {
    fn from(value: &str) -> Self {
        Self(value.to_owned())
    }
}

impl From<String> for WeaponName {
    fn from(value: String) -> Self {
        Self(value)
    }
}

/// Database server operating mode matching `csdm/common/types/database-mode.ts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DatabaseMode {
    #[serde(rename = "embedded")]
    Embedded,
    #[serde(rename = "external")]
    External,
}

/// Demo analysis status filter matching `csdm/common/types/analysis-status-filter.ts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AnalysisStatusFilter {
    #[serde(rename = "all")]
    All,
    #[serde(rename = "not-in-database")]
    NotInDatabase,
    #[serde(rename = "pending")]
    Pending,
    #[serde(rename = "in-progress")]
    InProgress,
    #[serde(rename = "in-database")]
    InDatabase,
    #[serde(rename = "error")]
    Error,
}

/// Step enum emitted while loading the demos table (`csdm/common/types/load-demos-progress.ts`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LoadDemosStep {
    #[serde(rename = "scanning-archives")]
    ScanningArchives,
    #[serde(rename = "extracting-archives")]
    ExtractingArchives,
    #[serde(rename = "loading-demos")]
    LoadingDemos,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LoadDemosProgress {
    pub step: LoadDemosStep,
    pub current: usize,
    pub total: usize,
}

/// Match demo download status matching `csdm/common/types/download-status.ts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DownloadStatus {
    #[serde(rename = "not-downloaded")]
    NotDownloaded,
    #[serde(rename = "downloaded")]
    Downloaded,
    #[serde(rename = "downloading")]
    Downloading,
    #[serde(rename = "error")]
    Error,
    #[serde(rename = "expired")]
    Expired,
    #[serde(rename = "corrupted")]
    Corrupted,
}

/// Connection settings used to connect to PostgreSQL.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DatabaseConnectionSettings {
    pub hostname: String,
    pub port: u16,
    pub username: String,
    pub password: String,
    pub database: String,
}

/// Full database configuration including optional mode (absent in legacy settings files).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DatabaseSettings {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<DatabaseMode>,
    pub hostname: String,
    pub port: u16,
    pub username: String,
    pub password: String,
    pub database: String,
}

impl DatabaseSettings {
    pub fn as_connection_settings(&self) -> DatabaseConnectionSettings {
        DatabaseConnectionSettings {
            hostname: self.hostname.clone(),
            port: self.port,
            username: self.username.clone(),
            password: self.password.clone(),
            database: self.database.clone(),
        }
    }

    pub fn effective_mode(&self) -> DatabaseMode {
        // Legacy settings written before the embedded server existed have no mode and target external.
        self.mode.unwrap_or(DatabaseMode::External)
    }
}

/// Entity position sampled only when coordinates change (`csdm/common/types/timeline-position.ts`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct TimelinePosition {
    pub tick: i32,
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

/// Helper for representing environment maps in pure unit tests.
pub type EnvMap = BTreeMap<String, String>;
