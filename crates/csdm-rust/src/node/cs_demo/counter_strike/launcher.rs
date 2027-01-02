// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/assert-demo-exists.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/assert-demo-path-is-valid.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/assert-players-slots-are-defined.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/assert-steam-is-running.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/capture-player-view.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/detect-demo-game.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/game-launch.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/generate-player-voices-values.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/start-counter-strike-with-hlae.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/start-counter-strike.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/try-starting-demo-through-web-socket.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/watch-demo-with-hlae.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/watch-demo.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/watch-player-as-suspect.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/watch-player-highlights.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/watch-player-lowlights.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/watch-player-rounds.ts

use crate::node::cs_demo::counter_strike::errors::CounterStrikeError;
use crate::node::cs_demo::counter_strike::json_actions::{
    delete_playback_files, generate_player_highlights_json_file,
    generate_player_lowlights_json_file, generate_player_rounds_json_file,
    JsonActionsFileGenerator, PlayerFocusId, PlayerHighlightsParams, PlayerPlaybackRound,
    PlayerRoundsParams,
};
use crate::node::cs_demo::counter_strike::paths::{
    assert_counter_strike_is_running_with, get_recording_folder_path_from_root,
    is_steam_running_with, ProcessManager,
};
use crate::node::cs_demo::counter_strike::plugins::build_cfg_folder_env;
use crate::node::cs_demo::types::{
    path_contains_invalid_csgo_chars, string_contains_only_basic_latin_chars, CameraCoordinates,
    DemoPlaybackAction, DisplayMode, Game, HlaeSettings, MatchPlayerSlot, Perspective, Platform,
    PlaybackMatch, PlaybackSettings,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

pub const USER_CFG_FILE_NAME: &str = "csdm.cfg";
pub const WEB_SOCKET_SERVER_PORT_ENV_NAME: &str = "CSDM_WS_PORT";

static CURRENT_LAUNCH_ID: AtomicU64 = AtomicU64::new(0);

/// Increments and returns the active game launch identifier (`game-launch.ts`).
pub fn begin_game_launch() -> u64 {
    CURRENT_LAUNCH_ID.fetch_add(1, Ordering::SeqCst) + 1
}

/// Checks whether `launch_id` is still the latest Counter-Strike launch (`game-launch.ts`).
pub fn is_current_game_launch(launch_id: u64) -> bool {
    CURRENT_LAUNCH_ID.load(Ordering::SeqCst) == launch_id
}

/// Asserts that the demo file exists on disk (`assert-demo-exists.ts`).
pub fn assert_demo_exists(demo_path: &Path) -> Result<(), CounterStrikeError> {
    if !demo_path.exists() {
        return Err(CounterStrikeError::DemoNotFound);
    }
    Ok(())
}

/// Validates that `demo_path` contains only basic Latin chars and (for CS:GO) no `&;@^` chars
/// (`assert-demo-path-is-valid.ts`).
pub fn assert_demo_path_is_valid(demo_path: &str, game: Game) -> Result<(), CounterStrikeError> {
    if game == Game::Csgo && path_contains_invalid_csgo_chars(demo_path) {
        return Err(CounterStrikeError::InvalidDemoPath);
    }
    if !string_contains_only_basic_latin_chars(demo_path) {
        return Err(CounterStrikeError::InvalidDemoPath);
    }
    Ok(())
}

/// Asserts every playback action has non-zero `player_slot` and `opponent_slot`
/// (`assert-players-slots-are-defined.ts`).
pub fn assert_players_slots_are_defined(
    actions: &[DemoPlaybackAction],
) -> Result<(), CounterStrikeError> {
    for action in actions {
        if action.player_slot == Some(0) || action.opponent_slot == Some(0) {
            return Err(CounterStrikeError::MissingPlayerSlot);
        }
    }
    Ok(())
}

/// Asserts Steam is currently running (`assert-steam-is-running.ts`).
pub fn assert_steam_is_running_with<P: ProcessManager>(
    pm: &P,
    platform: Platform,
) -> Result<(), CounterStrikeError> {
    if !is_steam_running_with(pm, platform) {
        return Err(CounterStrikeError::SteamNotRunning);
    }
    Ok(())
}

/// Detects CS:GO vs CS2 from the first 8-byte filestamp (`HL2DEMO` vs `PBDEMS2`)
/// (`detect-demo-game.ts`).
pub fn detect_demo_game_from_bytes(header_bytes: &[u8]) -> Result<Game, CounterStrikeError> {
    let slice = &header_bytes[..header_bytes.len().min(8)];
    let filestamp = String::from_utf8_lossy(slice).replace('\0', "");
    match filestamp.as_str() {
        "HL2DEMO" => Ok(Game::Csgo),
        "PBDEMS2" => Ok(Game::Cs2),
        _ => Err(CounterStrikeError::InvalidDemoHeader {
            reason: format!("Invalid filestamp {filestamp}"),
        }),
    }
}

/// Detects CS:GO vs CS2 by reading the first 8 bytes of `demo_path` (`detect-demo-game.ts`).
pub fn detect_demo_game(demo_path: &Path) -> Result<Game, CounterStrikeError> {
    assert_demo_exists(demo_path)?;
    let mut file = File::open(demo_path)?;
    let mut buf = [0u8; 8];
    let n = file.read(&mut buf)?;
    detect_demo_game_from_bytes(&buf[..n])
}

/// 64-bit split voice bitmask for CS2 `tv_listen_voice_indices` / `tv_listen_voice_indices_h`
/// (`generate-player-voices-values.ts`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerVoicesBitmask {
    pub value_low: i32,
    pub value_high: i32,
}

