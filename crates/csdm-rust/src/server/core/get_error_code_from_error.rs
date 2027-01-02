// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/get-error-code-from-error.ts

use super::types::{ErrorCode, ServerError};

/// Trait implemented by domain errors that carry a structured `ErrorCode` (matching TS `BaseError`).
pub trait HasErrorCode {
    fn error_code(&self) -> Option<ErrorCode>;
}

impl HasErrorCode for ServerError {
    fn error_code(&self) -> Option<ErrorCode> {
        Some(ServerError::error_code(self))
    }
}

impl HasErrorCode for ErrorCode {
    fn error_code(&self) -> Option<ErrorCode> {
        Some(*self)
    }
}

/// Extracts the structured `ErrorCode` from a domain error, defaulting to `ErrorCode::UnknownError`.
pub fn get_error_code_from_error<E: HasErrorCode + ?Sized>(error: &E) -> ErrorCode {
    error.error_code().unwrap_or(ErrorCode::UnknownError)
}

/// Extracts an `ErrorCode` from an arbitrary `std::error::Error`, downcasting to `ServerError`
/// when possible and falling back to `ErrorCode::UnknownError`.
pub fn get_error_code_from_dyn_error(error: &(dyn std::error::Error + 'static)) -> ErrorCode {
    if let Some(server_err) = error.downcast_ref::<ServerError>() {
        server_err.error_code()
    } else {
        ErrorCode::UnknownError
    }
}
