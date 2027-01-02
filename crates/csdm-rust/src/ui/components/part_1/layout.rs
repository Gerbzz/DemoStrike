//! Layout and presentation components: action bar, avatar, card, collapse panel, content.

use serde::{Deserialize, Serialize};

use super::types::PlayerColor;

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/action-bar.tsx
/// Props for the horizontal `ActionBar` layout component.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActionBarProps {
    pub start: Option<String>,
    pub center: Option<String>,
    pub end: Option<String>,
}

/// Resolved CSS/layout state for `ActionBar`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActionBarLayout {
    pub has_center: bool,
    pub root_class_name: &'static str,
    pub start_class_name: &'static str,
    pub center_class_name: Option<&'static str>,
    pub end_class_name: &'static str,
}

pub fn resolve_action_bar_layout(props: &ActionBarProps) -> ActionBarLayout {
    let has_center = props.center.is_some();
    ActionBarLayout {
        has_center,
        root_class_name: "flex flex-wrap items-center gap-x-8 border-b border-b-gray-300 p-8",
        start_class_name: "flex flex-1 flex-wrap items-center gap-8",
        center_class_name: has_center.then_some("flex w-max items-center"),
        end_class_name: if has_center {
            "flex flex-wrap items-center gap-8 flex-1 justify-end"
        } else {
            "flex flex-wrap items-center gap-8"
        },
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/avatar.tsx
/// Props for the player `Avatar` component.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AvatarProps {
    pub avatar_url: Option<String>,
    pub player_name: Option<String>,
    pub player_color: Option<PlayerColor>,
    pub size: Option<u32>,
    pub show_name_on_hover: bool,
}

impl Default for AvatarProps {
    fn default() -> Self {
        Self {
            avatar_url: None,
            player_name: None,
            player_color: None,
            size: None,
            show_name_on_hover: true,
        }
    }
}

/// State machine tracking failed image loads for `Avatar`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AvatarState {
    pub failed_url: Option<String>,
}

impl AvatarState {
    pub fn new() -> Self {
        Self::default()
    }

    /// Mirrors `onError={() => setFailedUrl(avatarUrl)}`.
    pub fn on_error(&mut self, avatar_url: Option<&str>) {
        self.failed_url = avatar_url.map(ToOwned::to_owned);
    }

    /// Returns the effective image URL, or `None` if absent or previously failed.
    pub fn effective_src<'a>(&self, avatar_url: Option<&'a str>) -> Option<&'a str> {
        match avatar_url {
            Some(url) if !url.is_empty() && self.failed_url.as_deref() != Some(url) => Some(url),
            _ => None,
        }
    }

    pub fn resolve<'a>(&self, props: &'a AvatarProps, default_avatar_url: &'a str) -> AvatarRenderPlan<'a> {
        let src = self.effective_src(props.avatar_url.as_deref());
        let title = if props.show_name_on_hover {
            props.player_name.as_deref()
        } else {
            None
        };
        let border_class_name = get_player_color_border_class_name(props.player_color)
            .unwrap_or("border border-gray-300");
        let initials = match (src, props.player_name.as_deref()) {
            (None, Some(name)) => get_player_initials(name),
            _ => String::new(),
        };

        if !initials.is_empty() {
            let pixel_size = props.size.unwrap_or(100);
            AvatarRenderPlan::Initials {
                initials,
                pixel_size,
                font_size_px: avatar_initials_font_size(pixel_size),
                aria_label: props.player_name.as_deref(),
                title,
                border_class_name,
                fill_class_name: get_player_color_fill_class_name(props.player_color),
            }
        } else {
            AvatarRenderPlan::Image {
                src: src.unwrap_or(default_avatar_url),
                size: props.size,
                alt: props.player_name.as_deref(),
                title,
                border_class_name,
            }
        }
    }
}

/// Output render plan for `Avatar`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AvatarRenderPlan<'a> {
    Initials {
        initials: String,
        pixel_size: u32,
        font_size_px: u32,
        aria_label: Option<&'a str>,
        title: Option<&'a str>,
        border_class_name: &'static str,
        fill_class_name: &'static str,
    },
    Image {
        src: &'a str,
        size: Option<u32>,
        alt: Option<&'a str>,
        title: Option<&'a str>,
        border_class_name: &'static str,
    },
}

/// Computes font size in pixels for initials fallback (`Math.round(pixelSize * 0.4)`).
pub fn avatar_initials_font_size(pixel_size: u32) -> u32 {
    (f64::from(pixel_size) * 0.4).round() as u32
}

/// Mirrors `getPlayerColorBorderClassName`.
pub const fn get_player_color_border_class_name(color: Option<PlayerColor>) -> Option<&'static str> {
    match color {
        None => None,
        Some(PlayerColor::Grey) => Some("border border-cs-gray"),
        Some(PlayerColor::Yellow) => Some("border border-cs-yellow"),
        Some(PlayerColor::Purple) => Some("border border-cs-purple"),
        Some(PlayerColor::Green) => Some("border border-cs-green"),
        Some(PlayerColor::Blue) => Some("border border-cs-blue"),
        Some(PlayerColor::Orange) => Some("border border-cs-orange"),
    }
}

