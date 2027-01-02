// Ported from: rust-candidate/upstream/cs-demo-manager/src/cli/commands/download-5eplay-command.ts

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
pub struct FiveEPlayMatchSummary {
    pub id: String,
    pub demo_url: String,
}

/// Port of `Download5EPlayCommand` (`src/cli/commands/download-5eplay-command.ts`).
#[derive(Debug, Clone)]
pub struct Download5EPlayCommand {
    pub download: DownloadBase,
    pub id: Option<String>,
}

impl Download5EPlayCommand {
    pub const NAME: &'static str = "dl-5eplay";
    pub const DESCRIPTION: &'static str = "Download the last demos of a 5EPlay account.";

    pub fn new(args: Vec<String>) -> Self {
        Self {
            download: DownloadBase::new(args),
            id: None,
        }
    }

    pub fn options() -> CommandOptions {
        DownloadBase::download_options().with(
            "id",
            CommandOption::string(
                "ID of the 5EPlay account to download demos from, the current 5EPlay account by default.",
            )
            .value_name("id"),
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
                CommandExample::new("Download the last demos of the current 5EPlay account", ""),
                CommandExample::new(
                    "Download the demos of a specific account identified by its ID",
                    "--id \"myid\"",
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
        self.id = parsed.get_str("id").map(ToString::to_string);
        Ok(None)
    }

    pub fn resolve_account_id<CurrentFn, FetchFn>(
        &self,
        fetch_current_account_domain_id: CurrentFn,
        fetch_account_id_by_domain: FetchFn,
    ) -> Result<String, CliError>
    where
        CurrentFn: FnOnce() -> Result<Option<String>, CliError>,
        FetchFn: FnOnce(&str) -> Result<String, CliError>,
    {
        match &self.id {
            None => match fetch_current_account_domain_id()? {
                Some(domain_id) => Ok(domain_id),
                None => Err(CliError::Command(CommandError::new(
                    "No current 5EPlay account found.",
                ))),
            },
            Some(id) => fetch_account_id_by_domain(id).map_err(|error| {
                CliError::Command(CommandError::with_cause(
                    format!("Failed to retrieve account with ID: {id}"),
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
    fn parses_5eplay_id_and_output_options() {
        let mut cmd = Download5EPlayCommand::new(vec![
            "--id".into(),
            "myid".into(),
            "--output".into(),
            "/tmp/demos".into(),
            "--json".into(),
        ]);
        let mut out = Output::buffered(false, 80);
        assert_eq!(cmd.parse_args(&mut out).unwrap(), None);
        assert_eq!(cmd.id.as_deref(), Some("myid"));
        assert_eq!(cmd.download.output_folder_path, "/tmp/demos");
        assert!(cmd.download.is_json_output);
    }

    #[test]
    fn missing_current_account_returns_expected_error() {
        let cmd = Download5EPlayCommand::new(vec![]);
        let err = cmd
            .resolve_account_id(|| Ok(None), |_| unreachable!())
            .unwrap_err();
        assert_eq!(err.to_string(), "No current 5EPlay account found.");
    }
}
