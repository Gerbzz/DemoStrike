//! Pure-Rust port of all 20 `src/ui/demo/*.tsx` view models and component descriptors.

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/demo/demo-analyze-date.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/demo/demo-comment-input.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/demo/demo-date.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/demo/demo-duration.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/demo/demo-field.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/demo/demo-information.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/demo/demo-loader.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/demo/demo-map.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/demo/demo-match-status.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/demo/demo-name-input.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/demo/demo-source.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/demo/demo-tags.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/demo/demo-with-valve-match.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/demo/demo-without-valve-match.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/demo/demo.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/demo/next-demo-link.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/demo/previous-demo-link.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/demo/reveal-demo-in-explorer-button.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/demo/see-match-button.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/demo/watch-demo-button.tsx

use serde::{Deserialize, Serialize};

use super::demo_state::{DemoState, is_demo_in_database};
use super::keyboard::modifier_key;
use super::routes::{build_demo_path, decode_uri_component};
use super::types::{
    Demo, DemoSource, ErrorCode, Game, MSG_LOAD_DEMO_BY_PATH, MSG_RENAME_DEMO, Part3Error, Status,
    ValveMatch, ValvePlayer, is_blank_string, is_demo_source_supported, round_number,
};

/// Generic field descriptor mirroring `src/ui/demo/demo-field.tsx`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DemoFieldViewModel {
    pub label: String,
    pub value: String,
    pub is_copyable: bool,
}

impl DemoFieldViewModel {
    pub fn new(label: impl Into<String>, value: impl Into<String>, is_copyable: bool) -> Self {
        Self {
            label: label.into(),
            value: value.into(),
            is_copyable,
        }
    }

    pub fn copy_value(&self) -> Option<&str> {
        if self.is_copyable {
            Some(&self.value)
        } else {
            None
        }
    }
}

/// View model for `demo-map.tsx`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DemoMapViewModel {
    pub field: DemoFieldViewModel,
    pub map_name: String,
    pub game: Game,
    pub thumbnail_src: String,
}

pub fn build_demo_map_view_model(
    map_name: impl Into<String>,
    game: Game,
    thumbnail_src: impl Into<String>,
) -> DemoMapViewModel {
    let map_name = map_name.into();
    DemoMapViewModel {
        field: DemoFieldViewModel::new("Map:", map_name.clone(), false),
        map_name,
        game,
        thumbnail_src: thumbnail_src.into(),
    }
}

/// View model for `demo-date.tsx`.
pub fn build_demo_date_field(formatted_utc_date: impl Into<String>) -> DemoFieldViewModel {
    DemoFieldViewModel::new("Date:", formatted_utc_date, false)
}

/// View model for `demo-analyze-date.tsx`.
pub fn build_demo_analyze_date_field(formatted_utc_date: impl Into<String>) -> DemoFieldViewModel {
    DemoFieldViewModel::new("Analyze date:", formatted_utc_date, false)
}

/// View model for `demo-duration.tsx`.
pub fn build_demo_duration_field(formatted_duration: impl Into<String>) -> DemoFieldViewModel {
    DemoFieldViewModel::new("Duration:", formatted_duration, false)
}

/// View model for `demo-source.tsx`.
pub fn build_demo_source_field(source_display_name: impl Into<String>) -> DemoFieldViewModel {
    DemoFieldViewModel::new("Source:", source_display_name, false)
}

/// View model for `demo-tags.tsx`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DemoTagsViewModel {
    pub label: String,
    pub checksum: String,
    pub tag_ids: Vec<String>,
}

pub fn build_demo_tags_view_model(checksum: impl Into<String>, tag_ids: &[String]) -> DemoTagsViewModel {
    DemoTagsViewModel {
        label: "Tags:".to_string(),
        checksum: checksum.into(),
        tag_ids: tag_ids.to_vec(),
    }
}

/// Request emitted by `demo-comment-input.tsx` on blur when comment changed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateDemoCommentRequest {
    pub checksum: String,
    pub comment: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DemoCommentInputViewModel {
    pub label: String,
    pub checksum: String,
    pub current_comment: String,
    pub max_height_px: u32,
}

pub fn build_demo_comment_input(
    checksum: impl Into<String>,
    current_comment: impl Into<String>,
) -> DemoCommentInputViewModel {
    DemoCommentInputViewModel {
        label: "Comment:".to_string(),
        checksum: checksum.into(),
        current_comment: current_comment.into(),
        max_height_px: 120,
    }
}

