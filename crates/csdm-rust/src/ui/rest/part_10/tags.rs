//! Port of `src/ui/settings/tags/` (4 source files).

use serde::{Deserialize, Serialize};

use super::types::{ErrorCode, SettingsToast, Tag};

/// Default tag color matching upstream `AddTag`.
pub const DEFAULT_TAG_COLOR: &str = "#000000";

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/tags/use-get-tag-error-message-from-error.ts
pub const fn get_tag_error_message(error: ErrorCode) -> &'static str {
    match error {
        ErrorCode::TagNameAlreadyTaken => "The name is already taken",
        ErrorCode::TagNameTooLong => "The name is too long",
        ErrorCode::TagNameTooShort => "The name is too short",
        ErrorCode::InvalidTagColor => "Invalid color",
        _ => "An error occurred",
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/tags/add-tag.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AddTagState {
    pub name: String,
    pub color: String,
}

impl Default for AddTagState {
    fn default() -> Self {
        Self {
            name: String::new(),
            color: DEFAULT_TAG_COLOR.to_string(),
        }
    }
}

impl AddTagState {
    pub fn is_add_disabled(&self) -> bool {
        self.name.is_empty()
    }

    pub fn finish_insert(
        &mut self,
        result: Result<Tag, ErrorCode>,
        tags: &mut Vec<Tag>,
    ) -> Option<SettingsToast> {
        match result {
            Ok(tag) => {
                tags.push(tag);
                self.name.clear();
                self.color = DEFAULT_TAG_COLOR.to_string();
                None
            }
            Err(code) => Some(SettingsToast::error(
                Some("add-tag-error"),
                get_tag_error_message(code),
            )),
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/tags/tag-entry.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TagEntryState {
    pub tag: Tag,
    pub name: String,
    pub color: String,
}

impl TagEntryState {
    pub fn new(tag: Tag) -> Self {
        Self {
            name: tag.name.clone(),
            color: tag.color.clone(),
            tag,
        }
    }

    pub fn has_changed(&self) -> bool {
        self.tag.name != self.name || self.tag.color != self.color
    }

    /// Commits tag changes; returns `None` if unchanged or succeeded, or an error toast on failure.
    pub fn finish_update(
        &mut self,
        result: Result<(), ErrorCode>,
        tags: &mut [Tag],
    ) -> Option<SettingsToast> {
        if !self.has_changed() {
            return None;
        }
        match result {
            Ok(()) => {
                let updated = Tag {
                    id: self.tag.id.clone(),
                    name: self.name.clone(),
                    color: self.color.clone(),
                };
                if let Some(entry) = tags.iter_mut().find(|t| t.id == updated.id) {
                    *entry = updated.clone();
                }
                self.tag = updated;
                None
            }
            Err(code) => {
                self.name = self.tag.name.clone();
                Some(SettingsToast::error(
                    Some("edit-tag-error"),
                    get_tag_error_message(code),
                ))
            }
        }
    }

    pub fn finish_delete(
        &self,
        result: Result<(), ErrorCode>,
        tags: &mut Vec<Tag>,
    ) -> Option<SettingsToast> {
        match result {
            Ok(()) => {
                tags.retain(|t| t.id != self.tag.id);
                None
            }
            Err(code) => Some(SettingsToast::error(
                Some("delete-tag-error"),
                get_tag_error_message(code),
            )),
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/tags/tags-settings.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TagsSettingsModel {
    pub add_tag: AddTagState,
    pub tags: Vec<Tag>,
}

impl TagsSettingsModel {
    pub fn new(tags: Vec<Tag>) -> Self {
        Self {
            add_tag: AddTagState::default(),
            tags,
        }
    }
}
