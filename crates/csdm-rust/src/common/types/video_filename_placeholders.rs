// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/video-filename-placeholders.ts
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum VideoFilenamePlaceholder {
    #[serde(rename = "{map}")]
    Map,
    #[serde(rename = "{checksum}")]
    Checksum,
    #[serde(rename = "{game}")]
    Game,
    #[serde(rename = "{date}")]
    Date,
    #[serde(rename = "{time}")]
    Time,
    #[serde(rename = "{encoder}")]
    Encoder,
    #[serde(rename = "{resolution}")]
    Resolution,
    #[serde(rename = "{framerate}")]
    Framerate,
}

impl VideoFilenamePlaceholder {
    pub const ALL: &'static [Self] = &[
        Self::Map,
        Self::Checksum,
        Self::Game,
        Self::Date,
        Self::Time,
        Self::Encoder,
        Self::Resolution,
        Self::Framerate,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Map => "{map}",
            Self::Checksum => "{checksum}",
            Self::Game => "{game}",
            Self::Date => "{date}",
            Self::Time => "{time}",
            Self::Encoder => "{encoder}",
            Self::Resolution => "{resolution}",
            Self::Framerate => "{framerate}",
        }
    }
}
