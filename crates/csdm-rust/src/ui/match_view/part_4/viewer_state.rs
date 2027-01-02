//! 2D viewer Redux slice, actions, context state machine, loader, fullscreen, kills feed,
//! timer, no-positions dialog, and keyboard shortcut controller.

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/fullscreen-provider.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/kills-feed.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/no-positions-found.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/timer.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/use-fullscreen.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/use-viewer-context.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/use-viewer-state.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/viewer-2d-loader.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/viewer-2d-reducer.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/viewer-2d.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/viewer-actions.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/viewer-context.tsx

use super::audio::{delete_demo_audio_offset, persist_demo_audio_offset};
use super::bomb_damage::DecodedMapBombDamage;
use super::drawing::DrawingTool;
use super::types::{
    format_milliseconds_to_timer, is_defuse_map_from_name, BombPlanted, ErrorCode, Game, Kill,
    LocalStorageMap, MapInfo, Round, Status, Viewer2DSettings, Viewer2DSettingsPatch,
};
use serde::{Deserialize, Serialize};

// ---------------------------------------------------------------------------
// viewer-actions.ts & viewer-2d-reducer.ts & use-viewer-state.ts
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ViewerAction {
    FocusedPlayerChanged { focused_player_id: Option<String> },
    SpeedChanged { speed: f64 },
    VolumeChanged { volume: f64 },
    AudioLoaded { audio_file_path: String, offset_seconds: f64 },
    AudioOffsetChanged { seconds: f64 },
    ResetAudioOffset,
    FetchMatchSuccess,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Viewer2DState {
    pub speed: f64,
    pub focused_player_id: Option<String>,
    pub audio_offset_seconds: f64,
    pub volume: f64,
}

impl Default for Viewer2DState {
    fn default() -> Self {
        Self {
            speed: 1.0,
            focused_player_id: None,
            audio_offset_seconds: 0.0,
            volume: 1.0,
        }
    }
}

pub fn viewer_2d_reducer(state: &Viewer2DState, action: &ViewerAction) -> Viewer2DState {
    let mut next = state.clone();
    match action {
        ViewerAction::FocusedPlayerChanged { focused_player_id } => {
            next.focused_player_id = focused_player_id.clone();
        }
        ViewerAction::SpeedChanged { speed } => {
            next.speed = *speed;
        }
        ViewerAction::VolumeChanged { volume } => {
            next.volume = *volume;
        }
        ViewerAction::AudioLoaded { offset_seconds, .. } => {
            next.audio_offset_seconds = *offset_seconds;
        }
        ViewerAction::AudioOffsetChanged { seconds } => {
            next.audio_offset_seconds = *seconds;
        }
        ViewerAction::ResetAudioOffset => {
            next.audio_offset_seconds = 0.0;
        }
        ViewerAction::FetchMatchSuccess => {
            return Viewer2DState::default();
        }
    }
    next
}

pub fn select_viewer_2d_state(state: &Viewer2DState) -> &Viewer2DState {
    state
}

// ---------------------------------------------------------------------------
// fullscreen-provider.tsx & use-fullscreen.ts
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FullscreenState {
    pub is_fullscreen_enabled: bool,
}

impl FullscreenState {
    pub fn toggle(&mut self) -> bool {
        self.is_fullscreen_enabled = !self.is_fullscreen_enabled;
        self.is_fullscreen_enabled
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        self.is_fullscreen_enabled = enabled;
    }
}

// ---------------------------------------------------------------------------
// kills-feed.tsx
// ---------------------------------------------------------------------------

pub const KILL_FEED_VISIBLE_DURATION_SECONDS: f64 = 5.0;

pub fn get_visible_kills<'a>(kills: &'a [Kill], current_tick: i32, tickrate: f64) -> Vec<&'a Kill> {
    if tickrate <= 0.0 {
        return Vec::new();
    }
    let mut visible: Vec<&Kill> = kills
        .iter()
        .filter(|kill| {
            if kill.tick <= current_tick {
                let seconds_elapsed = (current_tick - kill.tick) as f64 / tickrate;
                seconds_elapsed < KILL_FEED_VISIBLE_DURATION_SECONDS
            } else {
                false
            }
        })
        .collect();
    visible.sort_by_key(|k| k.tick);
    visible
}

