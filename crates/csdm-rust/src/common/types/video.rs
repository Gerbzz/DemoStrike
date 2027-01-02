// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/video.ts
use serde::{Deserialize, Serialize};

use super::counter_strike::Game;
use super::encoder_software::EncoderSoftware;
use super::external_types::{ErrorCode, FfmpegSettings};
use super::recording_output::RecordingOutput;
use super::recording_system::RecordingSystem;
use super::sequence::Sequence;
use super::video_status::VideoStatus;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Video {
    pub id: String,
    pub date: String,
    pub checksum: String,
    pub demo_path: String,
    pub map_name: String,
    pub game: Game,
    pub tickrate: f64,
    pub recording_system: RecordingSystem,
    pub recording_output: RecordingOutput,
    pub encoder_software: EncoderSoftware,
    pub framerate: u32,
    pub width: u32,
    pub height: u32,
    pub close_game_after_recording: bool,
    pub keep_raw_files_on_game_error: bool,
    pub concatenate_sequences: bool,
    pub output_file_name: String,
    pub ffmpeg_settings: FfmpegSettings,
    pub output_folder_path: String,
    pub sequences: Vec<Sequence>,
    pub output: String,
    pub status: VideoStatus,
    pub true_view: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error_code: Option<ErrorCode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub current_sequence: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub current_sequence_position: Option<u32>,
}

/// Equivalent to `Omit<Video, 'id' | 'date' | 'status' | 'output'> & { id?: string; date?: string; }`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AddVideoPayload {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
    pub checksum: String,
    pub demo_path: String,
    pub map_name: String,
    pub game: Game,
    pub tickrate: f64,
    pub recording_system: RecordingSystem,
    pub recording_output: RecordingOutput,
    pub encoder_software: EncoderSoftware,
    pub framerate: u32,
    pub width: u32,
    pub height: u32,
    pub close_game_after_recording: bool,
    pub keep_raw_files_on_game_error: bool,
    pub concatenate_sequences: bool,
    pub output_file_name: String,
    pub ffmpeg_settings: FfmpegSettings,
    pub output_folder_path: String,
    pub sequences: Vec<Sequence>,
    pub true_view: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error_code: Option<ErrorCode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub current_sequence: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub current_sequence_position: Option<u32>,
}

/// Equivalent to `Omit<Video, 'id' | 'date' | 'status' | 'output' | 'errorCode' | 'currentSequence' | 'currentSequencePosition'>`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WatchVideoSequencesPayload {
    pub checksum: String,
    pub demo_path: String,
    pub map_name: String,
    pub game: Game,
    pub tickrate: f64,
    pub recording_system: RecordingSystem,
    pub recording_output: RecordingOutput,
    pub encoder_software: EncoderSoftware,
    pub framerate: u32,
    pub width: u32,
    pub height: u32,
    pub close_game_after_recording: bool,
    pub keep_raw_files_on_game_error: bool,
    pub concatenate_sequences: bool,
    pub output_file_name: String,
    pub ffmpeg_settings: FfmpegSettings,
    pub output_folder_path: String,
    pub sequences: Vec<Sequence>,
    pub true_view: bool,
}