pub fn on_demo_comment_blur(
    checksum: &str,
    current_comment: &str,
    next_comment: &str,
) -> Option<UpdateDemoCommentRequest> {
    if next_comment == current_comment {
        None
    } else {
        Some(UpdateDemoCommentRequest {
            checksum: checksum.to_string(),
            comment: next_comment.to_string(),
        })
    }
}

/// Request emitted by `demo-name-input.tsx` on blur when name changed and is non-blank.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RenameDemoRequest {
    pub message_name: String,
    pub checksum: String,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DemoNameInputViewModel {
    pub label: String,
    pub checksum: String,
    pub current_name: String,
}

pub fn build_demo_name_input(
    checksum: impl Into<String>,
    current_name: impl Into<String>,
) -> DemoNameInputViewModel {
    DemoNameInputViewModel {
        label: "Name:".to_string(),
        checksum: checksum.into(),
        current_name: current_name.into(),
    }
}

pub fn on_demo_name_blur(
    checksum: &str,
    current_name: &str,
    next_name: &str,
) -> Option<RenameDemoRequest> {
    if next_name == current_name || is_blank_string(next_name) {
        None
    } else {
        Some(RenameDemoRequest {
            message_name: MSG_RENAME_DEMO.to_string(),
            checksum: checksum.to_string(),
            name: next_name.to_string(),
        })
    }
}

pub const RENAME_DEMO_ERROR_TOAST_ID: &str = "rename-demo-error";
pub const RENAME_DEMO_ERROR_TOAST_MESSAGE: &str = "An error occurred";

/// Composite view model for `src/ui/demo/demo-information.tsx`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DemoInformationViewModel {
    pub map: DemoMapViewModel,
    pub date: DemoFieldViewModel,
    pub duration: DemoFieldViewModel,
    pub source: DemoFieldViewModel,
    pub path: DemoFieldViewModel,
    pub share_code: Option<DemoFieldViewModel>,
    pub analyze_date: Option<DemoFieldViewModel>,
    pub tags: DemoTagsViewModel,
    pub name_input: DemoNameInputViewModel,
    pub comment_input: DemoCommentInputViewModel,
    pub server_name: DemoFieldViewModel,
    pub client_name: DemoFieldViewModel,
    pub tickrate: DemoFieldViewModel,
    pub framerate: DemoFieldViewModel,
}

pub fn build_demo_information(
    demo: &Demo,
    map_thumbnail_src: impl Into<String>,
    formatted_date: impl Into<String>,
    formatted_duration: impl Into<String>,
    source_name: impl Into<String>,
    formatted_analyze_date: Option<String>,
) -> DemoInformationViewModel {
    let share_code = if demo.share_code.is_empty() {
        None
    } else {
        Some(DemoFieldViewModel::new(
            "Share code:",
            demo.share_code.clone(),
            true,
        ))
    };
    let analyze_date = match (&demo.analyze_date, formatted_analyze_date) {
        (Some(_), Some(formatted)) => Some(build_demo_analyze_date_field(formatted)),
        (Some(raw), None) => Some(build_demo_analyze_date_field(raw.clone())),
        (None, _) => None,
    };

    let rounded_fps = round_number(demo.frame_rate, None);
    let rounded_fps_text = if rounded_fps.fract() == 0.0 {
        format!("{}", rounded_fps as i64)
    } else {
        format!("{rounded_fps}")
    };

    DemoInformationViewModel {
        map: build_demo_map_view_model(demo.map_name.clone(), demo.game, map_thumbnail_src),
        date: build_demo_date_field(formatted_date),
        duration: build_demo_duration_field(formatted_duration),
        source: build_demo_source_field(source_name),
        path: DemoFieldViewModel::new("Path:", demo.file_path.clone(), true),
        share_code,
        analyze_date,
        tags: build_demo_tags_view_model(demo.checksum.clone(), &demo.tag_ids),
        name_input: build_demo_name_input(demo.checksum.clone(), demo.name.clone()),
        comment_input: build_demo_comment_input(demo.checksum.clone(), demo.comment.clone()),
        server_name: DemoFieldViewModel::new("Server name:", demo.server_name.clone(), false),
        client_name: DemoFieldViewModel::new("Client name:", demo.client_name.clone(), false),
        tickrate: DemoFieldViewModel::new("Tickrate:", demo.tickrate.to_string(), false),
        framerate: DemoFieldViewModel::new("Framerate:", rounded_fps_text, false),
    }
}

/// View model for `watch-demo-button.tsx`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WatchDemoButtonViewModel {
    pub demo_path: String,
    pub game: Game,
}

