// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/json-actions-file/cameras-file.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/json-actions-file/delete-playback-files.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/json-actions-file/generate-player-highlights-json-file.test.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/json-actions-file/generate-player-highlights-json-file.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/json-actions-file/generate-player-lowlights-json-file.test.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/json-actions-file/generate-player-lowlights-json-file.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/json-actions-file/generate-player-rounds-json-file.test.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/json-actions-file/generate-player-rounds-json-file.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/json-actions-file/json-actions-file-generator.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/json-actions-file/timeline-file.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/json-actions-file/write-playback-files.ts

use crate::node::cs_demo::counter_strike::errors::CounterStrikeError;
use crate::node::cs_demo::demo::{
    get_demo_checksum_from_file_stats, get_demo_header, get_demo_map_name_from_header,
};
use crate::node::cs_demo::types::{
    windows_to_unix_path_separator, Camera, DemoPlaybackAction, Game, Perspective,
    MAX_SECONDS_BETWEEN_PLAYBACK_ACTIONS,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fs;
use std::path::Path;

/// Minimum tick offset for commands (at least ~1.5s at 64 tick after `demo_gototick 0`).
pub const MIN_ACTION_TICK: i64 = 96;

/// Single console action executed by the CS server plugin at `tick`.
/// Field order (`cmd`, `tick`) matches upstream JSON snapshots identically.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JsonAction {
    pub cmd: String,
    pub tick: i64,
}

/// Sequence of console actions read by the game server plugin.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct JsonActionSequence {
    pub actions: Vec<JsonAction>,
}

/// Player identifier used when focusing a spectator camera (Steam ID on CS:GO, player slot on CS2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlayerFocusId {
    SteamId(String),
    Slot(i32),
}

impl std::fmt::Display for PlayerFocusId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::SteamId(s) => f.write_str(s),
            Self::Slot(n) => write!(f, "{n}"),
        }
    }
}

/// Generates `<demoPath>.json` read by the CS:GO / CS2 server plugin (VDM replacement).
#[derive(Debug, Clone)]
pub struct JsonActionsFileGenerator {
    file_path: String,
    current_sequence: JsonActionSequence,
    sequences: Vec<JsonActionSequence>,
    game: Game,
}

impl JsonActionsFileGenerator {
    pub fn new(demo_path: &str, game: Game) -> Self {
        Self {
            file_path: windows_to_unix_path_separator(&format!("{demo_path}.json")),
            current_sequence: JsonActionSequence::default(),
            sequences: Vec::new(),
            game,
        }
    }

    pub fn file_path(&self) -> &str {
        &self.file_path
    }

    fn valid_tick(tick: i64) -> i64 {
        tick.max(MIN_ACTION_TICK)
    }

    pub fn add_go_to_tick(&mut self, start_tick: i64, to_tick: i64) -> &mut Self {
        self.current_sequence.actions.push(JsonAction {
            cmd: format!("demo_gototick {}", Self::valid_tick(to_tick)),
            tick: Self::valid_tick(start_tick),
        });
        self
    }

    pub fn add_spec_player(&mut self, tick: i64, player_id: &PlayerFocusId) -> &mut Self {
        let action_tick = Self::valid_tick(tick);
        if self.game == Game::Csgo {
            self.current_sequence.actions.push(JsonAction {
                cmd: format!("spec_lock_to_accountid {player_id}"),
                tick: action_tick,
            });
            self.current_sequence.actions.push(JsonAction {
                cmd: format!("spec_player_by_accountid {player_id}"),
                tick: action_tick,
            });
        } else {
            // Force first-person camera mode before spec_player on CS2.
            self.current_sequence.actions.push(JsonAction {
                cmd: "spec_mode 1".to_string(),
                tick: action_tick,
            });
            self.current_sequence.actions.push(JsonAction {
                cmd: format!("spec_player {player_id}"),
                tick: action_tick,
            });
        }
        self
    }

