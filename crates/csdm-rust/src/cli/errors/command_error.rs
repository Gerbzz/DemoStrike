// Ported from: rust-candidate/upstream/cs-demo-manager/src/cli/errors/command-error.ts

use crate::cli::errors::InvalidArgument;
use crate::cli::types::{BaseError, CliErrorCode};
use thiserror::Error;

/// Expected failure of a command, such as a missing account or an unreachable daemon.
/// Only its message, followed by the message of its cause if any, is printed;
/// unexpected errors print their stack trace.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("{message}")]
pub struct CommandError {
    pub message: String,
    pub cause: Option<Box<CliError>>,
    pub stack: Option<String>,
}

impl CommandError {
    pub const NAME: &'static str = "CommandError";

    pub fn new(message: impl Into<String>) -> Self {
        let message = message.into();
        let stack = Some(format!("{}: {message}", Self::NAME));
        Self {
            message,
            cause: None,
            stack,
        }
    }

    pub fn with_cause(message: impl Into<String>, cause: impl Into<CliError>) -> Self {
        let message = message.into();
        let stack = Some(format!("{}: {message}", Self::NAME));
        Self {
            message,
            cause: Some(Box::new(cause.into())),
            stack,
        }
    }

    pub fn with_stack(mut self, stack: impl Into<String>) -> Self {
        self.stack = Some(stack.into());
        self
    }

    pub fn name(&self) -> &'static str {
        Self::NAME
    }
}

/// Unified CLI error representation capturing expected errors (`InvalidArgument`, `CommandError`,
/// `BaseError`, `CliErrorCode`) as well as unexpected runtime errors.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum CliError {
    #[error("{0}")]
    InvalidArgument(#[from] InvalidArgument),

    #[error("{0}")]
    Command(#[from] CommandError),

    #[error("{0}")]
    Base(#[from] BaseError),

    #[error("ErrorCode({0})")]
    ErrorCode(CliErrorCode),

    #[error("{message}")]
    Unexpected {
        name: String,
        message: String,
        stack: Option<String>,
        cause: Option<Box<CliError>>,
    },
}

impl CliError {
    pub fn command(message: impl Into<String>) -> Self {
        Self::Command(CommandError::new(message))
    }

    pub fn command_with_cause(message: impl Into<String>, cause: impl Into<CliError>) -> Self {
        Self::Command(CommandError::with_cause(message, cause))
    }

    pub fn invalid_argument(message: impl Into<String>) -> Self {
        Self::InvalidArgument(InvalidArgument::new(message))
    }

    pub fn unexpected(name: impl Into<String>, message: impl Into<String>) -> Self {
        let name = name.into();
        let message = message.into();
        let stack = Some(format!("{name}: {message}"));
        Self::Unexpected {
            name,
            message,
            stack,
            cause: None,
        }
    }

    pub fn is_invalid_argument(&self) -> bool {
        matches!(self, Self::InvalidArgument(_))
    }
}

impl From<CliErrorCode> for CliError {
    fn from(code: CliErrorCode) -> Self {
        Self::ErrorCode(code)
    }
}

impl From<std::io::Error> for CliError {
    fn from(err: std::io::Error) -> Self {
        Self::unexpected("IoError", err.to_string())
    }
}

impl From<serde_json::Error> for CliError {
    fn from(err: serde_json::Error) -> Self {
        Self::unexpected("SyntaxError", err.to_string())
    }
}
