// Ported from: rust-candidate/upstream/cs-demo-manager/src/cli/commands/xlsx-command.ts

use crate::cli::commands::command::OptionParseOutcome;
use crate::cli::commands::export_command::{DemoToExport, ExportBase};
use crate::cli::errors::{CliError, InvalidArgument};
use crate::cli::exit_code::ExitCode;
use crate::cli::help_formatter::{CommandExample, CommandHelp, HelpRow};
use crate::cli::output::Output;
use crate::cli::parse_command_args::{CommandOption, CommandOptions};
use crate::cli::types::SheetName;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct XlsxExportJob {
    pub checksums: Vec<String>,
    pub output_file_path: String,
    pub sheets: BTreeMap<SheetName, bool>,
}

/// Port of `XlsxCommand` (`src/cli/commands/xlsx-command.ts`).
#[derive(Debug, Clone)]
pub struct XlsxCommand {
    pub export: ExportBase,
    pub generate_single_file: bool,
    pub sheets: BTreeMap<SheetName, bool>,
}

impl XlsxCommand {
    pub const NAME: &'static str = "xlsx";
    pub const DESCRIPTION: &'static str = "Export demos into XLSX files.";

    pub fn new(args: Vec<String>) -> Self {
        let mut sheets = BTreeMap::new();
        for &sheet in SheetName::ALL {
            sheets.insert(sheet, true);
        }
        Self {
            export: ExportBase::new(args),
            generate_single_file: false,
            sheets,
        }
    }

    pub fn options() -> CommandOptions {
        ExportBase::export_options()
            .with(
                "single",
                CommandOption::boolean(
                    "Generate a single XLSX file instead of one per demo.",
                ),
            )
            .with(
                "sheets",
                CommandOption::string(format!(
                    "Comma-separated list of the sheets to include, all sheets by default.\nAllowed values: {}",
                    SheetName::ALL_NAMES.join(", ")
                ))
                .value_name("sheets"),
            )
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
                    "Export 1 demo",
                    f.format_example_path(&["Desktop", "demo.dem"]),
                ),
                CommandExample::new(
                    "Export multiple demos with only the \"rounds\" and \"kills\" sheets",
                    format!(
                        "{} {} --sheets rounds,kills",
                        f.format_example_path(&["Desktop", "demo.dem"]),
                        f.format_example_path(&["Desktop", "demo2.dem"])
                    ),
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
        self.apply_xlsx_options(&parsed)?;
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
        self.apply_xlsx_options(&parsed)?;
        Ok(None)
    }

    fn apply_xlsx_options(
        &mut self,
        parsed: &crate::cli::parse_command_args::ParsedCommandArgs,
    ) -> Result<(), CliError> {
        self.generate_single_file = parsed.get_bool("single").unwrap_or(false);

        if let Some(sheets_arg) = parsed.get_str("sheets") {
            let mut selected = Vec::new();
            for raw_name in sheets_arg.split(',') {
                let trimmed = raw_name.trim();
                let Some(sheet) = SheetName::parse(trimmed) else {
                    return Err(CliError::InvalidArgument(InvalidArgument::new(format!(
                        "Invalid sheet name \"{trimmed}\", allowed values: {}",
                        SheetName::ALL_NAMES.join(", ")
                    ))));
                };
                selected.push(sheet);
            }
            for &sheet in SheetName::ALL {
                self.sheets.insert(sheet, selected.contains(&sheet));
            }
        }

        Ok(())
    }

    /// Builds the export job plan (either a single combined `export-<N>-matches.xlsx` or one `.xlsx` per demo).
    pub fn build_export_jobs(&self, demos: &[DemoToExport]) -> Vec<XlsxExportJob> {
        if self.generate_single_file {
            let checksums: Vec<String> = demos.iter().map(|d| d.checksum.clone()).collect();
            let output_file_path = Path::new(&self.export.output_folder_path)
                .join(format!("export-{}-matches.xlsx", checksums.len()))
                .to_string_lossy()
                .to_string();
            vec![XlsxExportJob {
                checksums,
                output_file_path,
                sheets: self.sheets.clone(),
            }]
        } else {
            demos
                .iter()
                .map(|demo| {
                    let output_file_path = Path::new(&self.export.output_folder_path)
                        .join(format!("{}.xlsx", demo.demo_name))
                        .to_string_lossy()
                        .to_string();
                    XlsxExportJob {
                        checksums: vec![demo.checksum.clone()],
                        output_file_path,
                        sheets: self.sheets.clone(),
                    }
                })
                .collect()
        }
    }

    pub fn export_matches<F>(
        &self,
        demos: &[DemoToExport],
        output: &mut Output,
        mut generate_fn: F,
    ) -> Result<(), CliError>
    where
        F: FnMut(&XlsxExportJob) -> Result<(), CliError>,
    {
        let jobs = self.build_export_jobs(demos);
        if self.generate_single_file {
            let job = &jobs[0];
            let file_name = Path::new(&job.output_file_path)
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or(&job.output_file_path);
            output.progress(&format!(
                "Exporting {} matches to {file_name}...",
                demos.len()
            ));
            generate_fn(job)?;
            output.success(&format!(
                "Exported {} matches in {}",
                demos.len(),
                output.format_path(&job.output_file_path)
            ));
        } else {
            for (index, (demo, job)) in demos.iter().zip(jobs.iter()).enumerate() {
                output.progress(&format!(
                    "[{}/{}] Exporting {}.xlsx...",
                    index + 1,
                    demos.len(),
                    demo.demo_name
                ));
                generate_fn(job)?;
            }
            output.success(&format!(
                "Exported {} matches in folder {}",
                demos.len(),
                output.format_path(&self.export.output_folder_path)
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_sheets_and_single_flag_and_rejects_invalid_sheet() {
        let mut cmd = XlsxCommand::new(vec![
            "a.dem".into(),
            "b.dem".into(),
            "--single".into(),
            "--sheets".into(),
            "rounds, kills".into(),
        ]);
        let mut out = Output::buffered(false, 80);
        assert_eq!(cmd.parse_args_without_fs(&mut out).unwrap(), None);
        assert!(cmd.generate_single_file);
        assert_eq!(cmd.sheets[&SheetName::Rounds], true);
        assert_eq!(cmd.sheets[&SheetName::Kills], true);
        assert_eq!(cmd.sheets[&SheetName::General], false);
        assert_eq!(cmd.sheets[&SheetName::Players], false);

        let mut bad = XlsxCommand::new(vec!["a.dem".into(), "--sheets".into(), "invalid".into()]);
        let err = bad.parse_args_without_fs(&mut out).unwrap_err();
        assert!(err
            .to_string()
            .starts_with("Invalid sheet name \"invalid\", allowed values: general, players"));
    }
}
