// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/encoder-software.ts
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EncoderSoftware {
    #[serde(rename = "VirtualDub")]
    VirtualDub,
    #[serde(rename = "FFmpeg")]
    FFmpeg,
}

impl EncoderSoftware {
    pub const ALL: &'static [Self] = &[Self::VirtualDub, Self::FFmpeg];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::VirtualDub => "VirtualDub",
            Self::FFmpeg => "FFmpeg",
        }
    }

    pub fn from_str_value(value: &str) -> Option<Self> {
        match value {
            "VirtualDub" => Some(Self::VirtualDub),
            "FFmpeg" => Some(Self::FFmpeg),
            _ => None,
        }
    }
}

pub fn is_valid_encoder_software(value: &str) -> bool {
    EncoderSoftware::from_str_value(value).is_some()
}
