// Ported from: rust-candidate/upstream/cs-demo-manager/src/cli/commands/analyze-command.ts

use crate::cli::commands::command::{CommandBase, OptionParseOutcome};
use crate::cli::errors::{CliError, CommandError, InvalidArgument};
use crate::cli::exit_code::ExitCode;
use crate::cli::help_formatter::{CommandExample, CommandHelp, HelpRow};
use crate::cli::output::{FailedDemo, Output, Summary};
use crate::cli::parse_command_args::{CommandOption, CommandOptions};
use crate::cli::resolve_demo_paths::resolve_demo_paths;
use crate::cli::types::{
    AddDemoPathsToAnalysesPayload, AddDemoPathsToAnalysesResult, AddedDemo, Analysis,
    AnalysisStatus, DemoSource, UnsupportedDemoReason, SUPPORTED_DEMO_SOURCES,
};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnalyzeSkippedItem {
    pub demo_path: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnalyzeFailedItem {
    pub demo_path: String,
    pub error: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnalyzeJsonResult {
    pub analyzed: Vec<AddedDemo>,
    pub skipped: Vec<AnalyzeSkippedItem>,
    pub failed: Vec<AnalyzeFailedItem>,
}

/// Port of `AnalyzeCommand` (`src/cli/commands/analyze-command.ts`).
#[derive(Debug, Clone)]
pub struct AnalyzeCommand {
    pub base: CommandBase,
    pub demo_paths: Vec<String>,
    pub is_json_output: bool,
    pub analyze_positions: bool,
    pub force_analyze: bool,
    pub source: Option<DemoSource>,
}

impl AnalyzeCommand {
    pub const NAME: &'static str = "analyze";
    pub const DESCRIPTION: &'static str = "Analyze and persist demos into the database.";

    pub fn new(args: Vec<String>) -> Self {
        Self {
            base: CommandBase::new(args),
            demo_paths: Vec::new(),
            is_json_output: false,
            analyze_positions: false,
            force_analyze: false,
            source: None,
        }
    }

    pub fn options() -> CommandOptions {
        CommandOptions::new()
            .with(
                "source",
                CommandOption::string(
                    "Force the analysis logic of the demo analyzer, detected from the demo by default.",
                )
                .value_name("source")
                .choices(SUPPORTED_DEMO_SOURCES),
            )
            .with(
                "force",
                CommandOption::boolean("Analyze demos even if they are already in the database."),
            )
            .with(
                "analyze-positions",
                CommandOption::boolean(
                    "Include the players, grenades... positions in the analysis.",
                ),
            )
            .merged(&CommandBase::json_option())
    }

    pub fn format_help(&self) -> String {
        let f = &self.base.help_formatter;
        self.base.format_command_help(&CommandHelp {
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
                    "Analyze 1 demo",
                    f.format_example_path(&["Desktop", "demo.dem"]),
                ),
                CommandExample::new(
                    "Analyze multiple demos",
                    format!(
                        "{} {}",
                        f.format_example_path(&["Desktop", "demo.dem"]),
                        f.format_example_path(&["Desktop", "demo2.dem"])
                    ),
                ),
                CommandExample::new(
                    "Analyze all demos in a folder with the ESL analyzer, including the ones already analyzed",
                    format!(
                        "{} --source esl --force",
                        f.format_example_path(&["Desktop", "MyFolder"])
                    ),
                ),
            ],
        })
    }

    pub fn print_help(&self, output: &mut Output) {
        output.print(&self.format_help());
    }

    /// Parses CLI arguments and resolves `.dem` paths on disk.
    /// Returns `Ok(Some(ExitCode))` when help was printed (`Success` for `--help`, `InvalidUsage` for empty args).
    pub fn parse_args(&mut self, output: &mut Output) -> Result<Option<ExitCode>, CliError> {
        if self.base.args.is_empty() {
            self.print_help(output);
            return Ok(Some(ExitCode::InvalidUsage));
        }

        let parsed = match self.base.parse_options(&Self::options(), true, output)? {
            OptionParseOutcome::HelpRequested => {
                self.print_help(output);
                return Ok(Some(ExitCode::Success));
            }
            OptionParseOutcome::Parsed(p) => p,
        };

        if parsed.positionals.is_empty() {
            return Err(CliError::InvalidArgument(InvalidArgument::new(
                "Missing demo paths",
            )));
        }

        self.demo_paths = resolve_demo_paths(&parsed.positionals)?;
        self.apply_parsed_flags(&parsed, output);
        Ok(None)
    }

    /// Parses CLI options without hitting the filesystem (for unit tests and dry-run routing).
    pub fn parse_args_without_fs(
        &mut self,
        output: &mut Output,
    ) -> Result<Option<ExitCode>, CliError> {
        if self.base.args.is_empty() {
            self.print_help(output);
            return Ok(Some(ExitCode::InvalidUsage));
        }

        let parsed = match self.base.parse_options(&Self::options(), true, output)? {
            OptionParseOutcome::HelpRequested => {
                self.print_help(output);
                return Ok(Some(ExitCode::Success));
            }
            OptionParseOutcome::Parsed(p) => p,
        };

        if parsed.positionals.is_empty() {
            return Err(CliError::InvalidArgument(InvalidArgument::new(
                "Missing demo paths",
            )));
        }

        self.demo_paths = parsed.positionals.clone();
        self.apply_parsed_flags(&parsed, output);
        Ok(None)
    }

    fn apply_parsed_flags(
        &mut self,
        parsed: &crate::cli::parse_command_args::ParsedCommandArgs,
        output: &mut Output,
    ) {
        self.analyze_positions = parsed.get_bool("analyze-positions").unwrap_or(false);
        self.force_analyze = parsed.get_bool("force").unwrap_or(false);
        self.source = parsed.get_str("source").and_then(DemoSource::parse);
        self.is_json_output = parsed.get_bool("json").unwrap_or(false);
        if self.is_json_output {
            output.enable_json_mode();
        }
    }

    /// Builds the `AddDemoPathsToAnalyses` WebSocket request payload.
    pub fn build_request_payload(&self) -> Result<AddDemoPathsToAnalysesPayload, CliError> {
        if self.demo_paths.is_empty() {
            return Err(CliError::Command(CommandError::new("No demos found")));
        }
        Ok(AddDemoPathsToAnalysesPayload {
            demo_paths: self.demo_paths.clone(),
            force: self.force_analyze,
            analyze_positions: self.analyze_positions,
            source: self.source,
        })
    }

    /// Mirrors `AnalyzeCommand.getUnsupportedDemoMessage()`.
    pub fn get_unsupported_demo_message(
        &self,
        source: DemoSource,
        reason: UnsupportedDemoReason,
    ) -> String {
        if reason == UnsupportedDemoReason::Pov {
            return "POV demos are supported only for CS:GO".to_string();
        }
        if self.source.is_some() {
            return format!("The source \"{source}\" is not supported for this game");
        }
        if source == DemoSource::Unknown {
            return "The demo source could not be detected, use --source to force one".to_string();
        }
        format!("The demo source \"{source}\" is not supported, use --source to force another one")
    }

    /// Processes an initial daemon `AddDemoPathsToAnalysesResult` followed by a stream of
    /// `AnalysisUpdated` push events, emitting progress, summary, failed demo details, and JSON.
    pub fn process_analysis_events(
        &mut self,
        result: &AddDemoPathsToAnalysesResult,
        updates: &[Analysis],
        output: &mut Output,
    ) -> Result<(ExitCode, AnalyzeJsonResult), CliError> {
        output.log(&format!("{} demos to process", self.demo_paths.len()));

        let mut pending_checksums: HashSet<String> = HashSet::new();
        let mut last_status_per_checksum: HashMap<String, AnalysisStatus> = HashMap::new();
        let mut demo_path_per_checksum: HashMap<String, String> = HashMap::new();
        let mut analyzed_demos: Vec<AddedDemo> = Vec::new();
        let mut failed_demos: Vec<FailedDemo> = Vec::new();
        let mut skipped_demo_paths: Vec<String> = Vec::new();
        let total = self.demo_paths.len();

        let format_progress = |analyzed: usize, skipped: usize, failed: usize, msg: &str| {
            format!("[{}/{total}] {msg}", analyzed + skipped + failed)
        };

        for demo_path in &result.skipped_demo_paths {
            skipped_demo_paths.push(demo_path.clone());
            let name = basename(demo_path);
            output.progress(&format_progress(
                analyzed_demos.len(),
                skipped_demo_paths.len(),
                failed_demos.len(),
                &format!("{name} already in the database, skipping it"),
            ));
        }

        for unsupported in &result.unsupported_demos {
            let details = self.get_unsupported_demo_message(unsupported.source, unsupported.reason);
            failed_demos.push(FailedDemo {
                demo_path: unsupported.demo_path.clone(),
                details,
            });
            output.error(&format!(
                "Failed to analyze {}",
                basename(&unsupported.demo_path)
            ));
        }

        for added in &result.added_demos {
            pending_checksums.insert(added.checksum.clone());
            demo_path_per_checksum.insert(added.checksum.clone(), added.demo_path.clone());
        }

        for analysis in updates {
            let checksum = &analysis.demo_checksum;
            if !pending_checksums.contains(checksum)
                || last_status_per_checksum.get(checksum) == Some(&analysis.status)
            {
                continue;
            }
            last_status_per_checksum.insert(checksum.clone(), analysis.status);

            let demo_name = basename(&analysis.demo_path);
            match analysis.status {
                AnalysisStatus::Analyzing => {
                    output.progress(&format_progress(
                        analyzed_demos.len(),
                        skipped_demo_paths.len(),
                        failed_demos.len(),
                        &format!("Analyzing {demo_name}..."),
                    ));
                }
                AnalysisStatus::Inserting => {
                    output.progress(&format_progress(
                        analyzed_demos.len(),
                        skipped_demo_paths.len(),
                        failed_demos.len(),
                        &format!("Inserting {demo_name} into the database..."),
                    ));
                }
                AnalysisStatus::InsertSuccess => {
                    analyzed_demos.push(AddedDemo {
                        demo_path: analysis.demo_path.clone(),
                        checksum: checksum.clone(),
                    });
                    output.progress(&format_progress(
                        analyzed_demos.len(),
                        skipped_demo_paths.len(),
                        failed_demos.len(),
                        &format!("{demo_name} inserted into the database"),
                    ));
                    pending_checksums.remove(checksum);
                }
                AnalysisStatus::AnalyzeError | AnalysisStatus::InsertError => {
                    let message = if analysis.status == AnalysisStatus::AnalyzeError {
                        format!("Failed to analyze {demo_name}")
                    } else {
                        format!("Failed to insert {demo_name} into the database")
                    };
                    let details = if analysis.output.is_empty() {
                        message.clone()
                    } else {
                        analysis.output.clone()
                    };
                    failed_demos.push(FailedDemo {
                        demo_path: analysis.demo_path.clone(),
                        details,
                    });
                    output.error(&message);
                    pending_checksums.remove(checksum);
                }
                AnalysisStatus::Pending | AnalysisStatus::AnalyzeSuccess => {}
            }
        }

        let mut remaining: Vec<String> = pending_checksums.into_iter().collect();
        remaining.sort();
        for checksum in remaining {
            let demo_path = demo_path_per_checksum
                .get(&checksum)
                .cloned()
                .unwrap_or(checksum);
            failed_demos.push(FailedDemo {
                demo_path,
                details: "The analysis did not complete".to_string(),
            });
        }

        output.summary(&Summary::with_counts(
            analyzed_demos.len(),
            "analyzed",
            skipped_demo_paths.len(),
            failed_demos.len(),
        ));
        output.failed_demos(&failed_demos);

        let json_result = AnalyzeJsonResult {
            analyzed: analyzed_demos,
            skipped: skipped_demo_paths
                .into_iter()
                .map(|demo_path| AnalyzeSkippedItem { demo_path })
                .collect(),
            failed: failed_demos
                .iter()
                .map(|f| AnalyzeFailedItem {
                    demo_path: f.demo_path.clone(),
                    error: f.details.clone(),
                })
                .collect(),
        };

        if self.is_json_output {
            output.json(&json_result)?;
        }

        if !failed_demos.is_empty() {
            self.base.mark_as_failed();
        }

        Ok((self.base.exit_code, json_result))
    }
}

