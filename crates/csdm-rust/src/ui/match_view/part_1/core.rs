// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/entity-reducer.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/get-time-elapsed-between-ticks.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/match-actions.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/match-comment-input.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/match-loader.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/match-reducer.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/match-tabs.tsx

//! Core match state, entity reducer, action descriptors, loader view model, and tab navigation.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::grenades_stats::{GrenadesAction, GrenadesState, grenades_reducer};
use super::heatmap::{MatchHeatmapAction, MatchHeatmapState, heatmap_reducer};
use super::types::{
    DemoType, ErrorCode, Game, MatchData, MatchViewError, RoutePath, Status, build_match_path,
    format_milliseconds_to_timer, is_counter_strike_startable,
};

// ---------------------------------------------------------------------------
// match-actions.ts
// ---------------------------------------------------------------------------

pub const ACTION_FETCH_MATCH_START: &str = "match/fetchStart";
pub const ACTION_FETCH_MATCH_SUCCESS: &str = "match/fetchSuccess";
pub const ACTION_FETCH_MATCH_ERROR: &str = "match/fetchError";
pub const ACTION_UPDATE_MATCH_DEMO_LOCATION_SUCCESS: &str = "match/demoLocationUpdated";

/// Account ban payload referenced by ignored-account reducer cases.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IgnoredSteamAccountPayload {
    pub steam_id: String,
    pub last_ban_date: Option<String>,
}

/// Core match lifecycle actions plus cross-slice entity actions consumed by `entity-reducer.ts`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
pub enum EntityAction {
    #[serde(rename = "match/fetchStart")]
    FetchMatchStart,
    #[serde(rename = "match/fetchSuccess")]
    FetchMatchSuccess { match_data: Box<MatchData> },
    #[serde(rename = "match/fetchError")]
    FetchMatchError { error_code: ErrorCode },
    #[serde(rename = "match/demoLocationUpdated")]
    UpdateMatchDemoLocationSuccess {
        checksum: String,
        demo_file_path: String,
    },
    #[serde(rename = "comment/updated")]
    CommentUpdated { checksum: String, comment: String },
    #[serde(rename = "round/commentUpdated")]
    RoundCommentUpdated {
        checksum: String,
        number: i32,
        comment: String,
    },
    #[serde(rename = "demos/renamed")]
    DemoRenamed { checksum: String, name: String },
    #[serde(rename = "tags/checksumsUpdated")]
    ChecksumsTagsUpdated {
        checksums: Vec<String>,
        tag_ids: Vec<String>,
    },
    #[serde(rename = "tags/playersUpdated")]
    PlayersTagsUpdated {
        steam_ids: Vec<String>,
        tag_ids: Vec<String>,
    },
    #[serde(rename = "tags/roundUpdated")]
    RoundTagsUpdated {
        checksum: String,
        round_number: i32,
        tag_ids: Vec<String>,
    },
    #[serde(rename = "matches/typeUpdated")]
    MatchesTypeUpdated {
        checksums: Vec<String>,
        #[serde(rename = "demoType")]
        demo_type: DemoType,
    },
    #[serde(rename = "ban/addIgnoredSteamAccountSuccess")]
    AddIgnoredSteamAccountSuccess { account: IgnoredSteamAccountPayload },
    #[serde(rename = "ban/deleteIgnoredSteamAccountSuccess")]
    DeleteIgnoredSteamAccountSuccess { account: IgnoredSteamAccountPayload },
    #[serde(rename = "analyses/insertMatchSuccess")]
    InsertMatchSuccess { checksum: String },
    #[serde(rename = "player/steamAccountNameUpdated")]
    SteamAccountNameUpdated { steam_id: String, name: String },
}

// ---------------------------------------------------------------------------
// entity-reducer.ts
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EntityState {
    pub match_data: Option<MatchData>,
    pub status: Status,
    pub error_code: Option<ErrorCode>,
}

impl Default for EntityState {
    fn default() -> Self {
        Self {
            match_data: None,
            status: Status::Loading,
            error_code: None,
        }
    }
}

