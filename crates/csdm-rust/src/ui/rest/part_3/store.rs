//! Pure-Rust port of `src/ui/store/` (reducers, store, typed dispatch & selector helpers).

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/store/reducers.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/store/store.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/store/use-dispatch.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/store/use-selector.ts

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::demo_state::{DemoAction, DemoState, demo_reducer};
use super::matches_state::{MatchesAction, MatchesState, matches_reducer};

/// Exact list of all 19 root reducer slice keys from `src/ui/store/reducers.ts`.
pub const ROOT_SLICE_KEYS: &[&str] = &[
    "bootstrap",
    "matches",
    "demos",
    "maps",
    "analyses",
    "demo",
    "match",
    "ban",
    "downloads",
    "cache",
    "players",
    "player",
    "teams",
    "team",
    "settings",
    "tags",
    "search",
    "videos",
    "cameras",
];

/// Port of `RootState = ReturnType<typeof reducers>` covering all 19 slices.
///
/// `matches` and `demo` are full typed slices owned by this shard; sibling slices are
/// represented as `serde_json::Value` snapshots to remain 100% self-contained.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RootState {
    pub bootstrap: Value,
    pub matches: MatchesState,
    pub demos: Value,
    pub maps: Value,
    pub analyses: Value,
    pub demo: DemoState,
    #[serde(rename = "match")]
    pub current_match: Value,
    pub ban: Value,
    pub downloads: Value,
    pub cache: Value,
    pub players: Value,
    pub player: Value,
    pub teams: Value,
    pub team: Value,
    pub settings: Value,
    pub tags: Value,
    pub search: Value,
    pub videos: Value,
    pub cameras: Value,
}

impl Default for RootState {
    fn default() -> Self {
        Self::initial()
    }
}

impl RootState {
    pub fn initial() -> Self {
        Self {
            bootstrap: Value::Object(Default::default()),
            matches: MatchesState::initial(),
            demos: Value::Object(Default::default()),
            maps: Value::Object(Default::default()),
            analyses: Value::Object(Default::default()),
            demo: DemoState::initial(),
            current_match: Value::Object(Default::default()),
            ban: Value::Object(Default::default()),
            downloads: Value::Object(Default::default()),
            cache: Value::Object(Default::default()),
            players: Value::Object(Default::default()),
            player: Value::Object(Default::default()),
            teams: Value::Object(Default::default()),
            team: Value::Object(Default::default()),
            settings: Value::Object(Default::default()),
            tags: Value::Object(Default::default()),
            search: Value::Object(Default::default()),
            videos: Value::Object(Default::default()),
            cameras: Value::Object(Default::default()),
        }
    }
}

/// Unified action enum routed through `root_reducer`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "slice", content = "action")]
pub enum RootAction {
    Matches(MatchesAction),
    Demo(DemoAction),
}

/// Combined root reducer mirroring `combineReducers(...)` in `reducers.ts`.
///
/// Cross-slice actions (`CommentUpdated`, `DemoRenamed`, `ChecksumsTagsUpdated`,
/// `DemosSourceUpdated`, `DemosTypeUpdated`) are fanned out across both `matches` and `demo`.
pub fn root_reducer(mut state: RootState, action: &RootAction) -> RootState {
    match action {
        RootAction::Matches(m_action) => {
            state.matches = matches_reducer(state.matches, m_action);
            match m_action {
                MatchesAction::CommentUpdated { checksum, comment } => {
                    state.demo = demo_reducer(
                        state.demo,
                        &DemoAction::CommentUpdated {
                            checksum: checksum.clone(),
                            comment: comment.clone(),
                        },
                    );
                }
                MatchesAction::DemoRenamed { checksum, name } => {
                    state.demo = demo_reducer(
                        state.demo,
                        &DemoAction::DemoRenamed {
                            checksum: checksum.clone(),
                            name: name.clone(),
                        },
                    );
                }
                MatchesAction::ChecksumsTagsUpdated { checksums, tag_ids } => {
                    state.demo = demo_reducer(
                        state.demo,
                        &DemoAction::ChecksumsTagsUpdated {
                            checksums: checksums.clone(),
                            tag_ids: tag_ids.clone(),
                        },
                    );
                }
                MatchesAction::DemosSourceUpdated { checksums, source } => {
                    state.demo = demo_reducer(
                        state.demo,
                        &DemoAction::DemosSourceUpdated {
                            checksums: checksums.clone(),
                            source: *source,
                        },
                    );
                }
                MatchesAction::DemosTypeUpdated {
                    checksums,
                    demo_type,
                } => {
                    state.demo = demo_reducer(
                        state.demo,
                        &DemoAction::DemosTypeUpdated {
                            checksums: checksums.clone(),
                            demo_type: *demo_type,
                        },
                    );
                }
                _ => {}
            }
            state
        }
        RootAction::Demo(d_action) => {
            state.demo = demo_reducer(state.demo, d_action);
            match d_action {
                DemoAction::CommentUpdated { checksum, comment } => {
                    state.matches = matches_reducer(
                        state.matches,
                        &MatchesAction::CommentUpdated {
                            checksum: checksum.clone(),
                            comment: comment.clone(),
                        },
                    );
                }
                DemoAction::DemoRenamed { checksum, name } => {
                    state.matches = matches_reducer(
                        state.matches,
                        &MatchesAction::DemoRenamed {
                            checksum: checksum.clone(),
                            name: name.clone(),
                        },
                    );
                }
                DemoAction::ChecksumsTagsUpdated { checksums, tag_ids } => {
                    state.matches = matches_reducer(
                        state.matches,
                        &MatchesAction::ChecksumsTagsUpdated {
                            checksums: checksums.clone(),
                            tag_ids: tag_ids.clone(),
                        },
                    );
                }
                DemoAction::DemosSourceUpdated { checksums, source } => {
                    state.matches = matches_reducer(
                        state.matches,
                        &MatchesAction::DemosSourceUpdated {
                            checksums: checksums.clone(),
                            source: *source,
                        },
                    );
                }
                DemoAction::DemosTypeUpdated {
                    checksums,
                    demo_type,
                } => {
                    state.matches = matches_reducer(
                        state.matches,
                        &MatchesAction::DemosTypeUpdated {
                            checksums: checksums.clone(),
                            demo_type: *demo_type,
                        },
                    );
                }
                _ => {}
            }
            state
        }
    }
}

