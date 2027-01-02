// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/hlae/hlae-actions.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/hlae/hlae-browse-button.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/hlae/hlae-config-folder-path.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/hlae/hlae-install-button.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/hlae/hlae-parameters.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/hlae/hlae-reducer.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/hlae/hlae-update-button.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/hlae/hlae.tsx

use serde::{Deserialize, Serialize};

use super::types::{ButtonVariant, HlaeSettings};

pub const HLAE_WIKI_URL: &str =
    "https://github.com/advancedfx/advancedfx/wiki/Half-Life-Advanced-Effects";

// ---------------------------------------------------------------------------
// hlae-actions.ts & hlae-reducer.ts
// ---------------------------------------------------------------------------

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/hlae/hlae-actions.ts
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum HlaeAction {
    InstallSuccess {
        version: String,
    },
    UpdateSuccess {
        version: String,
    },
    InitializeVideoSuccess {
        hlae_version: Option<String>,
        hlae_update_available: bool,
    },
    VersionChanged {
        version: Option<String>,
        is_update_available: bool,
    },
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/hlae/hlae-reducer.ts
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct HlaeState {
    pub is_update_available: bool,
    pub version: Option<String>,
}

pub fn reduce_hlae_state(state: &HlaeState, action: HlaeAction) -> HlaeState {
    let mut next = state.clone();
    match action {
        HlaeAction::InstallSuccess { version } | HlaeAction::UpdateSuccess { version } => {
            next.version = Some(version);
            next.is_update_available = false;
        }
        HlaeAction::InitializeVideoSuccess {
            hlae_version,
            hlae_update_available,
        } => {
            next.version = hlae_version;
            next.is_update_available = hlae_update_available;
        }
        HlaeAction::VersionChanged {
            version,
            is_update_available,
        } => {
            next.version = version;
            next.is_update_available = is_update_available;
        }
    }
    next
}

// ---------------------------------------------------------------------------
// Buttons & settings inputs
// ---------------------------------------------------------------------------

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/hlae/hlae-browse-button.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HlaeBrowseButtonView {
    pub is_disabled: bool,
}

pub fn build_hlae_browse_button(hlae: &HlaeState) -> HlaeBrowseButtonView {
    HlaeBrowseButtonView {
        is_disabled: hlae.version.is_none(),
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/hlae/hlae-install-button.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HlaeInstallButtonView {
    pub is_disabled: bool,
    pub is_installing: bool,
}

pub fn build_hlae_install_button(hlae: &HlaeState, is_installing: bool) -> HlaeInstallButtonView {
    HlaeInstallButtonView {
        is_disabled: hlae.version.is_some(),
        is_installing,
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/hlae/hlae-update-button.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HlaeUpdateButtonView {
    pub is_disabled: bool,
    pub variant: ButtonVariant,
}

pub fn build_hlae_update_button(hlae: &HlaeState, is_updating: bool) -> HlaeUpdateButtonView {
    HlaeUpdateButtonView {
        is_disabled: !hlae.is_update_available || is_updating,
        variant: if hlae.is_update_available {
            ButtonVariant::Primary
        } else {
            ButtonVariant::Default
        },
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/hlae/hlae-config-folder-path.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HlaeConfigFolderPathView {
    pub checkbox_label: String,
    pub input_label: String,
    pub placeholder: String,
    pub dialog_title: String,
    pub path: String,
    pub is_checked: bool,
    pub is_input_disabled: bool,
    pub is_select_button_disabled: bool,
    pub is_reveal_button_disabled: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum HlaeConfigFolderToggleOutcome {
    Updated {
        config_folder_enabled: bool,
        config_folder_path: String,
    },
    Cancelled,
}

pub fn build_hlae_config_folder_path_view(settings: &HlaeSettings) -> HlaeConfigFolderPathView {
    let disabled = !settings.config_folder_enabled;
    HlaeConfigFolderPathView {
        checkbox_label: "Enable config folder".to_string(),
        input_label: "Config folder".to_string(),
        placeholder: "Config folder".to_string(),
        dialog_title: "Select config folder".to_string(),
        path: settings.config_folder_path.clone(),
        is_checked: settings.config_folder_enabled,
        is_input_disabled: disabled,
        is_select_button_disabled: disabled,
        is_reveal_button_disabled: disabled,
    }
}

pub fn apply_hlae_config_folder_toggle(
    settings: &mut HlaeSettings,
    checked: bool,
    folder_exists: bool,
    picked_folder: Option<String>,
) -> HlaeConfigFolderToggleOutcome {
    if checked && !folder_exists {
        match picked_folder {
            Some(folder) if !folder.is_empty() => {
                settings.config_folder_path = folder.clone();
                settings.config_folder_enabled = true;
                HlaeConfigFolderToggleOutcome::Updated {
                    config_folder_enabled: true,
                    config_folder_path: folder,
                }
            }
            _ => HlaeConfigFolderToggleOutcome::Cancelled,
        }
    } else {
        settings.config_folder_enabled = checked;
        HlaeConfigFolderToggleOutcome::Updated {
            config_folder_enabled: checked,
            config_folder_path: settings.config_folder_path.clone(),
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/hlae/hlae-parameters.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HlaeParametersView {
    pub label: String,
    pub value: String,
}

pub fn build_hlae_parameters_view(settings: &HlaeSettings) -> HlaeParametersView {
    HlaeParametersView {
        label: "Parameters".to_string(),
        value: settings.parameters.clone().unwrap_or_default(),
    }
}

pub fn apply_hlae_parameters_change(settings: &mut HlaeSettings, value: impl Into<String>) {
    settings.parameters = Some(value.into());
}

// ---------------------------------------------------------------------------
// hlae.tsx
// ---------------------------------------------------------------------------

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/hlae/hlae.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HlaeSectionView {
    pub name: String,
    pub website_link: String,
    pub installed_version: Option<String>,
    pub install_button: HlaeInstallButtonView,
    pub update_button: HlaeUpdateButtonView,
    pub browse_button: HlaeBrowseButtonView,
    pub config_folder: HlaeConfigFolderPathView,
    pub parameters: HlaeParametersView,
}

pub fn build_hlae_section(
    hlae: &HlaeState,
    settings: &HlaeSettings,
    is_hlae_enabled: bool,
    is_installing: bool,
    is_updating: bool,
) -> Option<HlaeSectionView> {
    if !is_hlae_enabled {
        return None;
    }
    Some(HlaeSectionView {
        name: "HLAE".to_string(),
        website_link: HLAE_WIKI_URL.to_string(),
        installed_version: hlae.version.clone(),
        install_button: build_hlae_install_button(hlae, is_installing),
        update_button: build_hlae_update_button(hlae, is_updating),
        browse_button: build_hlae_browse_button(hlae),
        config_folder: build_hlae_config_folder_path_view(settings),
        parameters: build_hlae_parameters_view(settings),
    })
}
