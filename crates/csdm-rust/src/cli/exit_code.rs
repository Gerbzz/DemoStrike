// Ported from: rust-candidate/upstream/cs-demo-manager/src/cli/exit-code.ts

use serde::{Deserialize, Serialize};
use std::process::ExitCode as StdExitCode;

/// Process exit codes matching `csdm/cli/exit-code.ts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum ExitCode {
    Success = 0,
    Failure = 1,
    /// Invalid arguments, options or unknown command.
    InvalidUsage = 2,
    /// Interrupted with Ctrl+C, 128 + the SIGINT signal number by convention.
    Interrupted = 130,
}

impl ExitCode {
    pub const fn code(self) -> i32 {
        self as i32
    }

    pub const fn as_u8(self) -> u8 {
        self as u8
    }
}

impl From<ExitCode> for StdExitCode {
    fn from(value: ExitCode) -> Self {
        StdExitCode::from(value.as_u8())
    }
}

impl From<ExitCode> for i32 {
    fn from(value: ExitCode) -> Self {
        value.code()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exit_codes_match_upstream_values() {
        assert_eq!(ExitCode::Success.code(), 0);
        assert_eq!(ExitCode::Failure.code(), 1);
        assert_eq!(ExitCode::InvalidUsage.code(), 2);
        assert_eq!(ExitCode::Interrupted.code(), 130);
    }
}
