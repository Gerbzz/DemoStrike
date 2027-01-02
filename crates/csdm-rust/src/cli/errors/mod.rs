//! Ported CLI error types from `src/cli/errors/`.

pub mod command_error;
pub mod invalid_argument;

pub use command_error::{CliError, CommandError};
pub use invalid_argument::InvalidArgument;
