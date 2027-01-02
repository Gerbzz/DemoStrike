// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/csgo-voice-extractor/start-csgo-voice-extractor.ts

//! Command builder and process runner for `csgove` (`cs-voice-extractor`).

use super::super::os::TargetPlatform;
use super::errors::VoiceExtractorError;
use super::export_voice_mode::ExportVoiceMode;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Options for invoking `csgove` on a demo file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CsgoVoiceExtractorOptions {
    pub demo_path: PathBuf,
    pub output_folder_path: PathBuf,
    pub mode: ExportVoiceMode,
    pub steam_ids: Vec<String>,
}

/// Complete command specification for invoking `csgove`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VoiceExtractorCommandSpec {
    pub libraries_folder_path: PathBuf,
    pub executable_path: PathBuf,
    pub args: Vec<String>,
    pub command_line: String,
    pub library_path_env_var: &'static str,
}

/// Builds the exact `csgove` executable path, CLI arguments, formatted command line,
/// and dynamic library path environment variable for `platform`.
pub fn build_csgo_voice_extractor_command(
    options: &CsgoVoiceExtractorOptions,
    static_folder_path: &Path,
    platform: TargetPlatform,
) -> VoiceExtractorCommandSpec {
    let libraries_folder_path = static_folder_path.join("csgove");
    let executable_name = if platform.is_windows() {
        "csgove.exe"
    } else {
        "csgove"
    };
    let executable_path = libraries_folder_path.join(executable_name);

    let output_str = options.output_folder_path.to_string_lossy();
    let demo_str = options.demo_path.to_string_lossy();

    let mut args = vec![
        "-exit-on-first-error".to_string(),
        format!("-mode={}", options.mode.as_str()),
        format!("-output={output_str}"),
    ];
    let mut quoted_parts = vec![
        format!("\"{}\"", executable_path.to_string_lossy()),
        "-exit-on-first-error".to_string(),
        format!("-mode={}", options.mode.as_str()),
        format!("-output=\"{output_str}\""),
    ];

    if !options.steam_ids.is_empty() {
        let joined = options.steam_ids.join(",");
        args.push(format!("-steam-ids={joined}"));
        quoted_parts.push(format!("-steam-ids=\"{joined}\""));
    }

    args.push(demo_str.to_string());
    quoted_parts.push(format!("\"{demo_str}\""));

    let library_path_env_var = if platform.is_mac() {
        "DYLD_LIBRARY_PATH"
    } else {
        "LD_LIBRARY_PATH"
    };

    VoiceExtractorCommandSpec {
        libraries_folder_path,
        executable_path,
        args,
        command_line: quoted_parts.join(" "),
        library_path_env_var,
    }
}

/// Ensures the output directory exists, runs `csgove`, and maps its exit code / stderr.
pub fn start_csgo_voice_extractor(
    options: &CsgoVoiceExtractorOptions,
    static_folder_path: &Path,
) -> Result<(), VoiceExtractorError> {
    fs::create_dir_all(&options.output_folder_path)?;

    let spec = build_csgo_voice_extractor_command(
        options,
        static_folder_path,
        TargetPlatform::current(),
    );

    let mut cmd = Command::new(&spec.executable_path);
    cmd.args(&spec.args)
        .env(spec.library_path_env_var, &spec.libraries_folder_path);

    #[cfg(target_os = "windows")]
    cmd.creation_flags(CREATE_NO_WINDOW);

    let output = cmd.output()?;
    let stderr = String::from_utf8_lossy(&output.stderr);
    VoiceExtractorError::from_exit_status(output.status.code(), &stderr)
}