/// Pure reducer faithfully mirroring `ui/match/entity-reducer.ts`.
pub fn entity_reducer(mut state: EntityState, action: &EntityAction) -> EntityState {
    match action {
        EntityAction::FetchMatchStart => {
            state.status = Status::Loading;
            state.error_code = None;
        }
        EntityAction::FetchMatchSuccess { match_data } => {
            state.match_data = Some((**match_data).clone());
            state.status = Status::Success;
            state.error_code = None;
        }
        EntityAction::FetchMatchError { error_code } => {
            state.status = Status::Error;
            state.error_code = Some(*error_code);
        }
        EntityAction::CommentUpdated { checksum, comment } => {
            if let Some(m) = state.match_data.as_mut()
                && m.checksum == *checksum
            {
                m.comment = comment.clone();
            }
        }
        EntityAction::RoundCommentUpdated {
            checksum,
            number,
            comment,
        } => {
            if let Some(m) = state.match_data.as_mut()
                && m.checksum == *checksum
                && let Some(round) = m.rounds.iter_mut().find(|r| r.number == *number)
            {
                round.comment = comment.clone();
            }
        }
        EntityAction::DemoRenamed { checksum, name } => {
            if let Some(m) = state.match_data.as_mut()
                && m.checksum == *checksum
            {
                m.name = name.clone();
            }
        }
        EntityAction::ChecksumsTagsUpdated { checksums, tag_ids } => {
            if let Some(m) = state.match_data.as_mut()
                && checksums.iter().any(|c| c == &m.checksum)
            {
                m.tag_ids = tag_ids.clone();
            }
        }
        EntityAction::PlayersTagsUpdated { steam_ids, tag_ids } => {
            if let Some(m) = state.match_data.as_mut() {
                for player in &mut m.players {
                    if steam_ids.iter().any(|id| id == &player.steam_id) {
                        player.tag_ids = tag_ids.clone();
                    }
                }
            }
        }
        EntityAction::RoundTagsUpdated {
            checksum,
            round_number,
            tag_ids,
        } => {
            if let Some(m) = state.match_data.as_mut()
                && m.checksum == *checksum
                && let Some(round) = m.rounds.iter_mut().find(|r| r.number == *round_number)
            {
                round.tag_ids = tag_ids.clone();
            }
        }
        EntityAction::MatchesTypeUpdated {
            checksums,
            demo_type,
        } => {
            if let Some(m) = state.match_data.as_mut()
                && checksums.iter().any(|c| c == &m.checksum)
            {
                m.demo_type = *demo_type;
            }
        }
        EntityAction::UpdateMatchDemoLocationSuccess {
            checksum: _,
            demo_file_path,
        } => {
            if let Some(m) = state.match_data.as_mut() {
                m.demo_file_path = demo_file_path.clone();
            }
        }
        EntityAction::AddIgnoredSteamAccountSuccess { account } => {
            if let Some(m) = state.match_data.as_mut() {
                for player in &mut m.players {
                    if player.steam_id == account.steam_id {
                        player.last_ban_date = None;
                    }
                }
            }
        }
        EntityAction::DeleteIgnoredSteamAccountSuccess { account } => {
            if let Some(m) = state.match_data.as_mut() {
                for player in &mut m.players {
                    if player.steam_id == account.steam_id {
                        player.last_ban_date = account.last_ban_date.clone();
                    }
                }
            }
        }
        EntityAction::InsertMatchSuccess { checksum } => {
            if state
                .match_data
                .as_ref()
                .is_some_and(|m| m.checksum == *checksum)
            {
                state.match_data = None;
                state.status = Status::Loading;
            }
        }
        EntityAction::SteamAccountNameUpdated { steam_id, name } => {
            if let Some(m) = state.match_data.as_mut() {
                for player in &mut m.players {
                    if player.steam_id == *steam_id {
                        player.name = name.clone();
                    }
                }
                for kill in &mut m.kills {
                    if kill.killer_steam_id == *steam_id {
                        kill.killer_name = name.clone();
                    }
                    if kill.assister_steam_id == *steam_id {
                        kill.assister_name = name.clone();
                    }
                    if kill.victim_steam_id == *steam_id {
                        kill.victim_name = name.clone();
                    }
                }
                for chat in &mut m.chat_messages {
                    if chat.sender_steam_id == *steam_id {
                        chat.sender_name = name.clone();
                    }
                }
            }
        }
    }
    state
}

// ---------------------------------------------------------------------------
// match-reducer.ts
// ---------------------------------------------------------------------------

