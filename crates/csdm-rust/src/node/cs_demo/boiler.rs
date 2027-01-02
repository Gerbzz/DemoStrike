// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/boiler/errors/already-connected.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/boiler/errors/boiler-steam-not-running.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/boiler/errors/boiler-unknown-error.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/boiler/errors/invalid-args.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/boiler/errors/matches-info-file-not-found.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/boiler/errors/no-matches-found.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/boiler/errors/steam-communication-error.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/boiler/errors/steam-restart-required.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/boiler/errors/user-not-connected.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/boiler/errors/write-file-error.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/boiler/start-boiler.ts

use crate::node::cs_demo::counter_strike::paths::{
    is_steam_running_with, kill_counter_strike_processes_with, ProcessManager,
};
use crate::node::cs_demo::protobuf::{MatchListProtobuf, ProtobufError};
use crate::node::cs_demo::types::{ErrorCode, Platform};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use thiserror::Error;

/// Unified error type mirroring all 10 `node/boiler/errors/*.ts` classes plus Steam/IO/Protobuf failures.
#[derive(Debug, Error)]
pub enum BoilerError {
    #[error("Already connected to GC")]
    AlreadyConnected,

    #[error("Steam not running or logged in")]
    BoilerSteamNotRunning,

    #[error("An unknown error occurred while running boiler")]
    BoilerUnknownError,

    #[error("Invalid arguments")]
    InvalidArgs,

    #[error("matches.info file not found")]
    MatchesInfoFileNotFound,

    #[error("No matches found")]
    NoMatchesFound,

    #[error("Error while communicating with the GC")]
    SteamCommunicationError,

    #[error("Steam restart required")]
    SteamRestartRequired,

    #[error("User not connected")]
    UserNotConnected,

    #[error("Error while writing protobuf file")]
    WriteFileError,

    #[error("Steam is not running")]
    SteamNotRunning,

    #[error("Failed to decode boiler matches.info protobuf: {0}")]
    Protobuf(#[from] ProtobufError),

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}

impl BoilerError {
    pub const fn error_code(&self) -> ErrorCode {
        match self {
            Self::AlreadyConnected => ErrorCode::BoilerAlreadyConnected,
            Self::BoilerSteamNotRunning => ErrorCode::BoilerSteamNotRunningOrLoggedIn,
            Self::BoilerUnknownError => ErrorCode::BoilerUnknownError,
            Self::InvalidArgs => ErrorCode::BoilerInvalidArgs,
            Self::MatchesInfoFileNotFound => ErrorCode::BoilerMatchesFileNotFound,
            Self::NoMatchesFound => ErrorCode::BoilerNoMatchesFound,
            Self::SteamCommunicationError => ErrorCode::BoilerCommunicationFailure,
            Self::SteamRestartRequired => ErrorCode::BoilerSteamRestartRequired,
            Self::UserNotConnected => ErrorCode::BoilerUserNotConnected,
            Self::WriteFileError => ErrorCode::BoilerWriteFileFailure,
            Self::SteamNotRunning => ErrorCode::SteamNotRunning,
            Self::Protobuf(_) | Self::Io(_) => ErrorCode::BoilerUnknownError,
        }
    }
}

/// Process exit codes returned by `boiler-writter` (`start-boiler.ts`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum BoilerExitCode {
    Success = 0,
    Error = 1,
    InvalidArgs = 2,
    CommunicationFailure = 3,
    AlreadyConnected = 4,
    SteamRestartRequired = 5,
    SteamNotRunningOrLoggedIn = 6,
    UserNotLoggedIn = 7,
    NoMatchesFound = 8,
    WriteFileFailure = 9,
}

impl BoilerExitCode {
    pub const fn from_i32(code: i32) -> Option<Self> {
        match code {
            0 => Some(Self::Success),
            1 => Some(Self::Error),
            2 => Some(Self::InvalidArgs),
            3 => Some(Self::CommunicationFailure),
            4 => Some(Self::AlreadyConnected),
            5 => Some(Self::SteamRestartRequired),
            6 => Some(Self::SteamNotRunningOrLoggedIn),
            7 => Some(Self::UserNotLoggedIn),
            8 => Some(Self::NoMatchesFound),
            9 => Some(Self::WriteFileFailure),
            _ => None,
        }
    }
}

