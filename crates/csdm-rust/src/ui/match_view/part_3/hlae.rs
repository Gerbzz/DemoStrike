//! HLAE video state selectors.
//!
//! Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/hlae/use-hlae-state.ts
//! Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/hlae/use-installed-hlae-version.ts
//! Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/hlae/use-is-hlae-enabled.ts
//! Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/hlae/use-is-hlae-installed.ts
//! Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/hlae/use-is-hlae-update-available.ts

use serde::{Deserialize, Serialize};

use super::types::{RecordingSystem, VideoSettings};

/// State slice matching `csdm/ui/match/video/hlae/hlae-reducer` (`HlaeState`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HlaeState {
    pub is_update_available: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
}

/// Actions affecting [`HlaeState`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum HlaeAction {
    InstallSuccess { version: String },
    UpdateSuccess { version: String },
    InitializeVideoSuccess {
        hlae_version: Option<String>,
        hlae_update_available: bool,
    },
    VersionChanged {
        version: Option<String>,
        is_update_available: bool,
    },
}

/// Pure reducer matching `hlaeReducer`.
pub fn reduce_hlae_state(_state: &HlaeState, action: HlaeAction) -> HlaeState {
    match action {
        HlaeAction::InstallSuccess { version } | HlaeAction::UpdateSuccess { version } => HlaeState {
            version: Some(version),
            is_update_available: false,
        },
        HlaeAction::InitializeVideoSuccess {
            hlae_version,
            hlae_update_available,
        } => HlaeState {
            version: hlae_version,
            is_update_available: hlae_update_available,
        },
        HlaeAction::VersionChanged {
            version,
            is_update_available,
        } => HlaeState {
            version,
            is_update_available,
        },
    }
}

/// Container slice exposing `video.hlae` for selector parity.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoHlaeSlice {
    pub hlae: HlaeState,
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/hlae/use-hlae-state.ts
pub fn select_hlae_state(video: &VideoHlaeSlice) -> &HlaeState {
    &video.hlae
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/hlae/use-installed-hlae-version.ts
pub fn select_installed_hlae_version(hlae_state: &HlaeState) -> Option<&str> {
    hlae_state.version.as_deref()
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/hlae/use-is-hlae-enabled.ts
pub fn select_is_hlae_enabled(settings: &VideoSettings) -> bool {
    settings.recording_system == RecordingSystem::Hlae
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/hlae/use-is-hlae-installed.ts
pub fn select_is_hlae_installed(hlae_state: &HlaeState) -> bool {
    hlae_state.version.is_some()
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/hlae/use-is-hlae-update-available.ts
pub fn select_is_hlae_update_available(hlae_state: &HlaeState) -> bool {
    hlae_state.is_update_available
}
