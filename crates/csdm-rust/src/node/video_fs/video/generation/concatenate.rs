// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/video/generation/concatenate-videos-from-sequences.ts

//! FFmpeg concat demuxer playlist builder and multi-sequence video concatenator.

use super::super::super::types::{AbortSignal, Sequence, VideoContainer, sort_sequences_by_number};
use super::super::errors::VideoError;
use super::super::ffmpeg::execute_ffmpeg;
use super::sequence_paths::get_sequence_output_file_path;
use std::fs;
use std::path::{Path, PathBuf};

/// Options for concatenating per-sequence videos into a single output file.
#[derive(Debug, Clone)]
pub struct ConcatenateVideosOptions {
    pub ffmpeg_executable_path: PathBuf,
    pub sequences: Vec<Sequence>,
    pub output_folder_path: PathBuf,
    pub video_container: VideoContainer,
    pub file_name: String,
}

/// Sorts sequences by `number` and constructs the ordered sequence file paths + FFmpeg concat
/// demuxer `videos.txt` file content (`file '<path>'` per line).
pub fn build_concat_list_content(
    output_folder_path: &Path,
    sequences: &[Sequence],
    video_container: VideoContainer,
) -> (Vec<PathBuf>, String) {
    let sorted = sort_sequences_by_number(sequences);
    let video_paths: Vec<PathBuf> = sorted
        .iter()
        .map(|seq| get_sequence_output_file_path(output_folder_path, seq, video_container))
        .collect();
    let content = video_paths
        .iter()
        .map(|p| format!("file '{}'", p.to_string_lossy()))
        .collect::<Vec<_>>()
        .join("\n");
    (video_paths, content)
}

/// Builds the exact FFmpeg concat arguments:
/// `-y -f concat -safe 0 -i "<listFilePath>" -c copy "<outputFolder>/<fileName>.<container>"`.
pub fn build_concatenate_ffmpeg_args(
    list_file_path: &Path,
    output_folder_path: &Path,
    file_name: &str,
    video_container: VideoContainer,
) -> Vec<String> {
    let final_output = output_folder_path.join(format!("{file_name}.{}", video_container.as_str()));
    vec![
        "-y".to_string(),
        "-f concat".to_string(),
        "-safe 0".to_string(),
        format!("-i \"{}\"", list_file_path.to_string_lossy()),
        "-c copy".to_string(),
        format!("\"{}\"", final_output.to_string_lossy()),
    ]
}

/// Writes `<appFolder>/videos.txt`, concatenates all sequence videos with FFmpeg stream copy,
/// and removes the individual sequence video files on success.
pub fn concatenate_videos_from_sequences(
    options: &ConcatenateVideosOptions,
    app_folder_path: &Path,
    signal: &AbortSignal,
) -> Result<PathBuf, VideoError> {
    let (video_paths, list_content) = build_concat_list_content(
        &options.output_folder_path,
        &options.sequences,
        options.video_container,
    );
    fs::create_dir_all(app_folder_path)?;
    let list_file_path = app_folder_path.join("videos.txt");
    fs::write(&list_file_path, list_content)?;

    let args = build_concatenate_ffmpeg_args(
        &list_file_path,
        &options.output_folder_path,
        &options.file_name,
        options.video_container,
    );
    execute_ffmpeg(&options.ffmpeg_executable_path, &args, signal)?;

    for path in &video_paths {
        if path.exists() {
            let _ = fs::remove_file(path);
        }
    }

    Ok(options
        .output_folder_path
        .join(format!("{}.{}", options.file_name, options.video_container.as_str())))
}
