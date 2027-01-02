// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/sequence.ts
use serde::{Deserialize, Serialize};

use super::custom_camera_focus::CustomCameraFocus;
use super::player_camera_focus::PlayerCameraFocus;
use super::sequence_player_options::SequencePlayerOptions;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Sequence {
    /// The sequence number defines the order of the sequence in the final video, not during recording.
    /// It means that a sequence can be recorded in any order, but it will be sorted by number when
    /// generating the final video.
    pub number: u32,
    pub start_tick: i64,
    pub end_tick: i64,
    #[serde(rename = "showXRay")]
    pub show_x_ray: bool,
    pub show_assists: bool,
    pub show_only_death_notices: bool,
    pub players_options: Vec<SequencePlayerOptions>,
    pub player_cameras: Vec<PlayerCameraFocus>,
    pub cameras: Vec<CustomCameraFocus>,
    pub player_voices_enabled: bool,
    pub record_audio: bool,
    /// `@platform win32` Requires HLAE.
    pub death_notices_duration: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cfg: Option<String>,
}
