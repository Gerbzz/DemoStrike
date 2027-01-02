// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/video/generation/get-sequence-raw-files.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/video/generation/delete-sequences-raw-files.ts

//! Discovery and cleanup of raw HLAE and `startmovie` TGA/WAV/video capture files.

use super::super::super::filesystem::{GlobOptions, glob};
use super::super::super::types::{Game, RecordingOutput, RecordingSystem, Sequence, VideoContainer};
use super::super::errors::VideoError;
use super::sequence_paths::{get_sequence_name, get_sequence_output_folder_path};
use std::fs;
use std::path::{Path, PathBuf};

/// Discovered raw capture artifacts for a single recording sequence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawFiles {
    pub tga_files: Vec<PathBuf>,
    pub wav_file_path: Option<PathBuf>,
    pub video_file_path: Option<PathBuf>,
}

fn assert_wav_file_exists(wav_file_path: &Path) -> Result<(), VideoError> {
    if !wav_file_path.exists() {
        return Err(VideoError::WavFileNotFound);
    }
    Ok(())
}

fn assert_path_exists(path: &Path) -> Result<(), VideoError> {
    if !path.exists() {
        return Err(VideoError::RawFilesNotFound);
    }
    Ok(())
}

fn assert_paths_not_empty(paths: &[PathBuf]) -> Result<(), VideoError> {
    if paths.is_empty() {
        return Err(VideoError::RawFilesNotFound);
    }
    Ok(())
}

/// Returns the latest `take*` directory inside `<outputFolderPath>/<number>-sequence`.
pub fn get_hlae_take_folder_path(sequence_output_folder_path: &Path) -> Result<PathBuf, VideoError> {
    let take_folders = glob(
        &["take*"],
        &GlobOptions {
            cwd: sequence_output_folder_path.to_path_buf(),
            absolute: true,
            only_files: false,
            only_directories: true,
            deep: Some(1),
            follow_symbolic_links: true,
        },
    )?;
    assert_paths_not_empty(&take_folders)?;

    let take_folder_path = take_folders
        .last()
        .cloned()
        .ok_or(VideoError::RawFilesNotFound)?;
    assert_path_exists(&take_folder_path)?;
    Ok(take_folder_path)
}

/// Options for discovering raw HLAE output files.
#[derive(Debug, Clone)]
pub struct GetHlaeRawFilesOptions<'a> {
    pub sequence: &'a Sequence,
    pub game: Game,
    pub output_folder_path: &'a Path,
    pub recording_output: RecordingOutput,
    pub video_container: VideoContainer,
    pub record_audio: bool,
}

/// Locates HLAE `takeXXXX` TGA frames, `audio.wav`, and/or `video.<container>`.
pub fn get_hlae_raw_files(options: &GetHlaeRawFilesOptions<'_>) -> Result<RawFiles, VideoError> {
    let sequence_output_folder_path =
        get_sequence_output_folder_path(options.sequence, options.output_folder_path);
    assert_path_exists(&sequence_output_folder_path)?;

    let take_folder_path = get_hlae_take_folder_path(&sequence_output_folder_path)?;
    let wav_file_path = if options.record_audio {
        let wav = take_folder_path.join("audio.wav");
        assert_wav_file_exists(&wav)?;
        Some(wav)
    } else {
        None
    };

    if options.recording_output == RecordingOutput::Video {
        let video_file_path = sequence_output_folder_path
            .join(format!("video.{}", options.video_container.as_str()));
        assert_path_exists(&video_file_path)?;
        return Ok(RawFiles {
            tga_files: Vec::new(),
            wav_file_path,
            video_file_path: Some(video_file_path),
        });
    }

    let pattern = if options.game == Game::Csgo {
        "defaultNormal/*.tga"
    } else {
        "*.tga"
    };
    let tga_files = glob(
        &[pattern],
        &GlobOptions {
            cwd: take_folder_path,
            absolute: true,
            only_files: true,
            only_directories: false,
            deep: None,
            follow_symbolic_links: true,
        },
    )?;
    assert_paths_not_empty(&tga_files)?;

    Ok(RawFiles {
        tga_files,
        wav_file_path,
        video_file_path: None,
    })
}