pub fn build_kills_feed(
    kills: &[Kill],
    current_tick: i32,
    tickrate: f64,
    show_kills_feed: bool,
) -> Vec<&Kill> {
    if show_kills_feed {
        get_visible_kills(kills, current_tick, tickrate)
    } else {
        Vec::new()
    }
}

// ---------------------------------------------------------------------------
// timer.tsx
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TimerViewModel {
    pub remaining_timer: String,
    pub elapsed_timer: String,
    pub is_bomb_planted: bool,
}

pub fn build_timer_view_model(
    round: &Round,
    current_tick: i32,
    tickrate: f64,
    bomb_planted: Option<&BombPlanted>,
) -> TimerViewModel {
    let time_remaining_ms = if tickrate > 0.0 {
        ((round.end_officially_tick - current_tick) as f64 / tickrate) * 1000.0
    } else {
        0.0
    };
    let elapsed_ms = if tickrate > 0.0 {
        ((current_tick - round.freezetime_end_tick) as f64 / tickrate) * 1000.0
    } else {
        0.0
    };
    TimerViewModel {
        remaining_timer: format_milliseconds_to_timer(time_remaining_ms),
        elapsed_timer: format_milliseconds_to_timer(elapsed_ms),
        is_bomb_planted: bomb_planted.is_some_and(|p| p.tick <= current_tick),
    }
}

// ---------------------------------------------------------------------------
// no-positions-found.tsx
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GeneratingPositionsDialogState {
    pub status: Status,
    pub message: String,
    pub error: String,
}

impl Default for GeneratingPositionsDialogState {
    fn default() -> Self {
        Self {
            status: Status::Idle,
            message: "It will analyze the demo and generate positions required for the 2D viewer."
                .to_string(),
            error: "An error occurred.".to_string(),
        }
    }
}

impl GeneratingPositionsDialogState {
    pub fn on_start_generate(&mut self) {
        self.message = "Analyzing demo…".to_string();
        self.status = Status::Loading;
    }

    pub fn on_inserting_positions(&mut self) {
        self.message = "Inserting positions into the database…".to_string();
    }

    pub fn on_error(&mut self, error_code: Option<ErrorCode>) {
        if error_code == Some(ErrorCode::DemoNotFound) {
            self.error = "Demo not found.".to_string();
        }
        self.status = Status::Error;
    }

    pub fn is_actions_disabled(&self) -> bool {
        self.status == Status::Loading
    }
}

// ---------------------------------------------------------------------------
// viewer-2d-loader.tsx
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Viewer2DLoaderView {
    Loading { round_number: u32, message: String },
    Error { message: String },
    UnsupportedMap,
    RoundNotFound { round_number: u32 },
    NoPositionsFound,
    Ready,
}

pub fn build_bomb_damage_cache_key(game: Game, map_name: &str, network_protocol: u32) -> String {
    let game_str = match game {
        Game::Csgo => "CSGO",
        Game::Cs2 => "CS2",
        Game::Cs2Lt => "CS2 LT",
    };
    format!("{game_str}_{map_name}_{network_protocol}")
}

pub fn viewer_loader_error_message(round_number: u32, error_code: Option<ErrorCode>) -> String {
    if error_code == Some(ErrorCode::RoundNotFound) {
        format!("Round number {round_number} not found.")
    } else {
        format!("An error occurred while loading round number {round_number}.")
    }
}

