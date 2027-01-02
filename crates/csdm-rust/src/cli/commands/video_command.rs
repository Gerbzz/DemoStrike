// Ported from: rust-candidate/upstream/cs-demo-manager/src/cli/commands/video-command.ts

use crate::cli::commands::command::{CommandBase, OptionParseOutcome};
use crate::cli::errors::{CliError, CommandError, InvalidArgument};
use crate::cli::exit_code::ExitCode;
use crate::cli::format::{format_duration, format_iso_date};
use crate::cli::get_error_code_message::get_error_code_message_from_u32;
use crate::cli::help_formatter::{CommandExample, CommandHelp, HelpRow};
use crate::cli::output::{Output, TableCell, TextStyle};
use crate::cli::parse_command_args::{CommandOption, CommandOptions};
use crate::cli::types::{
    AddVideoPayload, DemoHeaderSummary, EncoderSoftware, FfmpegSettings, Perspective,
    PlayerCameraFocus, PlayerSequenceEvent, RecordingOutput, RecordingSystem, Sequence, Video,
    VideoContainer, VideoDefaults, VideoQueueState, VideoStatus,
};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

/// JSON config file structure accepted via `--config-file <path>`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoCommandConfig {
    pub demo_path: String,
    #[serde(default)]
    pub recording_system: Option<RecordingSystem>,
    #[serde(default)]
    pub recording_output: Option<RecordingOutput>,
    #[serde(default)]
    pub encoder_software: Option<EncoderSoftware>,
    #[serde(default)]
    pub framerate: Option<u32>,
    #[serde(default)]
    pub width: Option<u32>,
    #[serde(default)]
    pub height: Option<u32>,
    #[serde(default)]
    pub close_game_after_recording: Option<bool>,
    #[serde(default)]
    pub keep_raw_files_on_game_error: Option<bool>,
    #[serde(default)]
    pub true_view: Option<bool>,
    #[serde(default)]
    pub concatenate_sequences: Option<bool>,
    #[serde(default)]
    pub output_file_name: Option<String>,
    #[serde(default)]
    pub ffmpeg_settings: Option<FfmpegSettings>,
    #[serde(default)]
    pub output_folder_path: Option<String>,
    #[serde(default)]
    pub sequences: Option<Vec<Sequence>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum VideoMode {
    Player,
}

impl VideoMode {
    pub const ALL: &'static [&'static str] = &["player"];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Player => "player",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "player" => Some(Self::Player),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum QueueSubCommand {
    List,
    Pause,
    Resume,
}

