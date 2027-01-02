// Ported from: rust-candidate/ported/native-original-viewer-match.ts
// Ported from: rust-candidate/ported/native-original-viewer-events.ts
// Ported from: rust-candidate/ported/native-original-event-list.tsx
// Ported from: rust-candidate/ported/native-original-draw-players.ts
// Ported from: rust-candidate/ported/native-original-team-panel.tsx
// Ported from: rust-candidate/ported/native-original-viewer-2d.tsx
// Ported from: rust-candidate/ported/native-viewer-2d.tsx
// Ported from: rust-candidate/ported/native-viewer-no-audio.tsx
// Ported from: rust-candidate/ported/viewer-2d-drawing-button.tsx
// Ported from: rust-candidate/ported/viewer-2d-playback-bar.tsx

use std::collections::{BTreeMap, HashMap};

use serde::{Deserialize, Serialize};

use super::types::{
    MatchDetail, RecordedRound, ViewerFrameChunk, ViewerGrenadeFrame, ViewerPlayerFrame,
    ViewerRoundMeta, ViewerUtilityEvent,
};

pub const VIEWER_CHUNK_TICKS: i64 = 512;
pub const VIEWER_SETTINGS_KEY: &str = "demostrike-viewer2d-settings";

// ---------------------------------------------------------------------------
// Native Viewer Match & Round Adapter (`native-original-viewer-match.ts`)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[repr(i32)]
pub enum TeamNumber {
    #[default]
    Unassigned = 0,
    Spectator = 1,
    T = 2,
    Ct = 3,
}

pub fn native_side(side: Option<&str>) -> TeamNumber {
    match side {
        Some("CT") => TeamNumber::Ct,
        Some("T" | "TERRORIST") => TeamNumber::T,
        _ => TeamNumber::Unassigned,
    }
}

