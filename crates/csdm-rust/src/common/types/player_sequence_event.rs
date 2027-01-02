// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/player-sequence-event.ts
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PlayerSequenceEvent {
    #[serde(rename = "kills")]
    Kills,
    #[serde(rename = "deaths")]
    Deaths,
    #[serde(rename = "rounds")]
    Rounds,
}

impl PlayerSequenceEvent {
    pub const ALL: &'static [Self] = &[Self::Kills, Self::Deaths, Self::Rounds];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Kills => "kills",
            Self::Deaths => "deaths",
            Self::Rounds => "rounds",
        }
    }

    pub fn from_str_value(value: &str) -> Option<Self> {
        match value {
            "kills" => Some(Self::Kills),
            "deaths" => Some(Self::Deaths),
            "rounds" => Some(Self::Rounds),
            _ => None,
        }
    }
}

pub fn is_valid_player_sequence_event(value: &str) -> bool {
    PlayerSequenceEvent::from_str_value(value).is_some()
}