/// Combined match state mirroring `combineReducers({ entity, heatmap, video, grenades, viewer2D })`.
/// Sibling-owned slices (`video`, `viewer_2d`) are retained as opaque JSON values to keep `part_1` self-contained.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchState {
    pub entity: EntityState,
    pub heatmap: MatchHeatmapState,
    pub video: Value,
    pub grenades: GrenadesState,
    #[serde(rename = "viewer2D")]
    pub viewer_2d: Value,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "slice", content = "action")]
pub enum MatchActionEnvelope {
    Entity(EntityAction),
    Heatmap(MatchHeatmapAction),
    Grenades(GrenadesAction),
}

/// Combined reducer forwarding `match/fetchSuccess` resets into `heatmap` and `grenades` just like Redux.
pub fn match_reducer(mut state: MatchState, action: &MatchActionEnvelope) -> MatchState {
    match action {
        MatchActionEnvelope::Entity(entity_action) => {
            if matches!(entity_action, EntityAction::FetchMatchSuccess { .. }) {
                state.heatmap = heatmap_reducer(state.heatmap, &MatchHeatmapAction::ResetForNewMatch);
                state.grenades = grenades_reducer(state.grenades, &GrenadesAction::ResetForNewMatch);
            }
            state.entity = entity_reducer(state.entity, entity_action);
        }
        MatchActionEnvelope::Heatmap(hm_action) => {
            state.heatmap = heatmap_reducer(state.heatmap, hm_action);
        }
        MatchActionEnvelope::Grenades(gr_action) => {
            state.grenades = grenades_reducer(state.grenades, gr_action);
        }
    }
    state
}

// ---------------------------------------------------------------------------
// get-time-elapsed-between-ticks.ts
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TimeElapsedParams {
    pub tickrate: f64,
    pub start_tick: i64,
    pub end_tick: i64,
}

pub fn get_time_elapsed_between_ticks(params: TimeElapsedParams) -> String {
    if params.tickrate <= 0.0 || !params.tickrate.is_finite() {
        return "00:00".to_string();
    }
    let elapsed_tick_count = (params.end_tick - params.start_tick) as f64;
    let milliseconds_elapsed = (elapsed_tick_count / params.tickrate) * 1000.0;
    format_milliseconds_to_timer(milliseconds_elapsed)
}

// ---------------------------------------------------------------------------
// match-comment-input.tsx
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchCommentInputProps {
    pub checksum: String,
    pub current_comment: String,
    pub is_resizable: bool,
}

pub fn build_match_comment_input(match_data: &MatchData, is_resizable: bool) -> MatchCommentInputProps {
    MatchCommentInputProps {
        checksum: match_data.checksum.clone(),
        current_comment: match_data.comment.clone(),
        is_resizable,
    }
}

// ---------------------------------------------------------------------------
// match-loader.tsx
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum MatchLoaderView {
    AnalyzingDemo { message: String },
    Loading { message: String },
    Error { message: String, error_code: Option<ErrorCode> },
    Ready { checksum: String, should_fetch: bool },
}

pub fn resolve_match_loader_view(
    checksum: Option<&str>,
    entity: &EntityState,
    is_analysis_in_progress: bool,
) -> Result<(MatchLoaderView, bool), MatchViewError> {
    let checksum = checksum.ok_or(MatchViewError::MissingChecksum)?;
    let is_current_match = entity
        .match_data
        .as_ref()
        .is_some_and(|m| m.checksum == checksum);
    let should_fetch = !is_current_match && !is_analysis_in_progress;

    let view = if is_analysis_in_progress {
        MatchLoaderView::AnalyzingDemo {
            message: "Analyzing demo…".to_string(),
        }
    } else if entity.status == Status::Loading {
        MatchLoaderView::Loading {
            message: "Fetching match…".to_string(),
        }
    } else if entity.status == Status::Error {
        let message = if entity.error_code == Some(ErrorCode::MatchNotFound) {
            "Match not found.".to_string()
        } else {
            "An error occurred.".to_string()
        };
        MatchLoaderView::Error {
            message,
            error_code: entity.error_code,
        }
    } else {
        MatchLoaderView::Ready {
            checksum: checksum.to_string(),
            should_fetch,
        }
    };

    Ok((view, should_fetch))
}