pub fn build_watch_demo_button(demo: &Demo) -> WatchDemoButtonViewModel {
    WatchDemoButtonViewModel {
        demo_path: demo.file_path.clone(),
        game: demo.game,
    }
}

/// View model for `reveal-demo-in-explorer-button.tsx`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RevealDemoInExplorerButtonViewModel {
    pub demo_path: String,
}

pub fn build_reveal_demo_in_explorer_button(demo: &Demo) -> RevealDemoInExplorerButtonViewModel {
    RevealDemoInExplorerButtonViewModel {
        demo_path: demo.file_path.clone(),
    }
}

/// View model for `see-match-button.tsx`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SeeMatchButtonViewModel {
    pub label: String,
    pub target_checksum: String,
    pub is_disabled: bool,
    pub tooltip: Option<String>,
}

pub fn build_see_match_button(
    demo: &Demo,
    analysis_in_progress: bool,
    match_checksums: &[String],
) -> SeeMatchButtonViewModel {
    let (is_disabled, tooltip) = if analysis_in_progress {
        (true, Some("Demo analysis in progress.".to_string()))
    } else if !is_demo_in_database(match_checksums, &demo.checksum) {
        (
            true,
            Some("This demo has not been analyzed yet.".to_string()),
        )
    } else {
        (false, None)
    };

    SeeMatchButtonViewModel {
        label: "See match".to_string(),
        target_checksum: demo.checksum.clone(),
        is_disabled,
        tooltip,
    }
}

/// View model for `next-demo-link.tsx` and `previous-demo-link.tsx`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SiblingDemoLinkViewModel {
    pub to: String,
    pub tooltip: String,
}

pub fn build_next_demo_link(
    current_demo_path: Option<&str>,
    sibling_demo_paths: &[String],
    is_mac: bool,
) -> Result<SiblingDemoLinkViewModel, Part3Error> {
    let current = current_demo_path.ok_or(Part3Error::CurrentDemoPathNotFound)?;
    let to = sibling_demo_paths
        .iter()
        .position(|p| p == current)
        .and_then(|idx| sibling_demo_paths.get(idx + 1))
        .map(|next| build_demo_path(next))
        .unwrap_or_default();

    Ok(SiblingDemoLinkViewModel {
        to,
        tooltip: format!("Next demo ({}+→)", modifier_key(is_mac)),
    })
}

pub fn build_previous_demo_link(
    current_demo_path: Option<&str>,
    sibling_demo_paths: &[String],
    is_mac: bool,
) -> Result<SiblingDemoLinkViewModel, Part3Error> {
    let current = current_demo_path.ok_or(Part3Error::CurrentDemoPathNotFound)?;
    let to = sibling_demo_paths
        .iter()
        .position(|p| p == current)
        .and_then(|idx| idx.checked_sub(1))
        .and_then(|prev_idx| sibling_demo_paths.get(prev_idx))
        .map(|prev| build_demo_path(prev))
        .unwrap_or_default();

    Ok(SiblingDemoLinkViewModel {
        to,
        tooltip: format!("Previous demo ({}+←)", modifier_key(is_mac)),
    })
}

/// View model for `demo-match-status.tsx`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum DemoMatchStatusViewModel {
    UnsupportedSource {
        message: String,
        button_label: String,
        checksum: String,
        initial_source: DemoSource,
    },
    AnalysisInProgress {
        message: String,
    },
    Analyzed {
        message: String,
        see_match_button: SeeMatchButtonViewModel,
    },
    NotAnalyzed {
        message: String,
        demo_checksum: String,
    },
}

pub fn build_demo_match_status(
    demo: &Demo,
    analysis_in_progress: bool,
    match_checksums: &[String],
) -> DemoMatchStatusViewModel {
    if !is_demo_source_supported(demo.game, demo.source) {
        return DemoMatchStatusViewModel::UnsupportedSource {
            message: "The source of this demo is not supported.".to_string(),
            button_label: "Change source".to_string(),
            checksum: demo.checksum.clone(),
            initial_source: demo.source,
        };
    }

    if analysis_in_progress {
        return DemoMatchStatusViewModel::AnalysisInProgress {
            message: "Demo analysis in progress.".to_string(),
        };
    }

    if is_demo_in_database(match_checksums, &demo.checksum) {
        return DemoMatchStatusViewModel::Analyzed {
            message: "This demo has been analyzed.".to_string(),
            see_match_button: build_see_match_button(demo, false, match_checksums),
        };
    }

    DemoMatchStatusViewModel::NotAnalyzed {
        message: "This demo has not been analyzed yet.".to_string(),
        demo_checksum: demo.checksum.clone(),
    }
}

