// Ported from: rust-candidate/upstream/cs-demo-manager/src/cli/commands/download-base-command.ts

use crate::cli::commands::command::CommandBase;
use crate::cli::errors::{CliError, CommandError};
use crate::cli::format::format_bytes;
use crate::cli::output::{Output, Summary};
use crate::cli::parse_command_args::{CommandOption, CommandOptions, ParsedCommandArgs};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadedDemo {
    pub demo_path: String,
    pub url: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SkippedDownload {
    pub demo_path: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FailedDownload {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub demo_path: Option<String>,
    pub error: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadJsonResult {
    pub downloaded: Vec<DownloadedDemo>,
    pub skipped: Vec<SkippedDownload>,
    pub failed: Vec<FailedDownload>,
}

/// Shared base state and helpers for all `dl-*` commands (`DownloadBaseCommand`).
#[derive(Debug, Clone)]
pub struct DownloadBase {
    pub base: CommandBase,
    pub output_folder_path: String,
    pub is_json_output: bool,
    pub downloaded_demos: Vec<DownloadedDemo>,
    pub skipped_demo_paths: Vec<String>,
    pub failed_downloads: Vec<FailedDownload>,
    pub progress_prefix: String,
    pub demo_path_being_downloaded: Option<String>,
}

impl DownloadBase {
    pub fn new(args: Vec<String>) -> Self {
        Self {
            base: CommandBase::new(args),
            output_folder_path: String::new(),
            is_json_output: false,
            downloaded_demos: Vec::new(),
            skipped_demo_paths: Vec::new(),
            failed_downloads: Vec::new(),
            progress_prefix: String::new(),
            demo_path_being_downloaded: None,
        }
    }

    /// Common download options (`--output <folder>`, `--json`).
    pub fn download_options() -> CommandOptions {
        CommandOptions::new()
            .with(
                "output",
                CommandOption::string(
                    "Folder where demos are downloaded. Defaults to the download folder from the app settings, then the Counter-Strike \"replays\" folder, then the current folder.",
                )
                .value_name("folder"),
            )
            .merged(&CommandBase::json_option())
    }

    pub fn parse_download_options(&mut self, parsed: &ParsedCommandArgs, output: &mut Output) {
        self.output_folder_path = parsed.get_str("output").unwrap_or("").to_string();
        self.is_json_output = parsed.get_bool("json").unwrap_or(false);
        if self.is_json_output {
            output.enable_json_mode();
        }
    }

    /// Resolves the output folder priority:
    /// 1. Explicit `--output` flag
    /// 2. App download settings folder
    /// 3. Counter-Strike CS2/CS:GO `replays` folder (second entry in 2-element default folders list)
    /// 4. Current working directory
    pub fn resolve_output_folder(
        &self,
        settings_download_folder: Option<&str>,
        default_cs2_folders: &[String],
        default_csgo_folders: &[String],
        cwd: &str,
    ) -> String {
        if !self.output_folder_path.is_empty() {
            return self.output_folder_path.clone();
        }
        if let Some(folder) = settings_download_folder.filter(|s| !s.is_empty()) {
            return folder.to_string();
        }
        if default_cs2_folders.len() == 2 {
            return default_cs2_folders[1].clone();
        }
        if default_csgo_folders.len() == 2 {
            return default_csgo_folders[1].clone();
        }
        cwd.to_string()
    }

    /// Verifies that the destination output folder exists and is writable.
    pub fn assert_output_folder_is_valid(output_folder_path: &str) -> Result<(), CliError> {
        let path = Path::new(output_folder_path);
        if !path.exists() {
            return Err(CliError::Command(CommandError::new(format!(
                "The output folder does not exist: {output_folder_path}"
            ))));
        }

        let writable = fs::metadata(path)
            .map(|meta| meta.is_dir() && !meta.permissions().readonly())
            .unwrap_or(false);
        if !writable {
            return Err(CliError::Command(CommandError::new(format!(
                "The output folder is not writable: {output_folder_path}"
            ))));
        }

        Ok(())
    }

    /// Processes matches sequentially with `[i/n]` progress prefixes, emits summary + optional JSON,
    /// and marks the command as failed if any download failed.
    pub fn process_matches<M, F>(
        &mut self,
        matches: &[M],
        output: &mut Output,
        mut process_match: F,
    ) -> Result<DownloadJsonResult, CliError>
    where
        F: FnMut(&mut Self, &M, &mut Output) -> Result<(), CliError>,
    {
        let total = matches.len();
        for (index, item) in matches.iter().enumerate() {
            self.progress_prefix = format!("[{}/{total}]", index + 1);
            process_match(self, item, output)?;
        }
        self.progress_prefix.clear();

        output.summary(&Summary::with_counts(
            self.downloaded_demos.len(),
            "downloaded",
            self.skipped_demo_paths.len(),
            self.failed_downloads.len(),
        ));

        let result = DownloadJsonResult {
            downloaded: self.downloaded_demos.clone(),
            skipped: self
                .skipped_demo_paths
                .iter()
                .map(|demo_path| SkippedDownload {
                    demo_path: demo_path.clone(),
                })
                .collect(),
            failed: self.failed_downloads.clone(),
        };

        if self.is_json_output {
            output.json(&result)?;
        }

        if !self.failed_downloads.is_empty() {
            self.base.mark_as_failed();
        }

        Ok(result)
    }

    pub fn print_progress(&self, message: &str, output: &mut Output) {
        output.progress(&self.with_progress_prefix(message));
    }

    pub fn print_demo_already_downloaded(&mut self, demo_path: &str, output: &mut Output) {
        self.skipped_demo_paths.push(demo_path.to_string());
        let demo_name = Path::new(demo_path)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(demo_path);
        self.print_progress(&format!("{demo_name} already in the download folder"), output);
    }

    pub fn print_download_error(
        &mut self,
        message: impl Into<String>,
        demo_path: Option<String>,
        output: &mut Output,
    ) {
        let message = message.into();
        self.failed_downloads.push(FailedDownload {
            demo_path,
            error: message.clone(),
        });
        output.error(&self.with_progress_prefix(&message));
    }

    pub fn record_download_success(
        &mut self,
        demo_url: &str,
        demo_path: &str,
        output: &mut Output,
    ) {
        let demo_name = Path::new(demo_path)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(demo_path);
        self.downloaded_demos.push(DownloadedDemo {
            demo_path: demo_path.to_string(),
            url: demo_url.to_string(),
        });
        self.print_progress(&format!("{demo_name} downloaded"), output);
    }

    pub fn format_live_download_progress(
        &self,
        demo_name: &str,
        downloaded_bytes: u64,
        total_bytes: Option<u64>,
    ) -> String {
        let progress = match total_bytes {
            Some(total) if total > 0 => {
                let pct = ((downloaded_bytes as f64 / total as f64) * 100.0).floor() as u64;
                format!(
                    "{pct}% ({} / {})",
                    format_bytes(downloaded_bytes as f64),
                    format_bytes(total as f64)
                )
            }
            _ => format_bytes(downloaded_bytes as f64),
        };
        self.with_progress_prefix(&format!("Downloading {demo_name} {progress}"))
    }

    pub fn with_progress_prefix(&self, message: &str) -> String {
        if self.progress_prefix.is_empty() {
            message.to_string()
        } else {
            format!("{} {message}", self.progress_prefix)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_output_folder_in_priority_order() {
        let mut dl = DownloadBase::new(vec![]);
        assert_eq!(
            dl.resolve_output_folder(
                Some("/settings/dl"),
                &["/cs2".into(), "/cs2/replays".into()],
                &[],
                "/cwd"
            ),
            "/settings/dl"
        );
        assert_eq!(
            dl.resolve_output_folder(
                None,
                &["/cs2".into(), "/cs2/replays".into()],
                &[],
                "/cwd"
            ),
            "/cs2/replays"
        );
        assert_eq!(dl.resolve_output_folder(None, &[], &[], "/cwd"), "/cwd");

        dl.output_folder_path = "/explicit".to_string();
        assert_eq!(
            dl.resolve_output_folder(Some("/settings/dl"), &[], &[], "/cwd"),
            "/explicit"
        );
    }

    #[test]
    fn formats_live_download_progress_with_and_without_total() {
        let mut dl = DownloadBase::new(vec![]);
        dl.progress_prefix = "[2/5]".to_string();
        assert_eq!(
            dl.format_live_download_progress("match.dem", 512 * 1024, Some(1024 * 1024)),
            "[2/5] Downloading match.dem 50% (512.0 KB / 1.0 MB)"
        );
        assert_eq!(
            dl.format_live_download_progress("match.dem", 2048, None),
            "[2/5] Downloading match.dem 2.0 KB"
        );
    }
}