impl QueueSubCommand {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::List => "list",
            Self::Pause => "pause",
            Self::Resume => "resume",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "list" => Some(Self::List),
            "pause" => Some(Self::Pause),
            "resume" => Some(Self::Resume),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VideoParsedAction {
    HelpRequested,
    Queue {
        sub_command: QueueSubCommand,
        json: bool,
    },
    Generate,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoQueueJsonItem {
    pub id: String,
    pub date: String,
    pub status: VideoStatus,
    pub demo_path: String,
    pub output_folder_path: String,
    pub sequence_count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoQueueJsonOutput {
    pub is_paused: bool,
    pub videos: Vec<VideoQueueJsonItem>,
}

/// Removes `//`, `/* ... */`, and `#` comments from JSONC config files while preserving string literals.
pub fn strip_jsonc_comments(input: &str) -> String {
    let bytes = input.as_bytes();
    let len = bytes.len();
    let mut out = String::with_capacity(len);
    let mut i = 0;
    let mut in_string = false;
    let mut escaped = false;

    while i < len {
        let ch = bytes[i];
        if in_string {
            let c = input[i..].chars().next().unwrap();
            out.push(c);
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == '"' {
                in_string = false;
            }
            i += c.len_utf8();
            continue;
        }

        if ch == b'"' {
            in_string = true;
            out.push('"');
            i += 1;
            continue;
        }

        if ch == b'#' {
            while i < len && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }

        if ch == b'/' && i + 1 < len && bytes[i + 1] == b'/' {
            i += 2;
            while i < len && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }

        if ch == b'/' && i + 1 < len && bytes[i + 1] == b'*' {
            i += 2;
            while i + 1 < len && !(bytes[i] == b'*' && bytes[i + 1] == b'/') {
                i += 1;
            }
            i = (i + 2).min(len);
            continue;
        }

        let c = input[i..].chars().next().unwrap();
        out.push(c);
        i += c.len_utf8();
    }

    out.trim().to_string()
}

/// Port of `VideoCommand` (`src/cli/commands/video-command.ts`).
#[derive(Debug, Clone)]
pub struct VideoCommand {
    pub base: CommandBase,
    pub output_folder_path: Option<String>,
    pub demo_path: String,
    pub start_tick: u64,
    pub end_tick: u64,
    pub framerate: Option<u32>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub close_game_after_recording: Option<bool>,
    pub keep_raw_files_on_game_error: Option<bool>,
    pub concatenate_sequences: Option<bool>,
    pub output_file_name: Option<String>,
    pub true_view: Option<bool>,
    pub encoder_software: Option<EncoderSoftware>,
    pub recording_system: Option<RecordingSystem>,
    pub recording_output: Option<RecordingOutput>,
    pub ffmpeg_executable_path: Option<String>,
    pub ffmpeg_crf: Option<u32>,
    pub ffmpeg_audio_bitrate: Option<u32>,
    pub ffmpeg_video_codec: Option<String>,
    pub ffmpeg_audio_codec: Option<String>,
    pub ffmpeg_video_container: Option<VideoContainer>,
    pub ffmpeg_input_parameters: Option<String>,
    pub ffmpeg_output_parameters: Option<String>,
    pub show_x_ray: Option<bool>,
    pub show_assists: Option<bool>,
    pub show_only_death_notices: Option<bool>,
    pub record_audio: Option<bool>,
    pub player_voices: Option<bool>,
    pub death_notices_duration: Option<f64>,
    pub cfg: Option<String>,
    pub focus_player_steam_id: Option<String>,
    pub config: Option<VideoCommandConfig>,
    pub mode: Option<VideoMode>,
    pub steam_ids: Vec<String>,
    pub event: Option<PlayerSequenceEvent>,
    pub perspective: Perspective,
    pub rounds: Vec<u32>,
    pub start_seconds_before: f64,
    pub end_seconds_after: f64,
}

impl VideoCommand {
    pub const NAME: &'static str = "video";
    pub const DESCRIPTION: &'static str =
        "Generate videos from demos and control the video generation queue.";

    pub fn new(args: Vec<String>) -> Self {
        Self {
            base: CommandBase::new(args),
            output_folder_path: None,
            demo_path: String::new(),
            start_tick: 0,
            end_tick: 0,
            framerate: None,
            width: None,
            height: None,
            close_game_after_recording: None,
            keep_raw_files_on_game_error: None,
            concatenate_sequences: None,
            output_file_name: None,
            true_view: None,
            encoder_software: None,
            recording_system: None,
            recording_output: None,
            ffmpeg_executable_path: None,
            ffmpeg_crf: None,
            ffmpeg_audio_bitrate: None,
            ffmpeg_video_codec: None,
            ffmpeg_audio_codec: None,
            ffmpeg_video_container: None,
            ffmpeg_input_parameters: None,
            ffmpeg_output_parameters: None,
            show_x_ray: None,
            show_assists: None,
            show_only_death_notices: None,
            record_audio: None,
            player_voices: None,
            death_notices_duration: None,
            cfg: None,
            focus_player_steam_id: None,
            config: None,
            mode: None,
            steam_ids: Vec::new(),
            event: None,
            perspective: Perspective::Player,
            rounds: Vec::new(),
            start_seconds_before: 2.0,
            end_seconds_after: 2.0,
        }
    }

    pub fn options() -> CommandOptions {
        let player_group = format!("Player mode options (--mode {})", VideoMode::Player.as_str());
        CommandOptions::new()
            .with(
                "output",
                CommandOption::string("Folder where the video is generated.")
                    .short('o')
                    .value_name("folder")
                    .default_value("demo folder"),
            )
            .with(
                "config-file",
                CommandOption::string(
                    "Path to a JSON config file describing the video, the other options are ignored when provided.",
                )
                .short('c')
                .value_name("path"),
            )
            .with(
                "framerate",
                CommandOption::string("Video framerate.").value_name("number"),
            )
            .with(
                "width",
                CommandOption::string("Video width, at least 800.").value_name("number"),
            )
            .with(
                "height",
                CommandOption::string("Video height, at least 600.").value_name("number"),
            )
            .with(
                "recording-system",
                CommandOption::string("Software used to record the game.")
                    .value_name("system")
                    .choices(RecordingSystem::ALL),
            )
            .with(
                "recording-output",
                CommandOption::string("Generate a video, the raw images or both.")
                    .value_name("output")
                    .choices(RecordingOutput::ALL),
            )
            .with(
                "encoder-software",
                CommandOption::string("Software used to encode the video.")
                    .value_name("software")
                    .choices(EncoderSoftware::ALL),
            )
            .with(
                "output-file-name",
                CommandOption::string("Name of the video file.").value_name("name"),
            )
            .with(
                "close-game-after-recording",
                CommandOption::boolean("Close the game once the recording is done.").negatable(),
            )
            .with(
                "keep-raw-files-on-game-error",
                CommandOption::boolean("Keep the recorded files if the game crashes.").negatable(),
            )
            .with(
                "concatenate-sequences",
                CommandOption::boolean("Concatenate the sequences into a single video.")
                    .negatable(),
            )
            .with(
                "true-view",
                CommandOption::boolean("Record what the player actually saw.").negatable(),
            )
            .with(
                "show-x-ray",
                CommandOption::boolean("Show the X-Ray.").negatable(),
            )
            .with(
                "show-assists",
                CommandOption::boolean("Show the assists in the death notices.").negatable(),
            )
            .with(
                "show-only-death-notices",
                CommandOption::boolean("Hide the HUD except the death notices.").negatable(),
            )
            .with(
                "record-audio",
                CommandOption::boolean("Record the game audio.").negatable(),
            )
            .with(
                "player-voices",
                CommandOption::boolean("Include the players voices.").negatable(),
            )
            .with(
                "death-notices-duration",
                CommandOption::string("Duration of the death notices in seconds.")
                    .value_name("seconds"),
            )
            .with(
                "cfg",
                CommandOption::string("Game commands executed before the sequence, one per line.")
                    .value_name("commands"),
            )
            .with(
                "focus-player",
                CommandOption::string("Steam ID of the player to focus the camera on.")
                    .value_name("steamId"),
            )
            .with(
                "ffmpeg-executable-path",
                CommandOption::string("Path to a custom FFmpeg executable.")
                    .value_name("path")
                    .group("FFmpeg options"),
            )
            .with(
                "ffmpeg-crf",
                CommandOption::string("Constant Rate Factor, between 0 and 51.")
                    .value_name("number")
                    .group("FFmpeg options"),
            )
            .with(
                "ffmpeg-audio-bitrate",
                CommandOption::string("Audio bitrate, at least 8.")
                    .value_name("kbps")
                    .group("FFmpeg options"),
            )
            .with(
                "ffmpeg-video-codec",
                CommandOption::string("Video codec.")
                    .value_name("codec")
                    .group("FFmpeg options"),
            )
            .with(
                "ffmpeg-audio-codec",
                CommandOption::string("Audio codec.")
                    .value_name("codec")
                    .group("FFmpeg options"),
            )
            .with(
                "ffmpeg-video-container",
                CommandOption::string("Video container.")
                    .value_name("container")
                    .choices(VideoContainer::ALL)
                    .group("FFmpeg options"),
            )
            .with(
                "ffmpeg-input-parameters",
                CommandOption::string("Additional FFmpeg input parameters.")
                    .value_name("parameters")
                    .group("FFmpeg options"),
            )
            .with(
                "ffmpeg-output-parameters",
                CommandOption::string("Additional FFmpeg output parameters.")
                    .value_name("parameters")
                    .group("FFmpeg options"),
            )
            .with(
                "mode",
                CommandOption::string(
                    "Generate the sequences from players events instead of a tick range.",
                )
                .value_name("mode")
                .choices(VideoMode::ALL)
                .group(&player_group),
            )
            .with(
                "steamids",
                CommandOption::string("Comma-separated list of the players Steam IDs, required.")
                    .value_name("steamIds")
                    .group(&player_group),
            )
            .with(
                "event",
                CommandOption::string("Events to record, required.")
                    .value_name("event")
                    .choices(PlayerSequenceEvent::ALL)
                    .group(&player_group),
            )
            .with(
                "perspective",
                CommandOption::string(
                    "Record the events from the players or their enemies point of view.",
                )
                .value_name("perspective")
                .choices(Perspective::ALL)
                .default_value(Perspective::Player.as_str())
                .group(&player_group),
            )
            .with(
                "rounds",
                CommandOption::string(
                    "Comma-separated list of round numbers to include, all rounds by default.",
                )
                .value_name("rounds")
                .group(&player_group),
            )
            .with(
                "start-seconds-before",
                CommandOption::string("Seconds before the event to start the sequence.")
                    .value_name("seconds")
                    .default_value("2")
                    .group(&player_group),
            )
            .with(
                "end-seconds-after",
                CommandOption::string("Seconds after the event to end the sequence.")
                    .value_name("seconds")
                    .default_value("2")
                    .group(&player_group),
            )
    }

    pub fn list_options() -> CommandOptions {
        CommandOptions::new().with(
            "json",
            CommandOption::boolean("Print the queue as JSON.")
                .group(format!("\"{}\" options", QueueSubCommand::List.as_str())),
        )
    }

    pub fn format_help(&self) -> String {
        let f = &self.base.help_formatter;
        self.base.format_command_help(&CommandHelp {
            name: Self::NAME.to_string(),
            description: Self::DESCRIPTION.to_string(),
            usages: vec![
                "<demo-path> <start-tick> <end-tick> [options]".to_string(),
                format!(
                    "<demo-path> --mode {} --steamids <steamIds> --event <event> [options]",
                    VideoMode::Player.as_str()
                ),
                "--config-file <path>".to_string(),
                format!(
                    "<{}|{}>",
                    QueueSubCommand::Pause.as_str(),
                    QueueSubCommand::Resume.as_str()
                ),
                format!("{} [--json]", QueueSubCommand::List.as_str()),
            ],
            notes: vec![
                "The demo must have been analyzed and be present in the database.".to_string(),
                "Videos are added to the generation queue shared with the app, the command waits for its video to complete and pressing Ctrl+C aborts it. Options not provided default to the app video settings.".to_string(),
            ],
            arguments: vec![
                HelpRow::new("<demo-path>", "Path of the .dem file."),
                HelpRow::new("<start-tick>", "Tick where the recording starts."),
                HelpRow::new("<end-tick>", "Tick where the recording ends."),
            ],
            sub_commands: vec![
                HelpRow::new(
                    QueueSubCommand::List.as_str(),
                    "Print the videos in the queue and whether the queue is paused.",
                ),
                HelpRow::new(
                    QueueSubCommand::Pause.as_str(),
                    "Pause the queue, the video currently being generated completes before the queue stops.",
                ),
                HelpRow::new(QueueSubCommand::Resume.as_str(), "Resume the queue."),
            ],
            options: Self::options().merged(&Self::list_options()),
            examples: vec![
                CommandExample::new(
                    "Record a tick range",
                    format!("{} 1000 5000", f.format_example_path(&["Desktop", "demo.dem"])),
                ),
                CommandExample::new(
                    "Record the kills of a player",
                    format!(
                        "{} --mode {} --steamids 76561198000000000 --event {}",
                        f.format_example_path(&["Desktop", "demo.dem"]),
                        VideoMode::Player.as_str(),
                        PlayerSequenceEvent::Kills.as_str()
                    ),
                ),
            ],
        })
    }

    pub fn print_help(&self, output: &mut Output) {
        output.print(&self.format_help());
    }

    /// Parses either queue subcommands (`list`, `pause`, `resume`) or video generation arguments.
    /// Set `validate_fs_paths` to `true` for real filesystem validation (`--output`, `--ffmpeg-executable-path`).
    pub fn parse_args(
        &mut self,
        output: &mut Output,
        validate_fs_paths: bool,
    ) -> Result<VideoParsedAction, CliError> {
        if let Some(first) = self.base.args.first().and_then(|s| QueueSubCommand::parse(s)) {
            let parsed = match self
                .base
                .parse_options(&Self::list_options(), true, output)?
            {
                OptionParseOutcome::HelpRequested => {
                    self.print_help(output);
                    return Ok(VideoParsedAction::HelpRequested);
                }
                OptionParseOutcome::Parsed(p) => p,
            };

            if parsed.positionals.len() > 1 {
                return Err(CliError::InvalidArgument(InvalidArgument::new(format!(
                    "Unexpected argument: {}",
                    parsed.positionals[1]
                ))));
            }
            let is_json = parsed.get_bool("json").unwrap_or(false);
            if is_json {
                if first != QueueSubCommand::List {
                    return Err(CliError::InvalidArgument(InvalidArgument::new(format!(
                        "The --json option is available only with \"{}\"",
                        QueueSubCommand::List.as_str()
                    ))));
                }
                output.enable_json_mode();
            }
            return Ok(VideoParsedAction::Queue {
                sub_command: first,
                json: is_json,
            });
        }

        let parsed = match self.base.parse_options(&Self::options(), true, output)? {
            OptionParseOutcome::HelpRequested => {
                self.print_help(output);
                return Ok(VideoParsedAction::HelpRequested);
            }
            OptionParseOutcome::Parsed(p) => p,
        };

        if let Some(config_file_path) = parsed.get_str("config-file") {
            let raw = match fs::read_to_string(config_file_path) {
                Ok(content) => content,
                Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
                    return Err(CliError::InvalidArgument(InvalidArgument::new(format!(
                        "Config file not found: {config_file_path}"
                    ))));
                }
                Err(err) => {
                    return Err(CliError::Command(CommandError::with_cause(
                        format!("Failed to read the config file {config_file_path}"),
                        CliError::from(err),
                    )));
                }
            };
            let clean_json = strip_jsonc_comments(&raw);
            let config: VideoCommandConfig = serde_json::from_str(&clean_json).map_err(|err| {
                CliError::Command(CommandError::with_cause(
                    format!("Failed to read the config file {config_file_path}"),
                    CliError::from(err),
                ))
            })?;
            if !config.demo_path.ends_with(".dem") {
                return Err(CliError::InvalidArgument(InvalidArgument::new(
                    "Invalid demo path",
                )));
            }
            self.demo_path = resolve_absolute_path(&config.demo_path);
            self.config = Some(config);
            return Ok(VideoParsedAction::Generate);
        }

        if parsed.positionals.is_empty() {
            return Err(CliError::InvalidArgument(InvalidArgument::new(
                "Missing demo path",
            )));
        }

        let demo_path = &parsed.positionals[0];
        if !demo_path.ends_with(".dem") {
            return Err(CliError::InvalidArgument(InvalidArgument::new(
                "Invalid demo path",
            )));
        }
        self.demo_path = resolve_absolute_path(demo_path);

        if let Some(mode_val) = parsed.get_str("mode") {
            let Some(mode) = VideoMode::parse(mode_val) else {
                return Err(CliError::InvalidArgument(InvalidArgument::new(
                    "Invalid mode. Supported values: player",
                )));
            };
            self.mode = Some(mode);

            let Some(steam_ids_val) = parsed.get_str("steamids") else {
                return Err(CliError::InvalidArgument(InvalidArgument::new(
                    "The --steamids option is required for player mode",
                )));
            };
            let steam_ids: Vec<String> = steam_ids_val
                .split(',')
                .map(|id| id.trim().to_string())
                .filter(|id| !id.is_empty())
                .collect();
            if steam_ids.is_empty() {
                return Err(CliError::InvalidArgument(InvalidArgument::new(
                    "At least one Steam ID must be provided",
                )));
            }
            self.steam_ids = steam_ids;

            let Some(event_val) = parsed.get_str("event") else {
                return Err(CliError::InvalidArgument(InvalidArgument::new(
                    "The --event option is required for player mode",
                )));
            };
            let Some(event) = PlayerSequenceEvent::parse(event_val) else {
                return Err(CliError::InvalidArgument(InvalidArgument::new(format!(
                    "Invalid event. Supported values: {}",
                    PlayerSequenceEvent::ALL.join(", ")
                ))));
            };
            self.event = Some(event);

            if let Some(perspective_val) = parsed.get_str("perspective") {
                let Some(perspective) = Perspective::parse(perspective_val) else {
                    return Err(CliError::InvalidArgument(InvalidArgument::new(format!(
                        "Invalid perspective. Supported values: {}",
                        Perspective::ALL.join(", ")
                    ))));
                };
                self.perspective = perspective;
            }

            if let Some(rounds_val) = parsed.get_str("rounds") {
                let mut rounds = Vec::new();
                for raw in rounds_val.split(',') {
                    let parsed_num = raw.trim().parse::<i64>();
                    match parsed_num {
                        Ok(n) if n >= 1 => rounds.push(n as u32),
                        _ => {
                            return Err(CliError::InvalidArgument(InvalidArgument::new(format!(
                                "Invalid round number: {raw}"
                            ))));
                        }
                    }
                }
                self.rounds = rounds;
            }

            if let Some(val) = parsed.get_str("start-seconds-before") {
                let seconds = val.parse::<f64>().unwrap_or(f64::NAN);
                if seconds.is_nan() || seconds < 0.0 {
                    return Err(CliError::InvalidArgument(InvalidArgument::new(
                        "Start seconds before must be a non-negative number",
                    )));
                }
                self.start_seconds_before = seconds;
            }

            if let Some(val) = parsed.get_str("end-seconds-after") {
                let seconds = val.parse::<f64>().unwrap_or(f64::NAN);
                if seconds.is_nan() || seconds < 0.0 {
                    return Err(CliError::InvalidArgument(InvalidArgument::new(
                        "End seconds after must be a non-negative number",
                    )));
                }
                self.end_seconds_after = seconds;
            }
        } else {
            if parsed.positionals.len() < 3 {
                return Err(CliError::InvalidArgument(InvalidArgument::new(
                    "Missing arguments",
                )));
            }

            let start_num = parsed.positionals[1].parse::<f64>().unwrap_or(f64::NAN);
            if start_num.is_nan() {
                return Err(CliError::InvalidArgument(InvalidArgument::new(
                    "Start tick is invalid",
                )));
            }
            if start_num < 0.0 {
                return Err(CliError::InvalidArgument(InvalidArgument::new(
                    "Start tick must be a positive number",
                )));
            }
            self.start_tick = start_num as u64;

            let end_num = parsed.positionals[2].parse::<f64>().unwrap_or(f64::NAN);
            if end_num.is_nan() {
                return Err(CliError::InvalidArgument(InvalidArgument::new(
                    "End tick is invalid",
                )));
            }
            if end_num < 0.0 {
                return Err(CliError::InvalidArgument(InvalidArgument::new(
                    "End tick must be a positive number",
                )));
            }
            if end_num <= start_num {
                return Err(CliError::InvalidArgument(InvalidArgument::new(
                    "End tick must be greater than start tick",
                )));
            }
            self.end_tick = end_num as u64;
        }

        if let Some(output_folder) = parsed.get_str("output") {
            if validate_fs_paths {
                let meta = fs::metadata(output_folder).map_err(|_| {
                    CliError::InvalidArgument(InvalidArgument::new(
                        "Output folder does not exist",
                    ))
                })?;
                if !meta.is_dir() {
                    return Err(CliError::InvalidArgument(InvalidArgument::new(
                        "Output folder is not a directory",
                    )));
                }
            }
            self.output_folder_path = Some(output_folder.to_string());
        }

        if let Some(val) = parsed.get_str("framerate") {
            let num = val.parse::<f64>().unwrap_or(f64::NAN);
            if num.is_nan() {
                return Err(CliError::InvalidArgument(InvalidArgument::new(
                    "Framerate is not a number",
                )));
            }
            if num < 0.0 {
                return Err(CliError::InvalidArgument(InvalidArgument::new(
                    "Framerate must be a positive number",
                )));
            }
            self.framerate = Some(num as u32);
        }

        if let Some(val) = parsed.get_str("width") {
            let num = val.parse::<f64>().unwrap_or(f64::NAN);
            if num.is_nan() {
                return Err(CliError::InvalidArgument(InvalidArgument::new(
                    "Width is not a number",
                )));
            }
            if num < 800.0 {
                return Err(CliError::InvalidArgument(InvalidArgument::new(
                    "Width must be at least 800",
                )));
            }
            self.width = Some(num as u32);
        }

        if let Some(val) = parsed.get_str("height") {
            let num = val.parse::<f64>().unwrap_or(f64::NAN);
            if num.is_nan() {
                return Err(CliError::InvalidArgument(InvalidArgument::new(
                    "Height is not a number",
                )));
            }
            if num < 600.0 {
                return Err(CliError::InvalidArgument(InvalidArgument::new(
                    "Height must be at least 600",
                )));
            }
            self.height = Some(num as u32);
        }

        self.close_game_after_recording = parsed.get_bool("close-game-after-recording");
        self.keep_raw_files_on_game_error = parsed.get_bool("keep-raw-files-on-game-error");
        self.concatenate_sequences = parsed.get_bool("concatenate-sequences");
        self.output_file_name = parsed.get_str("output-file-name").map(ToString::to_string);

        if let Some(val) = parsed.get_str("encoder-software") {
            let Some(encoder) = EncoderSoftware::parse(val) else {
                return Err(CliError::InvalidArgument(InvalidArgument::new(
                    "Invalid encoder software",
                )));
            };
            self.encoder_software = Some(encoder);
        }

        if let Some(val) = parsed.get_str("recording-system") {
            let Some(sys) = RecordingSystem::parse(val) else {
                return Err(CliError::InvalidArgument(InvalidArgument::new(
                    "Invalid recording system",
                )));
            };
            self.recording_system = Some(sys);
        }

        if let Some(val) = parsed.get_str("recording-output") {
            let Some(rec_out) = RecordingOutput::parse(val) else {
                return Err(CliError::InvalidArgument(InvalidArgument::new(
                    "Invalid recording output",
                )));
            };
            self.recording_output = Some(rec_out);
        }

        if let Some(path_val) = parsed.get_str("ffmpeg-executable-path") {
            if validate_fs_paths && !Path::new(path_val).exists() {
                return Err(CliError::InvalidArgument(InvalidArgument::new(
                    "FFmpeg executable path does not exist",
                )));
            }
            self.ffmpeg_executable_path = Some(path_val.to_string());
        }

        if let Some(val) = parsed.get_str("ffmpeg-crf") {
            let num = val.parse::<f64>().unwrap_or(f64::NAN);
            if num.is_nan() {
                return Err(CliError::InvalidArgument(InvalidArgument::new(
                    "FFmpeg CRF is not a number",
                )));
            }
            if !(0.0..=51.0).contains(&num) {
                return Err(CliError::InvalidArgument(InvalidArgument::new(
                    "FFmpeg CRF must be between 0 and 51",
                )));
            }
            self.ffmpeg_crf = Some(num as u32);
        }

        if let Some(val) = parsed.get_str("ffmpeg-audio-bitrate") {
            let num = val.parse::<f64>().unwrap_or(f64::NAN);
            if num.is_nan() {
                return Err(CliError::InvalidArgument(InvalidArgument::new(
                    "FFmpeg audio bitrate is not a number",
                )));
            }
            if num < 8.0 {
                return Err(CliError::InvalidArgument(InvalidArgument::new(
                    "FFmpeg audio bitrate must be at least 8",
                )));
            }
            self.ffmpeg_audio_bitrate = Some(num as u32);
        }

        self.ffmpeg_video_codec = parsed
            .get_str("ffmpeg-video-codec")
            .map(ToString::to_string);
        self.ffmpeg_audio_codec = parsed
            .get_str("ffmpeg-audio-codec")
            .filter(|s| !s.is_empty())
            .map(ToString::to_string);

        if let Some(val) = parsed.get_str("ffmpeg-video-container") {
            let Some(container) = VideoContainer::parse(val) else {
                return Err(CliError::InvalidArgument(InvalidArgument::new(
                    "Invalid video container",
                )));
            };
            self.ffmpeg_video_container = Some(container);
        }

        self.ffmpeg_input_parameters = parsed
            .get_str("ffmpeg-input-parameters")
            .map(ToString::to_string);
        self.ffmpeg_output_parameters = parsed
            .get_str("ffmpeg-output-parameters")
            .filter(|s| !s.is_empty())
            .map(ToString::to_string);

        self.show_x_ray = parsed.get_bool("show-x-ray");
        self.show_assists = parsed.get_bool("show-assists");
        self.show_only_death_notices = parsed.get_bool("show-only-death-notices");
        self.true_view = parsed.get_bool("true-view");
        self.player_voices = parsed.get_bool("player-voices");
        self.record_audio = parsed.get_bool("record-audio");

        if let Some(val) = parsed
            .get_str("death-notices-duration")
            .filter(|s| !s.is_empty())
        {
            let num = val.parse::<f64>().unwrap_or(f64::NAN);
            if num.is_nan() {
                return Err(CliError::InvalidArgument(InvalidArgument::new(
                    "Death notices duration is not a number",
                )));
            }
            if num < 0.0 {
                return Err(CliError::InvalidArgument(InvalidArgument::new(
                    "Death notices duration must be at least 0",
                )));
            }
            self.death_notices_duration = Some(num);
        }

        self.cfg = parsed
            .get_str("cfg")
            .filter(|s| !s.is_empty())
            .map(ToString::to_string);
        self.focus_player_steam_id = parsed
            .get_str("focus-player")
            .filter(|s| !s.is_empty())
            .map(ToString::to_string);

        Ok(VideoParsedAction::Generate)
    }

    /// Builds an `AddVideoPayload` merging CLI overrides, optional config file, and app video defaults.
    pub fn build_add_video_payload(
        &self,
        demo: &DemoHeaderSummary,
        settings: &VideoDefaults,
        focus_player: Option<PlayerCameraFocus>,
        player_mode_sequences: Option<Vec<Sequence>>,
    ) -> Result<AddVideoPayload, CliError> {
        let default_output_folder = Path::new(&self.demo_path)
            .parent()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|| ".".to_string());

        let mut payload = AddVideoPayload {
            id: None,
            date: None,
            demo_path: self.demo_path.clone(),
            output_folder_path: self
                .output_folder_path
                .clone()
                .unwrap_or(default_output_folder),
            checksum: demo.checksum.clone(),
            game: demo.game,
            map_name: demo.map_name.clone(),
            tickrate: demo.tickrate as f64,
            recording_system: self.recording_system.unwrap_or(settings.recording_system),
            recording_output: self.recording_output.unwrap_or(settings.recording_output),
            encoder_software: self.encoder_software.unwrap_or(settings.encoder_software),
            framerate: self.framerate.unwrap_or(settings.framerate),
            width: self.width.unwrap_or(settings.width),
            height: self.height.unwrap_or(settings.height),
            close_game_after_recording: self
                .close_game_after_recording
                .unwrap_or(settings.close_game_after_recording),
            keep_raw_files_on_game_error: self
                .keep_raw_files_on_game_error
                .unwrap_or(settings.keep_raw_files_on_game_error),
            concatenate_sequences: self
                .concatenate_sequences
                .unwrap_or(settings.concatenate_sequences),
            output_file_name: self
                .output_file_name
                .clone()
                .unwrap_or_else(|| settings.output_file_name.clone()),
            true_view: self.true_view.unwrap_or(settings.true_view),
            sequences: Vec::new(),
            ffmpeg_settings: FfmpegSettings {
                custom_location_enabled: if self.ffmpeg_executable_path.is_some() {
                    true
                } else {
                    settings.ffmpeg_settings.custom_location_enabled
                },
                custom_executable_location: self
                    .ffmpeg_executable_path
                    .clone()
                    .unwrap_or_else(|| settings.ffmpeg_settings.custom_executable_location.clone()),
                audio_bitrate: self
                    .ffmpeg_audio_bitrate
                    .unwrap_or(settings.ffmpeg_settings.audio_bitrate),
                constant_rate_factor: self
                    .ffmpeg_crf
                    .unwrap_or(settings.ffmpeg_settings.constant_rate_factor),
                video_codec: self
                    .ffmpeg_video_codec
                    .clone()
                    .unwrap_or_else(|| settings.ffmpeg_settings.video_codec.clone()),
                audio_codec: self
                    .ffmpeg_audio_codec
                    .clone()
                    .unwrap_or_else(|| settings.ffmpeg_settings.audio_codec.clone()),
                video_container: self
                    .ffmpeg_video_container
                    .unwrap_or(settings.ffmpeg_settings.video_container),
                input_parameters: self
                    .ffmpeg_input_parameters
                    .clone()
                    .unwrap_or_else(|| settings.ffmpeg_settings.input_parameters.clone()),
                output_parameters: self
                    .ffmpeg_output_parameters
                    .clone()
                    .unwrap_or_else(|| settings.ffmpeg_settings.output_parameters.clone()),
            },
        };

        if let Some(config) = &self.config {
            if let Some(v) = config.recording_system {
                payload.recording_system = v;
            }
            if let Some(v) = config.recording_output {
                payload.recording_output = v;
            }
            if let Some(v) = config.encoder_software {
                payload.encoder_software = v;
            }
            if let Some(v) = config.framerate {
                payload.framerate = v;
            }
            if let Some(v) = config.width {
                payload.width = v;
            }
            if let Some(v) = config.height {
                payload.height = v;
            }
            if let Some(v) = config.true_view {
                payload.true_view = v;
            }
            if let Some(v) = config.close_game_after_recording {
                payload.close_game_after_recording = v;
            }
            if let Some(v) = config.keep_raw_files_on_game_error {
                payload.keep_raw_files_on_game_error = v;
            }
            if let Some(v) = config.concatenate_sequences {
                payload.concatenate_sequences = v;
            }
            if let Some(v) = &config.output_file_name {
                payload.output_file_name = v.clone();
            }
            if let Some(v) = &config.ffmpeg_settings {
                payload.ffmpeg_settings = v.clone();
            }
            if let Some(v) = &config.output_folder_path {
                payload.output_folder_path = v.clone();
            }
            if let Some(v) = &config.sequences {
                payload.sequences = v.clone();
            }
        } else if self.mode == Some(VideoMode::Player) {
            if self.steam_ids.is_empty() {
                return Err(CliError::InvalidArgument(InvalidArgument::new(
                    "--steamids is required for player mode",
                )));
            }
            if self.event.is_none() {
                return Err(CliError::InvalidArgument(InvalidArgument::new(
                    "--event is required for player mode",
                )));
            }
            let sequences = player_mode_sequences.unwrap_or_default();
            if sequences.is_empty() {
                return Err(CliError::Command(CommandError::new(
                    "No sequences generated, check that the players have matching events in the demo.",
                )));
            }
            payload.sequences = sequences;
        } else {
            payload.sequences = vec![Sequence {
                number: 1,
                start_tick: self.start_tick,
                end_tick: self.end_tick,
                show_x_ray: self.show_x_ray.unwrap_or(settings.show_x_ray),
                show_assists: self.show_assists.unwrap_or(settings.show_assists),
                show_only_death_notices: self
                    .show_only_death_notices
                    .unwrap_or(settings.show_only_death_notices),
                players_options: Vec::new(),
                cameras: Vec::new(),
                record_audio: self.record_audio.unwrap_or(settings.record_audio),
                player_cameras: focus_player.into_iter().collect(),
                player_voices_enabled: self
                    .player_voices
                    .unwrap_or(settings.player_voices_enabled),
                death_notices_duration: self
                    .death_notices_duration
                    .unwrap_or(settings.death_notices_duration),
                cfg: self.cfg.clone(),
            }];
        }

        Ok(payload)
    }

    /// Formats a `Video`'s status cell for `csdm video list`.
    pub fn video_status_cell(video: &Video) -> TableCell {
        match video.status {
            VideoStatus::Pending => TableCell::styled("Pending", TextStyle::Dim),
            VideoStatus::Recording => TableCell::styled("Recording", TextStyle::Cyan),
            VideoStatus::MovingFiles => TableCell::styled("Moving files", TextStyle::Cyan),
            VideoStatus::Converting => TableCell::styled(
                format!(
                    "Converting {}/{}",
                    video.current_sequence_position.unwrap_or(0),
                    video.sequences.len()
                ),
                TextStyle::Cyan,
            ),
            VideoStatus::Concatenating => TableCell::styled("Concatenating", TextStyle::Cyan),
            VideoStatus::Success => TableCell::styled("Done", TextStyle::Green),
            VideoStatus::Error => TableCell::styled("Failed", TextStyle::Red),
        }
    }

    /// Renders `csdm video list [--json]` output.
    pub fn render_queue_list(
        state: &VideoQueueState,
        is_json_output: bool,
        output: &mut Output,
    ) -> Result<(), CliError> {
        if is_json_output {
            let json_out = VideoQueueJsonOutput {
                is_paused: state.is_paused,
                videos: state
                    .videos
                    .iter()
                    .map(|video| VideoQueueJsonItem {
                        id: video.id.clone(),
                        date: video.date.clone(),
                        status: video.status,
                        demo_path: video.demo_path.clone(),
                        output_folder_path: video.output_folder_path.clone(),
                        sequence_count: video.sequences.len(),
                    })
                    .collect(),
            };
            output.json(&json_out)?;
            return Ok(());
        }

        output.print(&format!(
            "The queue is {}",
            if state.is_paused { "paused" } else { "running" }
        ));
        if state.videos.is_empty() {
            output.print("No videos in the queue");
            return Ok(());
        }

        output.print("");
        let rows: Vec<Vec<TableCell>> = state
            .videos
            .iter()
            .map(|video| {
                let demo_name = Path::new(&video.demo_path)
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or(&video.demo_path)
                    .to_string();
                vec![
                    TableCell::plain(video.id.clone()),
                    Self::video_status_cell(video),
                    TableCell::plain(format_iso_date(&video.date)),
                    TableCell::plain(video.sequences.len().to_string()),
                    TableCell::plain(demo_name),
                ]
            })
            .collect();
        output.table(&["ID", "STATUS", "ADDED", "SEQUENCES", "DEMO"], &rows);
        Ok(())
    }

    /// Processes a single `VideoUpdated` push event during `waitForVideoGeneration`.
    /// Returns `Some(true)` on success completion, `Some(false)` on error completion, or `None` if still running.
    pub fn handle_video_update(
        updated_video: &Video,
        target_video_id: &str,
        elapsed_ms: u64,
        last_printed_progress: &mut String,
        output: &mut Output,
    ) -> Option<bool> {
        if updated_video.id != target_video_id {
            return None;
        }

        let seq_tag = updated_video
            .current_sequence
            .map(|n| n.to_string())
            .unwrap_or_default();
        let progress_key = format!("{:?}:{seq_tag}", updated_video.status);
        if &progress_key == last_printed_progress {
            return None;
        }
        *last_printed_progress = progress_key;

        let seq_count = updated_video.sequences.len();
        match updated_video.status {
            VideoStatus::Recording => {
                let word = if seq_count == 1 {
                    "sequence"
                } else {
                    "sequences"
                };
                output.progress(&format!("Recording {seq_count} {word}..."));
                None
            }
            VideoStatus::MovingFiles => {
                output.progress("Moving files...");
                None
            }
            VideoStatus::Converting => {
                output.progress(&format!(
                    "Converting sequence #{} ({}/{seq_count})...",
                    updated_video.current_sequence.unwrap_or(0),
                    updated_video.current_sequence_position.unwrap_or(0)
                ));
                None
            }
            VideoStatus::Concatenating => {
                output.progress("Concatenating sequences...");
                None
            }
            VideoStatus::Success => {
                output.clear_progress();
                output.success(&format!(
                    "Video generated in {} ({})",
                    output.format_path(&updated_video.output_folder_path),
                    format_duration(elapsed_ms)
                ));
                Some(true)
            }
            VideoStatus::Error => {
                let mut lines = vec!["Error while generating the video".to_string()];
                if let Some(code) = updated_video.error_code {
                    lines.push(get_error_code_message_from_u32(code));
                }
                if !updated_video.output.is_empty() {
                    lines.push(updated_video.output.clone());
                }
                output.clear_progress();
                output.error(&lines.join("\n"));
                Some(false)
            }
            VideoStatus::Pending => None,
        }
    }
}

fn resolve_absolute_path(path: &str) -> String {
    let p = Path::new(path);
    if p.is_absolute() {
        path.to_string()
    } else {
        std::env::current_dir()
            .map(|cwd| cwd.join(p).to_string_lossy().to_string())
            .unwrap_or_else(|_| path.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_tick_range_and_negatable_video_options() {
        let mut cmd = VideoCommand::new(vec![
            "match.dem".into(),
            "1000".into(),
            "5000".into(),
            "--width".into(),
            "1920".into(),
            "--height".into(),
            "1080".into(),
            "--framerate".into(),
            "60".into(),
            "--no-show-x-ray".into(),
            "--true-view".into(),
            "--ffmpeg-crf".into(),
            "18".into(),
            "--ffmpeg-video-container".into(),
            "mp4".into(),
        ]);
        let mut out = Output::buffered(false, 80);
        assert_eq!(
            cmd.parse_args(&mut out, false).unwrap(),
            VideoParsedAction::Generate
        );
        assert_eq!(cmd.start_tick, 1000);
        assert_eq!(cmd.end_tick, 5000);
        assert_eq!(cmd.width, Some(1920));
        assert_eq!(cmd.height, Some(1080));
        assert_eq!(cmd.framerate, Some(60));
        assert_eq!(cmd.show_x_ray, Some(false));
        assert_eq!(cmd.true_view, Some(true));
        assert_eq!(cmd.ffmpeg_crf, Some(18));
        assert_eq!(cmd.ffmpeg_video_container, Some(VideoContainer::Mp4));
    }

    #[test]
    fn parses_player_mode_and_validates_required_options() {
        let mut cmd = VideoCommand::new(vec![
            "match.dem".into(),
            "--mode".into(),
            "player".into(),
            "--steamids".into(),
            "76561198000000000, 76561198000000001".into(),
            "--event".into(),
            "kills".into(),
            "--perspective".into(),
            "enemy".into(),
            "--rounds".into(),
            "1,5,12".into(),
            "--start-seconds-before".into(),
            "3".into(),
            "--end-seconds-after".into(),
            "1.5".into(),
        ]);
        let mut out = Output::buffered(false, 80);
        assert_eq!(
            cmd.parse_args(&mut out, false).unwrap(),
            VideoParsedAction::Generate
        );
        assert_eq!(cmd.mode, Some(VideoMode::Player));
        assert_eq!(
            cmd.steam_ids,
            vec!["76561198000000000", "76561198000000001"]
        );
        assert_eq!(cmd.event, Some(PlayerSequenceEvent::Kills));
        assert_eq!(cmd.perspective, Perspective::Enemy);
        assert_eq!(cmd.rounds, vec![1, 5, 12]);
        assert_eq!(cmd.start_seconds_before, 3.0);
        assert_eq!(cmd.end_seconds_after, 1.5);

        let mut missing_event = VideoCommand::new(vec![
            "match.dem".into(),
            "--mode".into(),
            "player".into(),
            "--steamids".into(),
            "76561198000000000".into(),
        ]);
        let err = missing_event.parse_args(&mut out, false).unwrap_err();
        assert_eq!(err.to_string(), "The --event option is required for player mode");
    }

    #[test]
    fn parses_queue_subcommands_and_rejects_json_on_pause() {
        let mut list_cmd = VideoCommand::new(vec!["list".into(), "--json".into()]);
        let mut out = Output::buffered(false, 80);
        assert_eq!(
            list_cmd.parse_args(&mut out, false).unwrap(),
            VideoParsedAction::Queue {
                sub_command: QueueSubCommand::List,
                json: true,
            }
        );

        let mut pause_json = VideoCommand::new(vec!["pause".into(), "--json".into()]);
        let err = pause_json.parse_args(&mut out, false).unwrap_err();
        assert_eq!(
            err.to_string(),
            "The --json option is available only with \"list\""
        );
    }

    #[test]
    fn strips_jsonc_comments_without_corrupting_strings() {
        let input = r##"
        # leading hash comment
        {
          // line comment
          "demoPath": "C://demos/test.dem",
          /* block
             comment */
          "outputFileName": "clip#1"
        }
        "##;
        let stripped = strip_jsonc_comments(input);
        let parsed: serde_json::Value = serde_json::from_str(&stripped).unwrap();
        assert_eq!(parsed["demoPath"], "C://demos/test.dem");
        assert_eq!(parsed["outputFileName"], "clip#1");
    }

    #[test]
    fn validates_tick_and_dimension_bounds() {
        let mut out = Output::buffered(false, 80);
        let mut bad_ticks =
            VideoCommand::new(vec!["a.dem".into(), "500".into(), "500".into()]);
        assert_eq!(
            bad_ticks.parse_args(&mut out, false).unwrap_err().to_string(),
            "End tick must be greater than start tick"
        );

        let mut bad_width = VideoCommand::new(vec![
            "a.dem".into(),
            "100".into(),
            "200".into(),
            "--width".into(),
            "640".into(),
        ]);
        assert_eq!(
            bad_width.parse_args(&mut out, false).unwrap_err().to_string(),
            "Width must be at least 800"
        );

        let mut bad_crf = VideoCommand::new(vec![
            "a.dem".into(),
            "100".into(),
            "200".into(),
            "--ffmpeg-crf".into(),
            "60".into(),
        ]);
        assert_eq!(
            bad_crf.parse_args(&mut out, false).unwrap_err().to_string(),
            "FFmpeg CRF must be between 0 and 51"
        );
    }
}
