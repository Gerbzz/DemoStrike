// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/perspective.ts
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Perspective {
    #[serde(rename = "player")]
    Player,
    #[serde(rename = "enemy")]
    Enemy,
}

impl Perspective {
    pub const ALL: &'static [Self] = &[Self::Player, Self::Enemy];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Player => "player",
            Self::Enemy => "enemy",
        }
    }

    pub fn from_str_value(value: &str) -> Option<Self> {
        match value {
            "player" => Some(Self::Player),
            "enemy" => Some(Self::Enemy),
            _ => None,
        }
    }
}

pub fn is_valid_perspective(value: &str) -> bool {
    Perspective::from_str_value(value).is_some()
}
