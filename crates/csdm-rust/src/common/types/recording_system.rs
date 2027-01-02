// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/recording-system.ts
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RecordingSystem {
    #[serde(rename = "CS")]
    CounterStrike,
    #[serde(rename = "HLAE")]
    HLAE,
}

impl RecordingSystem {
    pub const ALL: &'static [Self] = &[Self::CounterStrike, Self::HLAE];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::CounterStrike => "CS",
            Self::HLAE => "HLAE",
        }
    }

    pub fn from_str_value(value: &str) -> Option<Self> {
        match value {
            "CS" => Some(Self::CounterStrike),
            "HLAE" => Some(Self::HLAE),
            _ => None,
        }
    }
}

pub fn is_valid_recording_system(value: &str) -> bool {
    RecordingSystem::from_str_value(value).is_some()
}
