// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/demo-analyzer/corrupted-demo-error.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/demo-analyzer/player-color-to-string.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/demo-analyzer/run-demo-analyzer.ts

use crate::node::cs_demo::types::{DemoSource, ErrorCode, Platform, PlayerColor};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use thiserror::Error;

/// Error returned by the demo analyzer runner (`corrupted-demo-error.ts`, `run-demo-analyzer.ts`).
#[derive(Debug, Error)]
pub enum DemoAnalyzerError {
    #[error("Corrupted demo")]
    CorruptedDemo,

    #[error("Demo analyzer exited with non-zero status ({code:?}): {stderr}")]
    ProcessFailed { code: Option<i32>, stderr: String },

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}

impl DemoAnalyzerError {
    pub const fn error_code(&self) -> ErrorCode {
        match self {
            Self::CorruptedDemo => ErrorCode::AnalyzeCorruptedDemo,
            Self::ProcessFailed { .. } | Self::Io(_) => ErrorCode::UnknownError,
        }
    }
}

/// Converts a CS competitive [`PlayerColor`] into its display label (`player-color-to-string.ts`).
pub const fn player_color_to_string(color: PlayerColor) -> &'static str {
    match color {
        PlayerColor::Grey => "Grey",
        PlayerColor::Yellow => "Yellow",
        PlayerColor::Purple => "Purple",
        PlayerColor::Green => "Green",
        PlayerColor::Blue => "Blue",
        PlayerColor::Orange => "Orange",
    }
}

/// Returns the platform-specific demo analyzer executable path (`csda.exe` / `csda`).
pub fn get_demo_analyzer_executable_path(static_folder_path: &Path, platform: Platform) -> PathBuf {
    static_folder_path.join(if platform.is_windows() {
        "csda.exe"
    } else {
        "csda"
    })
}

/// Execution contract for invoking `@akiver/cs-demo-analyzer` (`csda`) (`run-demo-analyzer.ts`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DemoAnalyzerOptions {
    pub demo_path: PathBuf,
    pub output_folder_path: PathBuf,
    pub executable_path: PathBuf,
    pub source: Option<DemoSource>,
    pub analyze_positions: bool,
    pub minify: bool,
    pub map_geometry_folder_path: Option<PathBuf>,
    pub format: String,
}

impl DemoAnalyzerOptions {
    pub fn csdm(
        demo_path: PathBuf,
        output_folder_path: PathBuf,
        static_folder_path: &Path,
        platform: Platform,
    ) -> Self {
        Self {
            demo_path,
            output_folder_path,
            executable_path: get_demo_analyzer_executable_path(static_folder_path, platform),
            source: None,
            analyze_positions: false,
            minify: false,
            map_geometry_folder_path: None,
            format: "csdm".to_string(),
        }
    }
}

/// Builds the exact CLI arguments list passed to `csda` (`@akiver/cs-demo-analyzer/dist/index.js`).
pub fn build_demo_analyzer_args(options: &DemoAnalyzerOptions) -> Vec<String> {
    let mut args = vec![
        format!("-demo-path={}", options.demo_path.to_string_lossy()),
        format!("-output={}", options.output_folder_path.to_string_lossy()),
        format!("-format={}", options.format),
    ];
    if let Some(source) = options.source {
        args.push(format!("-source={}", source.as_str()));
    }
    if options.analyze_positions {
        args.push("-positions=true".to_string());
    }
    if options.minify {
        args.push("-minify".to_string());
    }
    if let Some(ref geom_dir) = options.map_geometry_folder_path {
        args.push(format!("-map-geometry-dir={}", geom_dir.to_string_lossy()));
    }
    args
}

/// Formats the display shell command string matching `@akiver/cs-demo-analyzer`.
pub fn build_demo_analyzer_command_string(options: &DemoAnalyzerOptions) -> String {
    let mut parts = vec![
        format!("\"{}\"", options.executable_path.to_string_lossy()),
        format!("-demo-path=\"{}\"", options.demo_path.to_string_lossy()),
        format!("-output=\"{}\"", options.output_folder_path.to_string_lossy()),
        format!("-format=\"{}\"", options.format),
    ];
    if let Some(source) = options.source {
        parts.push(format!("-source=\"{}\"", source.as_str()));
    }
    if options.analyze_positions {
        parts.push("-positions=\"true\"".to_string());
    }
    if options.minify {
        parts.push("-minify".to_string());
    }
    if let Some(ref geom_dir) = options.map_geometry_folder_path {
        parts.push(format!("-map-geometry-dir=\"{}\"", geom_dir.to_string_lossy()));
    }
    parts.join(" ")
}

/// Checks stderr output from `csda` for `ErrUnexpectedEndOfDemo`, returning [`DemoAnalyzerError::CorruptedDemo`].
pub fn check_analyzer_stderr_for_corruption(stderr: &str) -> Result<(), DemoAnalyzerError> {
    if stderr.contains("ErrUnexpectedEndOfDemo") {
        return Err(DemoAnalyzerError::CorruptedDemo);
    }
    Ok(())
}

/// Output captured from a successful `run_demo_analyzer` invocation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DemoAnalyzerOutput {
    pub command: String,
    pub stdout: String,
    pub stderr: String,
    pub exit_code: i32,
}

/// Executes the `csda` demo analyzer binary (`run-demo-analyzer.ts`).
pub fn run_demo_analyzer(
    options: &DemoAnalyzerOptions,
) -> Result<DemoAnalyzerOutput, DemoAnalyzerError> {
    fs::create_dir_all(&options.output_folder_path)?;
    let args = build_demo_analyzer_args(options);
    let command = build_demo_analyzer_command_string(options);

    let output = Command::new(&options.executable_path).args(&args).output()?;
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();

    check_analyzer_stderr_for_corruption(&stderr)?;

    let code = output.status.code();
    if output.status.success() {
        Ok(DemoAnalyzerOutput {
            command,
            stdout,
            stderr,
            exit_code: code.unwrap_or(0),
        })
    } else {
        Err(DemoAnalyzerError::ProcessFailed { code, stderr })
    }
}