// ---------------------------------------------------------------------------
// match-tabs.tsx
// ---------------------------------------------------------------------------

pub const fn modifier_key_for_platform(is_mac: bool) -> &'static str {
    if is_mac { "Cmd" } else { "Ctrl" }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchNavLinkView {
    pub to: String,
    pub tooltip: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchTabItem {
    pub url: String,
    pub label: String,
    pub end: bool,
    pub badge_count: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchTabsView {
    pub previous: MatchNavLinkView,
    pub next: MatchNavLinkView,
    pub tabs: Vec<MatchTabItem>,
}

pub fn build_previous_match_link(
    current_checksum: &str,
    sibling_checksums: &[String],
    is_mac: bool,
) -> MatchNavLinkView {
    let to = sibling_checksums
        .iter()
        .position(|c| c == current_checksum)
        .and_then(|idx| idx.checked_sub(1))
        .and_then(|prev| sibling_checksums.get(prev))
        .map(|checksum| build_match_path(checksum))
        .unwrap_or_default();
    let shortcut = format!("{}+←", modifier_key_for_platform(is_mac));
    MatchNavLinkView {
        to,
        tooltip: format!("Previous match ({shortcut})"),
    }
}

pub fn build_next_match_link(
    current_checksum: &str,
    sibling_checksums: &[String],
    is_mac: bool,
) -> MatchNavLinkView {
    let to = sibling_checksums
        .iter()
        .position(|c| c == current_checksum)
        .and_then(|idx| sibling_checksums.get(idx + 1))
        .map(|checksum| build_match_path(checksum))
        .unwrap_or_default();
    let shortcut = format!("{}+→", modifier_key_for_platform(is_mac));
    MatchNavLinkView {
        to,
        tooltip: format!("Next match ({shortcut})"),
    }
}

pub fn build_match_tabs(
    game: Game,
    current_checksum: &str,
    sibling_checksums: &[String],
    sequence_count: usize,
    is_mac: bool,
) -> MatchTabsView {
    let mut tabs = vec![
        MatchTabItem {
            url: String::new(),
            label: "Overview".to_string(),
            end: true,
            badge_count: None,
        },
        MatchTabItem {
            url: RoutePath::MATCH_ROUNDS.to_string(),
            label: "Rounds".to_string(),
            end: false,
            badge_count: None,
        },
        MatchTabItem {
            url: RoutePath::MATCH_PLAYERS.to_string(),
            label: "Players".to_string(),
            end: false,
            badge_count: None,
        },
        MatchTabItem {
            url: RoutePath::MATCH_HEATMAP.to_string(),
            label: "Heatmap".to_string(),
            end: true,
            badge_count: None,
        },
        MatchTabItem {
            url: RoutePath::MATCH_WEAPONS.to_string(),
            label: "Weapons".to_string(),
            end: true,
            badge_count: None,
        },
        MatchTabItem {
            url: RoutePath::MATCH_DUELS.to_string(),
            label: "Duels".to_string(),
            end: false,
            badge_count: None,
        },
        MatchTabItem {
            url: RoutePath::MATCH_GRENADES.to_string(),
            label: "Grenades".to_string(),
            end: false,
            badge_count: None,
        },
        MatchTabItem {
            url: RoutePath::MATCH_ECONOMY.to_string(),
            label: "Economy".to_string(),
            end: true,
            badge_count: None,
        },
        MatchTabItem {
            url: RoutePath::MATCH_2D_VIEWER.to_string(),
            label: "2D viewer".to_string(),
            end: false,
            badge_count: None,
        },
    ];

    if is_counter_strike_startable(game, is_mac) {
        tabs.push(MatchTabItem {
            url: RoutePath::MATCH_VIDEO.to_string(),
            label: "Video".to_string(),
            end: true,
            badge_count: Some(sequence_count),
        });
    }

    tabs.push(MatchTabItem {
        url: RoutePath::MATCH_CHAT.to_string(),
        label: "Chat".to_string(),
        end: true,
        badge_count: None,
    });

    MatchTabsView {
        previous: build_previous_match_link(current_checksum, sibling_checksums, is_mac),
        next: build_next_match_link(current_checksum, sibling_checksums, is_mac),
        tabs,
    }
}
