// Ported from: rust-candidate/upstream/cs-demo-manager/src/cli/cli.ts

use crate::cli::cli_setup::init_cli_context;
use crate::cli::commands::{
    AnalyzeCommand, Download5EPlayCommand, DownloadFaceitCommand, DownloadRenownCommand,
    DownloadValveCommand, HelpCommand, JsonCommand, VideoCommand, VideoParsedAction, WatchCommand,
    WatchParseOutcome, XlsxCommand,
};
use crate::cli::commands_registry::{find_command, CliCommandKind};
use crate::cli::errors::CliError;
use crate::cli::exit_code::ExitCode;
use crate::cli::get_error_message::{get_error_message, get_error_stack, is_expected_error};
use crate::cli::output::Output;
use crate::cli::print_unknown_command::print_unknown_command;
use crate::cli::types::CSDM_VERSION;

/// Resolves the top-level command name from CLI arguments (excluding binary argv[0]).
pub fn get_command_name<S: AsRef<str>>(args: &[S]) -> &str {
    let Some(first_arg) = args.first().map(AsRef::as_ref) else {
        return HelpCommand::NAME;
    };

    if first_arg == "--help" || first_arg == "-h" {
        return HelpCommand::NAME;
    }

    first_arg
}

/// Parsed command dispatch target produced by `parse_and_route`.
#[derive(Debug, Clone)]
pub enum RoutedCommand {
    Version,
    Help(HelpCommand),
    Analyze(AnalyzeCommand),
    DownloadFaceit(DownloadFaceitCommand),
    DownloadValve(DownloadValveCommand),
    DownloadRenown(DownloadRenownCommand),
    Download5EPlay(Download5EPlayCommand),
    Json(JsonCommand),
    Xlsx(XlsxCommand),
    Video(VideoCommand, VideoParsedAction),
    Watch(WatchCommand, WatchParseOutcome),
}

/// Result of routing a CLI invocation before running side-effectful backend services.
#[derive(Debug, Clone)]
pub enum CliDispatchOutcome {
    Exit(ExitCode),
    Ready(RoutedCommand),
}

/// Handles a `CliError` using the exact formatting and exit-code rules of `src/cli/cli.ts`.
pub fn handle_cli_error(command_name: &str, error: &CliError, output: &mut Output) -> ExitCode {
    if let CliError::InvalidArgument(inv) = error {
        output.error(&inv.message);
        output.hint(&format!("Run \"csdm {command_name} --help\" for usage."));
        output.flush();
        return ExitCode::InvalidUsage;
    }

    if is_expected_error(error) {
        output.error(&get_error_message(error));
        output.debug(&get_error_stack(error));
    } else {
        // Likely a bug; stack trace helps report it.
        output.clear_progress();
        output.error(&get_error_stack(error));
    }

    output.flush();
    ExitCode::Failure
}

/// Entrypoint router mirroring `main()` in `src/cli/cli.ts`:
/// - Initializes CLI context (`PROCESS_NAME=cli`)
/// - Handles `--version`, `--help`, `-h`, empty args, unknown command suggestions
/// - Parses command-specific arguments and returns either an immediate `ExitCode` or a `RoutedCommand`.
pub fn dispatch_cli<S: AsRef<str>>(
    args: &[S],
    output: &mut Output,
    validate_fs_paths: bool,
) -> CliDispatchOutcome {
    init_cli_context();

    if args.first().map(AsRef::as_ref) == Some("--version") {
        output.print(CSDM_VERSION);
        output.flush();
        return CliDispatchOutcome::Exit(ExitCode::Success);
    }

    let command_name = get_command_name(args);
    let Some(descriptor) = find_command(command_name) else {
        print_unknown_command(command_name, output);
        output.flush();
        return CliDispatchOutcome::Exit(ExitCode::InvalidUsage);
    };

    let command_args: Vec<String> = if args.len() > 1 {
        args[1..].iter().map(|s| s.as_ref().to_string()).collect()
    } else {
        Vec::new()
    };

    let result = route_descriptor(descriptor.kind, command_args, output, validate_fs_paths);
    match result {
        Ok(outcome) => outcome,
        Err(error) => CliDispatchOutcome::Exit(handle_cli_error(command_name, &error, output)),
    }
}

