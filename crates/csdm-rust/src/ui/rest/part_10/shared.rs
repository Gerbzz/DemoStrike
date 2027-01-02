//! Port of `src/ui/settings/shared/` (2 source files).

use serde::{Deserialize, Serialize};

use super::types::SettingsError;

/// Minimum game width resolution matching upstream `GameWidthInput`.
pub const MIN_GAME_WIDTH: u32 = 800;
/// Minimum game height resolution matching upstream `GameHeightInput`.
pub const MIN_GAME_HEIGHT: u32 = 600;

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/shared/game-width-input.tsx
/// Parses a game width input string (`parseInt`), returning `None` for non-numeric values.
pub fn parse_game_width(raw: &str) -> Option<u32> {
    raw.trim().parse::<i32>().ok().filter(|&v| v > 0).map(|v| v as u32)
}

/// Validates a game width against `MIN_GAME_WIDTH`.
pub fn validate_game_width(width: i32) -> Result<u32, SettingsError> {
    if width >= MIN_GAME_WIDTH as i32 {
        Ok(width as u32)
    } else {
        Err(SettingsError::InvalidGameWidth {
            value: width,
            min: MIN_GAME_WIDTH,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameWidthInputModel {
    pub width: u32,
    pub min: u32,
}

impl GameWidthInputModel {
    pub const fn new(width: u32) -> Self {
        Self {
            width,
            min: MIN_GAME_WIDTH,
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/shared/game-height-input.tsx
/// Parses a game height input string (`parseInt`), returning `None` for non-numeric values.
pub fn parse_game_height(raw: &str) -> Option<u32> {
    raw.trim().parse::<i32>().ok().filter(|&v| v > 0).map(|v| v as u32)
}

/// Validates a game height against `MIN_GAME_HEIGHT`.
pub fn validate_game_height(height: i32) -> Result<u32, SettingsError> {
    if height >= MIN_GAME_HEIGHT as i32 {
        Ok(height as u32)
    } else {
        Err(SettingsError::InvalidGameHeight {
            value: height,
            min: MIN_GAME_HEIGHT,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameHeightInputModel {
    pub height: u32,
    pub min: u32,
}

impl GameHeightInputModel {
    pub const fn new(height: u32) -> Self {
        Self {
            height,
            min: MIN_GAME_HEIGHT,
        }
    }
}
