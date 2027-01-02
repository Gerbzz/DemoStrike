// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/tabs/tab-link-number-badge.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/tabs/tab-link.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/tabs/tab-links.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/tags/tag-indicator.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/tags/tag.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/tags/tags.tsx
//! Tab navigation link models and tag indicator/chip/overflow view models.

use serde::{Deserialize, Serialize};

use super::display::{NumberBadgeModel, build_number_badge};
use super::types::{ColumnId, Tag};

// --- tabs/tab-link-number-badge.tsx ---

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TabLinkNumberBadgeModel {
    pub badge: NumberBadgeModel,
    pub class_name: String,
}

pub fn build_tab_link_number_badge(number: i64) -> Option<TabLinkNumberBadgeModel> {
    Some(TabLinkNumberBadgeModel {
        badge: build_number_badge(number)?,
        class_name: "absolute top-0 -right-4".to_string(),
    })
}

// --- tabs/tab-link.tsx ---

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TabLinkProps {
    pub url: String,
    pub label: String,
    pub end: bool,
    pub badge_count: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TabLinkModel {
    pub url: String,
    pub label: String,
    pub is_active: bool,
    pub opacity_class: String,
    pub badge: Option<TabLinkNumberBadgeModel>,
}

pub fn is_tab_url_active(current_path: &str, target_url: &str, end: bool) -> bool {
    let curr = current_path.trim_end_matches('/');
    let target = target_url.trim_end_matches('/');
    if end {
        curr == target
    } else {
        curr == target
            || curr
                .strip_prefix(target)
                .is_some_and(|rest| rest.starts_with('/'))
    }
}

pub fn build_tab_link(props: &TabLinkProps, current_path: &str) -> TabLinkModel {
    let is_active = is_tab_url_active(current_path, &props.url, props.end);
    TabLinkModel {
        url: props.url.clone(),
        label: props.label.clone(),
        is_active,
        opacity_class: if is_active { "" } else { "opacity-60" }.to_string(),
        badge: props.badge_count.and_then(build_tab_link_number_badge),
    }
}

// --- tabs/tab-links.tsx ---

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TabLinksModel {
    pub links: Vec<TabLinkModel>,
}

pub fn build_tab_links(props_list: &[TabLinkProps], current_path: &str) -> TabLinksModel {
    TabLinksModel {
        links: props_list
            .iter()
            .map(|p| build_tab_link(p, current_path))
            .collect(),
    }
}

// --- tags/tag-indicator.tsx ---

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TagIndicatorModel {
    pub id: ColumnId,
    pub tooltip: String,
    pub color: String,
    pub position: String,
    pub top_px: Option<u32>,
    pub render_in_portal: bool,
}

pub fn build_tag_indicator(tag: &Tag, top: Option<u32>) -> TagIndicatorModel {
    let has_top = top.is_some_and(|t| t > 0);
    TagIndicatorModel {
        id: tag.id.clone(),
        tooltip: tag.name.clone(),
        color: tag.color.clone(),
        position: if has_top { "absolute" } else { "relative" }.to_string(),
        top_px: if has_top { top } else { None },
        render_in_portal: true,
    }
}

// --- tags/tag.tsx ---

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TagChipModel {
    pub id: ColumnId,
    pub name: String,
    pub color: String,
}

pub fn build_tag_chip(all_tags: &[Tag], id: &str) -> Option<TagChipModel> {
    let tag = all_tags.iter().find(|t| t.id == id)?;
    Some(TagChipModel {
        id: tag.id.clone(),
        name: tag.name.clone(),
        color: tag.color.clone(),
    })
}

pub fn build_tags_tooltip(all_tags: &[Tag], tag_ids: &[ColumnId]) -> Vec<TagChipModel> {
    tag_ids
        .iter()
        .filter_map(|id| build_tag_chip(all_tags, id))
        .collect()
}

// --- tags/tags.tsx ---

pub const TAGS_VISIBLE_LIMIT: usize = 3;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TagsViewModel {
    pub show_edit_button: bool,
    pub visible_tags: Vec<TagChipModel>,
    pub hidden_tag_ids: Vec<ColumnId>,
    pub hidden_count_label: Option<String>,
    pub empty_label: Option<String>,
}

pub fn build_tags_view(
    all_tags: &[Tag],
    tag_ids: &[ColumnId],
    can_edit: bool,
) -> TagsViewModel {
    let visible_ids = &tag_ids[..tag_ids.len().min(TAGS_VISIBLE_LIMIT)];
    let hidden_ids = if tag_ids.len() > TAGS_VISIBLE_LIMIT {
        tag_ids[TAGS_VISIBLE_LIMIT..].to_vec()
    } else {
        Vec::new()
    };
    let visible_tags: Vec<TagChipModel> = visible_ids
        .iter()
        .filter_map(|id| build_tag_chip(all_tags, id))
        .collect();
    let hidden_count_label = if hidden_ids.is_empty() {
        None
    } else {
        Some(format!("+{}", hidden_ids.len()))
    };
    let empty_label = if visible_ids.is_empty() {
        Some("No tags".to_string())
    } else {
        None
    };

    TagsViewModel {
        show_edit_button: can_edit,
        visible_tags,
        hidden_tag_ids: hidden_ids,
        hidden_count_label,
        empty_label,
    }
}
