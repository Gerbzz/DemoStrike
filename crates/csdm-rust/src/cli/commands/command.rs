// Ported from: rust-candidate/upstream/cs-demo-manager/src/cli/commands/command.ts

use crate::cli::errors::{CliError, CommandError, InvalidArgument};
use crate::cli::exit_code::ExitCode;
use crate::cli::help_formatter::{CommandHelp, HelpFormatter};
use crate::cli::output::{Output, Verbosity};
use crate::cli::parse_command_args::{
    parse_command_args, CommandOption, CommandOptions, ParsedCommandArgs,
};
use crate::cli::types::{CliErrorCode, DatabaseConnectionSettings};
use crate::cli::web_socket::{
    CliRequest, CliWebSocketClient, CliWebSocketTransport, SendOptions,
};

/// Result of parsing options on a `Command` — either help was requested or args parsed cleanly.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OptionParseOutcome {
    HelpRequested,
    Parsed(ParsedCommandArgs),
}

/// Shared base behavior mirrored from `abstract class Command` (`src/cli/commands/command.ts`).
#[derive(Debug, Clone)]
pub struct CommandBase {
    pub args: Vec<String>,
    pub help_formatter: HelpFormatter,
    pub exit_code: ExitCode,
}

impl CommandBase {
    pub fn new(args: Vec<String>) -> Self {
        Self {
            args,
            help_formatter: HelpFormatter::new(),
            exit_code: ExitCode::Success,
        }
    }

    pub fn with_help_formatter(mut self, formatter: HelpFormatter) -> Self {
        self.help_formatter = formatter;
        self
    }

    /// Global options accepted by all commands (`--quiet` / `-q`, `--verbose`).
    pub fn global_options() -> CommandOptions {
        CommandOptions::new()
            .with(
                "quiet",
                CommandOption::boolean(
                    "Print only the errors and the requested data such as the JSON.",
                )
                .short('q'),
            )
            .with(
                "verbose",
                CommandOption::boolean(
                    "Print the details of each step, such as the daemon and database connections.",
                ),
            )
    }

    /// Optional `--json` flag shared by `analyze` and download commands.
    pub fn json_option() -> CommandOptions {
        CommandOptions::new().with(
            "json",
            CommandOption::boolean(
                "Print the result as JSON on stdout, the other messages are printed on stderr.",
            ),
        )
    }

    /// Marks the command execution as failed so the CLI exits with `ExitCode::Failure`
    /// once output has been flushed.
    pub fn mark_as_failed(&mut self) {
        self.exit_code = ExitCode::Failure;
    }

    /// Checks for `--help`/`-h`, otherwise parses options merged with `global_options()`
    /// and applies verbosity settings (`--quiet` and `--verbose` are mutually exclusive).
    pub fn parse_options(
        &self,
        options: &CommandOptions,
        allow_positionals: bool,
        output: &mut Output,
    ) -> Result<OptionParseOutcome, CliError> {
        if self.args.iter().any(|arg| arg == "--help" || arg == "-h") {
            return Ok(OptionParseOutcome::HelpRequested);
        }

        let merged = options.merged(&Self::global_options());
        let parsed = parse_command_args(&self.args, &merged, allow_positionals)?;
        let quiet = parsed.get_bool("quiet").unwrap_or(false);
        let verbose = parsed.get_bool("verbose").unwrap_or(false);
        if quiet && verbose {
            return Err(CliError::InvalidArgument(InvalidArgument::new(
                "The --quiet and --verbose options cannot be used together",
            )));
        }
        if quiet {
            output.set_verbosity(Verbosity::Quiet);
        } else if verbose {
            output.set_verbosity(Verbosity::Verbose);
        }

        Ok(OptionParseOutcome::Parsed(parsed))
    }

