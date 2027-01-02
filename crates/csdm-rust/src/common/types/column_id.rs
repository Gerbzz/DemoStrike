// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/column-id.ts
use std::fmt;

use serde::{Deserialize, Serialize};

/// Type for the primary key column ID of tables (`int8`/`BIGSERIAL` Postgres type).
/// It may be a string if the value is too big to be represented as a safe JS number.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ColumnId {
    Number(i64),
    String(String),
}

impl Default for ColumnId {
    fn default() -> Self {
        Self::Number(0)
    }
}

impl fmt::Display for ColumnId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Number(n) => write!(f, "{n}"),
            Self::String(s) => f.write_str(s),
        }
    }
}

impl From<i64> for ColumnId {
    fn from(value: i64) -> Self {
        Self::Number(value)
    }
}

impl From<i32> for ColumnId {
    fn from(value: i32) -> Self {
        Self::Number(i64::from(value))
    }
}

impl From<String> for ColumnId {
    fn from(value: String) -> Self {
        Self::String(value)
    }
}

impl From<&str> for ColumnId {
    fn from(value: &str) -> Self {
        Self::String(value.to_owned())
    }
}

/// Alias matching the exact upstream TypeScript identifier `ColumnID`.
pub type ColumnID = ColumnId;
