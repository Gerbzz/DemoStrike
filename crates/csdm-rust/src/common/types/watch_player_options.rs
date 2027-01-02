// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/watch-player-options.ts
use std::fmt;
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use super::perspective::Perspective;

pub type OnGameStartCallback = Arc<dyn Fn() + Send + Sync>;

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WatchPlayerOptions {
    pub demo_path: String,
    pub steam_id: String,
    pub perspective: Perspective,
    #[serde(skip)]
    pub on_game_start: Option<OnGameStartCallback>,
}

impl WatchPlayerOptions {
    pub fn trigger_on_game_start(&self) {
        if let Some(callback) = &self.on_game_start {
            callback();
        }
    }
}

impl fmt::Debug for WatchPlayerOptions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("WatchPlayerOptions")
            .field("demo_path", &self.demo_path)
            .field("steam_id", &self.steam_id)
            .field("perspective", &self.perspective)
            .field("on_game_start", &self.on_game_start.as_ref().map(|_| "<fn>"))
            .finish()
    }
}

impl PartialEq for WatchPlayerOptions {
    fn eq(&self, other: &Self) -> bool {
        self.demo_path == other.demo_path
            && self.steam_id == other.steam_id
            && self.perspective == other.perspective
    }
}

impl Eq for WatchPlayerOptions {}
