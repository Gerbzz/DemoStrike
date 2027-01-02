// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/grenades/finder/context-menu.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/grenades/finder/drawing/build-grenade-drawings.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/grenades/finder/drawing/draw-grenade-drawings.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/grenades/finder/drawing/grenade-drawing.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/grenades/finder/drawing/use-get-grenade-image.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/grenades/finder/grenade-name-select.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/grenades/finder/grenades-finder-actions.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/grenades/finder/grenades-finder-loader.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/grenades/finder/grenades-finder-reducer.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/grenades/finder/grenades-finder.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/grenades/finder/players-select.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/grenades/finder/rounds-select.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/grenades/finder/side-select.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/grenades/finder/use-filtered-grenades-throw.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/grenades/finder/use-grenades-finder-columns.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/grenades/finder/use-grenades-finder-state.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/grenades/finder/use-selected-grenade-name.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/grenades/finder/use-selected-rounds.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/grenades/finder/use-selected-sides.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/grenades/finder/use-selected-steamids.ts

//! Grenades finder state, actions, selectors, filter logic, table columns, and 2D trajectory canvas math.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::grenades_stats::GrenadesState;
use super::types::{
    ColumnDef, Game, GameMap, GrenadeName, GrenadeThrow, MatchData, MatchPlayer, Round,
    SelectOption, Status, TeamNumber, WatchDemoPayload, is_counter_strike_startable, round_number,
};

// ---------------------------------------------------------------------------
// grenades-finder-actions.ts
// ---------------------------------------------------------------------------

pub const ACTION_PLAYERS_CHANGED: &str = "match/grenades/finder/playersChanged";
pub const ACTION_ROUNDS_CHANGED: &str = "match/grenades/finder/roundsChanged";
pub const ACTION_GRENADE_NAME_CHANGED: &str = "match/grenades/finder/grenadeNameChanged";
pub const ACTION_SIDES_CHANGED: &str = "match/grenades/finder/sidesChanged";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
pub enum GrenadesFinderAction {
    #[serde(rename = "match/grenades/finder/playersChanged")]
    PlayersChanged { steam_ids: Vec<String> },
    #[serde(rename = "match/grenades/finder/roundsChanged")]
    RoundsChanged { rounds: Vec<i32> },
    #[serde(rename = "match/grenades/finder/grenadeNameChanged")]
    GrenadeNameChanged { grenade_name: GrenadeName },
    #[serde(rename = "match/grenades/finder/sidesChanged")]
    SidesChanged { sides: Vec<TeamNumber> },
    #[serde(rename = "match/fetchSuccess")]
    ResetForNewMatch,
}

// ---------------------------------------------------------------------------
// grenades-finder-reducer.ts
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GrenadesFinderState {
    pub steam_ids: Vec<String>,
    pub rounds: Vec<i32>,
    pub grenade_name: GrenadeName,
    pub sides: Vec<TeamNumber>,
}

impl Default for GrenadesFinderState {
    fn default() -> Self {
        Self {
            grenade_name: GrenadeName::Smoke,
            rounds: Vec::new(),
            steam_ids: Vec::new(),
            sides: Vec::new(),
        }
    }
}

pub fn grenades_finder_reducer(
    mut state: GrenadesFinderState,
    action: &GrenadesFinderAction,
) -> GrenadesFinderState {
    match action {
        GrenadesFinderAction::GrenadeNameChanged { grenade_name } => {
            state.grenade_name = *grenade_name;
        }
        GrenadesFinderAction::PlayersChanged { steam_ids } => {
            state.steam_ids = steam_ids.clone();
        }
        GrenadesFinderAction::RoundsChanged { rounds } => {
            state.rounds = rounds.clone();
        }
        GrenadesFinderAction::SidesChanged { sides } => {
            state.sides = sides.clone();
        }
        GrenadesFinderAction::ResetForNewMatch => {
            return GrenadesFinderState::default();
        }
    }
    state
}

// ---------------------------------------------------------------------------
// use-grenades-finder-state.ts & leaf selectors
// ---------------------------------------------------------------------------

pub fn select_grenades_finder_state(state: &GrenadesState) -> &GrenadesFinderState {
    &state.finder
}

pub fn select_selected_grenade_name(state: &GrenadesFinderState) -> GrenadeName {
    state.grenade_name
}

pub fn select_selected_rounds(state: &GrenadesFinderState) -> &[i32] {
    &state.rounds
}

