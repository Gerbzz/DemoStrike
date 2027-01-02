//! Ports of `ui/tags/*`.
//!
//! Covers:
//! - `rust-candidate/upstream/cs-demo-manager/src/ui/tags/tags-actions.ts`
//! - `rust-candidate/upstream/cs-demo-manager/src/ui/tags/tags-reducer.ts`
//! - `rust-candidate/upstream/cs-demo-manager/src/ui/tags/use-tags.ts`

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/tags/tags-actions.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/tags/tags-reducer.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/tags/use-tags.ts

use serde::{Deserialize, Serialize};

use super::types::Tag;

/// Action payload for `tags/checksumsTagsUpdated`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChecksumsTagsUpdatedPayload {
    pub checksums: Vec<String>,
    pub tag_ids: Vec<String>,
}

/// Action payload for `tags/roundTagsUpdated`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoundTagsUpdatedPayload {
    pub checksum: String,
    pub round_number: u32,
    pub tag_ids: Vec<String>,
}

/// Action payload for `tags/playersTagsUpdated`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayersTagsUpdatedPayload {
    pub steam_ids: Vec<String>,
    pub tag_ids: Vec<String>,
}

/// Actions defined in `tags-actions.ts` plus `initializeAppSuccess` handled by `tags-reducer.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
pub enum TagsAction {
    #[serde(rename = "bootstrap/initializeAppSuccess")]
    InitializeAppSuccess { tags: Vec<Tag> },
    #[serde(rename = "tags/insertSuccess")]
    TagInserted { tag: Tag },
    #[serde(rename = "tags/updateSuccess")]
    TagUpdated { tag: Tag },
    #[serde(rename = "tags/deleteSuccess")]
    TagDeleted { tag_id: String },
    #[serde(rename = "tags/checksumsTagsUpdated")]
    ChecksumsTagsUpdated(ChecksumsTagsUpdatedPayload),
    #[serde(rename = "tags/roundTagsUpdated")]
    RoundTagsUpdated(RoundTagsUpdatedPayload),
    #[serde(rename = "tags/playersTagsUpdated")]
    PlayersTagsUpdated(PlayersTagsUpdatedPayload),
}

impl TagsAction {
    pub fn tag_inserted(tag: Tag) -> Self {
        Self::TagInserted { tag }
    }

    pub fn tag_updated(tag: Tag) -> Self {
        Self::TagUpdated { tag }
    }

    pub fn tag_deleted(tag_id: impl Into<String>) -> Self {
        Self::TagDeleted {
            tag_id: tag_id.into(),
        }
    }

    pub fn checksums_tags_updated(checksums: Vec<String>, tag_ids: Vec<String>) -> Self {
        Self::ChecksumsTagsUpdated(ChecksumsTagsUpdatedPayload { checksums, tag_ids })
    }

    pub fn round_tags_updated(
        checksum: impl Into<String>,
        round_number: u32,
        tag_ids: Vec<String>,
    ) -> Self {
        Self::RoundTagsUpdated(RoundTagsUpdatedPayload {
            checksum: checksum.into(),
            round_number,
            tag_ids,
        })
    }

    pub fn players_tags_updated(steam_ids: Vec<String>, tag_ids: Vec<String>) -> Self {
        Self::PlayersTagsUpdated(PlayersTagsUpdatedPayload { steam_ids, tag_ids })
    }
}

/// Redux tags slice (`Tag[]`).
pub type TagsState = Vec<Tag>;

/// Initial state matching `tags-reducer.ts` (`[]`).
pub fn initial_tags_state() -> TagsState {
    Vec::new()
}

/// Pure reducer port of `tagsReducer` in `ui/tags/tags-reducer.ts`.
pub fn tags_reducer(mut state: TagsState, action: TagsAction) -> TagsState {
    match action {
        TagsAction::InitializeAppSuccess { tags } => tags,
        TagsAction::TagInserted { tag } => {
            state.push(tag);
            state
        }
        TagsAction::TagUpdated { tag } => {
            if let Some(existing) = state.iter_mut().find(|t| t.id == tag.id) {
                *existing = tag;
            }
            state
        }
        TagsAction::TagDeleted { tag_id } => {
            state.retain(|tag| tag.id != tag_id);
            state
        }
        TagsAction::ChecksumsTagsUpdated(_)
        | TagsAction::RoundTagsUpdated(_)
        | TagsAction::PlayersTagsUpdated(_) => state,
    }
}

/// Pure selector port of `useTags` in `ui/tags/use-tags.ts`.
pub fn use_tags(state: &[Tag]) -> &[Tag] {
    state
}

/// Helper to look up a single tag by id.
pub fn find_tag_by_id<'a>(tags: &'a [Tag], tag_id: &str) -> Option<&'a Tag> {
    tags.iter().find(|tag| tag.id == tag_id)
}

/// Helper to resolve a slice of tag ids preserving `tags` order.
pub fn filter_tags_by_ids<'a>(tags: &'a [Tag], tag_ids: &[String]) -> Vec<&'a Tag> {
    tags.iter()
        .filter(|tag| tag_ids.iter().any(|id| id == &tag.id))
        .collect()
}
