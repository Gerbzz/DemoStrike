// Ported from: rust-candidate/upstream/cs-demo-manager/src/cli/commands/json-command.ts

use crate::cli::commands::command::OptionParseOutcome;
use crate::cli::commands::export_command::{DemoToExport, ExportBase};
use crate::cli::errors::{CliError, CommandError};
use crate::cli::exit_code::ExitCode;
use crate::cli::help_formatter::{CommandExample, CommandHelp, HelpRow};
use crate::cli::output::Output;
use crate::cli::parse_command_args::{CommandOption, CommandOptions};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportMatchesToJsonOptions {
    pub output_folder_path: String,
    pub checksums: Vec<String>,
    pub minify: bool,
}

/// Port of `JsonCommand` (`src/cli/commands/json-command.ts`).
#[derive(Debug, Clone)]
pub struct JsonCommand {
    pub export: ExportBase,
    pub minify: bool,
}

impl JsonCommand {
    pub const NAME: &'static str = "json";
    pub const DESCRIPTION: &'static str = "Export demos into JSON files.";

    pub fn new(args: Vec<String>) -> Self {
        Self {
            export: ExportBase::new(args),
            minify: false,
        }
    }

    pub fn options() -> CommandOptions {
        ExportBase::export_options().with("minify", CommandOption::boolean("Minify the JSON files."))
    }

    pub fn format_help(&self) -> String {
        let f = &self.export.base.help_formatter;
        self.export.base.format_command_help(&CommandHelp {
            name: Self::NAME.to_string(),
            description: Self::DESCRIPTION.to_string(),
            usages: vec!["<demo-paths...> [options]".to_string()],
            notes: vec![],
            arguments: vec![HelpRow::new(
                "<demo-paths...>",
                ".dem files or folders containing .dem files, relative or absolute.",
            )],
            sub_commands: vec![],
            options: Self::options(),
            examples: vec![
                CommandExample::new(
                    "Export 1 demo into a minified JSON file",
                    format!("{} --minify", f.format_example_path(&["Desktop", "demo.dem"])),
                ),
                CommandExample::new(
                    "Export all demos in a folder with the ESL analyzer and save the files in a specific folder",
                    format!(
                        "{} --output-folder {} --source esl",
                        f.format_example_path(&["Desktop", "MyFolder"]),
                        f.format_example_path(&["Documents"])
                    ),
                ),
            ],
        })
    }

    pub fn print_help(&self, output: &mut Output) {
        output.print(&self.format_help());
    }

    pub fn parse_args(&mut self, output: &mut Output) -> Result<Option<ExitCode>, CliError> {
        if self.export.base.args.is_empty() {
            self.print_help(output);
            return Ok(Some(ExitCode::InvalidUsage));
        }
        let parsed = match self
            .export
            .base
            .parse_options(&Self::options(), true, output)?
        {
            OptionParseOutcome::HelpRequested => {
                self.print_help(output);
                return Ok(Some(ExitCode::Success));
            }
            OptionParseOutcome::Parsed(p) => p,
        };
        self.export.parse_export_args(&parsed)?;
        self.minify = parsed.get_bool("minify").unwrap_or(false);
        Ok(None)
    }

    pub fn parse_args_without_fs(
        &mut self,
        output: &mut Output,
    ) -> Result<Option<ExitCode>, CliError> {
        if self.export.base.args.is_empty() {
            self.print_help(output);
            return Ok(Some(ExitCode::InvalidUsage));
        }
        let parsed = match self
            .export
            .base
            .parse_options(&Self::options(), true, output)?
        {
            OptionParseOutcome::HelpRequested => {
                self.print_help(output);
                return Ok(Some(ExitCode::Success));
            }
            OptionParseOutcome::Parsed(p) => p,
        };
        self.export.parse_export_args_raw(&parsed)?;
        self.minify = parsed.get_bool("minify").unwrap_or(false);
        Ok(None)
    }

    pub fn export_matches<F>(
        &self,
        demos: &[DemoToExport],
        output: &mut Output,
        export_fn: F,
    ) -> Result<(), CliError>
    where
        F: FnOnce(&ExportMatchesToJsonOptions) -> Result<(), CliError>,
    {
        let options = ExportMatchesToJsonOptions {
            output_folder_path: self.export.output_folder_path.clone(),
            checksums: demos.iter().map(|d| d.checksum.clone()).collect(),
            minify: self.minify,
        };
        output.progress("Exporting the matches to JSON...");
        export_fn(&options).map_err(|error| {
            CliError::Command(CommandError::with_cause(
                "Failed to export the matches to JSON",
                error,
            ))
        })?;
        output.success(&format!(
            "Exported {} matches in folder {}",
            demos.len(),
            output.format_path(&self.export.output_folder_path)
        ));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::types::DemoSource;

    #[test]
    fn parses_json_command_options() {
        let mut cmd = JsonCommand::new(vec![
            "a.dem".into(),
            "--minify".into(),
            "--output-folder".into(),
            "/out".into(),
            "--source".into(),
            "esl".into(),
            "--force-analyze".into(),
        ]);
        let mut out = Output::buffered(false, 80);
        assert_eq!(cmd.parse_args_without_fs(&mut out).unwrap(), None);
        assert!(cmd.minify);
        assert_eq!(cmd.export.output_folder_path, "/out");
        assert_eq!(cmd.export.source, Some(DemoSource::Esl));
        assert!(cmd.export.force_analyze);
    }
}