fn route_descriptor(
    kind: CliCommandKind,
    command_args: Vec<String>,
    output: &mut Output,
    validate_fs_paths: bool,
) -> Result<CliDispatchOutcome, CliError> {
    match kind {
        CliCommandKind::Help => {
            let cmd = HelpCommand::new(command_args);
            let exit_code = cmd.run(output);
            output.flush();
            Ok(CliDispatchOutcome::Exit(exit_code))
        }
        CliCommandKind::Analyze => {
            let mut cmd = AnalyzeCommand::new(command_args);
            let early = if validate_fs_paths {
                cmd.parse_args(output)?
            } else {
                cmd.parse_args_without_fs(output)?
            };
            if let Some(code) = early {
                output.flush();
                return Ok(CliDispatchOutcome::Exit(code));
            }
            Ok(CliDispatchOutcome::Ready(RoutedCommand::Analyze(cmd)))
        }
        CliCommandKind::DownloadFaceit => {
            let mut cmd = DownloadFaceitCommand::new(command_args);
            if let Some(code) = cmd.parse_args(output)? {
                output.flush();
                return Ok(CliDispatchOutcome::Exit(code));
            }
            // Mirrors upstream: dl-faceit immediately fails with disabled message on run().
            cmd.run()?;
            Ok(CliDispatchOutcome::Ready(RoutedCommand::DownloadFaceit(cmd)))
        }
        CliCommandKind::DownloadValve => {
            let mut cmd = DownloadValveCommand::new(command_args);
            if let Some(code) = cmd.parse_args(output)? {
                output.flush();
                return Ok(CliDispatchOutcome::Exit(code));
            }
            Ok(CliDispatchOutcome::Ready(RoutedCommand::DownloadValve(cmd)))
        }
        CliCommandKind::DownloadRenown => {
            let mut cmd = DownloadRenownCommand::new(command_args);
            if let Some(code) = cmd.parse_args(output)? {
                output.flush();
                return Ok(CliDispatchOutcome::Exit(code));
            }
            Ok(CliDispatchOutcome::Ready(RoutedCommand::DownloadRenown(cmd)))
        }
        CliCommandKind::Download5EPlay => {
            let mut cmd = Download5EPlayCommand::new(command_args);
            if let Some(code) = cmd.parse_args(output)? {
                output.flush();
                return Ok(CliDispatchOutcome::Exit(code));
            }
            Ok(CliDispatchOutcome::Ready(RoutedCommand::Download5EPlay(cmd)))
        }
        CliCommandKind::Json => {
            let mut cmd = JsonCommand::new(command_args);
            let early = if validate_fs_paths {
                cmd.parse_args(output)?
            } else {
                cmd.parse_args_without_fs(output)?
            };
            if let Some(code) = early {
                output.flush();
                return Ok(CliDispatchOutcome::Exit(code));
            }
            Ok(CliDispatchOutcome::Ready(RoutedCommand::Json(cmd)))
        }
        CliCommandKind::Xlsx => {
            let mut cmd = XlsxCommand::new(command_args);
            let early = if validate_fs_paths {
                cmd.parse_args(output)?
            } else {
                cmd.parse_args_without_fs(output)?
            };
            if let Some(code) = early {
                output.flush();
                return Ok(CliDispatchOutcome::Exit(code));
            }
            Ok(CliDispatchOutcome::Ready(RoutedCommand::Xlsx(cmd)))
        }
        CliCommandKind::Video => {
            let mut cmd = VideoCommand::new(command_args);
            let action = cmd.parse_args(output, validate_fs_paths)?;
            if action == VideoParsedAction::HelpRequested {
                output.flush();
                return Ok(CliDispatchOutcome::Exit(ExitCode::Success));
            }
            Ok(CliDispatchOutcome::Ready(RoutedCommand::Video(cmd, action)))
        }
        CliCommandKind::Watch => {
            let cmd = WatchCommand::new(command_args);
            let outcome = cmd.parse_args(output)?;
            if outcome == WatchParseOutcome::HelpRequested {
                output.flush();
                return Ok(CliDispatchOutcome::Exit(ExitCode::Success));
            }
            Ok(CliDispatchOutcome::Ready(RoutedCommand::Watch(cmd, outcome)))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_command_name_for_empty_help_and_explicit() {
        let empty: [&str; 0] = [];
        assert_eq!(get_command_name(&empty), "help");
        assert_eq!(get_command_name(&["--help"]), "help");
        assert_eq!(get_command_name(&["-h"]), "help");
        assert_eq!(get_command_name(&["analyze", "a.dem"]), "analyze");
    }

    #[test]
    fn dispatches_version_unknown_and_invalid_argument_errors() {
        let mut out = Output::buffered(false, 80);
        match dispatch_cli(&["--version"], &mut out, false) {
            CliDispatchOutcome::Exit(code) => assert_eq!(code, ExitCode::Success),
            CliDispatchOutcome::Ready(_) => panic!("expected exit"),
        }
        assert_eq!(out.stdout_buffer().unwrap(), format!("{CSDM_VERSION}\n"));

        let mut out2 = Output::buffered(false, 80);
        match dispatch_cli(&["anlayze"], &mut out2, false) {
            CliDispatchOutcome::Exit(code) => assert_eq!(code, ExitCode::InvalidUsage),
            CliDispatchOutcome::Ready(_) => panic!("expected exit"),
        }
        assert!(out2
            .stderr_buffer()
            .unwrap()
            .contains("Did you mean \"csdm analyze\"?"));

        let mut out3 = Output::buffered(false, 80);
        match dispatch_cli(&["watch", "--unknown-flag"], &mut out3, false) {
            CliDispatchOutcome::Exit(code) => assert_eq!(code, ExitCode::InvalidUsage),
            CliDispatchOutcome::Ready(_) => panic!("expected exit"),
        }
        let err_buf = out3.stderr_buffer().unwrap();
        assert!(err_buf.contains("Unknown option: --unknown-flag"));
        assert!(err_buf.contains("Run \"csdm watch --help\" for usage."));
    }

    #[test]
    fn dispatches_all_subcommands_end_to_end() {
        let mut out = Output::buffered(false, 80);
        assert!(matches!(
            dispatch_cli(&["analyze", "a.dem", "--force"], &mut out, false),
            CliDispatchOutcome::Ready(RoutedCommand::Analyze(_))
        ));

        let mut out_faceit = Output::buffered(false, 80);
        match dispatch_cli(&["dl-faceit"], &mut out_faceit, false) {
            CliDispatchOutcome::Exit(code) => assert_eq!(code, ExitCode::Failure),
            CliDispatchOutcome::Ready(_) => panic!("dl-faceit should fail as disabled"),
        }
        assert!(out_faceit
            .stderr_buffer()
            .unwrap()
            .contains("This command is currently disabled"));

        let mut out_video = Output::buffered(false, 80);
        assert!(matches!(
            dispatch_cli(&["video", "list", "--json"], &mut out_video, false),
            CliDispatchOutcome::Ready(RoutedCommand::Video(
                _,
                VideoParsedAction::Queue {
                    sub_command: crate::cli::commands::QueueSubCommand::List,
                    json: true
                }
            ))
        ));

        let mut out_xlsx = Output::buffered(false, 80);
        assert!(matches!(
            dispatch_cli(&["xlsx", "a.dem", "--sheets", "kills"], &mut out_xlsx, false),
            CliDispatchOutcome::Ready(RoutedCommand::Xlsx(_))
        ));
    }
}
