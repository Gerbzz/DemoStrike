//! Pure-Rust ported CLI module covering all 35 TypeScript files across
//! `"cli"`, `"cli/commands"`, `"cli/errors"`, and `"cli/web-socket"`.

pub mod cli;
pub mod cli_setup;
pub mod commands;
pub mod commands_registry;
pub mod create_daemon_connection;
pub mod errors;
pub mod exit_code;
pub mod find_similar_name;
pub mod format;
pub mod get_error_code_message;
pub mod get_error_message;
pub mod help_formatter;
pub mod output;
pub mod parse_command_args;
pub mod print_unknown_command;
pub mod resolve_demo_paths;
pub mod types;
pub mod web_socket;

/// Exact manifest list of all 35 ported TypeScript source files owned by `crate::cli`.
pub const PORTED_SOURCE_FILES: &[&str] = &[
    // bucket: "cli" (19 files)
    "rust-candidate/upstream/cs-demo-manager/src/cli/cli-setup.ts",
    "rust-candidate/upstream/cs-demo-manager/src/cli/cli.ts",
    "rust-candidate/upstream/cs-demo-manager/src/cli/commands.ts",
    "rust-candidate/upstream/cs-demo-manager/src/cli/create-daemon-connection.ts",
    "rust-candidate/upstream/cs-demo-manager/src/cli/exit-code.ts",
    "rust-candidate/upstream/cs-demo-manager/src/cli/find-similar-name.test.ts",
    "rust-candidate/upstream/cs-demo-manager/src/cli/find-similar-name.ts",
    "rust-candidate/upstream/cs-demo-manager/src/cli/format.test.ts",
    "rust-candidate/upstream/cs-demo-manager/src/cli/format.ts",
    "rust-candidate/upstream/cs-demo-manager/src/cli/get-error-code-message.ts",
    "rust-candidate/upstream/cs-demo-manager/src/cli/get-error-message.test.ts",
    "rust-candidate/upstream/cs-demo-manager/src/cli/get-error-message.ts",
    "rust-candidate/upstream/cs-demo-manager/src/cli/help-formatter.test.ts",
    "rust-candidate/upstream/cs-demo-manager/src/cli/help-formatter.ts",
    "rust-candidate/upstream/cs-demo-manager/src/cli/output.ts",
    "rust-candidate/upstream/cs-demo-manager/src/cli/parse-command-args.test.ts",
    "rust-candidate/upstream/cs-demo-manager/src/cli/parse-command-args.ts",
    "rust-candidate/upstream/cs-demo-manager/src/cli/print-unknown-command.ts",
    "rust-candidate/upstream/cs-demo-manager/src/cli/resolve-demo-paths.ts",
    // bucket: "cli/commands" (13 files)
    "rust-candidate/upstream/cs-demo-manager/src/cli/commands/analyze-command.ts",
    "rust-candidate/upstream/cs-demo-manager/src/cli/commands/command.ts",
    "rust-candidate/upstream/cs-demo-manager/src/cli/commands/download-5eplay-command.ts",
    "rust-candidate/upstream/cs-demo-manager/src/cli/commands/download-base-command.ts",
    "rust-candidate/upstream/cs-demo-manager/src/cli/commands/download-faceit-command.ts",
    "rust-candidate/upstream/cs-demo-manager/src/cli/commands/download-renown-command.ts",
    "rust-candidate/upstream/cs-demo-manager/src/cli/commands/download-valve-command.ts",
    "rust-candidate/upstream/cs-demo-manager/src/cli/commands/export-command.ts",
    "rust-candidate/upstream/cs-demo-manager/src/cli/commands/help-command.ts",
    "rust-candidate/upstream/cs-demo-manager/src/cli/commands/json-command.ts",
    "rust-candidate/upstream/cs-demo-manager/src/cli/commands/video-command.ts",
    "rust-candidate/upstream/cs-demo-manager/src/cli/commands/watch-command.ts",
    "rust-candidate/upstream/cs-demo-manager/src/cli/commands/xlsx-command.ts",
    // bucket: "cli/errors" (2 files)
    "rust-candidate/upstream/cs-demo-manager/src/cli/errors/command-error.ts",
    "rust-candidate/upstream/cs-demo-manager/src/cli/errors/invalid-argument.ts",
    // bucket: "cli/web-socket" (1 file)
    "rust-candidate/upstream/cs-demo-manager/src/cli/web-socket/cli-web-socket-client.ts",
];

pub use cli::{dispatch_cli, get_command_name, handle_cli_error, CliDispatchOutcome, RoutedCommand};
pub use commands_registry::{
    command_names, find_command, format_command_help_by_kind, format_command_help_by_name,
    CliCommandKind, CommandDescriptor, REGISTERED_COMMANDS,
};
pub use errors::{CliError, CommandError, InvalidArgument};
pub use exit_code::ExitCode;
pub use find_similar_name::find_similar_name;
pub use format::{align_columns, format_bytes, format_date, format_duration, format_naive_date, truncate};
pub use get_error_code_message::{get_error_code_message, get_error_code_message_from_u32};
pub use get_error_message::{get_error_message, get_error_stack, is_expected_error};
pub use help_formatter::{CommandExample, CommandHelp, HelpFormatter, HelpRow};
pub use output::{FailedDemo, Output, Summary, TableCell, TextStyle, Verbosity};
pub use parse_command_args::{
    parse_command_args, CommandOption, CommandOptions, OptionType, ParsedCommandArgs,
    ParsedOptionValue,
};
pub use print_unknown_command::print_unknown_command;
pub use resolve_demo_paths::resolve_demo_paths;
pub use web_socket::{
    CliRequest, CliWebSocketClient, CliWebSocketTransport, InMemoryTransport, PushListenerId,
    SendOptions, ServerEnvelope,
};

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn ported_source_files_lists_all_35_unique_ts_files() {
        assert_eq!(PORTED_SOURCE_FILES.len(), 35);
        let unique: HashSet<&str> = PORTED_SOURCE_FILES.iter().copied().collect();
        assert_eq!(unique.len(), 35);
    }
}