/// Middleware configuration mirroring `src/ui/store/store.ts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StoreMiddlewareConfig {
    pub serializable_check: bool,
    pub immutable_check_warn_after_ms: u64,
}

impl Default for StoreMiddlewareConfig {
    fn default() -> Self {
        Self {
            serializable_check: false,
            immutable_check_warn_after_ms: 200,
        }
    }
}

/// Typed dispatch handle mirroring `useDispatch`.
pub type AppDispatch = fn(&mut AppStore, RootAction);

/// Subscription identifier returned by `AppStore::subscribe`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SubscriptionId(pub u64);

/// Pure-Rust store mirroring `configureStore(...)` in `src/ui/store/store.ts`.
pub struct AppStore {
    state: RootState,
    middleware: StoreMiddlewareConfig,
    subscribers: Vec<(SubscriptionId, Box<dyn Fn(&RootState)>)>,
    next_subscriber_id: u64,
    dispatch_count: u64,
}

impl Default for AppStore {
    fn default() -> Self {
        Self::new()
    }
}

impl AppStore {
    pub fn new() -> Self {
        Self {
            state: RootState::initial(),
            middleware: StoreMiddlewareConfig::default(),
            subscribers: Vec::new(),
            next_subscriber_id: 1,
            dispatch_count: 0,
        }
    }

    pub fn with_state(state: RootState) -> Self {
        Self {
            state,
            middleware: StoreMiddlewareConfig::default(),
            subscribers: Vec::new(),
            next_subscriber_id: 1,
            dispatch_count: 0,
        }
    }

    pub const fn middleware(&self) -> StoreMiddlewareConfig {
        self.middleware
    }

    pub fn get_state(&self) -> &RootState {
        &self.state
    }

    pub const fn dispatch_count(&self) -> u64 {
        self.dispatch_count
    }

    pub fn dispatch(&mut self, action: RootAction) {
        let prev = std::mem::take(&mut self.state);
        self.state = root_reducer(prev, &action);
        self.dispatch_count += 1;
        for (_, cb) in &self.subscribers {
            cb(&self.state);
        }
    }

    pub fn subscribe(&mut self, listener: impl Fn(&RootState) + 'static) -> SubscriptionId {
        let id = SubscriptionId(self.next_subscriber_id);
        self.next_subscriber_id += 1;
        self.subscribers.push((id, Box::new(listener)));
        id
    }

    pub fn unsubscribe(&mut self, id: SubscriptionId) {
        self.subscribers.retain(|(sub_id, _)| *sub_id != id);
    }
}

/// Port of `useDispatch()` — dispatches a `RootAction` onto `store`.
pub fn use_dispatch(store: &mut AppStore, action: RootAction) {
    store.dispatch(action);
}

/// Port of `useSelector()` — projects a value from `RootState`.
pub fn use_selector<'a, T>(store: &'a AppStore, selector: impl FnOnce(&'a RootState) -> T) -> T {
    selector(store.get_state())
}