pub fn select_selected_sides(state: &GrenadesFinderState) -> &[TeamNumber] {
    &state.sides
}

pub fn select_selected_steam_ids(state: &GrenadesFinderState) -> &[String] {
    &state.steam_ids
}

// ---------------------------------------------------------------------------
// use-filtered-grenades-throw.ts
// ---------------------------------------------------------------------------

pub fn filter_grenades_throw(
    grenades_throw: &[GrenadeThrow],
    state: &GrenadesFinderState,
) -> Vec<GrenadeThrow> {
    let selected_grenade = select_selected_grenade_name(state);
    let selected_steam_ids = select_selected_steam_ids(state);
    let selected_rounds = select_selected_rounds(state);
    let selected_sides = select_selected_sides(state);

    grenades_throw
        .iter()
        .filter(|g| g.grenade_name == selected_grenade)
        .filter(|g| {
            selected_steam_ids.is_empty()
                || selected_steam_ids.iter().any(|id| id == &g.thrower_steam_id)
        })
        .filter(|g| selected_rounds.is_empty() || selected_rounds.contains(&g.round_number))
        .filter(|g| selected_sides.is_empty() || selected_sides.contains(&g.thrower_side))
        .cloned()
        .collect()
}

// ---------------------------------------------------------------------------
// grenade-name-select.tsx, players-select.tsx, rounds-select.tsx, side-select.tsx
// ---------------------------------------------------------------------------