/// View model for `demo-with-valve-match.tsx`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DemoWithValveMatchViewModel {
    pub copy_share_code: String,
    pub watch_button: WatchDemoButtonViewModel,
    pub reveal_button: RevealDemoInExplorerButtonViewModel,
    pub valve_match: ValveMatch,
    pub demo_path: String,
    pub selected_player: Option<ValvePlayer>,
}

pub fn build_demo_with_valve_match(
    demo: &Demo,
    valve_match: &ValveMatch,
    selected_player: Option<ValvePlayer>,
) -> DemoWithValveMatchViewModel {
    DemoWithValveMatchViewModel {
        copy_share_code: valve_match.sharecode.clone(),
        watch_button: build_watch_demo_button(demo),
        reveal_button: build_reveal_demo_in_explorer_button(demo),
        valve_match: valve_match.clone(),
        demo_path: demo.file_path.clone(),
        selected_player,
    }
}

/// View model for `demo-without-valve-match.tsx`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DemoWithoutValveMatchViewModel {
    pub watch_button: WatchDemoButtonViewModel,
    pub reveal_button: RevealDemoInExplorerButtonViewModel,
    pub match_status: DemoMatchStatusViewModel,
}

pub fn build_demo_without_valve_match(
    demo: &Demo,
    analysis_in_progress: bool,
    match_checksums: &[String],
) -> DemoWithoutValveMatchViewModel {
    DemoWithoutValveMatchViewModel {
        watch_button: build_watch_demo_button(demo),
        reveal_button: build_reveal_demo_in_explorer_button(demo),
        match_status: build_demo_match_status(demo, analysis_in_progress, match_checksums),
    }
}

/// Branch decision mirroring `src/ui/demo/demo.tsx`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "variant", rename_all = "kebab-case")]
pub enum DemoViewVariant {
    WithValveMatch(Box<DemoWithValveMatchViewModel>),
    WithoutValveMatch(DemoWithoutValveMatchViewModel),
}

pub fn build_demo_view(
    demo_state: &DemoState,
    analysis_in_progress: bool,
    match_checksums: &[String],
) -> Result<DemoViewVariant, Part3Error> {
    let demo = demo_state.demo.as_ref().ok_or(Part3Error::DemoNotDefined)?;
    if let Some(valve_match) = &demo.valve_match {
        Ok(DemoViewVariant::WithValveMatch(Box::new(
            build_demo_with_valve_match(demo, valve_match, demo_state.selected_player.clone()),
        )))
    } else {
        Ok(DemoViewVariant::WithoutValveMatch(
            build_demo_without_valve_match(demo, analysis_in_progress, match_checksums),
        ))
    }
}

/// Loader decision mirroring `src/ui/demo/demo-loader.tsx`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum DemoLoaderViewModel {
    Loading {
        message: String,
    },
    UpdateLocation {
        demo_file_path: String,
        checksum: String,
    },
    NotFound {
        message: String,
    },
    Error {
        message: String,
    },
    Ready,
}

/// Decodes `:path` route param and checks whether a load request must be issued.
pub fn resolve_demo_loader_fetch_path(
    encoded_path_param: &str,
    demo_state: &DemoState,
) -> Result<(String, Option<&'static str>), Part3Error> {
    let demo_path = decode_uri_component(encoded_path_param).map_err(Part3Error::JsonError)?;
    let is_current = demo_state
        .demo
        .as_ref()
        .is_some_and(|d| d.file_path == demo_path);
    let request = if is_current {
        None
    } else {
        Some(MSG_LOAD_DEMO_BY_PATH)
    };
    Ok((demo_path, request))
}

pub fn build_demo_loader_view(
    demo_path: &str,
    location_checksum: Option<&str>,
    demo_state: &DemoState,
) -> DemoLoaderViewModel {
    if demo_state.status == Status::Loading {
        return DemoLoaderViewModel::Loading {
            message: "Loading demo…".to_string(),
        };
    }

    if demo_state.status == Status::Error {
        if demo_state.error_code == Some(ErrorCode::DemoNotFound) {
            if let Some(checksum) = location_checksum {
                return DemoLoaderViewModel::UpdateLocation {
                    demo_file_path: demo_path.to_string(),
                    checksum: checksum.to_string(),
                };
            }
            return DemoLoaderViewModel::NotFound {
                message: "Demo not found.".to_string(),
            };
        }
        return DemoLoaderViewModel::Error {
            message: "An error occurred while loading demo.".to_string(),
        };
    }

    DemoLoaderViewModel::Ready
}
