//! Pure-Rust port of `src/ui/styles/` plus DemoStrike's neutral dark & Strike Orange tokens.
//!
//! Covers:
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/styles/get-player-color-border-class-name.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/styles/get-team-color.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/styles/get-team-score-class-name.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/styles/tw.ts

use serde::{Deserialize, Serialize};

use super::types::{PlayerColor, TeamNumber};

// ---------------------------------------------------------------------------
// DemoStrike Theme Tokens (Spotify neutral dark surfaces + PWDS Strike Orange)
// ---------------------------------------------------------------------------

/// Deepest outer frame / shell void surface (`#000000`).
pub const SURFACE_VOID: &str = "#000000";
/// Primary workspace base surface (`#121212`).
pub const SURFACE_BASE: &str = "#121212";
/// Elevated card / panel / sidebar surface (`#181818`).
pub const SURFACE_ELEVATED: &str = "#181818";
/// Hovered row / control highlight surface (`#242424`).
pub const SURFACE_HIGHLIGHT: &str = "#242424";
/// Active / pressed / selected surface (`#282828`).
pub const SURFACE_PRESSED: &str = "#282828";
/// Primary brand accent: PWDS Strike Orange (`#F97316`).
pub const ACCENT_STRIKE_ORANGE: &str = "#F97316";

// Upstream semantic / CS colors from `src/ui/styles/variables.css`.
pub const COLOR_WHITE: &str = "#ffffff";
pub const COLOR_BLACK: &str = "#000000";
pub const COLOR_CT: &str = "#378ef0";
pub const COLOR_TERRO: &str = "#f29423";
pub const COLOR_VAC_BAN: &str = "#d7373f";
pub const COLOR_GAME_BAN: &str = "#bd640d";
pub const COLOR_COMMUNITY_BAN: &str = "#6d28d9";
pub const COLOR_BOMBSITE_A: &str = "#e34850";
pub const COLOR_BOMBSITE_B: &str = "#2680eb";
pub const FONT_SANS: &str = "Inter var, system-ui";

/// Complete theme token table combining Spotify neutral dark surfaces, PWDS Strike Orange,
/// and upstream semantic colors, spacing, radius, and typography scales.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DemoStrikeThemeTokens {
    pub surface_void: String,
    pub surface_base: String,
    pub surface_elevated: String,
    pub surface_highlight: String,
    pub surface_pressed: String,
    pub accent_strike_orange: String,
    pub color_ct: String,
    pub color_terro: String,
    pub color_vac_ban: String,
    pub color_game_ban: String,
    pub color_community_ban: String,
    pub color_bombsite_a: String,
    pub color_bombsite_b: String,
    pub font_sans: String,
    pub spacing_scale_px: Vec<u16>,
    pub radius_scale_px: Vec<u16>,
    pub title_bar_height_px: u16,
    pub duration_fast_ms: u16,
    pub duration_normal_ms: u16,
}

impl DemoStrikeThemeTokens {
    /// Returns the canonical DemoStrike dark theme token set.
    pub fn spotify_dark_strike_orange() -> Self {
        Self {
            surface_void: SURFACE_VOID.to_string(),
            surface_base: SURFACE_BASE.to_string(),
            surface_elevated: SURFACE_ELEVATED.to_string(),
            surface_highlight: SURFACE_HIGHLIGHT.to_string(),
            surface_pressed: SURFACE_PRESSED.to_string(),
            accent_strike_orange: ACCENT_STRIKE_ORANGE.to_string(),
            color_ct: COLOR_CT.to_string(),
            color_terro: COLOR_TERRO.to_string(),
            color_vac_ban: COLOR_VAC_BAN.to_string(),
            color_game_ban: COLOR_GAME_BAN.to_string(),
            color_community_ban: COLOR_COMMUNITY_BAN.to_string(),
            color_bombsite_a: COLOR_BOMBSITE_A.to_string(),
            color_bombsite_b: COLOR_BOMBSITE_B.to_string(),
            font_sans: FONT_SANS.to_string(),
            spacing_scale_px: vec![0, 2, 4, 8, 10, 12, 16, 20, 24, 28, 30, 32, 40, 48],
            radius_scale_px: vec![0, 4, 8, 9999],
            title_bar_height_px: 32,
            duration_fast_ms: 85,
            duration_normal_ms: 300,
        }
    }

    /// Returns the ordered elevation ramp from deepest shell to pressed surface.
    pub fn neutral_surface_ramp(&self) -> [&str; 5] {
        [
            self.surface_void.as_str(),
            self.surface_base.as_str(),
            self.surface_elevated.as_str(),
            self.surface_highlight.as_str(),
            self.surface_pressed.as_str(),
        ]
    }
}

impl Default for DemoStrikeThemeTokens {
    fn default() -> Self {
        Self::spotify_dark_strike_orange()
    }
}

/// Typography token descriptor matching `variables.css` (`caption`..`title`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TypographyToken {
    pub name: &'static str,
    pub font_size_px: u16,
    pub line_height_px: u16,
    pub font_weight: u16,
}

pub const TYPOGRAPHY_TOKENS: &[TypographyToken] = &[
    TypographyToken {
        name: "caption",
        font_size_px: 12,
        line_height_px: 16,
        font_weight: 400,
    },
    TypographyToken {
        name: "body",
        font_size_px: 14,
        line_height_px: 20,
        font_weight: 400,
    },
    TypographyToken {
        name: "body-strong",
        font_size_px: 14,
        line_height_px: 20,
        font_weight: 600,
    },
    TypographyToken {
        name: "subtitle",
        font_size_px: 20,
        line_height_px: 28,
        font_weight: 600,
    },
    TypographyToken {
        name: "title",
        font_size_px: 28,
        line_height_px: 36,
        font_weight: 600,
    },
];

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/styles/tw.ts
/// Marks a static class string as Tailwind classes (identity helper mirroring `tw`).
pub const fn tw(classes: &str) -> &str {
    classes
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/styles/get-player-color-border-class-name.ts
/// Returns the Tailwind border class matching a Counter-Strike player color.
pub const fn get_player_color_border_class_name(color: Option<PlayerColor>) -> Option<&'static str> {
    match color {
        None => None,
        Some(PlayerColor::Grey) => Some(tw("border border-cs-gray")),
        Some(PlayerColor::Yellow) => Some(tw("border border-cs-yellow")),
        Some(PlayerColor::Purple) => Some(tw("border border-cs-purple")),
        Some(PlayerColor::Green) => Some(tw("border border-cs-green")),
        Some(PlayerColor::Blue) => Some(tw("border border-cs-blue")),
        Some(PlayerColor::Orange) => Some(tw("border border-cs-orange")),
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/styles/get-team-color.ts
/// Returns hex color string for a team side (`CT` -> `#378ef0`, otherwise `#f29423`).
pub const fn get_team_color(team_number: TeamNumber) -> &'static str {
    match team_number {
        TeamNumber::CounterTerrorist => COLOR_CT,
        _ => COLOR_TERRO,
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/styles/get-team-score-class-name.ts
/// Returns Tailwind text color class comparing a team's score against the opponent's.
pub const fn get_team_score_class_name(score: i32, opposite_score: i32) -> &'static str {
    if score == opposite_score {
        "text-blue-400"
    } else if score > opposite_score {
        "text-green-400"
    } else {
        "text-red-400"
    }
}
