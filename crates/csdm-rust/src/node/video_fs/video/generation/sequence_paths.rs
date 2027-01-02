// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/video/generation/get-sequence-name.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/video/generation/get-sequence-output-file-path.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/video/generation/get-sequence-output-folder-path.ts

//! Recording sequence naming and output file/folder path builders.

use super::super::super::types::{Sequence, VideoContainer};
use std::path::{Path, PathBuf};

/// Returns the canonical recording name for `sequence` (`"<number>-sequence"`).
pub fn get_sequence_name(sequence: &Sequence) -> String {
    format!("{}-sequence", sequence.number)
}

/// Returns `<outputFolderPath>/sequence-<number>-tick-<startTick>-to-<endTick>.<videoContainer>`.
pub fn get_sequence_output_file_path(
    output_folder_path: &Path,
    sequence: &Sequence,
    video_container: VideoContainer,
) -> PathBuf {
    output_folder_path.join(format!(
        "sequence-{}-tick-{}-to-{}.{}",
        sequence.number,
        sequence.start_tick,
        sequence.end_tick,
        video_container.as_str()
    ))
}

/// Returns `<outputFolderPath>/<number>-sequence`.
pub fn get_sequence_output_folder_path(
    sequence: &Sequence,
    output_folder_path: &Path,
) -> PathBuf {
    output_folder_path.join(get_sequence_name(sequence))
}