    pub fn add_focus_camera(&mut self, tick: i64, camera: &Camera) -> &mut Self {
        let action_tick = Self::valid_tick(tick);
        if self.game == Game::Cs2 {
            self.current_sequence.actions.push(JsonAction {
                cmd: "cl_demo_freecam 0".to_string(),
                tick: action_tick,
            });
        }
        self.current_sequence.actions.push(JsonAction {
            cmd: format!(
                "spec_goto {} {} {} {} {}",
                camera.x, camera.y, camera.z, camera.pitch, camera.yaw
            ),
            tick: action_tick,
        });
        self
    }

    pub fn add_stop_playback(&mut self, tick: i64) -> &mut Self {
        self.current_sequence.actions.push(JsonAction {
            cmd: "disconnect".to_string(),
            tick: Self::valid_tick(tick),
        });
        self
    }

    pub fn add_pause_playback(&mut self, tick: i64) -> &mut Self {
        self.current_sequence.actions.push(JsonAction {
            cmd: "pause_playback".to_string(),
            tick: Self::valid_tick(tick),
        });
        self
    }

    pub fn add_exec_command(&mut self, tick: i64, cmd: impl Into<String>) -> &mut Self {
        self.current_sequence.actions.push(JsonAction {
            cmd: cmd.into(),
            tick: Self::valid_tick(tick),
        });
        self
    }

    pub fn enable_player_voices(&mut self, tick: Option<i64>) -> &mut Self {
        let action_tick = Self::valid_tick(tick.unwrap_or(1));
        if self.game == Game::Csgo {
            self.current_sequence.actions.push(JsonAction {
                cmd: "voice_enable 1".to_string(),
                tick: action_tick,
            });
        } else {
            self.current_sequence.actions.push(JsonAction {
                cmd: "tv_listen_voice_indices -1".to_string(),
                tick: action_tick,
            });
            self.current_sequence.actions.push(JsonAction {
                cmd: "tv_listen_voice_indices_h -1".to_string(),
                tick: action_tick,
            });
        }
        self
    }

    pub fn disable_player_voices(&mut self, tick: Option<i64>) -> &mut Self {
        let action_tick = Self::valid_tick(tick.unwrap_or(1));
        if self.game == Game::Csgo {
            self.current_sequence.actions.push(JsonAction {
                cmd: "voice_enable 0".to_string(),
                tick: action_tick,
            });
        } else {
            self.current_sequence.actions.push(JsonAction {
                cmd: "tv_listen_voice_indices 0".to_string(),
                tick: action_tick,
            });
            self.current_sequence.actions.push(JsonAction {
                cmd: "tv_listen_voice_indices_h 0".to_string(),
                tick: action_tick,
            });
        }
        self
    }

    pub fn add_go_to_next_sequence(&mut self, tick: i64) -> &mut Self {
        self.current_sequence.actions.push(JsonAction {
            cmd: "go_to_next_sequence".to_string(),
            tick: Self::valid_tick(tick),
        });
        let finished = std::mem::take(&mut self.current_sequence);
        self.sequences.push(finished);
        self
    }

    /// Returns all sequences (including any unflushed current sequence).
    pub fn build_sequences(&self) -> Vec<JsonActionSequence> {
        let mut all = self.sequences.clone();
        if !self.current_sequence.actions.is_empty() {
            all.push(self.current_sequence.clone());
        }
        all
    }

    /// Renders pretty-printed JSON (2-space indentation, matching `JSON.stringify(sequences, null, 2)`).
    pub fn to_json_string(&self) -> Result<Option<String>, CounterStrikeError> {
        let all = self.build_sequences();
        if all.is_empty() {
            return Ok(None);
        }
        Ok(Some(serde_json::to_string_pretty(&all)?))
    }

    /// Writes the generated JSON file to `<demoPath>.json` (no-op if empty).
    pub fn write(&mut self) -> Result<(), CounterStrikeError> {
        if !self.current_sequence.actions.is_empty() {
            let finished = std::mem::take(&mut self.current_sequence);
            self.sequences.push(finished);
        }
        if self.sequences.is_empty() {
            return Ok(());
        }
        if let Some(parent) = Path::new(&self.file_path).parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)?;
            }
        }
        let content = serde_json::to_string_pretty(&self.sequences)?;
        fs::write(&self.file_path, content)?;
        Ok(())
    }
}

