//! Port of `src/ui/settings/folders/` (13 source files).

use serde::{Deserialize, Serialize};
use serde_json::json;

use super::core::{use_update_settings, SettingsAction};
use super::types::{
    unique_vec, ArchiveFormat, DemosSettings, Folder, Settings, SettingsError, SettingsToast,
    UpdateSettingsOptions,
};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/folders/folder-actions.ts
/// Folder actions matching upstream Redux Toolkit action creators.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
pub enum FolderAction {
    #[serde(rename = "settings/folders/added")]
    Added(String),
    #[serde(rename = "settings/folders/removed")]
    Removed(String),
    #[serde(rename = "settings/folders/updated")]
    Updated(String),
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/folders/use-folders.ts
pub fn use_folders(settings: &Settings) -> &[Folder] {
    &settings.folders
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/folders/use-demos-settings.ts
pub fn use_folder_demos_settings(settings: &Settings) -> &DemosSettings {
    &settings.demos
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/folders/use-current-demo-folder.ts
pub fn use_current_demo_folder(settings: &Settings) -> &str {
    &use_folder_demos_settings(settings).current_folder_path
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/folders/folder-row.tsx
/// Returns `true` if `path` contains `&`, `;`, `@`, or `^` (breaks CS:GO playback).
pub fn path_contains_invalid_csgo_chars(path: &str) -> bool {
    path.chars().any(|c| matches!(c, '&' | ';' | '@' | '^'))
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FolderRowModel {
    pub folder: Folder,
    pub has_invalid_csgo_chars: bool,
}

impl FolderRowModel {
    pub fn from_folder(folder: Folder) -> Self {
        let has_invalid_csgo_chars = path_contains_invalid_csgo_chars(&folder.path);
        Self {
            folder,
            has_invalid_csgo_chars,
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/folders/include-sub-folders-switch.tsx
pub fn include_sub_folders_switch_id(folder_path: &str) -> String {
    format!("include-sub-folders-{folder_path}")
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/folders/use-toggle-folder-sub-folders-inclusion.ts
pub fn toggle_folder_sub_folders_inclusion(
    settings: &Settings,
    folder_path: &str,
    include_sub_folders: bool,
) -> Result<(Settings, SettingsAction, FolderAction), SettingsError> {
    let new_folders: Vec<Folder> = use_folders(settings)
        .iter()
        .map(|folder| {
            if folder.path == folder_path {
                Folder {
                    path: folder.path.clone(),
                    include_sub_folders,
                }
            } else {
                folder.clone()
            }
        })
        .collect();
    let (updated, settings_action) = use_update_settings(
        settings,
        &json!({ "folders": new_folders }),
        Some(UpdateSettingsOptions { preserve_source_array: true }),
    )?;
    Ok((
        updated,
        settings_action,
        FolderAction::Updated(folder_path.to_string()),
    ))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/folders/use-add-folder.tsx
/// Result of attempting to add a demo folder.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum AddFolderOutcome {
    Added {
        settings: Box<Settings>,
        settings_action: SettingsAction,
        folder_action: FolderAction,
    },
    AlreadyExists {
        toast: SettingsToast,
    },
}

pub fn add_folder(settings: &Settings, folder_path: &str) -> Result<AddFolderOutcome, SettingsError> {
    if use_folders(settings).iter().any(|f| f.path == folder_path) {
        return Ok(AddFolderOutcome::AlreadyExists {
            toast: SettingsToast::warning(None, "This folder is already in your settings"),
        });
    }
    let (updated, settings_action) = use_update_settings(
        settings,
        &json!({
            "demos": { "currentFolderPath": folder_path },
            "folders": [{ "path": folder_path, "includeSubFolders": false }],
        }),
        None,
    )?;
    Ok(AddFolderOutcome::Added {
        settings: Box::new(updated),
        settings_action,
        folder_action: FolderAction::Added(folder_path.to_string()),
    })
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/folders/add-folder-button.tsx
pub const ADD_FOLDER_BUTTON_LABEL: &str = "Add a folder";

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/folders/remove-folder-button.tsx
pub fn remove_folder(
    settings: &Settings,
    folder_path: &str,
) -> Result<(Settings, SettingsAction, FolderAction), SettingsError> {
    let current_folder_path = use_current_demo_folder(settings);
    let new_folders: Vec<Folder> = use_folders(settings)
        .iter()
        .filter(|folder| folder.path != folder_path)
        .cloned()
        .collect();
    let new_current_folder_path = if new_folders.is_empty() {
        String::new()
    } else if current_folder_path == folder_path {
        new_folders.last().map(|f| f.path.clone()).unwrap_or_default()
    } else {
        current_folder_path.to_string()
    };
    let (updated, settings_action) = use_update_settings(
        settings,
        &json!({
            "folders": new_folders,
            "demos": { "currentFolderPath": new_current_folder_path },
        }),
        Some(UpdateSettingsOptions { preserve_source_array: true }),
    )?;
    Ok((
        updated,
        settings_action,
        FolderAction::Removed(folder_path.to_string()),
    ))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/folders/demo-archive-extraction-settings.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchiveFormatSwitchModel {
    pub id: String,
    pub format: ArchiveFormat,
    pub label: String,
    pub is_checked: bool,
}

pub fn archive_format_switches(settings: &Settings) -> Vec<ArchiveFormatSwitchModel> {
    ArchiveFormat::ALL
        .iter()
        .map(|&format| ArchiveFormatSwitchModel {
            id: format!("archive-format-{}", format.as_str()),
            format,
            label: format.extension_label(),
            is_checked: settings.auto_extract_demos_from_archives.contains(&format),
        })
        .collect()
}

pub fn toggle_archive_format_extraction(
    settings: &Settings,
    format: ArchiveFormat,
    checked: bool,
) -> Result<(Settings, SettingsAction), SettingsError> {
    let new_formats = if checked {
        let mut list = settings.auto_extract_demos_from_archives.clone();
        list.push(format);
        unique_vec(list)
    } else {
        settings
            .auto_extract_demos_from_archives
            .iter()
            .copied()
            .filter(|&f| f != format)
            .collect()
    };
    use_update_settings(
        settings,
        &json!({ "autoExtractDemosFromArchives": new_formats }),
        Some(UpdateSettingsOptions { preserve_source_array: true }),
    )
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/folders/folders-list.tsx
pub fn folders_list_models(settings: &Settings) -> Vec<FolderRowModel> {
    use_folders(settings)
        .iter()
        .cloned()
        .map(FolderRowModel::from_folder)
        .collect()
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/folders/folders-settings.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FoldersSettingsModel {
    pub archive_switches: Vec<ArchiveFormatSwitchModel>,
    pub folders: Vec<FolderRowModel>,
}

impl FoldersSettingsModel {
    pub fn from_settings(settings: &Settings) -> Self {
        Self {
            archive_switches: archive_format_switches(settings),
            folders: folders_list_models(settings),
        }
    }
}
