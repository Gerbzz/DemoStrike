// Ported from: rust-candidate/upstream/cs-demo-manager/src/cli/commands/download-renown-command.ts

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
pub struct RenownMatchSummary {
    pub id: String,
    pub demo_url: String,
}

/// Port of `DownloadRenownCommand` (`src/cli/commands/download-renown-command.ts`).
#[derive(Debug, Clone)]
pub struct DownloadRenownCommand {
    pub download: DownloadBase,
    pub steam_id: Option<String>,
}

impl DownloadRenownCommand {
    pub const NAME: &'static str = "dl-renown";
    pub const DESCRIPTION: &'static str = "Download the last demos of a Renown account.";

    pub fn new(args: Vec<String>) -> Self {
        Self {
            download: DownloadBase::new(args),
            steam_id: None,
        }
    }

    pub fn options() -> CommandOptions {
        DownloadBase::download_options().with(
            "steamid",
            CommandOption::string(
                "Steam ID of the Renown account to download demos from, the current Renown account by default.",
            )
            .value_name("steamId"),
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
                CommandExample::new("Download the last demos of the current Renown account", ""),
                CommandExample::new(
                    "Download the demos of a specific account identified by its Steam ID",
                    "--steamid 76561198000000000",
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
        self.steam_id = parsed.get_str("steamid").map(ToString::to_string);
        Ok(None)
    }

    pub fn resolve_account_steam_id<CurrentFn, FetchFn>(
        &self,
        fetch_current_account_id: CurrentFn,
        fetch_account_steam_id: FetchFn,
    ) -> Result<String, CliError>
    where
        CurrentFn: FnOnce() -> Result<Option<String>, CliError>,
        FetchFn: FnOnce(&str) -> Result<String, CliError>,
    {
        match &self.steam_id {
            None => match fetch_current_account_id()? {
                Some(id) => Ok(id),
                None => Err(CliError::Command(CommandError::new(
                    "No current Renown account found.",
                ))),
            },
            Some(steam_id) => fetch_account_steam_id(steam_id).map_err(|error| {
                CliError::Command(CommandError::with_cause(
                    format!("Failed to retrieve account with Steam ID: {steam_id}"),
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
    fn parses_renown_steamid_option() {
        let mut cmd = DownloadRenownCommand::new(vec![
            "--steamid".into(),
            "76561198000000000".into(),
        ]);
        let mut out = Output::buffered(false, 80);
        assert_eq!(cmd.parse_args(&mut out).unwrap(), None);
        assert_eq!(cmd.steam_id.as_deref(), Some("76561198000000000"));
    }

    #[test]
    fn missing_current_renown_account_returns_expected_error() {
        let cmd = DownloadRenownCommand::new(vec![]);
        let err = cmd
            .resolve_account_steam_id(|| Ok(None), |_| unreachable!())
            .unwrap_err();
        assert_eq!(err.to_string(), "No current Renown account found.");
    }
}
