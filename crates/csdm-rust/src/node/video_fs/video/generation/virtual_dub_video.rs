// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/video/generation/generate-video-with-virtual-dub.ts

//! VirtualDub `csdm.jobs` Sylia script generator and process runner.

use super::super::super::os::IS_X64;
use super::super::super::types::{
    AbortSignal, Game, RecordingOutput, RecordingSystem, Sequence, VideoContainer,
};
use super::super::errors::VideoError;
use super::super::virtual_dub::{get_virtual_dub_executable_path, get_virtual_dub_folder_path};
use super::raw_files::{GetSequenceRawFilesOptions, get_sequence_raw_files};
use super::sequence_paths::get_sequence_output_file_path;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Filename written inside the VirtualDub installation directory.
pub const VIRTUAL_DUB_SCRIPT_FILENAME: &str = "csdm.jobs";

/// Settings for VirtualDub AVI generation.
#[derive(Debug, Clone)]
pub struct GenerateVideoWithVirtualDubSettings {
    pub recording_system: RecordingSystem,
    pub game: Game,
    pub output_folder_path: PathBuf,
    pub recording_folder_path: Option<PathBuf>,
    pub framerate: u32,
    pub sequence: Sequence,
    pub record_audio: bool,
}

/// Escapes `/` and `\` to `\\` as required by VirtualDub Sylia scripts.
///
/// Example: `C:\Users\username\Desktop` -> `C:\\Users\\username\\Desktop`.
pub fn sanitize_virtual_dub_path(path: &str) -> String {
    let mut out = String::with_capacity(path.len() + 8);
    for ch in path.chars() {
        if ch == '/' || ch == '\\' {
            out.push_str("\\\\");
        } else {
            out.push(ch);
        }
    }
    out
}

/// Generates the exact VirtualDub `csdm.jobs` Sylia script for combining TGA frames + optional WAV into AVI.
pub fn generate_virtual_dub_script(
    framerate: u32,
    first_tga_file_path: &str,
    wav_file_path: Option<&str>,
    tga_files_count: usize,
    video_file_path: &str,
) -> String {
    let audio_line = match wav_file_path {
        Some(wav) => format!("VirtualDub.audio.SetSource(\"{wav}\", \"\");"),
        None => String::new(),
    };

    format!(
        "\n      VirtualDub.Open(\"{first_tga_file_path}\",\"\",0);\n  \
{audio_line}\n  \
VirtualDub.audio.SetMode(0);\n  \
VirtualDub.audio.SetInterleave(1, 500, 1, 0, 0);\n  \
VirtualDub.audio.SetClipMode(1, 1);\n  \
VirtualDub.audio.SetEditMode(1);\n  \
VirtualDub.audio.SetConversion(0, 0, 0, 0, 0);\n  \
VirtualDub.audio.SetVolume();\n  \
VirtualDub.audio.SetCompression();\n  \
VirtualDub.audio.EnableFilterGraph(0);\n  \
VirtualDub.video.SetInputFormat(0);\n  \
VirtualDub.video.SetOutputFormat(7);\n  \
VirtualDub.video.SetMode(3);\n  \
VirtualDub.video.SetSmartRendering(0);\n  \
VirtualDub.video.SetPreserveEmptyFrames(0);\n  \
VirtualDub.video.SetFrameRate2({framerate}, 1, 1);\n  \
VirtualDub.video.SetIVTC(0, 0, 0, 0);\n  \
VirtualDub.video.SetCompression();\n  \
VirtualDub.video.filters.Clear();\n  \
VirtualDub.audio.filters.Clear();\n  \
VirtualDub.subset.Clear();\n  \
VirtualDub.subset.AddRange(0, {tga_files_count});\n  \
VirtualDub.video.SetRange();\n  \
VirtualDub.project.ClearTextInfo();\n  \
VirtualDub.SaveAVI(\"{video_file_path}\");\n  \
VirtualDub.audio.SetSource(1);\n  \
VirtualDub.Close();\n  "
    )
}