/// Computes `(value_low, value_high)` bitmasks where each bit corresponds to a CS2 user slot (0..63).
pub fn generate_player_voices_values(user_ids: &[i32]) -> PlayerVoicesBitmask {
    let mut value_low: i32 = 0;
    let mut value_high: i32 = 0;
    for &user_id in user_ids {
        if (0..32).contains(&user_id) {
            value_low |= 1i32.wrapping_shl(user_id as u32);
        } else if (32..64).contains(&user_id) {
            value_high |= 1i32.wrapping_shl((user_id - 32) as u32);
        }
    }
    PlayerVoicesBitmask {
        value_low,
        value_high,
    }
}

/// Launch mode for Counter-Strike (`start-counter-strike.ts`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum LaunchMode {
    #[default]
    Playback,
    Spectate,
}

/// Options for building and launching Counter-Strike (`start-counter-strike.ts`).
#[derive(Debug, Clone)]
pub struct StartCounterStrikeOptions {
    pub demo_path: Option<String>,
    pub map: Option<String>,
    pub game: Game,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub display_mode: Option<DisplayMode>,
    pub additional_launch_parameters: Vec<String>,
    pub uninstall_plugin_on_exit: bool,
    pub mode: LaunchMode,
    pub exec_user_cfg: bool,
}

impl StartCounterStrikeOptions {
    pub fn for_demo(game: Game, demo_path: impl Into<String>) -> Self {
        Self {
            demo_path: Some(demo_path.into()),
            map: None,
            game,
            width: None,
            height: None,
            display_mode: None,
            additional_launch_parameters: Vec::new(),
            uninstall_plugin_on_exit: true,
            mode: LaunchMode::Playback,
            exec_user_cfg: true,
        }
    }
}

/// Assembled CS2 / CS:GO launch specification (executable, args, command string, env, optional cfg).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CounterStrikeLaunchPlan {
    pub game: Game,
    pub platform: Platform,
    pub executable_path: String,
    pub launch_parameters: Vec<String>,
    pub command: String,
    pub env: BTreeMap<String, String>,
    pub needs_fullscreen_windowed_vdf: bool,
    pub resolved_width: u32,
    pub resolved_height: u32,
    pub spectate_cfg_content: Option<String>,
}

/// Builds the custom server CFG written in `spectate` mode (`start-counter-strike.ts`).
pub fn build_spectate_server_cfg(game: Game) -> String {
    if game == Game::Csgo {
        "\nsv_cheats 1\nbot_quota 0\ncl_draw_only_deathnotices 1\nspec_mode 6\necho \"CS:DM config loaded\"\n      "
            .to_string()
    } else {
        "\nsv_cheats 1\nbot_quota 0\ncl_draw_only_deathnotices 1\nsv_human_autojoin_team 1\ncl_hud_telemetry_frametime_show 0\ncl_hud_telemetry_net_misdelivery_show 0\ncl_hud_telemetry_ping_show 0\ncl_hud_telemetry_serverrecvmargin_graph_show 0\ncl_trueview_show_status 0\nr_show_build_info 0\necho \"CS:DM config loaded\"\n"
            .to_string()
    }
}

