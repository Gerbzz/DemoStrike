//! Pure-Rust port of `src/ui/keyboard/`.

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/keyboard/keyboard-shortcut.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/keyboard/keyboard.ts

use serde::{Deserialize, Serialize};

/// Key used to open the comment widget (`showCommentKey = 'C'`).
pub const SHOW_COMMENT_KEY: &str = "C";

/// Returns the platform modifier glyph (`⌘` on macOS, `CTRL` otherwise).
pub const fn modifier_key(is_mac: bool) -> &'static str {
    if is_mac { "⌘" } else { "CTRL" }
}

/// Modifier flags shared by mouse and keyboard events.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModifierKeys {
    pub alt_key: bool,
    pub ctrl_key: bool,
    pub meta_key: bool,
    pub shift_key: bool,
}

/// Pure-Rust representation of a DOM `KeyboardEvent`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KeyboardEventData {
    pub key: String,
    pub alt_key: bool,
    pub ctrl_key: bool,
    pub meta_key: bool,
    pub shift_key: bool,
    pub target: EventTargetKind,
}

impl KeyboardEventData {
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            ..Self::default()
        }
    }

    pub fn modifiers(&self) -> ModifierKeys {
        ModifierKeys {
            alt_key: self.alt_key,
            ctrl_key: self.ctrl_key,
            meta_key: self.meta_key,
            shift_key: self.shift_key,
        }
    }
}

/// Pure-Rust representation of relevant `EventTarget` kinds for `isEditableTarget`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum EventTargetKind {
    #[default]
    Other,
    None,
    Input,
    TextArea,
    ContentEditable,
    NonEditableElement,
}

/// Mirrors `isCtrlOrCmdEvent(event)`.
pub const fn is_ctrl_or_cmd_event(modifiers: &ModifierKeys, is_mac: bool) -> bool {
    (is_mac && modifiers.meta_key) || (!is_mac && modifiers.ctrl_key)
}

/// Mirrors `isSelectAllKeyboardEvent(event)`.
pub fn is_select_all_keyboard_event(event: &KeyboardEventData, is_mac: bool) -> bool {
    if event.key.to_lowercase() != "a" {
        return false;
    }

    is_ctrl_or_cmd_event(&event.modifiers(), is_mac)
}

/// Mirrors `isEditableTarget(target)`.
pub const fn is_editable_target(target: EventTargetKind) -> bool {
    matches!(
        target,
        EventTargetKind::Input | EventTargetKind::TextArea | EventTargetKind::ContentEditable
    )
}

/// Mirrors `hasModifierKey(event)`.
pub const fn has_modifier_key(event: &KeyboardEventData) -> bool {
    event.alt_key || event.ctrl_key || event.meta_key || event.shift_key
}