/// Formats the exact VirtualDub CLI invocation (`"<exe>" /s csdm.jobs /x`).
pub fn build_virtual_dub_command_line(executable_path: &Path) -> String {
    format!(
        "\"{}\" /s {} /x",
        executable_path.to_string_lossy(),
        VIRTUAL_DUB_SCRIPT_FILENAME
    )
}

/// Writes `csdm.jobs` inside `<appFolder>/virtualdub` from discovered raw files.
pub fn write_virtual_dub_script(
    settings: &GenerateVideoWithVirtualDubSettings,
    app_folder_path: &Path,
) -> Result<PathBuf, VideoError> {
    let raw_files = get_sequence_raw_files(&GetSequenceRawFilesOptions {
        recording_system: settings.recording_system,
        recording_output: RecordingOutput::ImagesAndVideo,
        sequence: &settings.sequence,
        game: settings.game,
        output_folder_path: &settings.output_folder_path,
        recording_folder_path: settings.recording_folder_path.as_deref(),
        video_container: VideoContainer::Avi,
        record_audio: settings.record_audio,
    })?;

    let first_tga = raw_files
        .tga_files
        .first()
        .ok_or(VideoError::RawFilesNotFound)?;
    let output_file_path = sanitize_virtual_dub_path(
        &get_sequence_output_file_path(
            &settings.output_folder_path,
            &settings.sequence,
            VideoContainer::Avi,
        )
        .to_string_lossy(),
    );

    let sanitized_wav = raw_files
        .wav_file_path
        .as_deref()
        .filter(|p| settings.record_audio && p.exists())
        .map(|p| sanitize_virtual_dub_path(&p.to_string_lossy()));

    let script = generate_virtual_dub_script(
        settings.framerate,
        &sanitize_virtual_dub_path(&first_tga.to_string_lossy()),
        sanitized_wav.as_deref(),
        raw_files.tga_files.len(),
        &output_file_path,
    );

    let vdub_folder = get_virtual_dub_folder_path(app_folder_path);
    fs::create_dir_all(&vdub_folder)?;
    let script_path = vdub_folder.join(VIRTUAL_DUB_SCRIPT_FILENAME);
    fs::write(&script_path, script)?;
    Ok(script_path)
}

/// Runs VirtualDub on `csdm.jobs` and exits on completion (`/s csdm.jobs /x`).
pub fn execute_virtual_dub(
    app_folder_path: &Path,
    signal: &AbortSignal,
) -> Result<(), VideoError> {
    if signal.is_aborted() {
        return Err(VideoError::Aborted);
    }

    let executable_path = get_virtual_dub_executable_path(app_folder_path, IS_X64);
    let vdub_folder = get_virtual_dub_folder_path(app_folder_path);

    let mut cmd = Command::new(&executable_path);
    cmd.args(["/s", VIRTUAL_DUB_SCRIPT_FILENAME, "/x"])
        .current_dir(&vdub_folder);
    #[cfg(target_os = "windows")]
    cmd.creation_flags(CREATE_NO_WINDOW);

    let status = cmd.status().map_err(|_| VideoError::VirtualDubError)?;
    if signal.is_aborted() {
        return Err(VideoError::Aborted);
    }
    if status.success() {
        Ok(())
    } else {
        Err(VideoError::VirtualDubError)
    }
}

/// Ensures output directory exists, writes `csdm.jobs`, and executes VirtualDub.
pub fn generate_video_with_virtual_dub(
    settings: &GenerateVideoWithVirtualDubSettings,
    app_folder_path: &Path,
    signal: &AbortSignal,
) -> Result<PathBuf, VideoError> {
    fs::create_dir_all(&settings.output_folder_path)?;
    write_virtual_dub_script(settings, app_folder_path)?;
    execute_virtual_dub(app_folder_path, signal)?;
    Ok(get_sequence_output_file_path(
        &settings.output_folder_path,
        &settings.sequence,
        VideoContainer::Avi,
    ))
}