/// Builds the Counter-Strike CLI arguments list (`start-counter-strike.ts`).
pub fn build_counter_strike_launch_args(
    options: &StartCounterStrikeOptions,
    settings: &PlaybackSettings,
    platform: Platform,
    user_cfg_exists: bool,
) -> (Vec<String>, bool, u32, u32) {
    let mut launch_parameters: Vec<String> = vec!["-insecure".to_string(), "-novid".to_string()];

    if let Some(ref demo_path) = options.demo_path {
        if options.game == Game::Cs2 && options.exec_user_cfg && user_cfg_exists {
            launch_parameters.push("+exec".to_string());
            launch_parameters.push(USER_CFG_FILE_NAME.to_string());
        }
        launch_parameters.push("+playdemo".to_string());
        launch_parameters.push(format!("\"{demo_path}\""));
    } else if let Some(ref map) = options.map {
        launch_parameters.push("+map".to_string());
        launch_parameters.push(map.clone());
    }

    launch_parameters.extend(options.additional_launch_parameters.iter().cloned());

    if !settings.launch_parameters.is_empty() {
        launch_parameters.push(settings.launch_parameters.clone());
    }

    let display_mode = options.display_mode.unwrap_or(settings.display_mode);
    let width = options.width.unwrap_or(settings.width);
    let height = options.height.unwrap_or(settings.height);

    // Width/height must NOT be set in FullscreenWindowed mode except on Linux.
    if display_mode != DisplayMode::FullscreenWindowed
        || (platform.is_linux() && display_mode == DisplayMode::FullscreenWindowed)
    {
        launch_parameters.push("-width".to_string());
        launch_parameters.push(width.to_string());
        launch_parameters.push("-height".to_string());
        launch_parameters.push(height.to_string());
    }

    let mut needs_fullscreen_windowed_vdf = false;
    match display_mode {
        DisplayMode::Fullscreen => {
            // On Linux, -fullscreen is broken since Sep 2025 CS2 update; fallback to fullscreen-windowed VDF.
            if platform.is_linux() {
                needs_fullscreen_windowed_vdf = true;
            } else {
                launch_parameters.push("-fullscreen".to_string());
            }
        }
        DisplayMode::FullscreenWindowed => {
            needs_fullscreen_windowed_vdf = true;
        }
        DisplayMode::Windowed => {
            launch_parameters.push("-sw".to_string());
        }
    }

    if options.mode == LaunchMode::Spectate {
        if options.game == Game::Csgo {
            launch_parameters.push("+game_type 3".to_string());
            launch_parameters.push("+game_mode 0".to_string());
            launch_parameters.push("forcespec".to_string());
        } else {
            launch_parameters.push("+game_alias custom".to_string());
        }
    }

    (launch_parameters, needs_fullscreen_windowed_vdf, width, height)
}

/// Formats the final OS-specific shell command string (`buildCommand` in `start-counter-strike.ts`).
pub fn build_counter_strike_command(
    executable_path: &str,
    args: &str,
    game: Game,
    platform: Platform,
    linux_steam_runtime_script: Option<&str>,
) -> Result<String, CounterStrikeError> {
    match platform {
        Platform::Windows => Ok(format!("\"{executable_path}\" {args}")),
        Platform::MacOs => {
            if game == Game::Csgo {
                Ok(format!("{executable_path} --args {args}"))
            } else {
                Ok(format!("{executable_path} {args}"))
            }
        }
        Platform::Linux => {
            let Some(runtime_script) = linux_steam_runtime_script else {
                return Err(CounterStrikeError::CounterStrikeExecutableNotFound { game });
            };
            let prefix = if game == Game::Cs2 {
                format!("\"{runtime_script}\" --verb=waitforexitandrun -- \"{executable_path}\"")
            } else {
                format!("\"{runtime_script}\" \"{executable_path}\"")
            };
            if game == Game::Csgo {
                Ok(format!("{prefix} --args {args}"))
            } else {
                Ok(format!("{prefix} {args}"))
            }
        }
    }
}

