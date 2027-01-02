// Ported from: rust-candidate/upstream/cs-demo-manager/src/cli/commands/watch-command.ts

use crate::cli::commands::command::{CommandBase, OptionParseOutcome};
use crate::cli::errors::{CliError, InvalidArgument};
use crate::cli::exit_code::ExitCode;
use crate::cli::help_formatter::{CommandExample, CommandHelp, HelpRow};
use crate::cli::output::Output;
use crate::cli::parse_command_args::{CommandOption, CommandOptions};
use crate::cli::types::{TickCommand, WatchDemoFromCliResult, WatchDemoPayload};
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WatchParseOutcome {
    HelpRequested,
    Payload(WatchDemoPayload),
}

/// Port of `WatchCommand` (`src/cli/commands/watch-command.ts`).
#[derive(Debug, Clone)]
pub struct WatchCommand {
    pub base: CommandBase,
}

impl WatchCommand {
    pub const NAME: &'static str = "watch";
    pub const DESCRIPTION: &'static str = "Start the playback of a demo in Counter-Strike.";

    pub fn new(args: Vec<String>) -> Self {
        Self {
            base: CommandBase::new(args),
        }
    }

    pub fn options() -> CommandOptions {
        CommandOptions::new()
            .with(
                "tick",
                CommandOption::string("Tick at which the playback starts.").value_name("number"),
            )
            .with(
                "focus-player",
                CommandOption::string(
                    "Steam ID of the player to focus the camera on, the demo must have been analyzed.",
                )
                .value_name("steamId"),
            )
            .with(
                "exec",
                CommandOption::string(
                    "Console command executed when the playback reaches the tick.",
                )
                .value_name("tick:command")
                .multiple(),
            )
    }

    pub fn format_help(&self) -> String {
        let f = &self.base.help_formatter;
        self.base.format_command_help(&CommandHelp {
            name: Self::NAME.to_string(),
            description: format!(
                "{}\nThe game is started with the playback settings of the app. The command returns when the game closes, or right away when the demo is sent to a game already running.",
                Self::DESCRIPTION
            ),
            usages: vec!["<demo-path> [options]".to_string()],
            notes: vec![],
            arguments: vec![HelpRow::new(
                "<demo-path>",
                ".dem file, relative or absolute.",
            )],
            sub_commands: vec![],
            options: Self::options(),
            examples: vec![
                CommandExample::new(
                    "Watch a demo",
                    f.format_example_path(&["Desktop", "demo.dem"]),
                ),
                CommandExample::new(
                    "Watch a demo from tick 12000 focusing on a player",
                    format!(
                        "{} --tick 12000 --focus-player 76561198000000000",
                        f.format_example_path(&["Desktop", "demo.dem"])
                    ),
                ),
                CommandExample::new(
                    "Watch a demo and quit the game at tick 5000",
                    format!(
                        "{} --exec 5000:quit",
                        f.format_example_path(&["Desktop", "demo.dem"])
                    ),
                ),
            ],
        })
    }

    pub fn print_help(&self, output: &mut Output) {
        output.print(&self.format_help());
    }

    pub fn parse_args(&self, output: &mut Output) -> Result<WatchParseOutcome, CliError> {
        let parsed = match self.base.parse_options(&Self::options(), true, output)? {
            OptionParseOutcome::HelpRequested => {
                self.print_help(output);
                return Ok(WatchParseOutcome::HelpRequested);
            }
            OptionParseOutcome::Parsed(p) => p,
        };

        if parsed.positionals.is_empty() {
            return Err(CliError::InvalidArgument(InvalidArgument::new(
                "Missing demo path",
            )));
        }
        if parsed.positionals.len() > 1 {
            // The arguments of an unquoted --exec command end up as extra positionals.
            let hint = if parsed.get_multi("exec").is_none() {
                ""
            } else {
                "\nQuote --exec values containing spaces: --exec \"100:status 1\""
            };
            return Err(CliError::InvalidArgument(InvalidArgument::new(format!(
                "Only one demo can be watched at a time{hint}"
            ))));
        }

        let raw_path = &parsed.positionals[0];
        let demo_path = if Path::new(raw_path).is_absolute() {
            raw_path.clone()
        } else {
            std::env::current_dir()
                .map(|cwd| cwd.join(raw_path).to_string_lossy().to_string())
                .unwrap_or_else(|_| raw_path.clone())
        };
        if !demo_path.ends_with(".dem") {
            return Err(CliError::InvalidArgument(InvalidArgument::new(format!(
                "Invalid demo path: {demo_path}"
            ))));
        }

        let start_tick = match parsed.get_str("tick") {
            Some(tick_str) => match tick_str.parse::<u64>() {
                Ok(t) => Some(t),
                Err(_) => {
                    return Err(CliError::InvalidArgument(InvalidArgument::new(
                        "Tick must be a positive integer",
                    )));
                }
            },
            None => None,
        };

        let commands = match parsed.get_multi("exec") {
            Some(exec_values) => {
                let mut parsed_cmds = Vec::with_capacity(exec_values.len());
                for value in exec_values {
                    parsed_cmds.push(Self::parse_tick_command(value)?);
                }
                Some(parsed_cmds)
            }
            None => None,
        };

        Ok(WatchParseOutcome::Payload(WatchDemoPayload {
            demo_path,
            start_tick,
            focus_steam_id: parsed.get_str("focus-player").map(ToString::to_string),
            additional_arguments: None,
            commands,
        }))
    }