/// Mirrors `getPlayerColorFillClassName` from `avatar.tsx`.
pub const fn get_player_color_fill_class_name(color: Option<PlayerColor>) -> &'static str {
    match color {
        None => "bg-gray-200",
        Some(PlayerColor::Grey) => "bg-cs-gray/30",
        Some(PlayerColor::Yellow) => "bg-cs-yellow/30",
        Some(PlayerColor::Purple) => "bg-cs-purple/30",
        Some(PlayerColor::Green) => "bg-cs-green/30",
        Some(PlayerColor::Blue) => "bg-cs-blue/30",
        Some(PlayerColor::Orange) => "bg-cs-orange/30",
    }
}

/// Returns true if a char is a Unicode letter, combining mark (common block), or digit.
fn is_initial_word_char(c: char) -> bool {
    c.is_alphanumeric() || ('\u{0300}'..='\u{036F}').contains(&c)
}

/// Mirrors `getPlayerInitials` (e.g. `"Tapz_Silver" -> "TS"`, `"-_Elo_-" -> "EL"`).
pub fn get_player_initials(player_name: &str) -> String {
    let words: Vec<&str> = player_name
        .split(|c: char| !is_initial_word_char(c))
        .filter(|w| !w.is_empty())
        .collect();

    if words.is_empty() {
        return String::new();
    }

    let raw = if words.len() == 1 {
        take_grapheme_approx(words[0], 2)
    } else {
        let mut out = take_grapheme_approx(words[0], 1);
        out.push_str(&take_grapheme_approx(words[1], 1));
        out
    };

    raw.to_uppercase()
}

/// Takes up to `count` user-perceived characters (base scalar + following combining marks).
fn take_grapheme_approx(word: &str, count: usize) -> String {
    let mut result = String::new();
    let mut seen = 0usize;
    for ch in word.chars() {
        let is_mark = ('\u{0300}'..='\u{036F}').contains(&ch);
        if !is_mark {
            if seen == count {
                break;
            }
            seen += 1;
        } else if seen == 0 {
            continue;
        }
        result.push(ch);
    }
    result
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/card.tsx
pub const CARD_MIN_WIDTH_PX: u32 = 152;
pub const CARD_CLASS_NAME: &str =
    "flex min-w-[152px] flex-col rounded-4 border border-gray-300 bg-gray-75 p-8";

/// Props descriptor for `Card`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CardProps {
    pub children: String,
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/collapse-panel/collapse-panel.tsx
/// Props for `CollapsePanel`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CollapsePanelProps {
    pub header: String,
    pub is_enabled: bool,
}

impl Default for CollapsePanelProps {
    fn default() -> Self {
        Self {
            header: String::new(),
            is_enabled: true,
        }
    }
}

/// State machine for `CollapsePanel` visibility and animated height.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CollapsePanelState {
    pub is_enabled: bool,
    pub is_content_visible: bool,
    pub height_px: u32,
}

impl Default for CollapsePanelState {
    fn default() -> Self {
        Self {
            is_enabled: true,
            is_content_visible: false,
            height_px: 0,
        }
    }
}

impl CollapsePanelState {
    pub fn new(is_enabled: bool) -> Self {
        Self {
            is_enabled,
            is_content_visible: false,
            height_px: 0,
        }
    }

    /// Toggles panel visibility when enabled; returns whether state changed.
    pub fn toggle(&mut self, scroll_height_px: u32) -> bool {
        if !self.is_enabled {
            return false;
        }
        self.is_content_visible = !self.is_content_visible;
        self.sync_height(scroll_height_px);
        true
    }

    /// Mirrors the `useEffect` height synchronization in `collapse-panel.tsx`.
    pub fn sync_height(&mut self, scroll_height_px: u32) {
        self.height_px = if self.is_content_visible {
            scroll_height_px
        } else {
            0
        };
    }

    pub fn height_style(&self) -> String {
        format!("{}px", self.height_px)
    }

    pub fn header_class_name(&self) -> &'static str {
        if self.is_enabled {
            "flex items-center rounded-4 border border-gray-300 bg-gray-75 p-12 cursor-pointer"
        } else {
            "flex items-center rounded-4 border border-gray-300 bg-gray-75 p-12"
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/content.tsx
pub const CONTENT_CLASS_NAME: &str = "flex flex-1 flex-col overflow-y-auto p-16";
pub const CENTERED_CONTENT_CLASS_NAME: &str =
    "flex flex-1 flex-col items-center justify-center overflow-y-auto p-16";

/// Variant selector for `Content` vs `CenteredContent`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum ContentVariant {
    #[default]
    Standard,
    Centered,
}

impl ContentVariant {
    pub const fn class_name(self) -> &'static str {
        match self {
            Self::Standard => CONTENT_CLASS_NAME,
            Self::Centered => CENTERED_CONTENT_CLASS_NAME,
        }
    }
}

/// Props descriptor for `Content` / `CenteredContent`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContentProps {
    pub variant: ContentVariant,
    pub children: String,
}