/// Validates and builds a complete [`CounterStrikeLaunchPlan`] without spawning a process.
pub fn plan_counter_strike_launch(
    options: &StartCounterStrikeOptions,
    settings: &PlaybackSettings,
    executable_path: &str,
    app_folder_path: &Path,
    ws_server_port: u16,
    platform: Platform,
    user_cfg_exists: bool,
    linux_steam_runtime_script: Option<&str>,
) -> Result<CounterStrikeLaunchPlan, CounterStrikeError> {
    if options.game == Game::Cs2 && platform.is_mac() {
        return Err(CounterStrikeError::UnsupportedGame { game: options.game });
    }
    if let Some(ref demo_path) = options.demo_path {
        assert_demo_path_is_valid(demo_path, options.game)?;
    }

    let (launch_parameters, needs_fullscreen_windowed_vdf, resolved_width, resolved_height) =
        build_counter_strike_launch_args(options, settings, platform, user_cfg_exists);
    let args_joined = launch_parameters.join(" ");
    let command = build_counter_strike_command(
        executable_path,
        &args_joined,
        options.game,
        platform,
        linux_steam_runtime_script,
    )?;

    let mut env = build_cfg_folder_env(app_folder_path, None);
    env.insert(
        WEB_SOCKET_SERVER_PORT_ENV_NAME.to_string(),
        ws_server_port.to_string(),
    );

    let spectate_cfg_content = if options.mode == LaunchMode::Spectate {
        Some(build_spectate_server_cfg(options.game))
    } else {
        None
    };

    Ok(CounterStrikeLaunchPlan {
        game: options.game,
        platform,
        executable_path: executable_path.to_string(),
        launch_parameters,
        command,
        env,
        needs_fullscreen_windowed_vdf,
        resolved_width,
        resolved_height,
        spectate_cfg_content,
    })
}

/// Classifies Counter-Strike exit status according to `start-counter-strike.ts`.
pub fn classify_counter_strike_exit(
    exit_code: i32,
    was_killed_prior: bool,
    elapsed_ms: u128,
    output: &str,
    aborted: bool,
) -> Result<(), CounterStrikeError> {
    if aborted {
        return Err(CounterStrikeError::Aborted);
    }
    if !was_killed_prior && exit_code != 0 {
        if elapsed_ms >= 2_000 {
            return Err(CounterStrikeError::GameError);
        }
        if output.contains("Access is denied") {
            return Err(CounterStrikeError::AccessDenied);
        }
        return Err(CounterStrikeError::StartCounterStrikeError {
            output: output.to_string(),
        });
    }
    Ok(())
}

/// Options for launching Counter-Strike with HLAE (`start-counter-strike-with-hlae.ts`).
#[derive(Debug, Clone)]
pub struct HlaeLaunchOptions {
    pub game: Game,
    pub demo_path: Option<String>,
    pub display_mode: Option<DisplayMode>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub additional_launch_parameters: Vec<String>,
    pub hlae_parameters: Option<String>,
    pub uninstall_plugin_on_exit: bool,
    pub register_ffmpeg_location: bool,
}

/// Complete HLAE launch plan (`start-counter-strike-with-hlae.ts`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HlaeLaunchPlan {
    pub command: String,
    pub hlae_parameters: Vec<String>,
    pub game_launch_parameters: Vec<String>,
    pub env: BTreeMap<String, String>,
    pub needs_fullscreen_windowed_vdf: bool,
    pub custom_cfg_folder: Option<PathBuf>,
}

/// Writes `<hlae_dir>/ffmpeg/ffmpeg.ini` pointing to `ffmpeg_executable_path` (`registerFfmpegLocation`).
pub fn register_ffmpeg_location(
    hlae_executable_path: &Path,
    ffmpeg_executable_path: &Path,
) -> Result<PathBuf, CounterStrikeError> {
    if !ffmpeg_executable_path.exists() {
        return Err(CounterStrikeError::FfmpegNotInstalled);
    }
    let hlae_dir = hlae_executable_path
        .parent()
        .unwrap_or_else(|| Path::new(""));
    let ffmpeg_folder = hlae_dir.join("ffmpeg");
    fs::create_dir_all(&ffmpeg_folder)?;
    let ini_path = ffmpeg_folder.join("ffmpeg.ini");
    fs::write(
        &ini_path,
        format!("[Ffmpeg]\nPath={}", ffmpeg_executable_path.to_string_lossy()),
    )?;
    Ok(ini_path)
}

