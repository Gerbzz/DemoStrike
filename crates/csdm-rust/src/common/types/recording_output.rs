// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/recording-output.ts
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RecordingOutput {
    #[serde(rename = "images")]
    Images,
    #[serde(rename = "images-and-video")]
    ImagesAndVideo,
    #[serde(rename = "video")]
    Video,
}

impl RecordingOutput {
    pub const ALL: &'static [Self] = &[Self::Images, Self::ImagesAndVideo, Self::Video];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Images => "images",
            Self::ImagesAndVideo => "images-and-video",
            Self::Video => "video",
        }
    }

    pub fn from_str_value(value: &str) -> Option<Self> {
        match value {
            "images" => Some(Self::Images),
            "images-and-video" => Some(Self::ImagesAndVideo),
            "video" => Some(Self::Video),
            _ => None,
        }
    }
}

pub fn is_valid_recording_output(value: &str) -> bool {
    RecordingOutput::from_str_value(value).is_some()
}