/// Parameters for generating player highlights or lowlights JSON action files.
#[derive(Debug, Clone)]
pub struct PlayerHighlightsParams<'a> {
    pub demo_path: &'a str,
    pub game: Game,
    pub tickrate: f64,
    pub tick_count: i64,
    pub actions: &'a [DemoPlaybackAction],
    pub perspective: Perspective,
    pub before_delay_seconds: f64,
    pub next_delay_seconds: f64,
    pub player_voices_enabled: bool,
}

fn focus_id_highlights(
    is_player_perspective: bool,
    action: &DemoPlaybackAction,
    game: Game,
) -> Option<PlayerFocusId> {
    if game == Game::Csgo {
        let id = if is_player_perspective {
            action
                .player_steam_id
                .as_ref()
                .or(action.opponent_steam_id.as_ref())
        } else {
            action
                .opponent_steam_id
                .as_ref()
                .or(action.player_steam_id.as_ref())
        };
        id.filter(|s| !s.is_empty())
            .map(|s| PlayerFocusId::SteamId(s.clone()))
    } else {
        let slot = if is_player_perspective {
            action.player_slot.or(action.opponent_slot)
        } else {
            action.opponent_slot.or(action.player_slot)
        };
        slot.filter(|&n| n != 0).map(PlayerFocusId::Slot)
    }
}

fn focus_id_lowlights(
    is_player_perspective: bool,
    action: &DemoPlaybackAction,
    game: Game,
) -> Option<PlayerFocusId> {
    if game == Game::Csgo {
        // Notice upstream subtlety: in lowlights for CS:GO, Perspective.Player focuses the opponent (killer)!
        let id = if is_player_perspective {
            action
                .opponent_steam_id
                .as_ref()
                .or(action.player_steam_id.as_ref())
        } else {
            action
                .player_steam_id
                .as_ref()
                .or(action.opponent_steam_id.as_ref())
        };
        id.filter(|s| !s.is_empty())
            .map(|s| PlayerFocusId::SteamId(s.clone()))
    } else {
        let slot = if is_player_perspective {
            action.player_slot.or(action.opponent_slot)
        } else {
            action.opponent_slot.or(action.player_slot)
        };
        slot.filter(|&n| n != 0).map(PlayerFocusId::Slot)
    }
}

fn build_highlights_or_lowlights(
    params: &PlayerHighlightsParams<'_>,
    is_lowlights: bool,
) -> JsonActionsFileGenerator {
    let mut json = JsonActionsFileGenerator::new(params.demo_path, params.game);

    if params.player_voices_enabled {
        json.enable_player_voices(None);
    } else {
        json.disable_player_voices(None);
    }

    let next_delay = params.next_delay_seconds.max(1.0);
    let before_delay = params.before_delay_seconds.max(1.0);

    let tick_before_delay_count = (params.tickrate * before_delay).round() as i64;
    let tick_next_delay_count = (params.tickrate * next_delay).round() as i64;
    let max_next_action_delay_tick_count = ((params.tickrate * MAX_SECONDS_BETWEEN_PLAYBACK_ACTIONS)
        .round() as i64)
        .max(tick_next_delay_count);
    let is_player_perspective = params.perspective == Perspective::Player;
    let mut is_first_action = true;

    for (index, action) in params.actions.iter().enumerate() {
        if is_first_action {
            let focus_id = if is_lowlights {
                focus_id_lowlights(is_player_perspective, action, params.game)
            } else {
                focus_id_highlights(is_player_perspective, action, params.game)
            };
            let Some(id_to_focus) = focus_id else {
                continue;
            };
            let to_tick = (action.tick - tick_before_delay_count).max(0);
            json.add_go_to_tick(0, to_tick);
            json.add_spec_player(to_tick, &id_to_focus);
            is_first_action = false;
        }

        let next_action = params.actions.get(index + 1);
        match next_action {
            None => {
                let stop_tick = params.tick_count.min(action.tick + tick_next_delay_count);
                json.add_stop_playback(stop_tick);
            }
            Some(next) => {
                let focus_id = if is_lowlights {
                    focus_id_lowlights(is_player_perspective, next, params.game)
                } else {
                    focus_id_highlights(is_player_perspective, next, params.game)
                };
                let Some(player_id_to_focus) = focus_id else {
                    continue;
                };

                let is_next_too_far = next.tick - action.tick > max_next_action_delay_tick_count;
                if is_next_too_far {
                    let skip_ahead_tick = action.tick + tick_next_delay_count;
                    let to_tick = next.tick - tick_before_delay_count;
                    json.add_go_to_tick(skip_ahead_tick, to_tick);
                    json.add_spec_player(to_tick, &player_id_to_focus);
                } else {
                    let tick =
                        (action.tick as f64 + (next.tick - action.tick) as f64 / 2.0).round() as i64;
                    json.add_spec_player(tick, &player_id_to_focus);
                }
            }
        }
    }

    json
}

