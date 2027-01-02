// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/video/generation/move-hlae-files-to-output-folder.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/video/generation/move-startmovie-files-to-output-folder.ts

//! Post-recording file movers for HLAE `takeXXXX` and Counter-Strike `startmovie` captures.

use super::super::super::filesystem::{GlobOptions, glob, move_files, move_path};
use super::super::super::types::{Game, Sequence};
use super::super::errors::VideoError;
use super::raw_files::{get_hlae_take_folder_path, get_start_movie_raw_files};
use super::sequence_paths::{get_sequence_name, get_sequence_output_folder_path};
use std::fs;
use std::path::Path;

/// Moves raw files captured by HLAE out of `takeXXXX` (and `defaultNormal/` for CS:GO)
/// directly into `<outputFolderPath>/<number>-sequence`.
pub fn move_hlae_raw_files_to_output_folder(
    sequences: &[Sequence],
    output_folder_path: &Path,
    game: Game,
) -> Result<(), VideoError> {
    let is_csgo = game == Game::Csgo;
    for sequence in sequences {
        let sequence_output_folder_path =
            get_sequence_output_folder_path(sequence, output_folder_path);
        let take_folder_path = get_hlae_take_folder_path(&sequence_output_folder_path)?;

        let pattern = if is_csgo { "defaultNormal/*" } else { "*" };
        let mut files = glob(
            &[pattern],
            &GlobOptions {
                cwd: take_folder_path.clone(),
                absolute: true,
                only_files: true,
                only_directories: false,
                deep: if is_csgo { Some(2) } else { Some(1) },
                follow_symbolic_links: true,
            },
        )?;

        if is_csgo {
            let audio_wav = take_folder_path.join("audio.wav");
            if audio_wav.exists() {
                files.push(audio_wav);
            }
        }

        move_files(&files, &sequence_output_folder_path)?;
    }
    Ok(())
}

/// Moves `startmovie` `.tga` frames and `.wav` audio from the Counter-Strike recording folder
/// into `<outputFolderPath>/<sequenceName>`.
pub fn move_start_movie_files_to_output_folder(
    sequences: &[Sequence],
    output_folder_path: &Path,
    game: Game,
    recording_folder_path: &Path,
) -> Result<(), VideoError> {
    for sequence in sequences {
        let sequence_name = get_sequence_name(sequence);
        let raw_files = get_start_movie_raw_files(sequence, game, recording_folder_path)?;

        let destination_path = output_folder_path.join(&sequence_name);
        fs::create_dir_all(&destination_path)?;

        move_files(&raw_files.tga_files, &destination_path)?;
        if let Some(wav_path) = raw_files.wav_file_path {
            move_path(
                &wav_path,
                &destination_path.join(format!("{sequence_name}.wav")),
                true,
            )?;
        }
    }
    Ok(())
}