/// Builds HLAE launch parameters and command string (`start-counter-strike-with-hlae.ts`).
pub fn plan_counter_strike_hlae_launch(
    options: &HlaeLaunchOptions,
    playback: &PlaybackSettings,
    hlae_settings: &HlaeSettings,
    hlae_executable_path: &Path,
    cs_executable_path: &str,
    app_folder_path: &Path,
    ws_server_port: u16,
    platform: Platform,
) -> Result<HlaeLaunchPlan, CounterStrikeError> {
    if !platform.is_windows() {
        return Err(CounterStrikeError::HlaeWindowsOnly);
    }
    if let Some(ref demo_path) = options.demo_path {
        assert_demo_path_is_valid(demo_path, options.game)?;
    }

    let mut launch_parameters: Vec<String> = vec!["-insecure".to_string(), "-novid".to_string()];
    if let Some(ref demo_path) = options.demo_path {
        launch_parameters.push("+playdemo".to_string());
        launch_parameters.push(format!("\\\"{demo_path}\\\""));
    }
    launch_parameters.extend(options.additional_launch_parameters.iter().cloned());

    let display_mode = options.display_mode.unwrap_or(playback.display_mode);
    let width = options.width.unwrap_or(playback.width);
    let height = options.height.unwrap_or(playback.height);

    if display_mode != DisplayMode::FullscreenWindowed {
        launch_parameters.push("-width".to_string());
        launch_parameters.push(width.to_string());
        launch_parameters.push("-height".to_string());
        launch_parameters.push(height.to_string());
    }

    let custom_cfg_folder =
        if hlae_settings.config_folder_enabled && !hlae_settings.config_folder_path.is_empty() {
            Some(PathBuf::from(&hlae_settings.config_folder_path))
        } else {
            None
        };

    let mut needs_fullscreen_windowed_vdf = false;
    match display_mode {
        DisplayMode::Fullscreen => launch_parameters.push("-fullscreen".to_string()),
        DisplayMode::FullscreenWindowed => needs_fullscreen_windowed_vdf = true,
        DisplayMode::Windowed => launch_parameters.push("-sw".to_string()),
    }

    if !playback.launch_parameters.is_empty() {
        launch_parameters.push(playback.launch_parameters.clone());
    }

    let mut hlae_parameters: Vec<String> = vec![
        "-noGui".to_string(),
        "-autoStart".to_string(),
        "-noConfig".to_string(),
        "-afxDisableSteamStorage".to_string(),
    ];

    if options.game == Game::Csgo {
        hlae_parameters.push("-csgoLauncher".to_string());
        hlae_parameters.push(format!("-csgoExe \"{cs_executable_path}\""));
        hlae_parameters.push(format!(
            "-customLaunchOptions \"{}\"",
            launch_parameters.join(" ")
        ));
    } else {
        let hook_dll_path = hlae_executable_path
            .parent()
            .unwrap_or_else(|| Path::new(""))
            .join("x64")
            .join("AfxHookSource2.dll");
        hlae_parameters.push("-customLoader".to_string());
        hlae_parameters.push(format!("-hookDllPath \"{}\"", hook_dll_path.to_string_lossy()));
        hlae_parameters.push(format!("-programPath \"{cs_executable_path}\""));
        hlae_parameters.push(format!("-cmdLine \"{}\"", launch_parameters.join(" ")));
    }

    let extra_hlae = options
        .hlae_parameters
        .as_deref()
        .unwrap_or(hlae_settings.parameters.as_str());
    if !extra_hlae.is_empty() {
        hlae_parameters.push(extra_hlae.to_string());
    }

    let command = format!(
        "\"{}\" {}",
        hlae_executable_path.to_string_lossy(),
        hlae_parameters.join(" ")
    );

    let mut env = build_cfg_folder_env(app_folder_path, custom_cfg_folder.as_deref());
    env.insert(
        WEB_SOCKET_SERVER_PORT_ENV_NAME.to_string(),
        ws_server_port.to_string(),
    );

    Ok(HlaeLaunchPlan {
        command,
        hlae_parameters,
        game_launch_parameters: launch_parameters,
        env,
        needs_fullscreen_windowed_vdf,
        custom_cfg_folder,
    })
}