/// Resolves the CS2 post-Armory update WAV folder path by removing the last `csdm/` (or `csdm\`)
/// path segment from the TGA capture folder path.
pub fn resolve_cs2_startmovie_wav_folder(raw_files_folder_path: &str) -> String {
    let unix_needle = "csdm/";
    let win_needle = "csdm\\";
    let last_unix = raw_files_folder_path.rfind(unix_needle);
    let last_win = raw_files_folder_path.rfind(win_needle);

    let cut = match (last_unix, last_win) {
        (Some(u), Some(w)) => {
            if u >= w {
                Some((u, unix_needle.len()))
            } else {
                Some((w, win_needle.len()))
            }
        }
        (Some(u), None) => Some((u, unix_needle.len())),
        (None, Some(w)) => Some((w, win_needle.len())),
        (None, None) => None,
    };

    if let Some((idx, len)) = cut {
        let mut out = String::with_capacity(raw_files_folder_path.len() - len);
        out.push_str(&raw_files_folder_path[..idx]);
        out.push_str(&raw_files_folder_path[idx + len..]);
        out
    } else {
        raw_files_folder_path.to_string()
    }
}

/// Locates Counter-Strike `startmovie` TGA frames and WAV audio inside `recording_folder_path`.
pub fn get_start_movie_raw_files(
    sequence: &Sequence,
    game: Game,
    recording_folder_path: &Path,
) -> Result<RawFiles, VideoError> {
    assert_path_exists(recording_folder_path)?;
    let sequence_name = get_sequence_name(sequence);
    let pattern = format!("**/{sequence_name}*.tga");
    let tga_files = glob(
        &[&pattern],
        &GlobOptions {
            cwd: recording_folder_path.to_path_buf(),
            absolute: true,
            only_files: true,
            only_directories: false,
            deep: None,
            follow_symbolic_links: false,
        },
    )?;
    assert_paths_not_empty(&tga_files)?;

    let raw_files_folder = tga_files[0]
        .parent()
        .ok_or(VideoError::RawFilesNotFound)?;
    let raw_files_folder_str = raw_files_folder.to_string_lossy();
    let is_csgo = game == Game::Csgo;
    let wav_folder = if is_csgo {
        raw_files_folder.to_path_buf()
    } else {
        PathBuf::from(resolve_cs2_startmovie_wav_folder(&raw_files_folder_str))
    };

    let wav_name = if is_csgo {
        format!("{sequence_name}.WAV")
    } else {
        format!("{sequence_name}.wav")
    };
    let wav_file_path = wav_folder.join(wav_name);
    assert_wav_file_exists(&wav_file_path)?;

    Ok(RawFiles {
        tga_files,
        wav_file_path: Some(wav_file_path),
        video_file_path: None,
    })
}

/// Options for unified raw file discovery (`HLAE` or `CounterStrike`).
#[derive(Debug, Clone)]
pub struct GetSequenceRawFilesOptions<'a> {
    pub recording_system: RecordingSystem,
    pub recording_output: RecordingOutput,
    pub sequence: &'a Sequence,
    pub game: Game,
    pub output_folder_path: &'a Path,
    pub recording_folder_path: Option<&'a Path>,
    pub video_container: VideoContainer,
    pub record_audio: bool,
}

/// Discovers raw files for either HLAE or Counter-Strike `startmovie`.
pub fn get_sequence_raw_files(
    options: &GetSequenceRawFilesOptions<'_>,
) -> Result<RawFiles, VideoError> {
    if options.recording_system == RecordingSystem::Hlae {
        return get_hlae_raw_files(&GetHlaeRawFilesOptions {
            sequence: options.sequence,
            game: options.game,
            output_folder_path: options.output_folder_path,
            recording_output: options.recording_output,
            video_container: options.video_container,
            record_audio: options.record_audio,
        });
    }

    let rec_dir = options
        .recording_folder_path
        .ok_or(VideoError::RawFilesNotFound)?;
    get_start_movie_raw_files(options.sequence, options.game, rec_dir)
}