fn basename(path: &str) -> &str {
    Path::new(path)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::types::UnsupportedDemo;

    #[test]
    fn parses_analyze_flags_and_validates_source() {
        let mut cmd = AnalyzeCommand::new(vec![
            "match1.dem".into(),
            "--source".into(),
            "esl".into(),
            "--force".into(),
            "--analyze-positions".into(),
            "--json".into(),
        ]);
        let mut out = Output::buffered(false, 80);
        assert_eq!(cmd.parse_args_without_fs(&mut out).unwrap(), None);
        assert_eq!(cmd.demo_paths, vec!["match1.dem"]);
        assert_eq!(cmd.source, Some(DemoSource::Esl));
        assert!(cmd.force_analyze);
        assert!(cmd.analyze_positions);
        assert!(cmd.is_json_output);
        assert!(out.is_json_mode());
    }

    #[test]
    fn unsupported_demo_messages_match_upstream() {
        let cmd = AnalyzeCommand::new(vec![]);
        assert_eq!(
            cmd.get_unsupported_demo_message(DemoSource::Valve, UnsupportedDemoReason::Pov),
            "POV demos are supported only for CS:GO"
        );
        assert_eq!(
            cmd.get_unsupported_demo_message(DemoSource::Unknown, UnsupportedDemoReason::Source),
            "The demo source could not be detected, use --source to force one"
        );
        assert_eq!(
            cmd.get_unsupported_demo_message(DemoSource::Cevo, UnsupportedDemoReason::Source),
            "The demo source \"cevo\" is not supported, use --source to force another one"
        );
    }

    #[test]
    fn processes_analysis_lifecycle_and_emits_json() {
        let mut cmd = AnalyzeCommand::new(vec!["a.dem".into(), "b.dem".into(), "--json".into()]);
        let mut out = Output::buffered(false, 80);
        cmd.parse_args_without_fs(&mut out).unwrap();

        let daemon_result = AddDemoPathsToAnalysesResult {
            added_demos: vec![AddedDemo {
                checksum: "chk1".into(),
                demo_path: "a.dem".into(),
            }],
            skipped_demo_paths: vec![],
            unsupported_demos: vec![UnsupportedDemo {
                demo_path: "b.dem".into(),
                source: DemoSource::Unknown,
                reason: UnsupportedDemoReason::Source,
            }],
        };

        let updates = vec![Analysis {
            demo_path: "a.dem".into(),
            demo_checksum: "chk1".into(),
            map_name: "de_mirage".into(),
            source: DemoSource::Valve,
            added_at: "2026-01-05T09:03:00Z".into(),
            status: AnalysisStatus::InsertSuccess,
            output: String::new(),
            error_code: None,
            analyze_positions: Some(false),
        }];

        let (code, json_res) = cmd
            .process_analysis_events(&daemon_result, &updates, &mut out)
            .unwrap();
        assert_eq!(code, ExitCode::Failure);
        assert_eq!(json_res.analyzed.len(), 1);
        assert_eq!(json_res.failed.len(), 1);
        assert!(out.stdout_buffer().unwrap().contains("\"checksum\": \"chk1\""));
    }
}