/// WebSocket message sent to an already-running Counter-Strike plugin (`try-starting-demo-through-web-socket.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameWebSocketMessage<T> {
    pub name: String,
    pub payload: T,
}

/// Trait abstracting the live game WebSocket bridge (`sendMessageToGame`).
pub trait GameWebSocketBridge {
    fn play_demo(&self, demo_path: &str) -> Result<(), CounterStrikeError>;
    fn capture_player_view(&self) -> Result<Option<CameraCoordinates>, CounterStrikeError>;
}

/// Attempts to switch demos in an already-running CS instance over WebSocket
/// (`try-starting-demo-through-web-socket.ts`).
pub fn try_starting_demo_through_web_socket<B: GameWebSocketBridge>(
    bridge: &B,
    demo_path: &str,
) -> Result<(), CounterStrikeError> {
    bridge.play_demo(demo_path)
}

/// Captured in-game view result (`capture-player-view.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "game")]
pub enum CapturePlayerViewPayload {
    #[serde(rename = "CS2")]
    Cs2 {
        #[serde(rename = "screenshotPath")]
        screenshot_path: String,
    },
    #[serde(rename = "CSGO")]
    Csgo {
        #[serde(rename = "screenshotPath")]
        screenshot_path: String,
        x: f64,
        y: f64,
        z: f64,
        pitch: f64,
        yaw: f64,
    },
}

fn find_camera_screenshots(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            find_camera_screenshots(&path, out);
        } else if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
            let lower = name.to_ascii_lowercase();
            if lower.starts_with("csdmcamera") && lower.ends_with(".jpg") {
                out.push(path);
            }
        }
    }
}

/// Captures the local player's in-game screenshot (and coordinates on CS:GO) via the server plugin
/// (`capture-player-view.ts`).
pub fn capture_player_view<P: ProcessManager, B: GameWebSocketBridge>(
    game: Game,
    csgo_folder_path: &Path,
    pm: &P,
    bridge: &B,
    platform: Platform,
) -> Result<CapturePlayerViewPayload, CounterStrikeError> {
    assert_counter_strike_is_running_with(pm, platform)?;
    let recording_folder = get_recording_folder_path_from_root(csgo_folder_path, game);

    // Clean old screenshots
    if game == Game::Csgo {
        let mut old_images = Vec::new();
        find_camera_screenshots(&recording_folder, &mut old_images);
        for img in old_images {
            let _ = fs::remove_file(img);
        }
    } else if recording_folder.exists() {
        let _ = fs::remove_dir_all(&recording_folder);
    }

    let coordinates = bridge.capture_player_view()?;

    if !recording_folder.exists() {
        return Err(CounterStrikeError::RawFilesNotFound);
    }
    let mut screenshots = Vec::new();
    find_camera_screenshots(&recording_folder, &mut screenshots);
    screenshots.sort();
    let Some(last_shot) = screenshots.last() else {
        return Err(CounterStrikeError::RawFilesNotFound);
    };
    let screenshot_path = last_shot.to_string_lossy().into_owned();

    if game == Game::Csgo {
        let coords = coordinates.ok_or(CounterStrikeError::MissingCaptureCoordinates)?;
        Ok(CapturePlayerViewPayload::Csgo {
            screenshot_path,
            x: coords.x,
            y: coords.y,
            z: coords.z,
            pitch: coords.pitch,
            yaw: coords.yaw,
        })
    } else {
        Ok(CapturePlayerViewPayload::Cs2 { screenshot_path })
    }
}

/// Console command executed at a specific demo tick (`watch-demo.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TickCommand {
    pub tick: i64,
    pub cmd: String,
}

/// Options for preparing a `watch-demo.ts` launch.
#[derive(Debug, Clone)]
pub struct WatchDemoOptions {
    pub demo_path: String,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub display_mode: Option<DisplayMode>,
    pub focus_steam_id: Option<String>,
    pub start_tick: Option<i64>,
    pub additional_arguments: Vec<String>,
    pub commands: Vec<TickCommand>,
}