/// Maps a non-zero `boiler-writter` exit code to its exact [`BoilerError`].
pub fn map_boiler_exit_code(code: i32) -> Result<(), BoilerError> {
    match BoilerExitCode::from_i32(code) {
        Some(BoilerExitCode::Success) => Ok(()),
        Some(BoilerExitCode::InvalidArgs) => Err(BoilerError::InvalidArgs),
        Some(BoilerExitCode::CommunicationFailure) => Err(BoilerError::SteamCommunicationError),
        Some(BoilerExitCode::AlreadyConnected) => Err(BoilerError::AlreadyConnected),
        Some(BoilerExitCode::SteamRestartRequired) => Err(BoilerError::SteamRestartRequired),
        Some(BoilerExitCode::SteamNotRunningOrLoggedIn) => Err(BoilerError::BoilerSteamNotRunning),
        Some(BoilerExitCode::UserNotLoggedIn) => Err(BoilerError::UserNotConnected),
        Some(BoilerExitCode::NoMatchesFound) => Err(BoilerError::NoMatchesFound),
        Some(BoilerExitCode::WriteFileFailure) => Err(BoilerError::WriteFileError),
        Some(BoilerExitCode::Error) | None => Err(BoilerError::BoilerUnknownError),
    }
}

/// Parses a `STEAMID:<steamId64>` line emitted on `boiler-writter` stdout (`start-boiler.ts`).
pub fn parse_boiler_steam_id_line(line: &str) -> Option<String> {
    line.strip_prefix("STEAMID:")
        .map(|rest| rest.trim().to_string())
        .filter(|s| !s.is_empty())
}

/// Scans complete `boiler-writter` stdout for a `STEAMID:` line.
pub fn extract_steam_id_from_boiler_stdout(stdout: &str) -> Option<String> {
    stdout.lines().find_map(parse_boiler_steam_id_line)
}

/// Resolved command specification for running `boiler-writter`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoilerCommandSpec {
    pub executable_path: PathBuf,
    pub matches_info_file_path: PathBuf,
    pub args: Vec<String>,
}

/// Builds the platform-specific `boiler-writter` executable path and argument vector.
pub fn build_boiler_command(
    static_folder_path: &Path,
    app_folder_path: &Path,
    extra_args: &[String],
    platform: Platform,
) -> BoilerCommandSpec {
    let executable_path = static_folder_path
        .join("boiler-writter")
        .join(if platform.is_windows() {
            "boiler-writter.exe"
        } else {
            "boiler-writter"
        });
    let matches_info_file_path = app_folder_path.join("matches.info");
    let mut args = vec![matches_info_file_path.to_string_lossy().into_owned()];
    args.extend(extra_args.iter().cloned());

    BoilerCommandSpec {
        executable_path,
        matches_info_file_path,
        args,
    }
}

/// Decodes raw `matches.info` protobuf bytes into [`MatchListProtobuf`].
pub fn parse_matches_info_bytes(bytes: &[u8]) -> Result<MatchListProtobuf, BoilerError> {
    Ok(MatchListProtobuf::decode(bytes)?)
}

/// Reads and decodes `matches.info` from disk, returning [`BoilerError::MatchesInfoFileNotFound`]
/// if missing.
pub fn read_matches_info_file(path: &Path) -> Result<MatchListProtobuf, BoilerError> {
    if !path.exists() {
        return Err(BoilerError::MatchesInfoFileNotFound);
    }
    let bytes = fs::read(path)?;
    parse_matches_info_bytes(&bytes)
}

/// Outcome of a `start_boiler` invocation.
#[derive(Debug, Clone)]
pub struct BoilerRunResult {
    pub match_list: MatchListProtobuf,
    pub detected_steam_id: Option<String>,
    pub exit_code: i32,
}

/// Executes `boiler-writter` to fetch recent Valve matchmaking history (`start-boiler.ts`).
pub fn start_boiler<P: ProcessManager>(
    static_folder_path: &Path,
    app_folder_path: &Path,
    extra_args: &[String],
    pm: &P,
    platform: Platform,
) -> Result<BoilerRunResult, BoilerError> {
    if !is_steam_running_with(pm, platform) {
        return Err(BoilerError::SteamNotRunning);
    }
    kill_counter_strike_processes_with(pm, platform);

    let spec = build_boiler_command(static_folder_path, app_folder_path, extra_args, platform);
    let output = Command::new(&spec.executable_path)
        .args(&spec.args)
        .output();

    // Always ensure Counter-Strike processes are cleaned up on exit/error (upstream contract).
    kill_counter_strike_processes_with(pm, platform);

    let output = output?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    let detected_steam_id = extract_steam_id_from_boiler_stdout(&stdout);
    let exit_code = output.status.code().unwrap_or(1);

    map_boiler_exit_code(exit_code)?;
    let match_list = read_matches_info_file(&spec.matches_info_file_path)?;

    Ok(BoilerRunResult {
        match_list,
        detected_steam_id,
        exit_code,
    })
}
