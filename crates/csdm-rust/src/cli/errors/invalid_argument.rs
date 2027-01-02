// Ported from: rust-candidate/upstream/cs-demo-manager/src/cli/errors/invalid-argument.ts

use crate::cli::errors::CommandError;
use thiserror::Error;

/// Subclass of `CommandError` representing invalid CLI arguments, flags, or values.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("{message}")]
pub struct InvalidArgument {
    pub message: String,
    pub stack: Option<String>,
}

impl InvalidArgument {
    pub const NAME: &'static str = "InvalidArgument";

    pub fn new(message: impl Into<String>) -> Self {
        let message = message.into();
        let stack = Some(format!("{}: {message}", Self::NAME));
        Self { message, stack }
    }

    pub fn name(&self) -> &'static str {
        Self::NAME
    }

    pub fn into_command_error(self) -> CommandError {
        CommandError {
            message: self.message,
            cause: None,
            stack: self.stack,
        }
    }
}