/// Prepares playback JSON actions and returns launch options for `watch-demo.ts` / `watch-demo-with-hlae.ts`.
pub fn prepare_watch_demo(
    options: &WatchDemoOptions,
    game: Game,
    settings: &PlaybackSettings,
    player_slots: &[MatchPlayerSlot],
) -> Result<(JsonActionsFileGenerator, StartCounterStrikeOptions), CounterStrikeError> {
    delete_playback_files(&options.demo_path);

    let mut json = JsonActionsFileGenerator::new(&options.demo_path, game);
    if settings.player_voices_enabled {
        json.enable_player_voices(None);
    } else {
        json.disable_player_voices(None);
    }

    if let Some(start_tick) = options.start_tick.filter(|&t| t != 0) {
        json.add_go_to_tick(0, start_tick);
    }

    if let Some(ref steam_id) = options.focus_steam_id {
        if let Some(player) = player_slots.iter().find(|p| p.steam_id == *steam_id) {
            json.add_spec_player(options.start_tick.unwrap_or(0), &PlayerFocusId::Slot(player.slot));
        }
    }

    for cmd in &options.commands {
        json.add_exec_command(cmd.tick, cmd.cmd.clone());
    }

    json.write()?;

    let launch_opts = StartCounterStrikeOptions {
        demo_path: Some(options.demo_path.clone()),
        map: None,
        game,
        width: options.width,
        height: options.height,
        display_mode: options.display_mode,
        additional_launch_parameters: options.additional_arguments.clone(),
        uninstall_plugin_on_exit: true,
        mode: LaunchMode::Playback,
        exec_user_cfg: true,
    };
    Ok((json, launch_opts))
}

/// Prepares launch arguments for watching a player as Overwatch suspect (`watch-player-as-suspect.ts`).
pub fn prepare_watch_player_as_suspect(
    demo_path: &str,
    steam_id: &str,
    game: Game,
) -> StartCounterStrikeOptions {
    delete_playback_files(demo_path);
    StartCounterStrikeOptions {
        demo_path: Some(demo_path.to_string()),
        map: None,
        game,
        width: None,
        height: None,
        display_mode: None,
        additional_launch_parameters: vec![steam_id.to_string(), "anonsuspect".to_string()],
        uninstall_plugin_on_exit: true,
        mode: LaunchMode::Playback,
        exec_user_cfg: true,
    }
}

/// Prepares highlights JSON actions or CS:GO built-in launch args (`watch-player-highlights.ts`).
pub fn prepare_watch_player_highlights(
    demo_path: &str,
    steam_id: &str,
    game: Game,
    perspective: Perspective,
    settings: &PlaybackSettings,
    playback_match: Option<&PlaybackMatch>,
) -> Result<StartCounterStrikeOptions, CounterStrikeError> {
    delete_playback_files(demo_path);
    let mut additional_launch_parameters = Vec::new();

    if game == Game::Csgo {
        if settings.use_custom_highlights {
            match playback_match {
                None => additional_launch_parameters.push(steam_id.to_string()),
                Some(m) => {
                    if m.actions.is_empty() {
                        return Err(CounterStrikeError::NoKillsFound);
                    }
                    generate_player_highlights_json_file(&PlayerHighlightsParams {
                        demo_path,
                        game,
                        tickrate: m.tickrate,
                        tick_count: m.tick_count,
                        actions: &m.actions,
                        perspective,
                        before_delay_seconds: settings.highlights.before_kill_delay_in_seconds,
                        next_delay_seconds: settings.highlights.after_kill_delay_in_seconds,
                        player_voices_enabled: settings.player_voices_enabled,
                    })?;
                }
            }
        } else {
            additional_launch_parameters.push(steam_id.to_string());
        }
    } else {
        let Some(m) = playback_match else {
            return Err(CounterStrikeError::NoKillsFound);
        };
        if m.actions.is_empty() {
            return Err(CounterStrikeError::NoKillsFound);
        }
        assert_players_slots_are_defined(&m.actions)?;
        generate_player_highlights_json_file(&PlayerHighlightsParams {
            demo_path,
            game,
            tickrate: m.tickrate,
            tick_count: m.tick_count,
            actions: &m.actions,
            perspective,
            before_delay_seconds: settings.highlights.before_kill_delay_in_seconds,
            next_delay_seconds: settings.highlights.after_kill_delay_in_seconds,
            player_voices_enabled: settings.player_voices_enabled,
        })?;
    }

    Ok(StartCounterStrikeOptions {
        demo_path: Some(demo_path.to_string()),
        map: None,
        game,
        width: None,
        height: None,
        display_mode: None,
        additional_launch_parameters,
        uninstall_plugin_on_exit: true,
        mode: LaunchMode::Playback,
        exec_user_cfg: true,
    })
}