pub fn resolve_viewer_2d_loader_view(
    status: Status,
    round_number: u32,
    error: Option<&str>,
    map: Option<&MapInfo>,
    has_round: bool,
    player_timelines_count: usize,
) -> Viewer2DLoaderView {
    if status == Status::Loading {
        return Viewer2DLoaderView::Loading {
            round_number,
            message: format!("Loading round number {round_number}…"),
        };
    }
    if status == Status::Error {
        return Viewer2DLoaderView::Error {
            message: error.unwrap_or("An error occurred.").to_string(),
        };
    }
    if map.is_none_or(|m| m.radar_file_path.is_none()) {
        return Viewer2DLoaderView::UnsupportedMap;
    }
    if !has_round {
        return Viewer2DLoaderView::RoundNotFound { round_number };
    }
    if player_timelines_count == 0 {
        return Viewer2DLoaderView::NoPositionsFound;
    }
    Viewer2DLoaderView::Ready
}

// ---------------------------------------------------------------------------
// viewer-context.tsx & use-viewer-context.ts
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ViewerMode {
    Drawing,
    #[default]
    Playback,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BombDamageModel {
    Baked,
    Legacy,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ViewerContextState {
    pub mode: ViewerMode,
    pub drawing_tool: DrawingTool,
    pub drawing_size: f64,
    pub drawing_color: String,
    pub current_tick: i32,
    pub is_playing: bool,
    pub lower_radar_offset_x: i32,
    pub lower_radar_offset_y: i32,
    pub lower_radar_opacity: f64,
    pub should_draw_bombs: bool,
    pub bomb_damage_model: BombDamageModel,
    pub settings: Viewer2DSettings,
    pub redux: Viewer2DState,
}

pub fn lower_radar_key(game: Game, map_name: &str, suffix: &str) -> String {
    let g = match game {
        Game::Csgo => "CSGO",
        Game::Cs2 => "CS2",
        Game::Cs2Lt => "CS2 LT",
    };
    format!("{g}_{map_name}_lower_radar_{suffix}")
}

pub fn clamp_audio_time(seconds: f64, duration: Option<f64>) -> f64 {
    let Some(dur) = duration else {
        return 0.0;
    };
    if dur.is_nan() || dur <= 0.0 {
        return 0.0;
    }
    seconds.clamp(0.0, dur)
}

pub fn build_reset_viewer_settings_patch(should_draw_bombs: bool) -> Viewer2DSettingsPatch {
    let defaults = Viewer2DSettings::default();
    if should_draw_bombs {
        Viewer2DSettingsPatch {
            show_player_names: Some(defaults.show_player_names),
            show_chickens: Some(defaults.show_chickens),
            show_deaths: Some(defaults.show_deaths),
            show_shots: Some(defaults.show_shots),
            show_kills_feed: Some(defaults.show_kills_feed),
            is_bomb_damage_visible: Some(defaults.is_bomb_damage_visible),
            bomb_damage_opacity: Some(defaults.bomb_damage_opacity),
        }
    } else {
        Viewer2DSettingsPatch {
            show_player_names: Some(defaults.show_player_names),
            show_chickens: Some(defaults.show_chickens),
            show_deaths: Some(defaults.show_deaths),
            show_shots: Some(defaults.show_shots),
            show_kills_feed: Some(defaults.show_kills_feed),
            is_bomb_damage_visible: None,
            bomb_damage_opacity: None,
        }
    }
}

impl ViewerContextState {
    pub fn from_round(
        game: Game,
        map_name: &str,
        round: &Round,
        bomb_damage: Option<&DecodedMapBombDamage>,
        storage: &LocalStorageMap,
    ) -> Self {
        let lower_radar_offset_x = storage
            .get_item(&lower_radar_key(game, map_name, "offset_x"))
            .and_then(|v| v.parse::<i32>().ok())
            .unwrap_or(0);
        let lower_radar_offset_y = storage
            .get_item(&lower_radar_key(game, map_name, "offset_y"))
            .and_then(|v| v.parse::<i32>().ok())
            .unwrap_or(0);
        let lower_radar_opacity = storage
            .get_item(&lower_radar_key(game, map_name, "opacity"))
            .and_then(|v| v.parse::<f64>().ok())
            .unwrap_or(1.0);

        Self {
            mode: ViewerMode::Playback,
            drawing_tool: DrawingTool::Pen,
            drawing_size: 2.0,
            drawing_color: "#ff0000".to_string(),
            current_tick: round.freezetime_end_tick,
            is_playing: false,
            lower_radar_offset_x,
            lower_radar_offset_y,
            lower_radar_opacity,
            should_draw_bombs: is_defuse_map_from_name(map_name),
            bomb_damage_model: if bomb_damage.is_some() {
                BombDamageModel::Baked
            } else {
                BombDamageModel::Legacy
            },
            settings: Viewer2DSettings::default(),
            redux: Viewer2DState::default(),
        }
    }

    pub fn is_drawing_mode(&self) -> bool {
        self.mode == ViewerMode::Drawing
    }

    pub fn toggle_mode(&mut self) {
        self.mode = match self.mode {
            ViewerMode::Drawing => ViewerMode::Playback,
            ViewerMode::Playback => ViewerMode::Drawing,
        };
    }

    pub fn play(&mut self, tick: Option<i32>) {
        self.is_playing = true;
        if let Some(t) = tick {
            self.current_tick = t;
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

    pub fn toggle_focused_player(&mut self, player_id: &str) {
        let next_id = if self.redux.focused_player_id.as_deref() == Some(player_id) {
            None
        } else {
            Some(player_id.to_string())
        };
        self.redux = viewer_2d_reducer(
            &self.redux,
            &ViewerAction::FocusedPlayerChanged {
                focused_player_id: next_id,
            },
        );
    }

    pub fn update_audio_offset(&mut self, storage: &mut LocalStorageMap, checksum: &str, seconds: f64) {
        self.redux = viewer_2d_reducer(&self.redux, &ViewerAction::AudioOffsetChanged { seconds });
        persist_demo_audio_offset(storage, checksum, seconds);
    }

    pub fn reset_audio_offset(&mut self, storage: &mut LocalStorageMap, checksum: &str) {
        self.redux = viewer_2d_reducer(&self.redux, &ViewerAction::ResetAudioOffset);
        delete_demo_audio_offset(storage, checksum);
    }

    pub fn reset_settings(&mut self) {
        let patch = build_reset_viewer_settings_patch(self.should_draw_bombs);
        self.settings.apply_patch(&patch);
    }

    pub fn set_lower_radar_offset_x(&mut self, storage: &mut LocalStorageMap, game: Game, map_name: &str, x: i32) {
        self.lower_radar_offset_x = x;
        storage.set_item(lower_radar_key(game, map_name, "offset_x"), x.to_string());
    }

    pub fn set_lower_radar_offset_y(&mut self, storage: &mut LocalStorageMap, game: Game, map_name: &str, y: i32) {
        self.lower_radar_offset_y = y;
        storage.set_item(lower_radar_key(game, map_name, "offset_y"), y.to_string());
    }

    pub fn set_lower_radar_opacity(&mut self, storage: &mut LocalStorageMap, game: Game, map_name: &str, opacity: f64) {
        self.lower_radar_opacity = opacity;
        storage.set_item(lower_radar_key(game, map_name, "opacity"), opacity.to_string());
    }

    /// Mirrors `useViewerContext()` invariant guard when provider is absent.
    pub fn require_context<'a>(ctx: Option<&'a ViewerContextState>) -> Result<&'a ViewerContextState, &'static str> {
        ctx.ok_or("useViewerContext must be used within ViewerProvider")
    }
}

// ---------------------------------------------------------------------------
// viewer-2d.tsx (frame stepping & keyboard shortcuts)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ViewerTickAdvanceOutcome {
    Stay,
    AdvanceToNextRound { next_round_number: u32 },
    PauseAtEnd,
}

pub fn advance_viewer_tick(
    ctx: &mut ViewerContextState,
    round: &Round,
    total_rounds: u32,
    tickrate: f64,
    elapsed_ms: f64,
) -> ViewerTickAdvanceOutcome {
    if !ctx.is_playing || tickrate <= 0.0 || ctx.redux.speed <= 0.0 {
        return ViewerTickAdvanceOutcome::Stay;
    }
    let ticks_to_advance = ((elapsed_ms / 1000.0) * tickrate * ctx.redux.speed).floor() as i32;
    if ticks_to_advance > 0 {
        ctx.current_tick += ticks_to_advance;
    }
    if ctx.current_tick >= round.end_officially_tick {
        if round.number < total_rounds {
            ViewerTickAdvanceOutcome::AdvanceToNextRound {
                next_round_number: round.number + 1,
            }
        } else {
            ctx.pause();
            ViewerTickAdvanceOutcome::PauseAtEnd
        }
    } else {
        ViewerTickAdvanceOutcome::Stay
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ViewerShortcutCommand {
    None,
    ToggleMode { hold_space: bool },
    PlayPause,
    Undo,
    Redo,
    Clear,
}

pub fn resolve_viewer_keydown_shortcut(
    key: &str,
    ctrl_or_cmd: bool,
    shift: bool,
    repeat: bool,
    is_drawing_mode: bool,
) -> ViewerShortcutCommand {
    match key.to_ascii_lowercase().as_str() {
        " " => {
            if is_drawing_mode {
                ViewerShortcutCommand::ToggleMode { hold_space: true }
            } else if !repeat {
                ViewerShortcutCommand::PlayPause
            } else {
                ViewerShortcutCommand::None
            }
        }
        "escape" if is_drawing_mode => ViewerShortcutCommand::ToggleMode { hold_space: false },
        "d" => ViewerShortcutCommand::ToggleMode { hold_space: false },
        "z" if ctrl_or_cmd => {
            if shift {
                ViewerShortcutCommand::Redo
            } else {
                ViewerShortcutCommand::Undo
            }
        }
        "x" if ctrl_or_cmd => ViewerShortcutCommand::Clear,
        _ => ViewerShortcutCommand::None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::types::{TeamNumber, WeaponType};

    fn sample_round() -> Round {
        Round {
            number: 1,
            start_tick: 0,
            freezetime_end_tick: 128,
            end_officially_tick: 768,
            team_a_side: TeamNumber::CT,
            team_b_side: TeamNumber::T,
            team_a_score: 0,
            team_b_score: 0,
            winner_side: None,
        }
    }

    #[test]
    fn reducer_context_timer_and_frame_advance() {
        let round = sample_round();
        let mut storage = LocalStorageMap::default();
        let mut ctx = ViewerContextState::from_round(Game::Cs2, "de_mirage", &round, None, &storage);
        assert!(ctx.should_draw_bombs);
        assert_eq!(ctx.bomb_damage_model, BombDamageModel::Legacy);
        assert_eq!(ctx.current_tick, 128);

        ctx.toggle_focused_player("1-A");
        assert_eq!(ctx.redux.focused_player_id.as_deref(), Some("1-A"));
        ctx.toggle_focused_player("1-A");
        assert_eq!(ctx.redux.focused_player_id, None);

        ctx.update_audio_offset(&mut storage, "chk", 2.5);
        assert_eq!(ctx.redux.audio_offset_seconds, 2.5);
        ctx.reset_audio_offset(&mut storage, "chk");
        assert_eq!(ctx.redux.audio_offset_seconds, 0.0);

        ctx.settings.is_bomb_damage_visible = false;
        ctx.should_draw_bombs = false;
        ctx.reset_settings();
        assert!(!ctx.settings.is_bomb_damage_visible);
        ctx.should_draw_bombs = true;
        ctx.reset_settings();
        assert!(ctx.settings.is_bomb_damage_visible);

        ctx.play(Some(256));
        assert!(ctx.is_playing);
        let outcome = advance_viewer_tick(&mut ctx, &round, 2, 64.0, 1000.0);
        assert_eq!(outcome, ViewerTickAdvanceOutcome::Stay);
        assert_eq!(ctx.current_tick, 320);
        let outcome_end = advance_viewer_tick(&mut ctx, &round, 2, 64.0, 10_000.0);
        assert_eq!(
            outcome_end,
            ViewerTickAdvanceOutcome::AdvanceToNextRound {
                next_round_number: 2
            }
        );

        let timer = build_timer_view_model(&round, 128, 64.0, None);
        assert_eq!(timer.remaining_timer, "00:10");
        assert_eq!(timer.elapsed_timer, "00:00");
        assert!(!timer.is_bomb_planted);

        assert_eq!(clamp_audio_time(-2.0, Some(10.0)), 0.0);
        assert_eq!(clamp_audio_time(12.0, Some(10.0)), 10.0);
        assert_eq!(clamp_audio_time(5.0, None), 0.0);
    }

    #[test]
    fn kills_feed_shortcuts_dialog_and_loader() {
        let kills = vec![
            Kill {
                id: 1,
                tick: 64,
                round_number: 1,
                killer_steam_id: "1".to_string(),
                killer_name: "a".to_string(),
                killer_team_name: "A".to_string(),
                killer_side: TeamNumber::CT,
                victim_steam_id: "2".to_string(),
                victim_name: "b".to_string(),
                victim_side: TeamNumber::T,
                victim_x: 0.0,
                victim_y: 0.0,
                victim_z: 0.0,
                weapon_name: "AK-47".to_string(),
                weapon_type: WeaponType::Rifle,
            },
            Kill {
                id: 2,
                tick: 400,
                round_number: 1,
                killer_steam_id: "2".to_string(),
                killer_name: "b".to_string(),
                killer_team_name: "B".to_string(),
                killer_side: TeamNumber::T,
                victim_steam_id: "1".to_string(),
                victim_name: "a".to_string(),
                victim_side: TeamNumber::CT,
                victim_x: 0.0,
                victim_y: 0.0,
                victim_z: 0.0,
                weapon_name: "AWP".to_string(),
                weapon_type: WeaponType::Sniper,
            },
        ];
        assert_eq!(build_kills_feed(&kills, 450, 64.0, true).len(), 1);
        assert!(build_kills_feed(&kills, 450, 64.0, false).is_empty());

        let mut fs = FullscreenState::default();
        assert!(fs.toggle());
        assert!(!fs.toggle());

        let mut dlg = GeneratingPositionsDialogState::default();
        dlg.on_start_generate();
        assert!(dlg.is_actions_disabled());
        dlg.on_inserting_positions();
        assert_eq!(dlg.message, "Inserting positions into the database…");
        dlg.on_error(Some(ErrorCode::DemoNotFound));
        assert_eq!(dlg.error, "Demo not found.");

        assert_eq!(
            resolve_viewer_keydown_shortcut("z", true, true, false, false),
            ViewerShortcutCommand::Redo
        );
        assert_eq!(
            resolve_viewer_keydown_shortcut(" ", false, false, false, true),
            ViewerShortcutCommand::ToggleMode { hold_space: true }
        );
        assert_eq!(
            resolve_viewer_2d_loader_view(Status::Success, 1, None, None, false, 0),
            Viewer2DLoaderView::UnsupportedMap
        );
        assert_eq!(
            build_bomb_damage_cache_key(Game::Cs2, "de_nuke", 14000),
            "CS2_de_nuke_14000"
        );
        assert!(ViewerContextState::require_context(None).is_err());
    }
}