pub fn get_grenade_name_select_options() -> Vec<SelectOption<GrenadeName>> {
    vec![
        SelectOption {
            label: "Smoke".to_string(),
            value: GrenadeName::Smoke,
        },
        SelectOption {
            label: "Flashbang".to_string(),
            value: GrenadeName::Flashbang,
        },
        SelectOption {
            label: "HE Grenade".to_string(),
            value: GrenadeName::HE,
        },
        SelectOption {
            label: "Decoy".to_string(),
            value: GrenadeName::Decoy,
        },
        SelectOption {
            label: "Molotov".to_string(),
            value: GrenadeName::Molotov,
        },
        SelectOption {
            label: "Incendiary".to_string(),
            value: GrenadeName::Incendiary,
        },
    ]
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FinderPlayerSelectProps {
    pub players: Vec<MatchPlayer>,
    pub selected_steam_ids: Vec<String>,
}

pub fn build_finder_player_select(
    match_data: &MatchData,
    state: &GrenadesFinderState,
) -> FinderPlayerSelectProps {
    FinderPlayerSelectProps {
        players: match_data.players.clone(),
        selected_steam_ids: select_selected_steam_ids(state).to_vec(),
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FinderRoundsSelectProps {
    pub rounds: Vec<Round>,
    pub selected_round_numbers: Vec<i32>,
}

pub fn build_finder_rounds_select(
    match_data: &MatchData,
    state: &GrenadesFinderState,
) -> FinderRoundsSelectProps {
    FinderRoundsSelectProps {
        rounds: match_data.rounds.clone(),
        selected_round_numbers: select_selected_rounds(state).to_vec(),
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FinderSideSelectProps {
    pub selected_sides: Vec<TeamNumber>,
}

pub fn build_finder_side_select(state: &GrenadesFinderState) -> FinderSideSelectProps {
    FinderSideSelectProps {
        selected_sides: select_selected_sides(state).to_vec(),
    }
}

pub fn map_selected_side_to_action(selected_side: Option<TeamNumber>) -> GrenadesFinderAction {
    let sides = match selected_side {
        Some(side) => vec![side],
        None => Vec::new(),
    };
    GrenadesFinderAction::SidesChanged { sides }
}

// ---------------------------------------------------------------------------
// use-grenades-finder-columns.ts
// ---------------------------------------------------------------------------

pub fn velocity_formatter(value: f64) -> f64 {
    round_number(value, None)
}

pub fn get_grenades_finder_columns() -> Vec<ColumnDef> {
    vec![
        ColumnDef {
            id: "throwerName".to_string(),
            accessor: "throwerName".to_string(),
            header_text: "Player".to_string(),
            header_tooltip: "Player's name".to_string(),
            width: 150,
            max_width: 300,
            text_align: None,
            formatter_id: None,
            sort_function_id: None,
            cell_renderer_id: None,
        },
        ColumnDef {
            id: "tick".to_string(),
            accessor: "tick".to_string(),
            header_text: "Tick".to_string(),
            header_tooltip: "Tick".to_string(),
            width: 70,
            max_width: 100,
            text_align: None,
            formatter_id: None,
            sort_function_id: None,
            cell_renderer_id: None,
        },
        ColumnDef {
            id: "roundNumber".to_string(),
            accessor: "roundNumber".to_string(),
            header_text: "Round".to_string(),
            header_tooltip: "Round".to_string(),
            width: 40,
            max_width: 100,
            text_align: None,
            formatter_id: None,
            sort_function_id: None,
            cell_renderer_id: None,
        },
        ColumnDef {
            id: "throwerVelocityX".to_string(),
            accessor: "throwerVelocityX".to_string(),
            header_text: "Vel X".to_string(),
            header_tooltip: "Thrower velocity X".to_string(),
            width: 70,
            max_width: 100,
            text_align: None,
            formatter_id: Some("velocityFormatter".to_string()),
            sort_function_id: None,
            cell_renderer_id: None,
        },
        ColumnDef {
            id: "throwerVelocityY".to_string(),
            accessor: "throwerVelocityY".to_string(),
            header_text: "Vel Y".to_string(),
            header_tooltip: "Thrower velocity Y".to_string(),
            width: 70,
            max_width: 100,
            text_align: None,
            formatter_id: Some("velocityFormatter".to_string()),
            sort_function_id: None,
            cell_renderer_id: None,
        },
        ColumnDef {
            id: "throwerVelocityZ".to_string(),
            accessor: "throwerVelocityZ".to_string(),
            header_text: "Vel Z".to_string(),
            header_tooltip: "Thrower velocity Z".to_string(),
            width: 70,
            max_width: 100,
            text_align: None,
            formatter_id: Some("velocityFormatter".to_string()),
            sort_function_id: None,
            cell_renderer_id: None,
        },
    ]
}

// ---------------------------------------------------------------------------
// context-menu.tsx
// ---------------------------------------------------------------------------

pub fn build_grenade_setpos_command(grenade_throw: &GrenadeThrow) -> Option<String> {
    let first = grenade_throw.positions.first()?;
    Some(format!(
        "setpos {} {} {}; setang {} {}",
        first.x, first.y, first.z, grenade_throw.thrower_pitch, grenade_throw.thrower_yaw
    ))
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum GrenadesFinderContextMenuItem {
    CopyPosition {
        label: String,
        command: Option<String>,
    },
    Watch {
        label: String,
    },
}

pub fn build_grenades_finder_context_menu(
    game: Game,
    grenade_throw: Option<&GrenadeThrow>,
    is_mac: bool,
) -> Vec<GrenadesFinderContextMenuItem> {
    let mut items = vec![GrenadesFinderContextMenuItem::CopyPosition {
        label: "Copy position".to_string(),
        command: grenade_throw.and_then(build_grenade_setpos_command),
    }];
    if is_counter_strike_startable(game, is_mac) {
        items.push(GrenadesFinderContextMenuItem::Watch {
            label: "Watch".to_string(),
        });
    }
    items
}

// ---------------------------------------------------------------------------
// drawing/use-get-grenade-image.ts
// ---------------------------------------------------------------------------

pub const fn get_grenade_image_filename(grenade_name: GrenadeName) -> &'static str {
    match grenade_name {
        GrenadeName::Smoke => "smoke-detonate.png",
        GrenadeName::Flashbang => "flashbang-detonate.png",
        GrenadeName::HE => "he-detonate.png",
        GrenadeName::Decoy => "decoy-detonate.png",
        GrenadeName::Molotov | GrenadeName::Incendiary => "molotov-detonate.png",
    }
}

pub fn get_grenade_image_path(images_folder_path: &str, grenade_name: GrenadeName) -> String {
    format!(
        "{}/grenades/{}",
        images_folder_path,
        get_grenade_image_filename(grenade_name)
    )
}

#[derive(Debug, Default, Clone)]
pub struct GrenadeImageCache {
    entries: HashMap<GrenadeName, String>,
}

impl GrenadeImageCache {
    pub fn get_or_resolve(&mut self, images_folder_path: &str, grenade_name: GrenadeName) -> &str {
        self.entries
            .entry(grenade_name)
            .or_insert_with(|| get_grenade_image_path(images_folder_path, grenade_name))
            .as_str()
    }
}

// ---------------------------------------------------------------------------
// drawing/grenade-drawing.ts
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PathSegment {
    pub start_x: f64,
    pub start_y: f64,
    pub end_x: f64,
    pub end_y: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GrenadeDrawing {
    pub id: String,
    pub image_path: String,
    pub image_x: f64,
    pub image_y: f64,
    pub segments: Vec<PathSegment>,
}

// ---------------------------------------------------------------------------
// drawing/build-grenade-drawings.ts
// ---------------------------------------------------------------------------

/// Abstraction over `InteractiveCanvas` coordinate transforms for headless/pure-Rust rendering.
pub trait MapTransform {
    fn zoomed_to_radar_x(&self, world_x: f64, world_z: f64) -> f64;
    fn zoomed_to_radar_y(&self, world_y: f64, world_z: f64) -> f64;
    fn zoomed_size(&self, size: f64) -> f64;
}

/// Builds polyline drawings for filtered grenade throws (matching `useBuildGrenadeDrawings`).
pub fn build_grenade_drawings(
    grenades_throw: &[GrenadeThrow],
    focused_id: Option<&str>,
    transform: &dyn MapTransform,
    images_folder_path: &str,
    cache: &mut GrenadeImageCache,
) -> Vec<GrenadeDrawing> {
    let mut drawings = Vec::new();
    for grenade_throw in grenades_throw {
        if let Some(target_id) = focused_id
            && target_id != grenade_throw.id
        {
            continue;
        }
        if grenade_throw.positions.is_empty() {
            continue;
        }

        let mut segments = Vec::with_capacity(grenade_throw.positions.len().saturating_sub(1));
        for pair in grenade_throw.positions.windows(2) {
            let start = pair[0];
            let end = pair[1];
            segments.push(PathSegment {
                start_x: transform.zoomed_to_radar_x(start.x, start.z),
                start_y: transform.zoomed_to_radar_y(start.y, start.z),
                end_x: transform.zoomed_to_radar_x(end.x, end.z),
                end_y: transform.zoomed_to_radar_y(end.y, end.z),
            });
        }
        let last = grenade_throw.positions[grenade_throw.positions.len() - 1];
        let image_x = transform.zoomed_to_radar_x(last.x, last.z);
        let image_y = transform.zoomed_to_radar_y(last.y, last.z);
        let image_path = cache
            .get_or_resolve(images_folder_path, grenade_throw.grenade_name)
            .to_string();

        drawings.push(GrenadeDrawing {
            id: grenade_throw.id.clone(),
            image_path,
            image_x,
            image_y,
            segments,
        });
    }
    drawings
}

// ---------------------------------------------------------------------------
// drawing/draw-grenade-drawings.ts
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum GrenadeDrawCommand {
    StrokePath {
        id: String,
        stroke_style: String,
        line_width: f64,
        segments: Vec<PathSegment>,
    },
    DrawImage {
        id: String,
        image_path: String,
        x: f64,
        y: f64,
        width: f64,
        height: f64,
    },
}

/// Shortest Euclidean distance from point `(px, py)` to segment `((x1, y1), (x2, y2))`.
pub fn point_to_segment_distance(px: f64, py: f64, x1: f64, y1: f64, x2: f64, y2: f64) -> f64 {
    let dx = x2 - x1;
    let dy = y2 - y1;
    let len_sq = dx * dx + dy * dy;
    if len_sq == 0.0 {
        return (px - x1).hypot(py - y1);
    }
    let t = (((px - x1) * dx + (py - y1) * dy) / len_sq).clamp(0.0, 1.0);
    let proj_x = x1 + t * dx;
    let proj_y = y1 + t * dy;
    (px - proj_x).hypot(py - proj_y)
}

/// Generates draw commands and returns the newly hovered grenade throw ID (if any).
pub fn draw_grenade_drawings(
    drawings: &[GrenadeDrawing],
    mouse_x: f64,
    mouse_y: f64,
    transform: &dyn MapTransform,
) -> (Option<String>, Vec<GrenadeDrawCommand>) {
    let line_width = transform.zoomed_size(2.0);
    let image_size = transform.zoomed_size(40.0);
    let hit_tolerance = (line_width * 0.5).max(1.0);

    let hovered = drawings.iter().find(|drawing| {
        drawing.segments.iter().any(|seg| {
            point_to_segment_distance(
                mouse_x,
                mouse_y,
                seg.start_x,
                seg.start_y,
                seg.end_x,
                seg.end_y,
            ) <= hit_tolerance
        })
    });

    let push_drawing = |cmds: &mut Vec<GrenadeDrawCommand>, drawing: &GrenadeDrawing, color: &str| {
        cmds.push(GrenadeDrawCommand::StrokePath {
            id: drawing.id.clone(),
            stroke_style: color.to_string(),
            line_width,
            segments: drawing.segments.clone(),
        });
        cmds.push(GrenadeDrawCommand::DrawImage {
            id: drawing.id.clone(),
            image_path: drawing.image_path.clone(),
            x: drawing.image_x - image_size / 2.0,
            y: drawing.image_y - image_size / 2.0,
            width: image_size,
            height: image_size,
        });
    };

    let mut commands = Vec::new();
    if let Some(hovered_drawing) = hovered {
        push_drawing(&mut commands, hovered_drawing, "green");
        (Some(hovered_drawing.id.clone()), commands)
    } else {
        for drawing in drawings {
            push_drawing(&mut commands, drawing, "red");
        }
        (None, commands)
    }
}

// ---------------------------------------------------------------------------
// grenades-finder-loader.tsx
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GrenadesFinderLoaderState {
    pub status: Status,
    pub grenades_throw: Vec<GrenadeThrow>,
}

impl Default for GrenadesFinderLoaderState {
    fn default() -> Self {
        Self {
            status: Status::Loading,
            grenades_throw: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum GrenadesFinderLoaderView {
    Loading { spinner_size: u32 },
    Error { message: String },
    UnsupportedMap,
    Empty { message: String },
    Ready { map: GameMap, grenades_throw: Vec<GrenadeThrow> },
}

pub fn resolve_grenades_finder_loader(
    state: &GrenadesFinderLoaderState,
    map: Option<&GameMap>,
    radar_file_src: Option<&str>,
) -> GrenadesFinderLoaderView {
    match state.status {
        Status::Loading | Status::Idle => GrenadesFinderLoaderView::Loading { spinner_size: 60 },
        Status::Error => GrenadesFinderLoaderView::Error {
            message: "An error occurred.".to_string(),
        },
        Status::Success => {
            let (Some(map), Some(_)) = (map, radar_file_src) else {
                return GrenadesFinderLoaderView::UnsupportedMap;
            };
            if state.grenades_throw.is_empty() {
                return GrenadesFinderLoaderView::Empty {
                    message: "No grenades found.".to_string(),
                };
            }
            GrenadesFinderLoaderView::Ready {
                map: map.clone(),
                grenades_throw: state.grenades_throw.clone(),
            }
        }
    }
}

// ---------------------------------------------------------------------------
// grenades-finder.tsx
// ---------------------------------------------------------------------------

pub fn get_grenade_throw_row_id(grenade_throw: &GrenadeThrow) -> String {
    grenade_throw.id.clone()
}

pub fn build_watch_grenade_throw_payload(
    match_data: &MatchData,
    selected: &GrenadeThrow,
) -> WatchDemoPayload {
    WatchDemoPayload {
        demo_path: match_data.demo_file_path.clone(),
        start_tick: selected.tick - (match_data.tickrate * 5.0).round() as i64,
        focus_steam_id: Some(selected.thrower_steam_id.clone()),
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GrenadesFinderViewModel {
    pub grenade_options: Vec<SelectOption<GrenadeName>>,
    pub selected_grenade_name: GrenadeName,
    pub players_select: FinderPlayerSelectProps,
    pub rounds_select: FinderRoundsSelectProps,
    pub side_select: FinderSideSelectProps,
    pub columns: Vec<ColumnDef>,
    pub filtered_grenades_throw: Vec<GrenadeThrow>,
}

pub fn build_grenades_finder_view(
    match_data: &MatchData,
    state: &GrenadesFinderState,
    grenades_throw: &[GrenadeThrow],
) -> GrenadesFinderViewModel {
    GrenadesFinderViewModel {
        grenade_options: get_grenade_name_select_options(),
        selected_grenade_name: select_selected_grenade_name(state),
        players_select: build_finder_player_select(match_data, state),
        rounds_select: build_finder_rounds_select(match_data, state),
        side_select: build_finder_side_select(state),
        columns: get_grenades_finder_columns(),
        filtered_grenades_throw: filter_grenades_throw(grenades_throw, state),
    }
}