    /// Formats a command's help text with `global_options()` automatically appended.
    pub fn format_command_help(&self, help: &CommandHelp) -> String {
        let mut with_globals = help.clone();
        with_globals.options = help.options.merged(&Self::global_options());
        self.help_formatter.format_command_help(&with_globals)
    }

    /// Requests the daemon to ensure its database connection is ready (`timeoutMs: null`).
    pub fn ensure_daemon_database_connection<T: CliWebSocketTransport>(
        client: &mut CliWebSocketClient<T>,
        output: &mut Output,
    ) -> Result<(), CliError> {
        output.debug("Asking the daemon to connect to the database");
        let result = client.send_and_receive(
            &CliRequest::EnsureDatabaseConnection,
            SendOptions::no_timeout(),
        );
        output.clear_progress();
        match result {
            Ok(_) => {
                output.debug("The daemon is connected to the database");
                Ok(())
            }
            Err(error) => Err(CliError::Command(CommandError::with_cause(
                "Failed to connect to the database",
                error,
            ))),
        }
    }

    /// Fetches database connection settings from the daemon and validates schema version via callback.
    pub fn init_database_connection<T, VerifyFn>(
        client: &mut CliWebSocketClient<T>,
        output: &mut Output,
        verify_and_connect: VerifyFn,
    ) -> Result<DatabaseConnectionSettings, CliError>
    where
        T: CliWebSocketTransport,
        VerifyFn: FnOnce(&DatabaseConnectionSettings) -> Result<(), CliError>,
    {
        Self::ensure_daemon_database_connection(client, output)?;
        let raw_settings = client
            .send_and_receive(
                &CliRequest::GetDatabaseConnectionSettings,
                SendOptions::default(),
            )
            .map_err(|error| {
                CliError::Command(CommandError::with_cause(
                    "Failed to connect to the database",
                    error,
                ))
            })?;
        let settings: DatabaseConnectionSettings = serde_json::from_value(raw_settings)
            .map_err(|error| {
                CliError::Command(CommandError::with_cause(
                    "Failed to connect to the database",
                    CliError::from(error),
                ))
            })?;

        output.debug(&format!(
            "Connecting to the database {} on {}:{} as {}",
            settings.database, settings.hostname, settings.port, settings.username
        ));

        match verify_and_connect(&settings) {
            Ok(()) => {
                output.debug("Connected to the database, its schema version matches this CLI");
                Ok(settings)
            }
            Err(CliError::Base(base))
                if base.code == CliErrorCode::DatabaseSchemaVersionMismatch =>
            {
                Err(CliError::Command(CommandError::new(format!(
                    "Failed to connect to the database\n{}\nThe database is managed by a CS Demo Manager daemon running a different version than this CLI, close the running CS Demo Manager instances so the daemon can be replaced and retry.",
                    base.message
                ))))
            }
            Err(error) => Err(CliError::Command(CommandError::with_cause(
                "Failed to connect to the database",
                error,
            ))),
        }
    }

    /// Wraps a daemon connection failure with the exact upstream error message.
    pub fn wrap_daemon_connect_error(error: CliError) -> CliError {
        CliError::Command(CommandError::with_cause(
            "Failed to connect to the CS Demo Manager daemon",
            error,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_quiet_and_verbose_together() {
        let base = CommandBase::new(vec!["--quiet".to_string(), "--verbose".to_string()]);
        let mut out = Output::buffered(false, 80);
        let err = base
            .parse_options(&CommandOptions::new(), false, &mut out)
            .unwrap_err();
        assert_eq!(
            err.to_string(),
            "The --quiet and --verbose options cannot be used together"
        );
    }

    #[test]
    fn returns_help_requested_when_help_flag_present() {
        let base = CommandBase::new(vec!["-h".to_string()]);
        let mut out = Output::buffered(false, 80);
        assert_eq!(
            base.parse_options(&CommandOptions::new(), false, &mut out)
                .unwrap(),
            OptionParseOutcome::HelpRequested
        );
    }
}
