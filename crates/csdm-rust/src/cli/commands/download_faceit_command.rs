// Ported from: rust-candidate/upstream/cs-demo-manager/src/cli/commands/download-faceit-command.ts

use crate::cli::commands::command::OptionParseOutcome;
use crate::cli::commands::download_base_command::DownloadBase;
use crate::cli::errors::{CliError, CommandError};
use crate::cli::exit_code::ExitCode;
use crate::cli::help_formatter::{CommandExample, CommandHelp};
use crate::cli::output::Output;
use crate::cli::parse_command_args::{CommandOption, CommandOptions};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FaceitMatchSummary {
    pub id: String,
    pub demo_url: String,
}

/// Port of `DownloadFaceitCommand` (`src/cli/commands/download-faceit-command.ts`).
#[derive(Debug, Clone)]
pub struct DownloadFaceitCommand {
    pub download: DownloadBase,
    pub player_nickname: Option<String>,
}

impl DownloadFaceitCommand {
    pub const NAME: &'static str = "dl-faceit";
    pub const DESCRIPTION: &'static str = "Download the last demos of a FACEIT account.";
    pub const DISABLED_MESSAGE: &'static str = "This command is currently disabled, see https://cs-demo-manager.com/docs/guides/downloads#why-faceit-downloads-are-disabled.";

    pub fn new(args: Vec<String>) -> Self {
        Self {
            download: DownloadBase::new(args),
            player_nickname: None,
        }
    }

    pub fn options() -> CommandOptions {
        DownloadBase::download_options().with(
            "nickname",
            CommandOption::string(
                "Nickname of the FACEIT account to download demos from, the current FACEIT account by default.",
            )
            .value_name("nickname"),
        )
    }

    pub fn format_help(&self) -> String {
        let f = &self.download.base.help_formatter;
        self.download.base.format_command_help(&CommandHelp {
            name: Self::NAME.to_string(),
            description: Self::DESCRIPTION.to_string(),
            usages: vec!["[options]".to_string()],
            notes: vec![],
            arguments: vec![],
            sub_commands: vec![],
            options: Self::options(),
            examples: vec![
                CommandExample::new("Download the last demos of the current FACEIT account", ""),
                CommandExample::new(
                    "Download the demos of a specific account identified by its nickname",
                    "--nickname \"PlayerNickname\"",
                ),
                CommandExample::new(
                    "Download demos in a specific folder",
                    format!("--output {}", f.format_example_path(&["Downloads"])),
                ),
            ],
        })
    }

    pub fn print_help(&self, output: &mut Output) {
        output.print(&self.format_help());
    }

    /// Mirrors upstream `DownloadFaceitCommand.run()`, which immediately returns the disabled error.
    pub fn run(&mut self) -> Result<ExitCode, CliError> {
        Err(CliError::Command(CommandError::new(Self::DISABLED_MESSAGE)))
    }

    pub fn parse_args(&mut self, output: &mut Output) -> Result<Option<ExitCode>, CliError> {
        let parsed = match self
            .download
            .base
            .parse_options(&Self::options(), false, output)?
        {
            OptionParseOutcome::HelpRequested => {
                self.print_help(output);
                return Ok(Some(ExitCode::Success));
            }
            OptionParseOutcome::Parsed(p) => p,
        };
        self.download.parse_download_options(&parsed, output);
        self.player_nickname = parsed.get_str("nickname").map(ToString::to_string);
        Ok(None)
    }

    pub fn resolve_account_id<CurrentFn, FetchFn>(
        &self,
        fetch_current_account_id: CurrentFn,
        fetch_account_id_by_nickname: FetchFn,
    ) -> Result<String, CliError>
    where
        CurrentFn: FnOnce() -> Result<Option<String>, CliError>,
        FetchFn: FnOnce(&str) -> Result<String, CliError>,
    {
        match &self.player_nickname {
            None => match fetch_current_account_id()? {
                Some(id) => Ok(id),
                None => Err(CliError::Command(CommandError::new(
                    "No current FACEIT account found.",
                ))),
            },
            Some(nickname) => fetch_account_id_by_nickname(nickname).map_err(|error| {
                CliError::Command(CommandError::with_cause(
                    format!("Failed to retrieve account with nickname: {nickname}"),
                    error,
                ))
            }),
        }
    }

    pub fn demo_path_for_match(&self, match_id: &str) -> String {
        Path::new(&self.download.output_folder_path)
            .join(format!("{match_id}.dem"))
            .to_string_lossy()
            .to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_returns_disabled_command_error() {
        let mut cmd = DownloadFaceitCommand::new(vec![]);
        let err = cmd.run().unwrap_err();
        assert_eq!(err.to_string(), DownloadFaceitCommand::DISABLED_MESSAGE);
    }

    #[test]
    fn parses_faceit_nickname_option() {
        let mut cmd = DownloadFaceitCommand::new(vec!["--nickname".into(), "AkiVer".into()]);
        let mut out = Output::buffered(false, 80);
        assert_eq!(cmd.parse_args(&mut out).unwrap(), None);
        assert_eq!(cmd.player_nickname.as_deref(), Some("AkiVer"));
    }
}