/// Builds the highlights JSON actions generator (in-memory, without disk I/O).
pub fn build_player_highlights_json(params: &PlayerHighlightsParams<'_>) -> JsonActionsFileGenerator {
    build_highlights_or_lowlights(params, false)
}

/// Generates and writes `<demoPath>.json` for player highlights.
pub fn generate_player_highlights_json_file(
    params: &PlayerHighlightsParams<'_>,
) -> Result<JsonActionsFileGenerator, CounterStrikeError> {
    let mut json = build_player_highlights_json(params);
    json.write()?;
    Ok(json)
}

/// Builds the lowlights JSON actions generator (in-memory, without disk I/O).
pub fn build_player_lowlights_json(params: &PlayerHighlightsParams<'_>) -> JsonActionsFileGenerator {
    build_highlights_or_lowlights(params, true)
}

/// Generates and writes `<demoPath>.json` for player lowlights.
pub fn generate_player_lowlights_json_file(
    params: &PlayerHighlightsParams<'_>,
) -> Result<JsonActionsFileGenerator, CounterStrikeError> {
    let mut json = build_player_lowlights_json(params);
    json.write()?;
    Ok(json)
}

/// Round data used by `watch-player-rounds.ts` and `generate-player-rounds-json-file.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerPlaybackRound {
    pub number: u32,
    pub tick_end: i64,
    pub freeze_time_end_tick: i64,
    pub death_tick: Option<i64>,
    pub killer_steam_id: Option<String>,
}

/// Options for generating a player's rounds JSON action file.
#[derive(Debug, Clone)]
pub struct PlayerRoundsParams<'a> {
    pub tickrate: f64,
    pub demo_path: &'a str,
    pub game: Game,
    pub rounds: &'a [PlayerPlaybackRound],
    pub player_id: PlayerFocusId,
    pub before_delay_seconds: f64,
    pub after_delay_seconds: f64,
    pub wait_for_round_end: bool,
    pub player_voices_enabled: bool,
}

/// Builds the rounds JSON actions generator (in-memory, without disk I/O).
pub fn build_player_rounds_json(params: &PlayerRoundsParams<'_>) -> JsonActionsFileGenerator {
    let mut json = JsonActionsFileGenerator::new(params.demo_path, params.game);

    if params.player_voices_enabled {
        json.enable_player_voices(None);
    } else {
        json.disable_player_voices(None);
    }

    let before_round_ticks = if params.before_delay_seconds > 0.0 {
        (params.before_delay_seconds * params.tickrate) as i64
    } else {
        128
    };
    let after_round_ticks = if params.after_delay_seconds > 0.0 {
        (params.after_delay_seconds * params.tickrate) as i64
    } else {
        params.tickrate as i64
    };

    let mut current_tick: i64 = 0;
    for (index, round) in params.rounds.iter().enumerate() {
        let start_tick = (round.freeze_time_end_tick - before_round_ticks).max(0);
        if current_tick + after_round_ticks < start_tick {
            json.add_go_to_tick(current_tick, start_tick);
        }
        json.add_spec_player(start_tick, &params.player_id);

        if params.wait_for_round_end {
            if let (Some(death_tick), Some(killer)) = (round.death_tick, &round.killer_steam_id) {
                if death_tick != 0 && !killer.is_empty() {
                    json.add_spec_player(
                        death_tick + after_round_ticks,
                        &PlayerFocusId::SteamId(killer.clone()),
                    );
                }
            }
            current_tick = round.tick_end + after_round_ticks;
        } else if let Some(death_tick) = round.death_tick {
            current_tick = death_tick + after_round_ticks;
        } else {
            current_tick = round.tick_end + after_round_ticks;
        }

        if index == params.rounds.len() - 1 {
            json.add_stop_playback(current_tick + after_round_ticks);
        }
    }

    json
}

