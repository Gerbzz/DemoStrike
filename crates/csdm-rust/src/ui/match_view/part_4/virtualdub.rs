//! VirtualDub video encoder sub-state, actions, reducer, selectors, and view models.

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/virtualdub/use-is-virtual-dub-installed.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/virtualdub/use-virtual-dub-state.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/virtualdub/virtual-dub-actions.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/virtualdub/virtual-dub-browse-button.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/virtualdub/virtual-dub-install-button.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/virtualdub/virtual-dub-reducer.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/virtualdub/virtual-dub.tsx

use super::types::{EncoderSoftware, RecordingOutput, VIRTUALDUB_VERSION};
use super::video::VideoState;
use serde::{Deserialize, Serialize};

pub const VIRTUALDUB_WEBSITE_LINK: &str = "http://www.virtualdub.org/";

// ---------------------------------------------------------------------------
// virtual-dub-actions.ts
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum VirtualDubAction {
    InstallVirtualDubSuccess { version: String },
    InitializeVideoSuccess { virtual_dub_version: Option<String> },
}

// ---------------------------------------------------------------------------
// virtual-dub-reducer.ts
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct VirtualDubState {
    pub version: Option<String>,
}

pub fn virtual_dub_reducer(state: &VirtualDubState, action: &VirtualDubAction) -> VirtualDubState {
    let mut next = state.clone();
    match action {
        VirtualDubAction::InstallVirtualDubSuccess { version } => {
            next.version = Some(version.clone());
        }
        VirtualDubAction::InitializeVideoSuccess {
            virtual_dub_version,
        } => {
            next.version = virtual_dub_version.clone();
        }
    }
    next
}

// ---------------------------------------------------------------------------
// use-virtual-dub-state.ts / use-is-virtual-dub-installed.ts
// ---------------------------------------------------------------------------

pub fn select_virtual_dub_state(video_state: &VideoState) -> &VirtualDubState {
    &video_state.virtual_dub
}

pub fn is_virtual_dub_installed(state: &VirtualDubState) -> bool {
    state.version.is_some()
}

// ---------------------------------------------------------------------------
// virtual-dub-browse-button.tsx / virtual-dub-install-button.tsx / virtual-dub.tsx
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VirtualDubBrowseButtonProps {
    pub is_disabled: bool,
}

pub fn build_virtual_dub_browse_button_props(state: &VirtualDubState) -> VirtualDubBrowseButtonProps {
    VirtualDubBrowseButtonProps {
        is_disabled: !is_virtual_dub_installed(state),
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VirtualDubInstallButtonProps {
    pub is_disabled: bool,
    pub is_installing: bool,
    pub toast_id: String,
}

pub fn build_virtual_dub_install_button_props(
    state: &VirtualDubState,
    is_installing: bool,
) -> VirtualDubInstallButtonProps {
    VirtualDubInstallButtonProps {
        is_disabled: is_virtual_dub_installed(state),
        is_installing,
        toast_id: "vb-installation".to_string(),
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VirtualDubPanelModel {
    pub name: String,
    pub website_link: String,
    pub version: Option<String>,
    pub install_button: VirtualDubInstallButtonProps,
    pub browse_button: VirtualDubBrowseButtonProps,
}

pub fn build_virtual_dub_panel_model(
    state: &VirtualDubState,
    encoder_software: EncoderSoftware,
    recording_output: RecordingOutput,
    is_installing: bool,
) -> Option<VirtualDubPanelModel> {
    if encoder_software != EncoderSoftware::VirtualDub {
        return None;
    }
    if recording_output == RecordingOutput::Images {
        return None;
    }

    let version = if is_virtual_dub_installed(state) {
        Some(VIRTUALDUB_VERSION.to_string())
    } else {
        None
    };

    Some(VirtualDubPanelModel {
        name: "VirtualDub".to_string(),
        website_link: VIRTUALDUB_WEBSITE_LINK.to_string(),
        version,
        install_button: build_virtual_dub_install_button_props(state, is_installing),
        browse_button: build_virtual_dub_browse_button_props(state),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn virtual_dub_reducer_and_panel_visibility() {
        let state = VirtualDubState::default();
        assert!(!is_virtual_dub_installed(&state));
        assert!(build_virtual_dub_browse_button_props(&state).is_disabled);
        assert!(!build_virtual_dub_install_button_props(&state, false).is_disabled);

        let installed = virtual_dub_reducer(
            &state,
            &VirtualDubAction::InstallVirtualDubSuccess {
                version: "1.10.4".to_string(),
            },
        );
        assert!(is_virtual_dub_installed(&installed));
        assert!(!build_virtual_dub_browse_button_props(&installed).is_disabled);
        assert!(build_virtual_dub_install_button_props(&installed, false).is_disabled);

        assert!(build_virtual_dub_panel_model(
            &installed,
            EncoderSoftware::FFmpeg,
            RecordingOutput::Video,
            false
        )
        .is_none());
        assert!(build_virtual_dub_panel_model(
            &installed,
            EncoderSoftware::VirtualDub,
            RecordingOutput::Images,
            false
        )
        .is_none());
        let panel = build_virtual_dub_panel_model(
            &installed,
            EncoderSoftware::VirtualDub,
            RecordingOutput::Video,
            false,
        )
        .unwrap();
        assert_eq!(panel.version.as_deref(), Some(VIRTUALDUB_VERSION));
        assert_eq!(panel.website_link, VIRTUALDUB_WEBSITE_LINK);

        let reset = virtual_dub_reducer(
            &installed,
            &VirtualDubAction::InitializeVideoSuccess {
                virtual_dub_version: None,
            },
        );
        assert!(!is_virtual_dub_installed(&reset));
    }
}