    pub fn parse_tick_command(value: &str) -> Result<TickCommand, InvalidArgument> {
        let Some(separator_index) = value.find(':') else {
            return Err(InvalidArgument::new(format!(
                "Invalid --exec value \"{value}\", expected <tick>:<command>"
            )));
        };

        if separator_index < 1 {
            return Err(InvalidArgument::new(format!(
                "Invalid --exec value \"{value}\", expected <tick>:<command>"
            )));
        }

        let tick_part = &value[..separator_index];
        let cmd = value[separator_index + 1..].trim();
        let Ok(tick) = tick_part.parse::<u64>() else {
            return Err(InvalidArgument::new(format!(
                "Invalid --exec value \"{value}\", expected <tick>:<command>"
            )));
        };
        if cmd.is_empty() {
            return Err(InvalidArgument::new(format!(
                "Invalid --exec value \"{value}\", expected <tick>:<command>"
            )));
        }

        Ok(TickCommand {
            tick,
            cmd: cmd.to_string(),
        })
    }

    pub fn report_watch_result(
        demo_path: &str,
        result: &WatchDemoFromCliResult,
        output: &mut Output,
    ) -> ExitCode {
        let demo_name = Path::new(demo_path)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(demo_path);
        output.clear_progress();
        if result.has_started_game {
            output.success(&format!(
                "Counter-Strike closed, playback of {demo_name} ended"
            ));
        } else {
            output.success(&format!(
                "Playback of {demo_name} started in the running Counter-Strike"
            ));
        }
        ExitCode::Success
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_watch_payload_with_tick_focus_and_exec_commands() {
        let cmd = WatchCommand::new(vec![
            "match.dem".into(),
            "--tick".into(),
            "12000".into(),
            "--focus-player".into(),
            "76561198000000000".into(),
            "--exec".into(),
            "500:spec_show_xray 1".into(),
            "--exec=5000:quit".into(),
        ]);
        let mut out = Output::buffered(false, 80);
        let WatchParseOutcome::Payload(payload) = cmd.parse_args(&mut out).unwrap() else {
            panic!("expected payload");
        };
        assert!(payload.demo_path.ends_with("match.dem"));
        assert_eq!(payload.start_tick, Some(12000));
        assert_eq!(payload.focus_steam_id.as_deref(), Some("76561198000000000"));
        assert_eq!(
            payload.commands,
            Some(vec![
                TickCommand {
                    tick: 500,
                    cmd: "spec_show_xray 1".into(),
                },
                TickCommand {
                    tick: 5000,
                    cmd: "quit".into(),
                },
            ])
        );
    }

    #[test]
    fn rejects_invalid_exec_and_multiple_demos_with_hint() {
        assert_eq!(
            WatchCommand::parse_tick_command(":quit").unwrap_err().message,
            "Invalid --exec value \":quit\", expected <tick>:<command>"
        );
        assert_eq!(
            WatchCommand::parse_tick_command("100:   ").unwrap_err().message,
            "Invalid --exec value \"100:   \", expected <tick>:<command>"
        );
        assert_eq!(
            WatchCommand::parse_tick_command("-5:quit").unwrap_err().message,
            "Invalid --exec value \"-5:quit\", expected <tick>:<command>"
        );

        let cmd = WatchCommand::new(vec![
            "a.dem".into(),
            "--exec".into(),
            "100:status".into(),
            "1".into(),
        ]);
        let mut out = Output::buffered(false, 80);
        let err = cmd.parse_args(&mut out).unwrap_err();
        assert_eq!(
            err.to_string(),
            "Only one demo can be watched at a time\nQuote --exec values containing spaces: --exec \"100:status 1\""
        );
    }
}
