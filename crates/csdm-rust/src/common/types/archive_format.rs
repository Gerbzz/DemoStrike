// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/archive-format.ts
use serde::{Deserialize, Serialize};

/// Supported archive formats from which demos can be automatically extracted.
/// Values match the archive file extension (without the leading dot).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ArchiveFormat {
    #[serde(rename = "zip")]
    Zip,
    #[serde(rename = "gz")]
    Gz,
    #[serde(rename = "bz2")]
    Bz2,
    #[serde(rename = "zst")]
    Zst,
}

impl ArchiveFormat {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Zip => "zip",
            Self::Gz => "gz",
            Self::Bz2 => "bz2",
            Self::Zst => "zst",
        }
    }
}

pub const SUPPORTED_ARCHIVE_FORMATS: &[ArchiveFormat] = &[
    ArchiveFormat::Zip,
    ArchiveFormat::Gz,
    ArchiveFormat::Bz2,
    ArchiveFormat::Zst,
];

/// Archive formats holding a single compressed stream, unlike `.zip` which may hold several files.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SingleStreamArchiveFormat {
    #[serde(rename = "gz")]
    Gz,
    #[serde(rename = "bz2")]
    Bz2,
    #[serde(rename = "zst")]
    Zst,
}

impl SingleStreamArchiveFormat {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Gz => "gz",
            Self::Bz2 => "bz2",
            Self::Zst => "zst",
        }
    }

    pub fn from_str_value(value: &str) -> Option<Self> {
        match value {
            "gz" => Some(Self::Gz),
            "bz2" => Some(Self::Bz2),
            "zst" => Some(Self::Zst),
            _ => None,
        }
    }
}

impl From<SingleStreamArchiveFormat> for ArchiveFormat {
    fn from(value: SingleStreamArchiveFormat) -> Self {
        match value {
            SingleStreamArchiveFormat::Gz => ArchiveFormat::Gz,
            SingleStreamArchiveFormat::Bz2 => ArchiveFormat::Bz2,
            SingleStreamArchiveFormat::Zst => ArchiveFormat::Zst,
        }
    }
}

const SINGLE_STREAM_ARCHIVE_FORMATS: &[SingleStreamArchiveFormat] = &[
    SingleStreamArchiveFormat::Gz,
    SingleStreamArchiveFormat::Bz2,
    SingleStreamArchiveFormat::Zst,
];

pub fn is_single_stream_archive_format(value: &str) -> bool {
    SINGLE_STREAM_ARCHIVE_FORMATS
        .iter()
        .any(|format| format.as_str() == value)
}
