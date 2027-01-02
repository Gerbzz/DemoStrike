//! Pure-Rust port of `src/ui/demo/` actions, reducer, and selector hooks.

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/demo/demo-actions.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/demo/demo-reducer.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/demo/use-current-demo.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/demo/use-demo-state.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/demo/use-is-demo-in-database.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/demo/use-selected-player.ts

use serde::{Deserialize, Serialize};

use super::types::{
    Demo, DemoSource, DemoType, ErrorCode, InsertedMatchPatch, Part3Error, Status, ValvePlayer,
};

/// Action type name constants mirroring `demo-actions.ts`.
pub mod demo_action_type {
    pub const LOAD_START: &str = "demo/loadStart";
    pub const LOAD_SUCCESS: &str = "demo/loadSuccess";
    pub const LOAD_ERROR: &str = "demo/loadError";
    pub const SELECT_PLAYER: &str = "demo/selectPlayer";
}

/// Actions handled by `demo_reducer`, including cross-slice actions from `demo-reducer.ts`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
pub enum DemoAction {
    #[serde(rename = "demo/loadStart")]
    LoadDemoStart,
    #[serde(rename = "demo/loadSuccess")]
    LoadDemoSuccess(Box<Demo>),
    #[serde(rename = "demo/loadError")]
    LoadDemoError { error_code: ErrorCode },
    #[serde(rename = "demo/selectPlayer")]
    SelectPlayer(Box<ValvePlayer>),
    // Cross-slice actions listened to by `demoReducer`:
    CommentUpdated {
        checksum: String,
        comment: String,
    },
    DemoRenamed {
        checksum: String,
        name: String,
    },
    ChecksumsTagsUpdated {
        checksums: Vec<String>,
        tag_ids: Vec<String>,
    },
    DeleteDemosSuccess {
        deleted_file_paths: Vec<String>,
    },
    DemosSourceUpdated {
        checksums: Vec<String>,
        source: DemoSource,
    },
    DemosTypeUpdated {
        checksums: Vec<String>,
        demo_type: DemoType,
    },
    InsertMatchSuccess(InsertedMatchPatch),
}

/// Mirrors `getPlayerWithBestScore(players)` in `demo-reducer.ts`.
pub fn get_player_with_best_score(players: &[ValvePlayer]) -> Option<ValvePlayer> {
    let mut best: Option<&ValvePlayer> = None;
    let mut best_score = -1_i32;
    for player in players {
        if player.score > best_score {
            best = Some(player);
            best_score = player.score;
        }
    }
    best.cloned()
}

/// Port of `DemoState` from `src/ui/demo/demo-reducer.ts`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DemoState {
    pub demo: Option<Demo>,
    pub selected_player: Option<ValvePlayer>,
    pub status: Status,
    pub error_code: Option<ErrorCode>,
}

impl Default for DemoState {
    fn default() -> Self {
        Self::initial()
    }
}

impl DemoState {
    /// Upstream `initialState` starts in `Status.Loading` with `errorCode: null`.
    pub fn initial() -> Self {
        Self {
            demo: None,
            selected_player: None,
            status: Status::Loading,
            error_code: None,
        }
    }
}

/// Pure reducer port of `demoReducer`.
pub fn demo_reducer(mut state: DemoState, action: &DemoAction) -> DemoState {
    match action {
        DemoAction::LoadDemoStart => {
            state.status = Status::Loading;
            state.error_code = None;
            state.demo = None;
            state.selected_player = None;
            state
        }
        DemoAction::LoadDemoSuccess(demo) => {
            let selected_player = demo
                .valve_match
                .as_ref()
                .and_then(|vm| get_player_with_best_score(&vm.players));
            DemoState {
                demo: Some((**demo).clone()),
                selected_player,
                status: Status::Success,
                error_code: None,
            }
        }
        DemoAction::LoadDemoError { error_code } => {
            state.status = Status::Error;
            state.error_code = Some(*error_code);
            state
        }
        DemoAction::SelectPlayer(player) => {
            state.selected_player = Some((**player).clone());
            state
        }
        DemoAction::CommentUpdated { checksum, comment } => {
            if let Some(demo) = state.demo.as_mut()
                && demo.checksum == *checksum
            {
                demo.comment = comment.clone();
            }
            state
        }
        DemoAction::DemoRenamed { checksum, name } => {
            if let Some(demo) = state.demo.as_mut()
                && demo.checksum == *checksum
            {
                demo.name = name.clone();
            }
            state
        }
        DemoAction::ChecksumsTagsUpdated { checksums, tag_ids } => {
            if let Some(demo) = state.demo.as_mut()
                && checksums.contains(&demo.checksum)
            {
                demo.tag_ids = tag_ids.clone();
            }
            state
        }
        DemoAction::DeleteDemosSuccess { deleted_file_paths } => {
            if let Some(demo) = &state.demo
                && deleted_file_paths.contains(&demo.file_path)
            {
                state.demo = None;
                state.status = Status::Loading;
            }
            state.selected_player = None;
            state
        }
        DemoAction::DemosSourceUpdated { checksums, source } => {
            if let Some(demo) = state.demo.as_mut()
                && checksums.contains(&demo.checksum)
            {
                demo.source = *source;
            }
            state
        }
        DemoAction::DemosTypeUpdated {
            checksums,
            demo_type,
        } => {
            if let Some(demo) = state.demo.as_mut()
                && checksums.contains(&demo.checksum)
            {
                demo.demo_type = *demo_type;
            }
            state
        }
        DemoAction::InsertMatchSuccess(patch) => {
            if let Some(demo) = state.demo.as_mut()
                && demo.checksum == patch.checksum
            {
                if let Some(analyze_date) = &patch.analyze_date {
                    demo.analyze_date = Some(analyze_date.clone());
                }
                if let Some(comment) = &patch.comment {
                    demo.comment = comment.clone();
                }
                if let Some(name) = &patch.name {
                    demo.name = name.clone();
                }
                if let Some(source) = patch.source {
                    demo.source = source;
                }
                if let Some(demo_type) = patch.demo_type {
                    demo.demo_type = demo_type;
                }
                if let Some(tag_ids) = &patch.tag_ids {
                    demo.tag_ids = tag_ids.clone();
                }
                if let Some(share_code) = &patch.share_code {
                    demo.share_code = share_code.clone();
                }
            }
            state
        }
    }
}

// --- Selectors mirroring `use-*.ts` hooks ---

pub fn select_demo_state(state: &DemoState) -> &DemoState {
    state
}

pub fn select_current_demo(state: &DemoState) -> Result<&Demo, Part3Error> {
    state.demo.as_ref().ok_or(Part3Error::DemoNotDefined)
}

pub fn select_selected_player(state: &DemoState) -> Result<&ValvePlayer, Part3Error> {
    state
        .selected_player
        .as_ref()
        .ok_or(Part3Error::NoPlayerSelected)
}

pub fn is_demo_in_database(match_checksums: &[String], demo_checksum: &str) -> bool {
    match_checksums.iter().any(|c| c == demo_checksum)
}
