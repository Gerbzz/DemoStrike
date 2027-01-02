// Ported from: rust-candidate/upstream/cs-demo-manager/src/cli/commands/export-command.ts

use crate::cli::commands::command::CommandBase;
use crate::cli::errors::{CliError, CommandError, InvalidArgument};
use crate::cli::exit_code::ExitCode;
use crate::cli::get_error_message::get_error_message;
use crate::cli::output::{FailedDemo, Output};
use crate::cli::parse_command_args::{CommandOption, CommandOptions, ParsedCommandArgs};
use crate::cli::resolve_demo_paths::resolve_demo_paths;
use crate::cli::types::{DemoSource, SUPPORTED_DEMO_SOURCES};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DemoToExport {
    pub checksum: String,
    pub demo_name: String,
}

/// Shared base state for `json` and `xlsx` export commands (`ExportCommand`).
#[derive(Debug, Clone)]
pub struct ExportBase {
    pub base: CommandBase,
    pub demo_paths: Vec<String>,
    pub force_analyze: bool,
    pub source: Option<DemoSource>,
    pub temporary_folder_path: PathBuf,
    pub output_folder_path: String,
    pub demos_to_export: Vec<DemoToExport>,
}

impl ExportBase {
    pub fn new(args: Vec<String>) -> Self {
        let cwd = std::env::current_dir()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|_| ".".to_string());
        Self {
            base: CommandBase::new(args),
            demo_paths: Vec::new(),
            force_analyze: false,
            source: None,
            temporary_folder_path: std::env::temp_dir().join("cs-demo-manager-cli"),
            output_folder_path: cwd,
            demos_to_export: Vec::new(),
        }
    }

    /// Common export options (`--output-folder`, `--source`, `--force-analyze`).
    pub fn export_options() -> CommandOptions {
        CommandOptions::new()
            .with(
                "output-folder",
                CommandOption::string("Folder where the files are saved.")
                    .value_name("folder")
                    .default_value("current folder"),
            )
            .with(
                "source",
                CommandOption::string(
                    "Force the analysis logic of the demo analyzer, detected from the demo by default.",
                )
                .value_name("source")
                .choices(SUPPORTED_DEMO_SOURCES),
            )
            .with(
                "force-analyze",
                CommandOption::boolean(
                    "Analyze demos even if they are already in the database.",
                ),
            )
    }

    /// Parses common export arguments and resolves `.dem` paths on disk.
    pub fn parse_export_args(&mut self, parsed: &ParsedCommandArgs) -> Result<(), CliError> {
        if parsed.positionals.is_empty() {
            return Err(CliError::InvalidArgument(InvalidArgument::new(
                "Missing demo paths",
            )));
        }

        let resolved = resolve_demo_paths(&parsed.positionals)?;
        self.demo_paths.extend(resolved);
        if let Some(folder) = parsed.get_str("output-folder") {
            self.output_folder_path = folder.to_string();
        }
        self.force_analyze = parsed.get_bool("force-analyze").unwrap_or(false);
        self.source = parsed.get_str("source").and_then(DemoSource::parse);
        Ok(())
    }

    /// Parses export flags without touching disk (useful for dry-run parsing and unit tests).
    pub fn parse_export_args_raw(&mut self, parsed: &ParsedCommandArgs) -> Result<(), CliError> {
        if parsed.positionals.is_empty() {
            return Err(CliError::InvalidArgument(InvalidArgument::new(
                "Missing demo paths",
            )));
        }
        self.demo_paths.extend(parsed.positionals.iter().cloned());
        if let Some(folder) = parsed.get_str("output-folder") {
            self.output_folder_path = folder.to_string();
        }
        self.force_analyze = parsed.get_bool("force-analyze").unwrap_or(false);
        self.source = parsed.get_str("source").and_then(DemoSource::parse);
        Ok(())
    }

    pub fn assert_output_folder_is_valid(&self) -> Result<(), CliError> {
        let path = Path::new(&self.output_folder_path);
        if !path.exists() {
            return Err(CliError::Command(CommandError::new(format!(
                "The output folder does not exist: {}",
                self.output_folder_path
            ))));
        }

        let writable = fs::metadata(path)
            .map(|meta| meta.is_dir() && !meta.permissions().readonly())
            .unwrap_or(false);
        if !writable {
            return Err(CliError::Command(CommandError::new(format!(
                "The output folder is not writable: {}",
                self.output_folder_path
            ))));
        }

        Ok(())
    }

    /// Runs the shared export pipeline (checksum lookup, optional analyze + DB insert, then export).
    pub fn run_export_pipeline<CheckFn, AnalyzeFn, ExportFn>(
        &mut self,
        checksums_in_database: &[String],
        output: &mut Output,
        mut get_checksum: CheckFn,
        mut analyze_and_insert: AnalyzeFn,
        mut export_matches: ExportFn,
    ) -> Result<ExitCode, CliError>
    where
        CheckFn: FnMut(&str) -> Result<String, CliError>,
        AnalyzeFn: FnMut(&str, &str, &str, Option<DemoSource>, &mut Output) -> Result<(), CliError>,
        ExportFn: FnMut(&[DemoToExport], &str, &mut Output) -> Result<(), CliError>,
    {
        if self.demo_paths.is_empty() {
            return Err(CliError::Command(CommandError::new("No demos found")));
        }

        self.assert_output_folder_is_valid()?;
        output.log(&format!("{} demos to process", self.demo_paths.len()));

        let mut failed_demos = Vec::new();
        let total = self.demo_paths.len();
        let demo_paths = self.demo_paths.clone();

        for (index, demo_path) in demo_paths.iter().enumerate() {
            let progress_prefix = format!("[{}/{total}]", index + 1);
            let demo_name = Path::new(demo_path)
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or(demo_path)
                .to_string();

            match get_checksum(demo_path) {
                Ok(checksum) => {
                    let already_in_db = checksums_in_database.iter().any(|c| c == &checksum);
                    if !already_in_db || self.force_analyze {
                        if let Err(err) = analyze_and_insert(
                            &checksum,
                            demo_path,
                            &progress_prefix,
                            self.source,
                            output,
                        ) {
                            failed_demos.push(FailedDemo {
                                demo_path: demo_path.clone(),
                                details: get_error_message(&err),
                            });
                            output.error(&format!("Failed to process {demo_name}"));
                            continue;
                        }
                    }
                    self.demos_to_export.push(DemoToExport {
                        checksum,
                        demo_name,
                    });
                }
                Err(err) => {
                    failed_demos.push(FailedDemo {
                        demo_path: demo_path.clone(),
                        details: get_error_message(&err),
                    });
                    output.error(&format!("Failed to process {demo_name}"));
                }
            }
        }

        if self.demos_to_export.is_empty() {
            output.failed_demos(&failed_demos);
            return Err(CliError::Command(CommandError::new("No demos to export")));
        }

        export_matches(&self.demos_to_export, &self.output_folder_path, output)?;
        output.failed_demos(&failed_demos);

        if !failed_demos.is_empty() {
            self.base.mark_as_failed();
        }

        Ok(self.base.exit_code)
    }
}
