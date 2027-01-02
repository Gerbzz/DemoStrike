// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/video/get-output-folder-path.ts

//! Output folder resolution fallback for video generation.

use super::super::types::VideoSettings;
use std::path::{Path, PathBuf};

/// Result of resolving a video output folder, indicating whether persisted settings should be updated.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutputFolderResolution {
    pub output_folder_path: PathBuf,
    pub updated_from_demo_parent: bool,
}

/// Resolves the active video output folder from `settings`.
///
/// Mirrors `getOutputFolderPath`: when `settings.output_folder_path` is empty or does not exist
/// on disk, falls back to the parent directory of `demo_file_path` and marks
/// `updated_from_demo_parent = true` so callers can persist the fallback into settings.
pub fn resolve_output_folder_path(
    current_output_folder_path: &str,
    demo_file_path: &Path,
) -> OutputFolderResolution {
    let candidate = PathBuf::from(current_output_folder_path);
    if current_output_folder_path.is_empty() || !candidate.exists() {
        let fallback = demo_file_path
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from("."));
        OutputFolderResolution {
            output_folder_path: fallback,
            updated_from_demo_parent: true,
        }
    } else {
        OutputFolderResolution {
            output_folder_path: candidate,
            updated_from_demo_parent: false,
        }
    }
}

/// Resolves the output folder path and invokes `update_settings` if it fell back to the demo directory.
pub fn get_output_folder_path<F>(
    settings: &VideoSettings,
    demo_file_path: &Path,
    mut update_settings: F,
) -> PathBuf
where
    F: FnMut(&Path),
{
    let resolution = resolve_output_folder_path(&settings.output_folder_path, demo_file_path);
    if resolution.updated_from_demo_parent {
        update_settings(&resolution.output_folder_path);
    }
    resolution.output_folder_path
}