/// Generates and writes `<demoPath>.json` for watching a player's rounds.
pub fn generate_player_rounds_json_file(
    params: &PlayerRoundsParams<'_>,
) -> Result<JsonActionsFileGenerator, CounterStrikeError> {
    let mut json = build_player_rounds_json(params);
    json.write()?;
    Ok(json)
}

/// Returns `<demoPath>.cameras.json`.
pub fn get_cameras_file_path(demo_path: &str) -> String {
    format!("{demo_path}.cameras.json")
}

/// Writes map cameras JSON file alongside the demo (silently skips if empty).
pub fn write_cameras_file(demo_path: &str, cameras: &[Camera]) -> Result<bool, CounterStrikeError> {
    if cameras.is_empty() {
        return Ok(false);
    }
    let path = get_cameras_file_path(demo_path);
    fs::write(path, serde_json::to_string(cameras)?)?;
    Ok(true)
}

/// Returns `<demoPath>.timeline.json`.
pub fn get_timeline_file_path(demo_path: &str) -> String {
    format!("{demo_path}.timeline.json")
}

/// Timeline payload serialized to `<demoPath>.timeline.json` for the CS2 playback panel.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchTimelineFile {
    pub checksum: String,
    pub rounds: Vec<Value>,
    pub kills: Vec<Value>,
    #[serde(default)]
    pub highlights: Value,
    #[serde(default)]
    pub lowlights: Value,
}

/// Writes `<demoPath>.timeline.json` if there is at least one round or kill.
pub fn write_timeline_file(
    demo_path: &str,
    timeline: &MatchTimelineFile,
) -> Result<bool, CounterStrikeError> {
    if timeline.rounds.is_empty() && timeline.kills.is_empty() {
        return Ok(false);
    }
    let path = get_timeline_file_path(demo_path);
    fs::write(path, serde_json::to_string(timeline)?)?;
    Ok(true)
}

/// Optional data provider used by [`write_playback_files`].
pub trait PlaybackFilesDataSource {
    fn fetch_timeline(&self, checksum: &str) -> Option<MatchTimelineFile>;
    fn fetch_map_cameras(&self, game: Game, map_name: &str) -> Vec<Camera>;
}

/// Writes optional CS2 playback helper files (`*.timeline.json` and `*.cameras.json`).
/// No-op for CS:GO; non-fatal on errors (matches `write-playback-files.ts`).
pub fn write_playback_files<S: PlaybackFilesDataSource>(
    demo_path: &str,
    game: Game,
    source: &S,
) {
    if game == Game::Csgo {
        return;
    }
    let Ok(header) = get_demo_header(Path::new(demo_path)) else {
        return;
    };
    let Ok(meta) = fs::metadata(demo_path) else {
        return;
    };
    let checksum = get_demo_checksum_from_file_stats(&header, meta.len());
    let map_name = get_demo_map_name_from_header(&header);

    if let Some(timeline) = source.fetch_timeline(&checksum) {
        let _ = write_timeline_file(demo_path, &timeline);
    }
    let cameras = source.fetch_map_cameras(game, &map_name);
    let _ = write_cameras_file(demo_path, &cameras);
}

/// Deletes `<demoPath>.json`, `<demoPath>.timeline.json`, and `<demoPath>.cameras.json` if present.
pub fn delete_playback_files(demo_path: &str) {
    let files = [
        format!("{demo_path}.json"),
        get_timeline_file_path(demo_path),
        get_cameras_file_path(demo_path),
    ];
    for file in files {
        let _ = fs::remove_file(file);
    }
}
