// Ported from: rust-candidate/upstream/cs-demo-manager/src/cli/commands/help-command.ts

use crate::cli::commands::command::CommandBase;
use crate::cli::commands_registry::{
    format_command_help_by_name, REGISTERED_COMMANDS,
};
use crate::cli::exit_code::ExitCode;
use crate::cli::help_formatter::HelpRow;
use crate::cli::output::Output;
use crate::cli::parse_command_args::CommandOption;
use crate::cli::print_unknown_command::print_unknown_command;
use crate::cli::types::CSDM_VERSION;

/// Port of `HelpCommand` (`src/cli/commands/help-command.ts`).
#[derive(Debug, Clone)]
pub struct HelpCommand {
    pub base: CommandBase,
}

impl HelpCommand {
    pub const NAME: &'static str = "help";
    pub const DESCRIPTION: &'static str = "Show CLI help usage, or the help of a command.";

    pub fn new(args: Vec<String>) -> Self {
        Self {
            base: CommandBase::new(args),
        }
    }

    pub fn format_help(&self) -> String {
        let command_rows: Vec<HelpRow> = REGISTERED_COMMANDS
            .iter()
            .map(|desc| HelpRow::new(desc.name, desc.description))
            .collect();

        let options = CommandBase::global_options().with(
            "help",
            CommandOption::boolean("Show the help of a command.").short('h'),
        );

        [
            format!("CS Demo Manager {CSDM_VERSION}"),
            String::new(),
            "Usage:".to_string(),
            "  csdm <command> [arguments] [options]".to_string(),
            String::new(),
            self.base
                .help_formatter
                .format_rows_section("Commands", &command_rows),
            String::new(),
            self.base
                .help_formatter
                .format_options_section("Options available for all commands", &options),
            String::new(),
            "Run \"csdm help <command>\" or \"csdm <command> --help\" for more information about a command.".to_string(),
            "Run \"csdm --version\" to print the version.".to_string(),
        ]
        .join("\n")
    }

    pub fn print_help(&self, output: &mut Output) {
        output.print(&self.format_help());
    }

    pub fn run(&self, output: &mut Output) -> ExitCode {
        let Some(command_name) = self.base.args.first() else {
            self.print_help(output);
            return ExitCode::Success;
        };

        if command_name == Self::NAME {
            self.print_help(output);
            return ExitCode::Success;
        }

        match format_command_help_by_name(command_name, &self.base.help_formatter) {
            Some(help_text) => {
                output.print(&help_text);
                ExitCode::Success
            }
            None => {
                print_unknown_command(command_name, output);
                ExitCode::InvalidUsage
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prints_top_level_help_and_specific_command_help() {
        let mut out = Output::buffered(false, 80);
        let cmd = HelpCommand::new(vec![]);
        assert_eq!(cmd.run(&mut out), ExitCode::Success);
        let text = out.stdout_buffer().unwrap();
        assert!(text.contains("CS Demo Manager 3.21.1"));
        assert!(text.contains("csdm <command> [arguments] [options]"));
        assert!(text.contains("analyze"));
        assert!(text.contains("watch"));

        let mut out2 = Output::buffered(false, 80);
        let sub = HelpCommand::new(vec!["watch".into()]);
        assert_eq!(sub.run(&mut out2), ExitCode::Success);
        assert!(out2
            .stdout_buffer()
            .unwrap()
            .contains("Start the playback of a demo in Counter-Strike."));

        let mut out3 = Output::buffered(false, 80);
        let bad = HelpCommand::new(vec!["analyse".into()]);
        assert_eq!(bad.run(&mut out3), ExitCode::InvalidUsage);
        assert!(out3
            .stderr_buffer()
            .unwrap()
            .contains("Did you mean \"csdm analyze\"?"));
    }
}
