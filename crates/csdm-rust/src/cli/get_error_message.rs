// Ported from: rust-candidate/upstream/cs-demo-manager/src/cli/get-error-message.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/cli/get-error-message.test.ts

use crate::cli::errors::CliError;
use crate::cli::get_error_code_message::get_error_code_message;

/// Returns whether the error is an expected failure that has a user-friendly message;
/// other errors are likely bugs.
pub fn is_expected_error(error: &CliError) -> bool {
    matches!(
        error,
        CliError::Command(_)
            | CliError::InvalidArgument(_)
            | CliError::Base(_)
            | CliError::ErrorCode(_)
    )
}

/// Formats a user-facing error message, unfolding nested `CommandError` causes line by line.
pub fn get_error_message(error: &CliError) -> String {
    match error {
        CliError::ErrorCode(code) => get_error_code_message(*code).to_string(),
        CliError::Base(base) => get_error_code_message(base.code).to_string(),
        CliError::Command(cmd_err) => match &cmd_err.cause {
            Some(cause) => format!("{}\n{}", cmd_err.message, get_error_message(cause)),
            None => cmd_err.message.clone(),
        },
        CliError::InvalidArgument(err) => err.message.clone(),
        CliError::Unexpected { message, .. } => message.clone(),
    }
}

/// Formats an error stack trace including chained causes (`Caused by: ...`).
pub fn get_error_stack(error: &CliError) -> String {
    match error {
        CliError::ErrorCode(code) => code.as_u32().to_string(),
        CliError::Base(base) => format!("{}: {}", base.name, base.message),
        CliError::InvalidArgument(err) => err
            .stack
            .clone()
            .unwrap_or_else(|| format!("{}: {}", err.name(), err.message)),
        CliError::Command(cmd_err) => {
            let stack = cmd_err
                .stack
                .clone()
                .unwrap_or_else(|| format!("{}: {}", cmd_err.name(), cmd_err.message));
            match &cmd_err.cause {
                Some(cause) => format!("{stack}\nCaused by: {}", get_error_stack(cause)),
                None => stack,
            }
        }
        CliError::Unexpected {
            name,
            message,
            stack,
            cause,
        } => {
            let base_stack = stack
                .clone()
                .unwrap_or_else(|| format!("{name}: {message}"));
            match cause {
                Some(cause) => format!("{base_stack}\nCaused by: {}", get_error_stack(cause)),
                None => base_stack,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::errors::{CommandError, InvalidArgument};
    use crate::cli::types::{BaseError, CliErrorCode};

    fn demo_not_found_error() -> CliError {
        CliError::Base(BaseError::with_name(
            CliErrorCode::DemoNotFound,
            "DemoNotFound",
            "Demo not found",
        ))
    }

    #[test]
    fn should_return_the_message_of_error_codes() {
        assert_eq!(
            get_error_message(&CliError::ErrorCode(CliErrorCode::DemoNotFound)),
            "Demo not found."
        );
        assert_eq!(get_error_message(&demo_not_found_error()), "Demo not found.");
    }

    #[test]
    fn should_append_the_message_of_the_cause_of_command_errors() {
        let error = CliError::Command(CommandError::with_cause(
            "Failed to retrieve the account",
            CommandError::with_cause("Request failed", CliErrorCode::NetworkError),
        ));

        assert_eq!(
            get_error_message(&error),
            "Failed to retrieve the account\nRequest failed\nA network error occurred, check your internet connection."
        );
    }

    #[test]
    fn should_return_the_message_of_other_errors() {
        assert_eq!(
            get_error_message(&CliError::unexpected("Error", "Boom")),
            "Boom"
        );
    }

    #[test]
    fn is_expected_error_returns_true_for_user_friendly_errors() {
        assert!(is_expected_error(&CliError::command("Failed")));
        assert!(is_expected_error(&CliError::InvalidArgument(
            InvalidArgument::new("Invalid")
        )));
        assert!(is_expected_error(&demo_not_found_error()));
        assert!(is_expected_error(&CliError::ErrorCode(
            CliErrorCode::DemoNotFound
        )));
    }

    #[test]
    fn is_expected_error_returns_false_for_unexpected_errors() {
        assert!(!is_expected_error(&CliError::unexpected(
            "TypeError",
            "Cannot read properties of undefined"
        )));
    }

    #[test]
    fn get_error_stack_appends_stack_traces_of_causes() {
        let cause = CliError::Unexpected {
            name: "Error".to_string(),
            message: "Request failed".to_string(),
            stack: Some("Error: Request failed\n    at fetch".to_string()),
            cause: None,
        };
        let cmd_err = CommandError::with_cause("Failed to retrieve the account", cause.clone())
            .with_stack("CommandError: Failed to retrieve the account\n    at run");
        let expected_stack = cmd_err.stack.clone().unwrap();
        let error = CliError::Command(cmd_err);

        assert_eq!(
            get_error_stack(&error),
            format!("{expected_stack}\nCaused by: Error: Request failed\n    at fetch")
        );
    }

    #[test]
    fn get_error_stack_prints_error_codes_used_as_causes_as_is() {
        let cmd_err = CommandError::with_cause(
            "Failed to retrieve the account",
            CliErrorCode::NetworkError,
        )
        .with_stack("CommandError: Failed to retrieve the account");
        let expected_stack = cmd_err.stack.clone().unwrap();
        let error = CliError::Command(cmd_err);

        assert_eq!(
            get_error_stack(&error),
            format!("{expected_stack}\nCaused by: {}", CliErrorCode::NetworkError.as_u32())
        );
    }
}