fn remove_path_if_exists(path: &Path) -> Result<(), VideoError> {
    if !path.exists() {
        return Ok(());
    }
    if path.is_dir() {
        fs::remove_dir_all(path)?;
    } else {
        fs::remove_file(path)?;
    }
    Ok(())
}

/// Deletes HLAE raw capture artifacts for one sequence.
pub fn delete_hlae_raw_files(
    sequence_name: &str,
    output_folder_path: &Path,
    recording_output: RecordingOutput,
) -> Result<(), VideoError> {
    let sequence_raw_files_folder_path = output_folder_path.join(sequence_name);
    if recording_output == RecordingOutput::Video {
        return remove_path_if_exists(&sequence_raw_files_folder_path);
    }

    let take_folders = glob(
        &["take*"],
        &GlobOptions {
            cwd: sequence_raw_files_folder_path,
            absolute: true,
            only_files: false,
            only_directories: true,
            deep: Some(1),
            follow_symbolic_links: true,
        },
    )?;

    for folder in take_folders {
        remove_path_if_exists(&folder)?;
    }
    Ok(())
}

/// Deletes CS2 `startmovie` capture folders (`game/csgo/movie` and `game/csgo/csdm/movie`).
pub fn delete_cs2_raw_files(csgo_folder_path: &Path) -> Result<(), VideoError> {
    let csgo_movie = csgo_folder_path.join("game").join("csgo").join("movie");
    let plugin_movie = csgo_folder_path
        .join("game")
        .join("csgo")
        .join("csdm")
        .join("movie");
    remove_path_if_exists(&plugin_movie)?;
    remove_path_if_exists(&csgo_movie)?;
    Ok(())
}

/// Deletes CS:GO `startmovie` `.tga` files and `<sequenceName>.WAV` inside `<csgoFolder>/csgo`.
pub fn delete_csgo_raw_files(
    csgo_folder_path: &Path,
    sequence_name: &str,
) -> Result<(), VideoError> {
    let raw_files_folder = csgo_folder_path.join("csgo");
    let tga_files = glob(
        &["*.tga"],
        &GlobOptions {
            cwd: raw_files_folder.clone(),
            absolute: true,
            only_files: true,
            only_directories: false,
            deep: Some(1),
            follow_symbolic_links: false,
        },
    )?;
    for file in tga_files {
        remove_path_if_exists(&file)?;
    }
    remove_path_if_exists(&raw_files_folder.join(format!("{sequence_name}.WAV")))?;
    Ok(())
}

/// Deletes `startmovie` raw files for CS:GO or CS2.
pub fn delete_start_movie_raw_files(
    sequence_name: &str,
    game: Game,
    csgo_folder_path: &Path,
) -> Result<(), VideoError> {
    if game == Game::Csgo {
        delete_csgo_raw_files(csgo_folder_path, sequence_name)
    } else {
        delete_cs2_raw_files(csgo_folder_path)
    }
}

/// Parameters for `delete_sequences_raw_files`.
#[derive(Debug, Clone)]
pub struct DeleteSequencesRawFilesParams<'a> {
    pub sequences: &'a [Sequence],
    pub game: Game,
    pub recording_system: RecordingSystem,
    pub output_folder_path: &'a Path,
    pub csgo_folder_path: Option<&'a Path>,
    pub recording_output: RecordingOutput,
}

/// Cleans up raw capture files across all sequences for either HLAE or `startmovie`.
pub fn delete_sequences_raw_files(
    params: &DeleteSequencesRawFilesParams<'_>,
) -> Result<(), VideoError> {
    for sequence in params.sequences {
        let sequence_name = get_sequence_name(sequence);
        if params.recording_system == RecordingSystem::Hlae {
            delete_hlae_raw_files(
                &sequence_name,
                params.output_folder_path,
                params.recording_output,
            )?;
        } else if let Some(csgo_folder) = params.csgo_folder_path {
            delete_start_movie_raw_files(&sequence_name, params.game, csgo_folder)?;
        }
    }
    Ok(())
}
