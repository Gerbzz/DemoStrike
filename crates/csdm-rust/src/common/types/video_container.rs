// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/video-container.ts
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum VideoContainer {
    #[serde(rename = "avi")]
    AVI,
    #[serde(rename = "mp4")]
    MP4,
    #[serde(rename = "mkv")]
    MKV,
    #[serde(rename = "mov")]
    MOV,
}

impl VideoContainer {
    pub const ALL: &'static [Self] = &[Self::AVI, Self::MP4, Self::MKV, Self::MOV];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::AVI => "avi",
            Self::MP4 => "mp4",
            Self::MKV => "mkv",
            Self::MOV => "mov",
        }
    }

    pub fn from_str_value(value: &str) -> Option<Self> {
        match value {
            "avi" => Some(Self::AVI),
            "mp4" => Some(Self::MP4),
            "mkv" => Some(Self::MKV),
            "mov" => Some(Self::MOV),
            _ => None,
        }
    }
}

pub fn is_valid_video_container(value: &str) -> bool {
    VideoContainer::from_str_value(value).is_some()
}
