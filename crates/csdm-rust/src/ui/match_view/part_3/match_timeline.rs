//! Match timeline layout math, marker geometry, tooltips, and context menus.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::sequence_form::get_sequence_player_color;
use super::types::{
    BombDefusedSnapshot, BombExplodedSnapshot, BombPlantedSnapshot, CameraDefinition,
    ContextMenuEntry, CustomCameraFocus, KillSnapshot, MatchSnapshot, PlayerCameraFocus,
    RoundSnapshot,
};

/// Context menu actions produced by timeline items and ticks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum TimelineAction {
    SetStartTick {
        tick: i64,
    },
    SetEndTick {
        tick: i64,
    },
    OpenSelectSecondsDialog {
        tick: i64,
        position: TickPosition,
        operation: TickOperation,
    },
    OpenFocusCameraSecondsDialog {
        tick: i64,
        player_steam_id: String,
    },
    SetCameraOnPlayerAtTick {
        tick: i64,
        player_steam_id: String,
    },
    SetCameraAtTick {
        tick: i64,
        camera_id: String,
    },
    RemoveCameraAtTick {
        tick: i64,
    },
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/match-timeline/select-seconds-dialog.tsx
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TickPosition {
    Start,
    End,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TickOperation {
    Minus,
    Plus,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SelectSecondsDialogState {
    pub tick: i64,
    pub operation: TickOperation,
    pub seconds_input: String,
    pub title: String,
    pub placeholder: String,
}

impl SelectSecondsDialogState {
    pub fn new(tick: i64, operation: TickOperation) -> Self {
        Self {
            tick,
            operation,
            seconds_input: String::new(),
            title: String::from("Enter the number of seconds"),
            placeholder: String::from("10"),
        }
    }

    /// Evaluates the adjusted tick matching `SelectSecondsDialog.submit`.
    /// Returns `Some(new_tick)` only when `0 < new_tick < tick_count`.
    pub fn compute_submit_tick(&self, tickrate: f64, tick_count: i64) -> Option<i64> {
        let trimmed = self.seconds_input.trim();
        let seconds_as_number: f64 = if trimmed.is_empty() {
            0.0
        } else {
            trimmed.parse::<f64>().ok()?
        };
        if !seconds_as_number.is_finite() {
            return None;
        }
        let ticks = seconds_as_number * tickrate;
        let new_tick = match self.operation {
            TickOperation::Minus => self.tick as f64 - ticks,
            TickOperation::Plus => self.tick as f64 + ticks,
        };
        if new_tick > 0.0 && new_tick < tick_count as f64 {
            Some(new_tick.round() as i64)
        } else {
            None
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/match-timeline/tick.tsx
pub fn format_tick_label(tick: i64) -> String {
    format!("Tick {tick}")
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/match-timeline/time-marker.tsx
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TimeMarkerDescriptor {
    pub tick: i64,
    pub x: f64,
    pub text: String,
}

pub fn build_time_marker(tick: i64, pixels_per_tick: f64, text: impl Into<String>) -> TimeMarkerDescriptor {
    TimeMarkerDescriptor {
        tick,
        x: tick as f64 * pixels_per_tick,
        text: text.into(),
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/match-timeline/camera-marker.tsx
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CameraMarkerDescriptor {
    pub tick: i64,
    pub x: f64,
    pub background_color: String,
}

pub fn build_camera_marker(
    tick: i64,
    pixels_per_tick: f64,
    background_color: impl Into<String>,
) -> CameraMarkerDescriptor {
    CameraMarkerDescriptor {
        tick,
        x: tick as f64 * pixels_per_tick,
        background_color: background_color.into(),
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/match-timeline/focus-camera-on-event-sub-context-menu.tsx
pub const FOCUS_CAMERA_PRESET_SECONDS: &[i64] = &[1, 2, 3, 4, 5, 10];

pub fn build_focus_camera_on_event_submenu(
    label: impl Into<String>,
    start_tick: i64,
    event_tick: i64,
    tickrate: f64,
    player_steam_id: &str,
) -> ContextMenuEntry<TimelineAction> {
    let mut items = Vec::with_capacity(FOCUS_CAMERA_PRESET_SECONDS.len() + 2);
    items.push(ContextMenuEntry::Item {
        label: String::from("At the start of the sequence"),
        is_disabled: false,
        action: TimelineAction::SetCameraOnPlayerAtTick {
            tick: start_tick,
            player_steam_id: player_steam_id.to_string(),
        },
    });

    for &second in FOCUS_CAMERA_PRESET_SECONDS {
        let label_text = if second == 1 {
            String::from("1 second before")
        } else {
            format!("{second} seconds before")
        };
        items.push(ContextMenuEntry::Item {
            label: label_text,
            is_disabled: false,
            action: TimelineAction::SetCameraOnPlayerAtTick {
                tick: event_tick - (second as f64 * tickrate).round() as i64,
                player_steam_id: player_steam_id.to_string(),
            },
        });
    }

    items.push(ContextMenuEntry::Item {
        label: String::from("X seconds before"),
        is_disabled: false,
        action: TimelineAction::OpenFocusCameraSecondsDialog {
            tick: event_tick,
            player_steam_id: player_steam_id.to_string(),
        },
    });

    ContextMenuEntry::SubMenu {
        label: label.into(),
        items,
    }
}

fn push_tick_boundary_entries(
    items: &mut Vec<ContextMenuEntry<TimelineAction>>,
    tick: i64,
    event_noun: &str,
) {
    items.push(ContextMenuEntry::Item {
        label: format!("Set the tick of the {event_noun} as start tick"),
        is_disabled: false,
        action: TimelineAction::SetStartTick { tick },
    });
    items.push(ContextMenuEntry::Item {
        label: format!("Set the tick of the {event_noun} minus X seconds as start tick"),
        is_disabled: false,
        action: TimelineAction::OpenSelectSecondsDialog {
            tick,
            position: TickPosition::Start,
            operation: TickOperation::Minus,
        },
    });
    items.push(ContextMenuEntry::Item {
        label: format!("Set the tick of the {event_noun} plus X seconds as start tick"),
        is_disabled: false,
        action: TimelineAction::OpenSelectSecondsDialog {
            tick,
            position: TickPosition::Start,
            operation: TickOperation::Plus,
        },
    });
    items.push(ContextMenuEntry::Separator);
    items.push(ContextMenuEntry::Item {
        label: format!("Set the tick of the {event_noun} as end tick"),
        is_disabled: false,
        action: TimelineAction::SetEndTick { tick },
    });
    items.push(ContextMenuEntry::Item {
        label: format!("Set the tick of the {event_noun} minus X seconds as end tick"),
        is_disabled: false,
        action: TimelineAction::OpenSelectSecondsDialog {
            tick,
            position: TickPosition::End,
            operation: TickOperation::Minus,
        },
    });
    items.push(ContextMenuEntry::Item {
        label: format!("Set the tick of the {event_noun} plus X seconds as end tick"),
        is_disabled: false,
        action: TimelineAction::OpenSelectSecondsDialog {
            tick,
            position: TickPosition::End,
            operation: TickOperation::Plus,
        },
    });
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/match-timeline/bomb-defused-item.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BombDefusedItemViewModel {
    pub tick_label: String,
    pub tooltip: String,
    pub icon_size: u32,
    pub context_menu: Vec<ContextMenuEntry<TimelineAction>>,
}

pub fn build_bomb_defused_item(
    bomb_defused: &BombDefusedSnapshot,
    sequence_start_tick: i64,
    tickrate: f64,
    icon_size: u32,
) -> BombDefusedItemViewModel {
    let mut context_menu = vec![
        build_focus_camera_on_event_submenu(
            "Focus camera on defuser",
            sequence_start_tick,
            bomb_defused.tick,
            tickrate,
            &bomb_defused.defuser_steam_id,
        ),
        ContextMenuEntry::Separator,
    ];
    push_tick_boundary_entries(&mut context_menu, bomb_defused.tick, "bomb defused");

    BombDefusedItemViewModel {
        tick_label: format_tick_label(bomb_defused.tick),
        tooltip: format!(
            "Bomb defused by {} on site {}",
            bomb_defused.defuser_name, bomb_defused.site
        ),
        icon_size,
        context_menu,
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/match-timeline/bomb-exploded-item.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BombExplodedItemViewModel {
    pub tick_label: String,
    pub tooltip: String,
    pub icon_size: u32,
    pub context_menu: Vec<ContextMenuEntry<TimelineAction>>,
}

pub fn build_bomb_exploded_item(
    bomb_exploded: &BombExplodedSnapshot,
    sequence_start_tick: i64,
    tickrate: f64,
    icon_size: u32,
) -> BombExplodedItemViewModel {
    let mut context_menu = vec![
        build_focus_camera_on_event_submenu(
            "Focus camera on planter",
            sequence_start_tick,
            bomb_exploded.tick,
            tickrate,
            &bomb_exploded.planter_steam_id,
        ),
        ContextMenuEntry::Separator,
    ];
    push_tick_boundary_entries(&mut context_menu, bomb_exploded.tick, "bomb exploded");

    BombExplodedItemViewModel {
        tick_label: format_tick_label(bomb_exploded.tick),
        tooltip: format!("Bomb exploded on site {}", bomb_exploded.site),
        icon_size,
        context_menu,
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/match-timeline/bomb-planted-item.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BombPlantedItemViewModel {
    pub tick_label: String,
    pub tooltip: String,
    pub icon_size: u32,
    pub context_menu: Vec<ContextMenuEntry<TimelineAction>>,
}

pub fn build_bomb_planted_item(
    bomb_planted: &BombPlantedSnapshot,
    sequence_start_tick: i64,
    tickrate: f64,
    icon_size: u32,
) -> BombPlantedItemViewModel {
    let mut context_menu = vec![
        build_focus_camera_on_event_submenu(
            "Focus camera on planter",
            sequence_start_tick,
            bomb_planted.tick,
            tickrate,
            &bomb_planted.planter_steam_id,
        ),
        ContextMenuEntry::Separator,
    ];
    push_tick_boundary_entries(&mut context_menu, bomb_planted.tick, "bomb planted");

    BombPlantedItemViewModel {
        tick_label: format_tick_label(bomb_planted.tick),
        tooltip: format!(
            "Bomb planted by {} on site {}",
            bomb_planted.planter_name, bomb_planted.site
        ),
        icon_size,
        context_menu,
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/match-timeline/camera-item.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerCameraItemViewModel {
    pub tick_label: String,
    pub tooltip: String,
    pub color: String,
    pub context_menu: Vec<ContextMenuEntry<TimelineAction>>,
}

pub fn build_player_camera_item(
    camera: &PlayerCameraFocus,
    match_data: &MatchSnapshot,
) -> Option<PlayerCameraItemViewModel> {
    let player_index = match_data
        .players
        .iter()
        .position(|p| p.steam_id == camera.player_steam_id)?;

    Some(PlayerCameraItemViewModel {
        tick_label: format_tick_label(camera.tick),
        tooltip: format!("Camera on {}", camera.player_name),
        color: get_sequence_player_color(player_index).to_string(),
        context_menu: vec![ContextMenuEntry::Item {
            label: String::from("Remove"),
            is_disabled: false,
            action: TimelineAction::RemoveCameraAtTick { tick: camera.tick },
        }],
    })
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/match-timeline/custom-camera-item.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomCameraItemViewModel {
    pub tick_label: String,
    pub tooltip: String,
    pub color: String,
    pub context_menu: Vec<ContextMenuEntry<TimelineAction>>,
}

pub fn build_custom_camera_item(camera: &CustomCameraFocus) -> CustomCameraItemViewModel {
    CustomCameraItemViewModel {
        tick_label: format_tick_label(camera.tick),
        tooltip: camera.name.clone(),
        color: camera.color.clone(),
        context_menu: vec![ContextMenuEntry::Item {
            label: String::from("Remove"),
            is_disabled: false,
            action: TimelineAction::RemoveCameraAtTick { tick: camera.tick },
        }],
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/match-timeline/kill-item.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KillItemViewModel {
    pub tick_label: String,
    pub kill: KillSnapshot,
    pub icon_size: u32,
    pub context_menu: Vec<ContextMenuEntry<TimelineAction>>,
}

pub fn build_kill_item(
    kill: &KillSnapshot,
    sequence_start_tick: i64,
    tickrate: f64,
    icon_size: u32,
) -> KillItemViewModel {
    let mut context_menu = vec![
        build_focus_camera_on_event_submenu(
            "Focus camera on killer",
            sequence_start_tick,
            kill.tick,
            tickrate,
            &kill.killer_steam_id,
        ),
        build_focus_camera_on_event_submenu(
            "Focus camera on victim",
            sequence_start_tick,
            kill.tick,
            tickrate,
            &kill.victim_steam_id,
        ),
        ContextMenuEntry::Separator,
    ];
    push_tick_boundary_entries(&mut context_menu, kill.tick, "kill");

    KillItemViewModel {
        tick_label: format_tick_label(kill.tick),
        kill: kill.clone(),
        icon_size,
        context_menu,
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/match-timeline/round-item.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoundItemViewModel {
    pub title_label: String,
    pub ticks_label: String,
    pub has_comment: bool,
    pub comment_tooltip: Option<String>,
    pub context_menu: Vec<ContextMenuEntry<TimelineAction>>,
}

pub fn build_round_item(round: &RoundSnapshot, ticks_per_second: f64) -> RoundItemViewModel {
    let duration_seconds = if ticks_per_second > 0.0 {
        ((round.end_tick - round.start_tick) as f64 / ticks_per_second).round() as i64
    } else {
        0
    };
    let has_comment = !round.comment.is_empty();

    RoundItemViewModel {
        title_label: format!("#{} - {}s", round.number, duration_seconds),
        ticks_label: format!("{}-{}", round.start_tick, round.end_tick),
        has_comment,
        comment_tooltip: if has_comment {
            Some(round.comment.clone())
        } else {
            None
        },
        context_menu: vec![
            ContextMenuEntry::Item {
                label: String::from("Set round start tick as start tick"),
                is_disabled: false,
                action: TimelineAction::SetStartTick {
                    tick: round.start_tick,
                },
            },
            ContextMenuEntry::Item {
                label: String::from("Set round start tick as end tick"),
                is_disabled: false,
                action: TimelineAction::SetEndTick {
                    tick: round.start_tick,
                },
            },
            ContextMenuEntry::Separator,
            ContextMenuEntry::Item {
                label: String::from("Set round end tick as start tick"),
                is_disabled: false,
                action: TimelineAction::SetStartTick {
                    tick: round.end_tick,
                },
            },
            ContextMenuEntry::Item {
                label: String::from("Set round end tick as end tick"),
                is_disabled: false,
                action: TimelineAction::SetEndTick {
                    tick: round.end_tick,
                },
            },
        ],
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/match-timeline/tick-context-menu.tsx
pub fn build_tick_context_menu(
    tick: i64,
    match_data: &MatchSnapshot,
    cameras: &[CameraDefinition],
) -> Vec<ContextMenuEntry<TimelineAction>> {
    let mut menu = vec![
        ContextMenuEntry::SubMenu {
            label: format!("Set tick {tick} as"),
            items: vec![
                ContextMenuEntry::Item {
                    label: String::from("Start tick"),
                    is_disabled: false,
                    action: TimelineAction::SetStartTick { tick },
                },
                ContextMenuEntry::Item {
                    label: String::from("End tick"),
                    is_disabled: false,
                    action: TimelineAction::SetEndTick { tick },
                },
            ],
        },
        ContextMenuEntry::SubMenu {
            label: String::from("Focus camera"),
            items: match_data
                .players
                .iter()
                .map(|player| ContextMenuEntry::Item {
                    label: player.name.clone(),
                    is_disabled: false,
                    action: TimelineAction::SetCameraOnPlayerAtTick {
                        tick,
                        player_steam_id: player.steam_id.clone(),
                    },
                })
                .collect(),
        },
    ];

    let matching_cameras: Vec<&CameraDefinition> = cameras
        .iter()
        .filter(|cam| cam.game == match_data.game && cam.map_name == match_data.map_name)
        .collect();
    if !matching_cameras.is_empty() {
        menu.push(ContextMenuEntry::SubMenu {
            label: String::from("Set camera"),
            items: matching_cameras
                .into_iter()
                .map(|cam| ContextMenuEntry::Item {
                    label: cam.name.clone(),
                    is_disabled: false,
                    action: TimelineAction::SetCameraAtTick {
                        tick,
                        camera_id: cam.id.clone(),
                    },
                })
                .collect(),
        });
    }

    menu
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/match-timeline/match-timeline.tsx
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum MatchTimelineItemPayload {
    Round(RoundItemViewModel),
    Kill(KillItemViewModel),
    BombPlanted(BombPlantedItemViewModel),
    BombDefused(BombDefusedItemViewModel),
    BombExploded(BombExplodedItemViewModel),
    PlayerCamera(PlayerCameraItemViewModel),
    CustomCamera(CustomCameraItemViewModel),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TimelineItemLayout {
    pub start_tick: i64,
    pub end_tick: i64,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub payload: MatchTimelineItemPayload,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TimelineGroupLayout {
    pub id: String,
    pub label: String,
    pub height: f64,
    /// Rendered sidebar row height (`height + 8` for 4px vertical padding).
    pub row_height: f64,
    pub items: Vec<TimelineItemLayout>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchTimelineLayout {
    pub groups: Vec<TimelineGroupLayout>,
    pub player_camera_markers: Vec<CameraMarkerDescriptor>,
    pub custom_camera_markers: Vec<CameraMarkerDescriptor>,
    pub start_time_marker: Option<TimeMarkerDescriptor>,
    pub end_time_marker: Option<TimeMarkerDescriptor>,
}

pub fn build_rounds_group(
    match_data: &MatchSnapshot,
    pixels_per_tick: f64,
    ticks_per_second: f64,
) -> TimelineGroupLayout {
    const ITEM_HEIGHT: f64 = 40.0;
    let items = match_data
        .rounds
        .iter()
        .map(|round| TimelineItemLayout {
            start_tick: round.start_tick,
            end_tick: round.end_tick,
            x: round.start_tick as f64 * pixels_per_tick,
            y: 0.0,
            width: (round.end_tick - round.start_tick) as f64 * pixels_per_tick,
            height: ITEM_HEIGHT,
            payload: MatchTimelineItemPayload::Round(build_round_item(round, ticks_per_second)),
        })
        .collect();

    TimelineGroupLayout {
        id: String::from("rounds"),
        label: String::from("Rounds"),
        height: ITEM_HEIGHT,
        row_height: ITEM_HEIGHT + 8.0,
        items,
    }
}

pub fn build_kills_group(
    match_data: &MatchSnapshot,
    sequence_start_tick: i64,
    pixels_per_tick: f64,
) -> TimelineGroupLayout {
    const ICON_SIZE: u32 = 20;
    let icon_size_f = ICON_SIZE as f64;
    let mut items = Vec::with_capacity(match_data.kills.len());
    let mut current_y = 0.0;
    let mut group_height = icon_size_f;

    for (index, kill) in match_data.kills.iter().enumerate() {
        let x = kill.tick as f64 * pixels_per_tick - icon_size_f / 2.0;
        if index > 0 {
            let previous_x =
                match_data.kills[index - 1].tick as f64 * pixels_per_tick - icon_size_f / 2.0;
            if x < previous_x + icon_size_f {
                current_y += icon_size_f;
                if current_y >= group_height {
                    group_height = current_y + icon_size_f;
                }
            } else {
                current_y = 0.0;
            }
        }

        items.push(TimelineItemLayout {
            start_tick: kill.tick,
            end_tick: kill.tick + 1,
            x,
            y: current_y,
            width: icon_size_f,
            height: icon_size_f,
            payload: MatchTimelineItemPayload::Kill(build_kill_item(
                kill,
                sequence_start_tick,
                match_data.tickrate,
                ICON_SIZE,
            )),
        });
    }

    TimelineGroupLayout {
        id: String::from("kills"),
        label: String::from("Kills"),
        height: group_height,
        row_height: group_height + 8.0,
        items,
    }
}

pub fn build_bomb_group(
    match_data: &MatchSnapshot,
    sequence_start_tick: i64,
    pixels_per_tick: f64,
) -> TimelineGroupLayout {
    const ICON_SIZE: u32 = 20;
    let icon_size_f = ICON_SIZE as f64;
    let mut items = Vec::new();

    for planted in &match_data.bombs_planted {
        items.push(TimelineItemLayout {
            start_tick: planted.tick,
            end_tick: planted.tick + 1,
            x: planted.tick as f64 * pixels_per_tick - icon_size_f / 2.0,
            y: icon_size_f / 2.0,
            width: icon_size_f,
            height: icon_size_f,
            payload: MatchTimelineItemPayload::BombPlanted(build_bomb_planted_item(
                planted,
                sequence_start_tick,
                match_data.tickrate,
                ICON_SIZE,
            )),
        });
    }

    for defused in &match_data.bombs_defused {
        items.push(TimelineItemLayout {
            start_tick: defused.tick,
            end_tick: defused.tick + 1,
            x: defused.tick as f64 * pixels_per_tick - icon_size_f / 2.0,
            y: icon_size_f / 2.0,
            width: icon_size_f,
            height: icon_size_f,
            payload: MatchTimelineItemPayload::BombDefused(build_bomb_defused_item(
                defused,
                sequence_start_tick,
                match_data.tickrate,
                ICON_SIZE,
            )),
        });
    }

    for exploded in &match_data.bombs_exploded {
        items.push(TimelineItemLayout {
            start_tick: exploded.tick,
            end_tick: exploded.tick + 1,
            x: exploded.tick as f64 * pixels_per_tick - icon_size_f / 2.0,
            y: icon_size_f / 2.0,
            width: icon_size_f,
            height: icon_size_f,
            payload: MatchTimelineItemPayload::BombExploded(build_bomb_exploded_item(
                exploded,
                sequence_start_tick,
                match_data.tickrate,
                ICON_SIZE,
            )),
        });
    }

    let group_height = icon_size_f * 2.0;
    TimelineGroupLayout {
        id: String::from("bombs"),
        label: String::from("Bomb"),
        height: group_height,
        row_height: group_height + 8.0,
        items,
    }
}

pub fn build_player_cameras_group(
    cameras: &[PlayerCameraFocus],
    match_data: &MatchSnapshot,
    pixels_per_tick: f64,
) -> TimelineGroupLayout {
    const ICON_SIZE: f64 = 12.0;
    let mut items = Vec::new();
    let mut current_y = 0.0;
    let mut group_height = ICON_SIZE;

    for (index, camera) in cameras.iter().enumerate() {
        let x = camera.tick as f64 * pixels_per_tick - ICON_SIZE / 2.0;
        if index > 0 {
            let previous_x = cameras[index - 1].tick as f64 * pixels_per_tick - ICON_SIZE / 2.0;
            if x < previous_x + ICON_SIZE {
                current_y += ICON_SIZE;
                if current_y >= group_height {
                    group_height = current_y + ICON_SIZE;
                }
            } else {
                current_y = 0.0;
            }
        }

        if let Some(vm) = build_player_camera_item(camera, match_data) {
            items.push(TimelineItemLayout {
                start_tick: camera.tick,
                end_tick: camera.tick + 1,
                x,
                y: current_y,
                width: ICON_SIZE,
                height: ICON_SIZE,
                payload: MatchTimelineItemPayload::PlayerCamera(vm),
            });
        }
    }

    TimelineGroupLayout {
        id: String::from("player-cameras"),
        label: String::from("Player cameras"),
        height: group_height,
        row_height: group_height + 8.0,
        items,
    }
}

pub fn build_custom_cameras_group(
    cameras: &[CustomCameraFocus],
    pixels_per_tick: f64,
) -> TimelineGroupLayout {
    const ICON_SIZE: f64 = 12.0;
    let mut items = Vec::with_capacity(cameras.len());
    let mut current_y = 0.0;
    let mut group_height = ICON_SIZE;

    for (index, camera) in cameras.iter().enumerate() {
        let x = camera.tick as f64 * pixels_per_tick - ICON_SIZE / 2.0;
        if index > 0 {
            let previous_x = cameras[index - 1].tick as f64 * pixels_per_tick - ICON_SIZE / 2.0;
            if x < previous_x + ICON_SIZE {
                current_y += ICON_SIZE;
                if current_y >= group_height {
                    group_height = current_y + ICON_SIZE;
                }
            } else {
                current_y = 0.0;
            }
        }

        items.push(TimelineItemLayout {
            start_tick: camera.tick,
            end_tick: camera.tick + 1,
            x,
            y: current_y,
            width: ICON_SIZE,
            height: ICON_SIZE,
            payload: MatchTimelineItemPayload::CustomCamera(build_custom_camera_item(camera)),
        });
    }

    TimelineGroupLayout {
        id: String::from("cameras"),
        label: String::from("Cameras"),
        height: group_height,
        row_height: group_height + 8.0,
        items,
    }
}

/// Builds the complete match timeline layout matching `MatchTimeline`.
pub fn build_match_timeline_layout(
    match_data: &MatchSnapshot,
    sequence_start_tick: i64,
    sequence_end_tick: i64,
    player_cameras: &[PlayerCameraFocus],
    custom_cameras: &[CustomCameraFocus],
    pixels_per_tick: f64,
) -> MatchTimelineLayout {
    let ticks_per_second = match_data.tickrate;
    let groups = vec![
        build_rounds_group(match_data, pixels_per_tick, ticks_per_second),
        build_kills_group(match_data, sequence_start_tick, pixels_per_tick),
        build_bomb_group(match_data, sequence_start_tick, pixels_per_tick),
        build_player_cameras_group(player_cameras, match_data, pixels_per_tick),
        build_custom_cameras_group(custom_cameras, pixels_per_tick),
    ];

    // First camera per tick wins, matching `playerCameraMarkers` in upstream.
    let mut marker_map: BTreeMap<i64, usize> = BTreeMap::new();
    for camera in player_cameras {
        if marker_map.contains_key(&camera.tick) {
            continue;
        }
        if let Some(player_index) = match_data
            .players
            .iter()
            .position(|p| p.steam_id == camera.player_steam_id)
        {
            marker_map.insert(camera.tick, player_index);
        }
    }

    let player_camera_markers = marker_map
        .into_iter()
        .map(|(tick, player_index)| {
            build_camera_marker(tick, pixels_per_tick, get_sequence_player_color(player_index))
        })
        .collect();

    let custom_camera_markers = custom_cameras
        .iter()
        .map(|camera| build_camera_marker(camera.tick, pixels_per_tick, camera.color.clone()))
        .collect();

    let start_time_marker = if sequence_start_tick > 0 {
        Some(build_time_marker(
            sequence_start_tick,
            pixels_per_tick,
            "Start tick",
        ))
    } else {
        None
    };

    let end_time_marker = if sequence_end_tick > 0 {
        Some(build_time_marker(
            sequence_end_tick,
            pixels_per_tick,
            "End tick",
        ))
    } else {
        None
    };

    MatchTimelineLayout {
        groups,
        player_camera_markers,
        custom_camera_markers,
        start_time_marker,
        end_time_marker,
    }
}