pub fn score_before(detail: &MatchDetail, round_number: i32, letter: char) -> Option<i32> {
    let mut score = 0i32;
    for round in &detail.rounds {
        if round.round_number >= round_number {
            break;
        }
        let side = if letter == 'A' {
            round.team_a_side.as_deref()
        } else {
            round.team_b_side.as_deref()
        };
        let (Some(side), Some(winner)) = (side, round.winner.as_deref()) else {
            return None;
        };
        if side == winner {
            score += 1;
        }
    }
    Some(score)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ViewerRoundSummary {
    pub number: i32,
    pub start_tick: i64,
    pub freezetime_end_tick: i64,
    pub end_tick: i64,
    pub end_officially_tick: i64,
    pub team_a_side: TeamNumber,
    pub team_b_side: TeamNumber,
    pub team_a_score: Option<i32>,
    pub team_b_score: Option<i32>,
    pub winner_side: Option<TeamNumber>,
}

pub fn original_round(
    detail: &MatchDetail,
    recorded: &RecordedRound,
    meta: Option<&ViewerRoundMeta>,
) -> ViewerRoundSummary {
    let start = meta
        .and_then(|m| m.start_tick)
        .or(recorded.start_tick)
        .unwrap_or(0);
    let end = meta
        .and_then(|m| m.end_tick)
        .or(recorded.end_tick)
        .unwrap_or(start);
    ViewerRoundSummary {
        number: recorded.round_number,
        start_tick: start,
        freezetime_end_tick: recorded.freeze_end_tick.unwrap_or(start),
        end_tick: end,
        end_officially_tick: end,
        team_a_side: native_side(recorded.team_a_side.as_deref()),
        team_b_side: native_side(recorded.team_b_side.as_deref()),
        team_a_score: score_before(detail, recorded.round_number, 'A'),
        team_b_score: score_before(detail, recorded.round_number, 'B'),
        winner_side: recorded.winner.as_deref().map(|w| native_side(Some(w))),
    }
}

// ---------------------------------------------------------------------------
// Observed Grenade & Bomb Events (`native-original-viewer-events.ts`)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FireSubtype {
    Molotov,
    Incendiary,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GrenadeName {
    Smoke,
    Flashbang,
    He,
    Molotov,
    Incendiary,
    Decoy,
}

/// Disambiguates Source 2 `CMolotovProjectile` lifetimes into Molotov vs Incendiary
/// by entity ID, thrower SteamID, and tick window (`observedFireSubtypes`).
pub fn observed_fire_subtypes(
    meta: &ViewerRoundMeta,
    frames: &[ViewerGrenadeFrame],
) -> BTreeMap<i64, FireSubtype> {
    struct PathSpan {
        entity: i64,
        thrower: Option<String>,
        start: i64,
        end: i64,
    }
    let mut paths: BTreeMap<i64, PathSpan> = BTreeMap::new();
    for frame in frames {
        if !frame
            .grenade_type
            .as_deref()
            .is_some_and(|t| t.contains("MolotovProjectile"))
        {
            continue;
        }
        paths
            .entry(frame.trajectory_index)
            .and_modify(|p| {
                p.start = p.start.min(frame.tick);
                p.end = p.end.max(frame.tick);
            })
            .or_insert_with(|| PathSpan {
                entity: frame.entity_id,
                thrower: frame.thrower_steamid.clone(),
                start: frame.tick,
                end: frame.tick,
            });
    }

    let mut assignments: BTreeMap<i64, Vec<FireSubtype>> = BTreeMap::new();
    for event in &meta.utility_events {
        let subtype = match event.utility_type.as_str() {
            "molotov" => FireSubtype::Molotov,
            "incendiary" => FireSubtype::Incendiary,
            _ => continue,
        };
        let Some(entity_id) = event.projectile_entity_id else {
            continue;
        };
        let candidates: Vec<i64> = paths
            .iter()
            .filter(|(_, path)| {
                path.entity == entity_id
                    && path.thrower.as_deref() == Some(event.thrower_steamid.as_str())
                    && path.start >= event.throw_tick - 2
                    && path.start <= event.throw_tick + 32
                    && event
                        .detonate_tick
                        .is_none_or(|dt| dt >= path.end && dt <= path.end + 16)
            })
            .map(|(&idx, _)| idx)
            .collect();
        if candidates.len() == 1 {
            assignments.entry(candidates[0]).or_default().push(subtype);
        }
    }

    assignments
        .into_iter()
        .filter_map(|(idx, types)| {
            if types.len() == 1 {
                Some((idx, types[0]))
            } else {
                None
            }
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GrenadeDetonationEvent {
    pub id: String,
    pub match_checksum: String,
    pub round_number: i32,
    pub tick: i64,
    pub grenade_id: String,
    pub projectile_id: String,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub thrower_steam_id: String,
    pub thrower_name: String,
    pub thrower_side: TeamNumber,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ObservedGrenadeLifecycle {
    pub smokes_start: Vec<GrenadeDetonationEvent>,
    pub decoys_start: Vec<GrenadeDetonationEvent>,
    pub he_grenades_explode: Vec<GrenadeDetonationEvent>,
    pub flashbangs_explode: Vec<GrenadeDetonationEvent>,
    pub recorded: Vec<ViewerUtilityEvent>,
}

pub fn observed_grenade_events(meta: &ViewerRoundMeta, checksum: &str) -> ObservedGrenadeLifecycle {
    let mut result = ObservedGrenadeLifecycle::default();
    let (Some(start), Some(end)) = (meta.start_tick, meta.end_tick) else {
        return result;
    };
    for event in &meta.utility_events {
        let Some(tick) = event.detonate_tick else {
            continue;
        };
        if tick < start || tick > end || tick < event.throw_tick {
            continue;
        }
        result.recorded.push(event.clone());
        let (Some(x), Some(y), Some(z)) = (event.detonate_x, event.detonate_y, event.detonate_z)
        else {
            continue;
        };
        if !(x.is_finite() && y.is_finite() && z.is_finite()) {
            continue;
        }
        let projectile_id = match event.observed_trajectory_index {
            Some(idx) => idx.to_string(),
            None => format!("unmatched-{}", event.id),
        };
        let base = GrenadeDetonationEvent {
            id: format!("native-utility-{}", event.id),
            match_checksum: checksum.to_string(),
            round_number: meta.round_number,
            tick,
            grenade_id: event
                .projectile_entity_id
                .unwrap_or(event.id)
                .to_string(),
            projectile_id,
            x,
            y,
            z,
            thrower_steam_id: event.thrower_steamid.clone(),
            thrower_name: event.thrower_name.clone(),
            thrower_side: native_side(Some(event.thrower_side.as_str())),
        };
        match event.utility_type.as_str() {
            "smoke" => result.smokes_start.push(base),
            "decoy" => result.decoys_start.push(base),
            "he" => result.he_grenades_explode.push(base),
            "flash" => result.flashbangs_explode.push(base),
            _ => {}
        }
    }
    result
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ObservedBombEventRecord {
    pub id: String,
    pub match_checksum: String,
    pub round_number: i32,
    pub tick: i64,
    pub site: String,
    pub actor_steam_id: String,
    pub actor_name: String,
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ObservedBombTimeline {
    pub bomb_planted: Option<ObservedBombEventRecord>,
    pub bomb_exploded: Option<ObservedBombEventRecord>,
    pub bomb_defused: Option<ObservedBombEventRecord>,
    pub observed_count: usize,
}

pub fn observed_bomb_timeline(meta: &ViewerRoundMeta, checksum: &str) -> ObservedBombTimeline {
    let mut result = ObservedBombTimeline {
        observed_count: meta.bomb_events.len(),
        ..ObservedBombTimeline::default()
    };
    let Some(selection) = meta.observed_bomb_selection.as_ref() else {
        return result;
    };
    let Some(plant_idx) = selection.plant_index else {
        return result;
    };
    let Some(plant) = meta.bomb_events.get(plant_idx) else {
        return result;
    };
    let (Some(px), Some(py), Some(pz)) = (plant.x, plant.y, plant.z) else {
        return result;
    };
    let planter_steam_id = plant.actor_steamid.clone().unwrap_or_default();
    let planter_name = plant
        .actor_name
        .clone()
        .unwrap_or_else(|| "unknown player".to_string());

    result.bomb_planted = Some(ObservedBombEventRecord {
        id: format!("native-bomb-{}", plant.source_index),
        match_checksum: checksum.to_string(),
        round_number: meta.round_number,
        tick: plant.tick,
        site: "C4".to_string(),
        actor_steam_id: planter_steam_id.clone(),
        actor_name: planter_name.clone(),
        x: px,
        y: py,
        z: pz,
    });

    if let Some(exp_idx) = selection.explosion_index
        && let Some(exp) = meta.bomb_events.get(exp_idx)
    {
        result.bomb_exploded = Some(ObservedBombEventRecord {
            id: format!("native-bomb-{}", exp.source_index),
            match_checksum: checksum.to_string(),
            round_number: meta.round_number,
            tick: exp.tick,
            site: "C4".to_string(),
            actor_steam_id: planter_steam_id.clone(),
            actor_name: planter_name.clone(),
            x: exp.x.unwrap_or(px),
            y: exp.y.unwrap_or(py),
            z: exp.z.unwrap_or(pz),
        });
    }

    if let Some(def_idx) = selection.defusal_index
        && let Some(def) = meta.bomb_events.get(def_idx)
    {
        result.bomb_defused = Some(ObservedBombEventRecord {
            id: format!("native-bomb-{}", def.source_index),
            match_checksum: checksum.to_string(),
            round_number: meta.round_number,
            tick: def.tick,
            site: "C4".to_string(),
            actor_steam_id: def.actor_steamid.clone().unwrap_or_default(),
            actor_name: def
                .actor_name
                .clone()
                .unwrap_or_else(|| "unknown player".to_string()),
            x: def.x.unwrap_or(px),
            y: def.y.unwrap_or(py),
            z: def.z.unwrap_or(pz),
        });
    }
    result
}

// ---------------------------------------------------------------------------
// Recorded Event List (`native-original-event-list.tsx`)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ViewerEventKind {
    Grenade,
    Damage,
    Death,
    Bomb,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecordedViewerEvent {
    pub key: String,
    pub tick: i64,
    pub kind: ViewerEventKind,
    pub label: String,
    pub seekable: bool,
}

pub fn build_recorded_event_rows(
    detail: &MatchDetail,
    recorded: &RecordedRound,
    meta: &ViewerRoundMeta,
) -> Vec<RecordedViewerEvent> {
    let (Some(start), Some(end)) = (meta.start_tick, meta.end_tick) else {
        return Vec::new();
    };
    let names: HashMap<&str, &str> = detail
        .players
        .iter()
        .map(|p| (p.steamid.as_str(), p.name.as_str()))
        .collect();
    let player_name = |sid: Option<&str>| -> String {
        match sid {
            None => "world".to_string(),
            Some(id) => names.get(id).copied().unwrap_or(id).to_string(),
        }
    };

    let mut rows = Vec::new();
    for event in &meta.utility_events {
        if let Some(dt) = event.detonate_tick
            && dt >= start
            && dt <= end
        {
            rows.push(RecordedViewerEvent {
                key: format!("utility-{}", event.id),
                tick: dt,
                kind: ViewerEventKind::Grenade,
                label: format!("{} detonated · {}", event.utility_type, event.thrower_name),
                seekable: true,
            });
        }
    }
    for hurt in recorded.hurts.as_deref().unwrap_or(&[]) {
        if hurt.tick < start || hurt.tick > end {
            continue;
        }
        let amount = match hurt.effective_damage {
            None => format!("{} raw damage", hurt.raw_damage),
            Some(hp) => format!("{hp} HP"),
        };
        rows.push(RecordedViewerEvent {
            key: format!("hurt-{}", hurt.source_index),
            tick: hurt.tick,
            kind: ViewerEventKind::Damage,
            label: format!(
                "{} hit {} · {amount}",
                player_name(hurt.attacker_steamid.as_deref()),
                player_name(Some(hurt.victim_steamid.as_str()))
            ),
            seekable: true,
        });
    }
    for death in recorded.deaths.as_deref().unwrap_or(&[]) {
        if death.tick < start || death.tick > end {
            continue;
        }
        rows.push(RecordedViewerEvent {
            key: format!("death-{}", death.source_index),
            tick: death.tick,
            kind: ViewerEventKind::Death,
            label: format!(
                "{} eliminated {}",
                player_name(death.attacker_steamid.as_deref()),
                player_name(Some(death.victim_steamid.as_str()))
            ),
            seekable: true,
        });
    }
    if meta.bomb_events_available {
        for event in &meta.bomb_events {
            let outside = event.tick < start || event.tick > end;
            rows.push(RecordedViewerEvent {
                key: format!("bomb-{}", event.source_index),
                tick: event.tick,
                kind: ViewerEventKind::Bomb,
                label: format!(
                    "{} · {}{}",
                    event.kind.replace("bomb_", "Bomb "),
                    event.actor_name.as_deref().unwrap_or("unknown player"),
                    if outside { " · between rounds" } else { "" }
                ),
                seekable: !outside,
            });
        }
    }

    rows.sort_by(|a, b| a.tick.cmp(&b.tick).then_with(|| a.key.cmp(&b.key)));
    rows
}

// ---------------------------------------------------------------------------
// Draw Players & Team Panel (`native-original-draw-players.ts`, `native-original-team-panel.tsx`)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeObservedPosition {
    pub id: String,
    pub match_checksum: String,
    pub round_number: i32,
    pub tick: i64,
    pub player_steam_id: String,
    pub player_name: String,
    pub side: TeamNumber,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub yaw: Option<f64>,
    pub health: Option<i32>,
    pub is_alive: bool,
    pub observed_alive: Option<bool>,
}

/// Hollow marker rendered when `m_bPawnIsAlive` is `None` (`native-original-draw-players.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HollowPlayerMarker {
    pub player_steam_id: String,
    pub x: f64,
    pub y: f64,
    pub radius: f64,
    pub fill_style: &'static str,
    pub stroke_style: &'static str,
    pub line_width: f64,
    pub line_dash: [u8; 2],
}

pub fn build_unknown_alive_markers(
    positions: &[NativeObservedPosition],
    zoom_scale: f64,
) -> Vec<HollowPlayerMarker> {
    positions
        .iter()
        .filter(|p| p.observed_alive.is_none())
        .map(|p| HollowPlayerMarker {
            player_steam_id: p.player_steam_id.clone(),
            x: p.x,
            y: p.y,
            radius: (8.0 * zoom_scale).max(4.0),
            fill_style: "#282828cc",
            stroke_style: "#e5e5e5",
            line_width: 2.0,
            line_dash: [3, 2],
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TeamPanelPlayerRow {
    pub id: String,
    pub name: String,
    pub status_label: String,
    pub focused: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TeamPanelModel {
    pub header_label: String,
    pub score_display: String,
    pub side_known: bool,
    pub players: Vec<TeamPanelPlayerRow>,
}

pub fn build_team_panel_model(
    team_number: TeamNumber,
    team_name: &str,
    team_score: Option<i32>,
    current_positions: &[NativeObservedPosition],
    detail: &MatchDetail,
    focused_player_id: Option<&str>,
) -> TeamPanelModel {
    let side_known = matches!(team_number, TeamNumber::Ct | TeamNumber::T);
    let header_label = if side_known {
        format!(
            "{team_name} ({})",
            if team_number == TeamNumber::Ct { "CT" } else { "T" }
        )
    } else {
        format!("{team_name} (side unavailable)")
    };
    let score_display = team_score
        .map(|s| s.to_string())
        .unwrap_or_else(|| "?".to_string());

    let players = if side_known {
        current_positions
            .iter()
            .filter(|p| p.side == team_number)
            .map(|p| {
                let name = detail
                    .players
                    .iter()
                    .find(|item| item.steamid == p.player_steam_id)
                    .map(|item| item.name.clone())
                    .unwrap_or_else(|| p.player_name.clone());
                let id = format!("{}-{}", p.player_steam_id, p.player_name);
                let status_label = match p.observed_alive {
                    None => "Alive unavailable".to_string(),
                    Some(false) => "Out".to_string(),
                    Some(true) => match p.health {
                        Some(hp) => format!("{hp} HP"),
                        None => "HP unavailable".to_string(),
                    },
                };
                TeamPanelPlayerRow {
                    focused: focused_player_id == Some(id.as_str()),
                    id,
                    name,
                    status_label,
                }
            })
            .collect()
    } else {
        Vec::new()
    };

    TeamPanelModel {
        header_label,
        score_display,
        side_known,
        players,
    }
}

// ---------------------------------------------------------------------------
// Drawing Swatches & Canvas Undo/Redo (`viewer-2d-drawing-button.tsx`)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DrawingSwatch {
    pub hex: &'static str,
    pub label: &'static str,
}

/// Exact 7-color PWDS Strike Orange + Neutral drawing swatch palette.
pub const DRAWING_SWATCHES: &[DrawingSwatch] = &[
    DrawingSwatch { hex: "#f97316", label: "Strike Orange" },
    DrawingSwatch { hex: "#ffffff", label: "White" },
    DrawingSwatch { hex: "#ef4444", label: "Red" },
    DrawingSwatch { hex: "#10b981", label: "Green" },
    DrawingSwatch { hex: "#60a5fa", label: "CT Blue" },
    DrawingSwatch { hex: "#fde047", label: "Yellow" },
    DrawingSwatch { hex: "#a3a3a3", label: "Neutral Gray" },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum DrawingTool {
    #[default]
    Pen,
    Eraser,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DrawingStroke {
    pub tool: DrawingTool,
    pub color: String,
    pub size: u8,
    pub points: Vec<(f64, f64)>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DrawingCanvasState {
    pub tool: DrawingTool,
    pub size: u8,
    pub color: String,
    pub strokes: Vec<DrawingStroke>,
    pub redo_stack: Vec<DrawingStroke>,
}

impl Default for DrawingCanvasState {
    fn default() -> Self {
        Self {
            tool: DrawingTool::Pen,
            size: 2,
            color: "#f97316".to_string(),
            strokes: Vec::new(),
            redo_stack: Vec::new(),
        }
    }
}

impl DrawingCanvasState {
    pub fn set_size(&mut self, size: u8) {
        self.size = size.clamp(1, 10);
    }

    pub fn set_color(&mut self, hex: impl Into<String>) {
        self.color = hex.into();
    }

    pub fn push_stroke(&mut self, points: Vec<(f64, f64)>) {
        if points.is_empty() {
            return;
        }
        self.strokes.push(DrawingStroke {
            tool: self.tool,
            color: self.color.clone(),
            size: self.size,
            points,
        });
        self.redo_stack.clear();
    }

    pub fn undo(&mut self) -> bool {
        if let Some(stroke) = self.strokes.pop() {
            self.redo_stack.push(stroke);
            true
        } else {
            false
        }
    }

    pub fn redo(&mut self) -> bool {
        if let Some(stroke) = self.redo_stack.pop() {
            self.strokes.push(stroke);
            true
        } else {
            false
        }
    }

    pub fn clear(&mut self) {
        self.strokes.clear();
        self.redo_stack.clear();
    }
}

// ---------------------------------------------------------------------------
// Playback Bar & Audio Support (`viewer-2d-playback-bar.tsx`, `native-viewer-no-audio.tsx`)
// ---------------------------------------------------------------------------

/// `native-viewer-no-audio.tsx`: no voice bytes are recorded by the native v10 contract.
pub const NATIVE_VIEWER_AUDIO_SUPPORTED: bool = false;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Viewer2DSettings {
    pub show_player_names: bool,
    pub show_kills_feed: bool,
    pub show_deaths: bool,
    pub is_bomb_damage_visible: bool,
}

impl Default for Viewer2DSettings {
    fn default() -> Self {
        Self {
            show_player_names: true,
            show_kills_feed: true,
            show_deaths: true,
            is_bomb_damage_visible: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ViewerMode {
    #[default]
    Playback,
    Drawing,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Viewer2DPlaybackState {
    pub round_number: i32,
    pub total_rounds: usize,
    pub start_tick: i64,
    pub end_tick: i64,
    pub current_tick: i64,
    pub tickrate: f64,
    pub is_playing: bool,
    pub speed: f64,
    pub mode: ViewerMode,
    pub focused_player_id: Option<String>,
    pub lower_radar_offset_x: f64,
    pub lower_radar_offset_y: f64,
    pub lower_radar_opacity: f64,
    pub settings: Viewer2DSettings,
    pub drawing: DrawingCanvasState,
    pub show_shortcuts: bool,
    fractional_ticks: f64,
}

impl Viewer2DPlaybackState {
    pub fn new(
        round_number: i32,
        total_rounds: usize,
        start_tick: i64,
        end_tick: i64,
        initial_tick: Option<i64>,
        freeze_end_tick: Option<i64>,
        tickrate: Option<f64>,
    ) -> Self {
        let rate = match tickrate {
            Some(r) if r.is_finite() && r > 0.0 => r,
            _ => 64.0,
        };
        let starting = initial_tick
            .or(freeze_end_tick)
            .unwrap_or(start_tick)
            .clamp(start_tick, end_tick.max(start_tick));
        Self {
            round_number,
            total_rounds,
            start_tick,
            end_tick,
            current_tick: starting,
            tickrate: rate,
            is_playing: false,
            speed: 1.0,
            mode: ViewerMode::Playback,
            focused_player_id: None,
            lower_radar_offset_x: 0.0,
            lower_radar_offset_y: 0.0,
            lower_radar_opacity: 1.0,
            settings: Viewer2DSettings::default(),
            drawing: DrawingCanvasState::default(),
            show_shortcuts: false,
            fractional_ticks: 0.0,
        }
    }

    pub fn set_current_tick(&mut self, tick: i64) {
        self.current_tick = tick.clamp(self.start_tick, self.end_tick);
        if self.current_tick >= self.end_tick {
            self.is_playing = false;
        }
    }

    pub fn play(&mut self, tick: Option<i64>) {
        if let Some(t) = tick {
            self.set_current_tick(t);
        }
        if self.current_tick < self.end_tick {
            self.is_playing = true;
        }
    }

    pub fn pause(&mut self) {
        self.is_playing = false;
    }

    pub fn play_pause(&mut self) {
        if self.is_playing {
            self.pause();
        } else {
            self.play(None);
        }
    }

    pub fn toggle_mode(&mut self) {
        self.mode = match self.mode {
            ViewerMode::Playback => ViewerMode::Drawing,
            ViewerMode::Drawing => ViewerMode::Playback,
        };
    }

    pub fn is_drawing_mode(&self) -> bool {
        self.mode == ViewerMode::Drawing
    }

    pub fn time_remaining_ms(&self) -> f64 {
        (((self.end_tick - self.current_tick).max(0) as f64) / self.tickrate) * 1000.0
    }

    pub fn toggle_focused_player(&mut self, id: &str) {
        if self.focused_player_id.as_deref() == Some(id) {
            self.focused_player_id = None;
        } else {
            self.focused_player_id = Some(id.to_string());
        }
    }

    pub fn update_settings(&mut self, next: Viewer2DSettings) {
        self.settings = Viewer2DSettings {
            is_bomb_damage_visible: false,
            ..next
        };
    }

    pub fn reset_settings(&mut self) {
        self.settings = Viewer2DSettings::default();
    }

    /// Advances playback by `elapsed_ms` (capped at 250ms per frame like `native-viewer-2d.tsx`).
    pub fn advance_frame(&mut self, elapsed_ms: f64) -> i64 {
        if !self.is_playing {
            return self.current_tick;
        }
        let clamped_ms = elapsed_ms.clamp(0.0, 250.0);
        self.fractional_ticks += clamped_ms * self.tickrate * self.speed / 1000.0;
        let whole = self.fractional_ticks.floor() as i64;
        if whole > 0 {
            self.fractional_ticks -= whole as f64;
            let next = (self.current_tick + whole).min(self.end_tick);
            self.set_current_tick(next);
        }
        self.current_tick
    }

    pub fn can_go_previous_round(&self) -> bool {
        self.round_number > 1
    }

    pub fn can_go_next_round(&self) -> bool {
        (self.round_number as usize) < self.total_rounds
    }

    pub fn play_pause_aria_label(&self) -> &'static str {
        if self.is_playing {
            "Pause replay"
        } else {
            "Play replay"
        }
    }

    pub fn drawing_toggle_aria_label(&self) -> &'static str {
        if self.is_drawing_mode() {
            "Exit drawing mode"
        } else {
            "Toggle drawing tools"
        }
    }
}

// ---------------------------------------------------------------------------
// Standalone 2D Viewer Helpers (`native-original-viewer-2d.tsx`, `native-viewer-2d.tsx`)
// ---------------------------------------------------------------------------

pub fn original_viewer_yaw(raw: Option<f64>) -> Option<f64> {
    let raw = raw?;
    if !raw.is_finite() {
        return None;
    }
    if raw == 0.0 {
        return Some(0.0);
    }
    Some((((raw % 360.0) + 360.0) % 360.0) - 180.0)
}

pub fn grenade_name_from_kind(
    kind: Option<&str>,
    fire_subtype: Option<FireSubtype>,
) -> Option<GrenadeName> {
    let kind = kind?;
    if kind.contains("Smoke") {
        return Some(GrenadeName::Smoke);
    }
    if kind.contains("Flash") {
        return Some(GrenadeName::Flashbang);
    }
    if kind.contains("HEGrenade") {
        return Some(GrenadeName::He);
    }
    if kind.contains("Incendiary") {
        return Some(GrenadeName::Incendiary);
    }
    if kind.contains("Molotov") {
        return match fire_subtype {
            Some(FireSubtype::Incendiary) => Some(GrenadeName::Incendiary),
            Some(FireSubtype::Molotov) => Some(GrenadeName::Molotov),
            None => None,
        };
    }
    if kind.contains("Decoy") {
        return Some(GrenadeName::Decoy);
    }
    None
}

pub fn player_position_from_frame(
    frame: &ViewerPlayerFrame,
    checksum: &str,
    round_number: i32,
) -> NativeObservedPosition {
    NativeObservedPosition {
        id: format!("{}-{}", frame.tick, frame.steamid),
        match_checksum: checksum.to_string(),
        round_number,
        tick: frame.tick,
        player_steam_id: frame.steamid.clone(),
        player_name: frame.name.clone(),
        side: native_side(frame.side.as_deref()),
        x: frame.x,
        y: frame.y,
        z: frame.z,
        yaw: original_viewer_yaw(frame.yaw),
        health: frame.health,
        is_alive: frame.is_alive == Some(true),
        observed_alive: frame.is_alive,
    }
}

pub fn standalone_side_color(side: Option<&str>) -> &'static str {
    match side {
        Some("CT") => "#60a5fa",
        Some("T") => "#f59e0b",
        _ => "#b3b3b3",
    }
}

pub fn standalone_grenade_color(kind: Option<&str>) -> &'static str {
    match kind {
        Some(k) if k.contains("Smoke") => "#d4d4d4",
        Some(k) if k.contains("Flash") => "#fde047",
        Some(k) if k.contains("Molotov") => "#f97316",
        Some(k) if k.contains("HEGrenade") => "#fb923c",
        _ => "#a3a3a3",
    }
}

pub fn standalone_grenade_label(kind: Option<&str>) -> &'static str {
    match kind {
        Some(k) if k.contains("Smoke") => "Smoke",
        Some(k) if k.contains("Flash") => "Flash",
        Some(k) if k.contains("Molotov") => "Fire",
        Some(k) if k.contains("HEGrenade") => "HE",
        Some(k) if k.contains("Decoy") => "Decoy",
        _ => "Projectile",
    }
}

pub fn display_tick_time(tick: i64, start_tick: i64, tick_rate: f64) -> String {
    let rate = if tick_rate.is_finite() && tick_rate > 0.0 {
        tick_rate
    } else {
        64.0
    };
    let secs = (((tick - start_tick) as f64) / rate).max(0.0);
    format!("{secs:.1}s")
}

/// Computes the 512-tick frame chunk window surrounding `tick` (`native-viewer-2d.tsx`).
pub fn compute_chunk_window(tick: i64, round_start: i64, round_end: i64) -> (i64, i64) {
    let start = round_start.max((tick - 64).min(round_end - VIEWER_CHUNK_TICKS + 1));
    let end = round_end.min(start + VIEWER_CHUNK_TICKS - 1);
    (start, end)
}

pub fn observed_player_tick(chunk: &ViewerFrameChunk, tick: i64) -> Option<i64> {
    if tick < chunk.start_tick || tick > chunk.end_tick {
        return None;
    }
    chunk
        .players
        .iter()
        .map(|p| p.tick)
        .filter(|&t| t <= tick)
        .max()
}

pub fn timeline_marker_percent(event_tick: i64, start_tick: i64, end_tick: i64) -> f64 {
    let span = (end_tick - start_tick).max(1) as f64;
    (((event_tick - start_tick) as f64) / span * 100.0).clamp(0.0, 100.0)
}