/// Prepares lowlights JSON actions or CS:GO built-in launch args (`watch-player-lowlights.ts`).
pub fn prepare_watch_player_lowlights(
    demo_path: &str,
    steam_id: &str,
    game: Game,
    perspective: Perspective,
    settings: &PlaybackSettings,
    playback_match: Option<&PlaybackMatch>,
) -> Result<StartCounterStrikeOptions, CounterStrikeError> {
    delete_playback_files(demo_path);
    let mut additional_launch_parameters = Vec::new();

    if game == Game::Csgo {
        if settings.use_custom_lowlights {
            match playback_match {
                None => {
                    additional_launch_parameters.push(steam_id.to_string());
                    additional_launch_parameters.push("lowlights".to_string());
                }
                Some(m) => {
                    if m.actions.is_empty() {
                        return Err(CounterStrikeError::NoDeathsFound);
                    }
                    generate_player_lowlights_json_file(&PlayerHighlightsParams {
                        demo_path,
                        game,
                        tickrate: m.tickrate,
                        tick_count: m.tick_count,
                        actions: &m.actions,
                        perspective,
                        before_delay_seconds: settings.lowlights.before_kill_delay_in_seconds,
                        next_delay_seconds: settings.lowlights.after_kill_delay_in_seconds,
                        player_voices_enabled: settings.player_voices_enabled,
                    })?;
                }
            }
        } else {
            additional_launch_parameters.push(steam_id.to_string());
            additional_launch_parameters.push("lowlights".to_string());
        }
    } else {
        let Some(m) = playback_match else {
            return Err(CounterStrikeError::NoDeathsFound);
        };
        if m.actions.is_empty() {
            return Err(CounterStrikeError::NoDeathsFound);
        }
        assert_players_slots_are_defined(&m.actions)?;
        generate_player_lowlights_json_file(&PlayerHighlightsParams {
            demo_path,
            game,
            tickrate: m.tickrate,
            tick_count: m.tick_count,
            actions: &m.actions,
            perspective,
            before_delay_seconds: settings.lowlights.before_kill_delay_in_seconds,
            next_delay_seconds: settings.lowlights.after_kill_delay_in_seconds,
            player_voices_enabled: settings.player_voices_enabled,
        })?;
    }

    Ok(StartCounterStrikeOptions {
        demo_path: Some(demo_path.to_string()),
        map: None,
        game,
        width: None,
        height: None,
        display_mode: None,
        additional_launch_parameters,
        uninstall_plugin_on_exit: true,
        mode: LaunchMode::Playback,
        exec_user_cfg: true,
    })
}

/// Prepares player rounds JSON actions (`watch-player-rounds.ts`).
pub fn prepare_watch_player_rounds(
    demo_path: &str,
    steam_id: &str,
    game: Game,
    tickrate: f64,
    rounds: &[PlayerPlaybackRound],
    player_slots: &[MatchPlayerSlot],
    settings: &PlaybackSettings,
) -> Result<StartCounterStrikeOptions, CounterStrikeError> {
    delete_playback_files(demo_path);
    if rounds.is_empty() {
        return Err(CounterStrikeError::NoRoundsFound);
    }

    let player_id = if game == Game::Csgo {
        PlayerFocusId::SteamId(steam_id.to_string())
    } else {
        let slot = player_slots
            .iter()
            .find(|p| p.steam_id == steam_id)
            .map(|p| p.slot)
            .ok_or(CounterStrikeError::NoRoundsFound)?;
        PlayerFocusId::Slot(slot)
    };

    generate_player_rounds_json_file(&PlayerRoundsParams {
        tickrate,
        demo_path,
        game,
        rounds,
        player_id,
        before_delay_seconds: settings.round.before_round_delay_in_seconds,
        after_delay_seconds: settings.round.after_round_delay_in_seconds,
        wait_for_round_end: settings.round.wait_for_round_end,
        player_voices_enabled: settings.player_voices_enabled,
    })?;

    Ok(StartCounterStrikeOptions::for_demo(game, demo_path))
}
