//! Sequence player camera and custom camera management view models and tables.

use serde::{Deserialize, Serialize};

use super::sequence_form::get_sequence_player_color;
use super::types::{
    CheckboxDescriptor, CustomCameraFocus, InputDescriptor, MatchSnapshot, PlayerCameraFocus,
    SelectOption, SortDirection, TableColumnDef, TableSortConfig, WeaponType,
};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/cameras/generate-cameras-form.ts
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum KillCameraPov {
    Killer,
    Victim,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GenerateCamerasForm {
    pub player_focus_steam_id: Option<String>,
    pub kill_camera_pov: Option<KillCameraPov>,
    pub before_kill_delay_seconds: i64,
}

impl Default for GenerateCamerasForm {
    fn default() -> Self {
        Self {
            player_focus_steam_id: None,
            kill_camera_pov: None,
            before_kill_delay_seconds: 2,
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/cameras/focus-camera-kill-pov-input.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KillFocusCameraPovSelectViewModel {
    pub checkbox: CheckboxDescriptor,
    pub is_options_visible: bool,
    pub options: Vec<SelectOption<KillCameraPov>>,
    pub selected_pov: KillCameraPov,
    pub seconds_input: InputDescriptor,
}

pub fn build_kill_focus_camera_pov_select(
    pov: Option<KillCameraPov>,
    before_kill_delay_seconds: i64,
) -> KillFocusCameraPovSelectViewModel {
    let has_pov_selected = pov.is_some();
    let options = vec![
        SelectOption {
            value: KillCameraPov::Killer,
            label: String::from("Killer"),
        },
        SelectOption {
            value: KillCameraPov::Victim,
            label: String::from("Victim"),
        },
    ];

    KillFocusCameraPovSelectViewModel {
        checkbox: CheckboxDescriptor {
            label: String::from(
                "Focus the camera on the killer or victim a few seconds before each kill",
            ),
            is_checked: has_pov_selected,
            is_disabled: false,
        },
        is_options_visible: has_pov_selected,
        options,
        selected_pov: pov.unwrap_or(KillCameraPov::Killer),
        seconds_input: InputDescriptor {
            label: String::from("Seconds"),
            placeholder: String::from("1"),
            value: before_kill_delay_seconds.to_string(),
            min: Some(1),
            max: Some(30),
            is_disabled: !has_pov_selected,
        },
    }
}

pub fn toggle_kill_camera_pov(is_checked: bool) -> Option<KillCameraPov> {
    if is_checked {
        Some(KillCameraPov::Killer)
    } else {
        None
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/cameras/generate-cameras-dialog.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GenerateCamerasDialogSummary {
    pub title: String,
    pub start_tick: i64,
    pub end_tick: i64,
    pub duration_seconds: i64,
    pub submit_label: String,
}

pub fn build_generate_cameras_dialog_summary(
    start_tick: i64,
    end_tick: i64,
    tickrate: f64,
) -> GenerateCamerasDialogSummary {
    let duration_seconds = if tickrate > 0.0 {
        ((end_tick - start_tick) as f64 / tickrate).round() as i64
    } else {
        0
    };

    GenerateCamerasDialogSummary {
        title: String::from("Generate cameras"),
        start_tick,
        end_tick,
        duration_seconds,
        submit_label: String::from("Generate"),
    }
}

/// Pure camera generator matching `GenerateCamerasDialog.onSubmit`.
pub fn generate_player_cameras(
    form: &GenerateCamerasForm,
    start_tick: i64,
    end_tick: i64,
    match_data: &MatchSnapshot,
) -> Vec<PlayerCameraFocus> {
    let mut cameras = Vec::new();

    if let Some(ref focus_steam_id) = form.player_focus_steam_id
        && !focus_steam_id.is_empty()
    {
        let player_name = match_data
            .players
            .iter()
            .find(|p| &p.steam_id == focus_steam_id)
            .map(|p| p.name.clone())
            .unwrap_or_default();
        cameras.push(PlayerCameraFocus {
            tick: start_tick,
            player_steam_id: focus_steam_id.clone(),
            player_name,
        });
    }

    if let Some(pov) = form.kill_camera_pov {
        let offset_ticks = form.before_kill_delay_seconds as f64 * match_data.tickrate;
        let kills_in_sequence = match_data
            .kills
            .iter()
            .filter(|kill| kill.tick >= start_tick && kill.tick <= end_tick);

        match pov {
            KillCameraPov::Killer => {
                for kill in kills_in_sequence {
                    if kill.weapon_type == WeaponType::World {
                        continue;
                    }
                    cameras.push(PlayerCameraFocus {
                        tick: (kill.tick as f64 - offset_ticks).round() as i64,
                        player_steam_id: kill.killer_steam_id.clone(),
                        player_name: kill.killer_name.clone(),
                    });
                }
            }
            KillCameraPov::Victim => {
                for kill in kills_in_sequence {
                    cameras.push(PlayerCameraFocus {
                        tick: (kill.tick as f64 - offset_ticks).round() as i64,
                        player_steam_id: kill.victim_steam_id.clone(),
                        player_name: kill.victim_name.clone(),
                    });
                }
            }
        }
    }

    cameras
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/cameras/manage-custom-cameras-buttons.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ManageCustomCamerasButtonsViewModel {
    pub clear_label: String,
}

pub fn build_manage_custom_cameras_buttons() -> ManageCustomCamerasButtonsViewModel {
    ManageCustomCamerasButtonsViewModel {
        clear_label: String::from("Clear"),
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/cameras/manage-player-cameras-buttons.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ManagePlayerCamerasButtonsViewModel {
    pub generate_label: String,
    pub clear_label: String,
}

pub fn build_manage_player_cameras_buttons() -> ManagePlayerCamerasButtonsViewModel {
    ManagePlayerCamerasButtonsViewModel {
        generate_label: String::from("Generate"),
        clear_label: String::from("Clear"),
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/cameras/sequence-custom-cameras-table.tsx
pub fn custom_camera_row_id(row: &CustomCameraFocus) -> String {
    format!("{}-{}", row.tick, row.id)
}

pub fn sequence_custom_cameras_columns() -> Vec<TableColumnDef> {
    vec![
        TableColumnDef {
            id: String::from("tick"),
            accessor: String::from("tick"),
            header_text: String::from("Tick"),
            header_tooltip: String::from("Tick"),
            width: 130,
            cell_kind: String::from("TickCell"),
            allow_sort: false,
            allow_resize: false,
            allow_move: true,
        },
        TableColumnDef {
            id: String::from("camera-name"),
            accessor: String::from("name"),
            header_text: String::from("Name"),
            header_tooltip: String::from("Name"),
            width: 200,
            cell_kind: String::from("NameCell"),
            allow_sort: false,
            allow_resize: true,
            allow_move: false,
        },
        TableColumnDef {
            id: String::from("actions"),
            accessor: String::from("id"),
            header_text: String::from("Actions"),
            header_tooltip: String::from("Actions"),
            width: 130,
            cell_kind: String::from("ActionsCell"),
            allow_sort: false,
            allow_resize: false,
            allow_move: false,
        },
    ]
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SequenceCustomCamerasTableViewModel {
    pub heading: String,
    pub camera_count: usize,
    pub columns: Vec<TableColumnDef>,
    pub rows: Vec<CustomCameraFocus>,
    pub sorted_column: TableSortConfig,
    pub controls: ManageCustomCamerasButtonsViewModel,
}

pub fn build_sequence_custom_cameras_table(
    cameras: &[CustomCameraFocus],
) -> SequenceCustomCamerasTableViewModel {
    let mut rows = cameras.to_vec();
    rows.sort_by(|a, b| b.tick.cmp(&a.tick));
    let camera_count = rows.len();

    SequenceCustomCamerasTableViewModel {
        heading: format!("Custom cameras ({camera_count})"),
        camera_count,
        columns: sequence_custom_cameras_columns(),
        rows,
        sorted_column: TableSortConfig {
            id: String::from("tick"),
            direction: SortDirection::Desc,
        },
        controls: build_manage_custom_cameras_buttons(),
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/cameras/sequence-player-cameras-table.tsx
pub fn player_camera_row_id(row: &PlayerCameraFocus) -> String {
    format!("{}-{}", row.tick, row.player_steam_id)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerCameraSelectOption {
    pub value: String,
    pub label: String,
    pub color: String,
}

pub fn build_player_camera_select_options(
    match_data: &MatchSnapshot,
) -> Vec<PlayerCameraSelectOption> {
    match_data
        .players
        .iter()
        .enumerate()
        .map(|(index, player)| PlayerCameraSelectOption {
            value: player.steam_id.clone(),
            label: player.name.clone(),
            color: get_sequence_player_color(index).to_string(),
        })
        .collect()
}

pub fn sequence_player_cameras_columns() -> Vec<TableColumnDef> {
    vec![
        TableColumnDef {
            id: String::from("tick"),
            accessor: String::from("tick"),
            header_text: String::from("Tick"),
            header_tooltip: String::from("Tick"),
            width: 130,
            cell_kind: String::from("TickCell"),
            allow_sort: false,
            allow_resize: false,
            allow_move: true,
        },
        TableColumnDef {
            id: String::from("player-name"),
            accessor: String::from("playerName"),
            header_text: String::from("Player"),
            header_tooltip: String::from("Player"),
            width: 200,
            cell_kind: String::from("PlayerNameCell"),
            allow_sort: false,
            allow_resize: true,
            allow_move: false,
        },
        TableColumnDef {
            id: String::from("actions"),
            accessor: String::from("playerSteamId"),
            header_text: String::from("Actions"),
            header_tooltip: String::from("Actions"),
            width: 130,
            cell_kind: String::from("ActionsCell"),
            allow_sort: false,
            allow_resize: false,
            allow_move: false,
        },
    ]
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SequencePlayerCamerasTableViewModel {
    pub heading: String,
    pub camera_count: usize,
    pub columns: Vec<TableColumnDef>,
    pub rows: Vec<PlayerCameraFocus>,
    pub player_options: Vec<PlayerCameraSelectOption>,
    pub sorted_column: TableSortConfig,
    pub controls: ManagePlayerCamerasButtonsViewModel,
}

pub fn build_sequence_player_cameras_table(
    cameras: &[PlayerCameraFocus],
    match_data: &MatchSnapshot,
) -> SequencePlayerCamerasTableViewModel {
    let mut rows = cameras.to_vec();
    rows.sort_by(|a, b| b.tick.cmp(&a.tick));
    let camera_count = rows.len();

    SequencePlayerCamerasTableViewModel {
        heading: format!("Player cameras ({camera_count})"),
        camera_count,
        columns: sequence_player_cameras_columns(),
        rows,
        player_options: build_player_camera_select_options(match_data),
        sorted_column: TableSortConfig {
            id: String::from("tick"),
            direction: SortDirection::Desc,
        },
        controls: build_manage_player_cameras_buttons(),
    }
}
