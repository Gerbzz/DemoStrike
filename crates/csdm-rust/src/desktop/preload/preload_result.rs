// Ported from: rust-candidate/upstream/cs-demo-manager/src/preload/preload-result.ts

//! Serializable Result wrapper preserving structured CSDM error codes across the preload/IPC boundary.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Structured preload error object matching `{ code: ErrorCode; [key: string]: unknown }`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PreloadErrorPayload {
    pub code: u32,
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

impl PreloadErrorPayload {
    pub fn new(code: u32) -> Self {
        Self {
            code,
            extra: BTreeMap::new(),
        }
    }

    pub fn with_field(mut self, key: impl Into<String>, value: Value) -> Self {
        self.extra.insert(key.into(), value);
        self
    }
}

/// Pure-Rust port of `PreloadResult<T>`.
///
/// Serializes to `{ "success": T }` or `{ "error": { "code": N, ... } }`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum PreloadResult<T> {
    Success { success: T },
    Error { error: PreloadErrorPayload },
}

impl<T> PreloadResult<T> {
    pub fn ok(value: T) -> Self {
        Self::Success { success: value }
    }

    pub fn err(code: u32) -> Self {
        Self::Error {
            error: PreloadErrorPayload::new(code),
        }
    }

    pub fn err_payload(error: PreloadErrorPayload) -> Self {
        Self::Error { error }
    }

    /// Port of `isSuccessResult<T>(result)`.
    pub fn is_success_result(&self) -> bool {
        matches!(self, Self::Success { .. })
    }

    pub fn into_result(self) -> Result<T, PreloadErrorPayload> {
        match self {
            Self::Success { success } => Ok(success),
            Self::Error { error } => Err(error),
        }
    }
}

/// Standalone function mirror of `isSuccessResult<T>(result)`.
pub fn is_success_result<T>(result: &PreloadResult<T>) -> bool {
    result.is_success_result()
}
