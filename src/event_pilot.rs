//! Three-role offline capture pilot for HLAE v2.194.0 + CS2 1.42.0.2 (ADR-3 / Wave 2A).
//!
//! Fixes all Wave 2A capture traps:
//! - Shared Wave 1C `COMPATIBILITY_MATRIX` + Mode 1 (`ConfigJournalGuard`) / Mode 2 runtime check
//!   and NTFS hardlink job-folder demo staging (`<job>/demo.dem`, Trap T-07 / T-29).
//! - Every `mirv.getHandleEntryIndex(...)` wrapped in `mirv.isHandleValid(h)` (Trap T-02).
//! - Exact BT.709 FFmpeg preset `dsEdit1080p60` using `{QUOTE}{AFX_OUTPUT_FILE}{QUOTE}` (Traps T-03, T-57).
//! - `+mirv_pov x<SteamID64>` set BEFORE `+playdemo` on the launch line (Trap T-14).
//! - Full sound/music/TrueView/clock config (Traps T-52, T-53) and `cfg/cs2_video.txt` with
//!   `setting.nowindowborder = "1"` & 1920x1080 high quality (Traps T-54, T-59).
//! - Per-take HUD switching: POV screen stream with crosshair & stripped overlays vs clean
//!   `beforeUi` `dsEventClean` for third-person & projectile (Traps T-13, T-18, T-30).
//! - 5-second lead-in + separate ticks for `demo_gototick` & `spec_player` (Trap T-28 / CSDM #1238),
//!   8 spare ticks past each planned take end (ADR-3), and scaled timeout + stalled-log watchdog.
//! - Initial camera set BEFORE `mirv_streams record start` on non-POV takes (Trap T-23).
//! - Yaw-relative third-person camera (`behind_right`, `behind_left`, `front_3q`, FOV 75) and
//!   1-tick Catmull-Rom projectile camera with elevated landing reveal.
//! - `DEMOSTRIKE_OBSERVE` supports both observer-target and local-controller `mirv_pov` identity
//!   and emits exact observed `record_start_tick` (Trap T-08).

use crate::capture_preflight::{
    CaptureTools, PreflightOptions, find_compatible_runtime_pair, preflight_capture_with_options,
    require_pilot_runtime, require_task_owned_pilot_runtime, stage_job_demo,
};
use crate::capture_request::{
    CaptureRequest, CrosshairMode, ThirdPersonPreset, hash_source,
    is_supported_capture_request_version,
};
use crate::config_guard::ConfigJournalGuard;
use crate::owned_capture::{
    OwnedLaunch, StalledLogWatchdog, capture_timeout_for_planned_takes, run_owned_with_watchdog,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

pub const EVENT_PILOT_MANIFEST_VERSION_V4: u32 = 4;
pub const EVENT_PILOT_MANIFEST_VERSION: u32 = 5;

/// ADR-3 / Trap T-28: 5-second seek lead-in (down from 30 s).
pub const EVENT_PILOT_LEAD_IN_SECS: f64 = 5.0;

/// ADR-3 / Traps T-03 & T-57: Exact BT.709 H.264 FFmpeg preset name and template.
pub const BT709_FFMPEG_PRESET_NAME: &str = "dsEdit1080p60";
pub const BT709_FFMPEG_PRESET_ARGS: &str = "-vf scale=out_color_matrix=bt709:out_range=tv,setparams=color_primaries=bt709:color_trc=bt709:colorspace=bt709:range=tv -c:v libx264 -pix_fmt yuv420p -preset veryfast -crf 16 -g 30 -bf 0 {QUOTE}{AFX_OUTPUT_FILE}{QUOTE}";

/// ADR-3 / Traps T-54 & T-59: Complete 1920x1080 borderless high-quality `cs2_video.txt`.
pub const DEFAULT_CAPTURE_VIDEO_CFG: &str = "\"video.cfg\"\n{\n\t\"Version\"\t\t\"16\"\n\t\"setting.defaultres\"\t\t\"1920\"\n\t\"setting.defaultresheight\"\t\t\"1080\"\n\t\"setting.fullscreen\"\t\t\"0\"\n\t\"setting.nowindowborder\"\t\t\"1\"\n\t\"setting.coop_fullscreen\"\t\t\"0\"\n\t\"setting.mat_vsync\"\t\t\"0\"\n\t\"setting.msaa_samples\"\t\t\"4\"\n\t\"setting.r_csgo_cmaa_enable\"\t\t\"0\"\n\t\"setting.videocfg_shadow_quality\"\t\t\"3\"\n\t\"setting.videocfg_dynamic_shadows\"\t\t\"1\"\n\t\"setting.videocfg_texture_detail\"\t\t\"2\"\n\t\"setting.r_texturefilteringquality\"\t\t\"4\"\n\t\"setting.shaderquality\"\t\t\"1\"\n\t\"setting.videocfg_particle_detail\"\t\t\"2\"\n\t\"setting.videocfg_ao_detail\"\t\t\"2\"\n\t\"setting.videocfg_hdr_detail\"\t\t\"1\"\n\t\"setting.videocfg_fsr_detail\"\t\t\"0\"\n\t\"setting.r_low_latency\"\t\t\"0\"\n\t\"setting.aspectratiomode\"\t\t\"1\"\n}\n";

fn default_lead_in_seconds() -> f64 {
    EVENT_PILOT_LEAD_IN_SECS
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EventPilotManifest {
    pub version: u32,
    pub request_path: PathBuf,
    pub request_sha256: String,
    pub output_root: PathBuf,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub staged_demo_path: Option<PathBuf>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_demo_sha256: Option<String>,
    pub cs2_exe: PathBuf,
    pub hlae_exe: PathBuf,
    pub ffmpeg_exe: PathBuf,
    pub ffprobe_exe: PathBuf,
    pub issued_spec_player_value: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mirv_pov_steamid64: Option<String>,
    #[serde(default)]
    pub pov_screen_stream: bool,
    #[serde(default = "default_lead_in_seconds")]
    pub lead_in_seconds: f64,
    pub cfg_sha256: String,
    pub script_sha256: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video_cfg_sha256: Option<String>,
    pub runtime_console_path: PathBuf,
}

impl EventPilotManifest {
    pub fn is_supported_version(&self) -> bool {
        matches!(
            self.version,
            EVENT_PILOT_MANIFEST_VERSION_V4 | EVENT_PILOT_MANIFEST_VERSION
        )
    }
}

fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn slash(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

fn json(value: &str) -> String {
    serde_json::to_string(value).unwrap()
}

fn angles(camera: [f64; 3], target: [f64; 3]) -> (f64, f64) {
    let dx = target[0] - camera[0];
    let dy = target[1] - camera[1];
    let dz = target[2] - camera[2];
    (
        -dz.atan2(dx.hypot(dy)).to_degrees(),
        dy.atan2(dx).to_degrees(),
    )
}

pub fn format_camera_command(position: [f64; 3], target: [f64; 3], fov: f64) -> String {
    let (pitch, yaw) = angles(position, target);
    format!(
        "mirv_input camera; mirv_input position {:.3} {:.3} {:.3}; mirv_input angles {:.3} {:.3} 0; mirv_input fov {:.1}",
        position[0], position[1], position[2], pitch, yaw, fov
    )
}

fn camera_action(tick: i64, position: [f64; 3], target: [f64; 3], fov: f64) -> String {
    format!(
        "[{tick},{}]",
        json(&format_camera_command(position, target, fov))
    )
}

/// Resolves the thrower's horizontal yaw in degrees: prefers v2 `request.throw_yaw`,
/// falling back to the initial flight/detonation direction for legacy v1 requests.
pub fn resolve_throw_yaw_deg(request: &CaptureRequest) -> f64 {
    if let Some(yaw) = request.throw_yaw.filter(|v| v.is_finite()) {
        return yaw;
    }
    if let (Some(first), Some(last)) = (
        request.flight_samples.first(),
        request.flight_samples.last(),
    ) {
        let dx = last[1] - first[1];
        let dy = last[2] - first[2];
        if dx.hypot(dy) > 1.0 {
            return dy.atan2(dx).to_degrees();
        }
    }
    let dx = request.detonate_position.x - request.throw_position.x;
    let dy = request.detonate_position.y - request.throw_position.y;
    if dx.hypot(dy) > 1.0 {
        dy.atan2(dx).to_degrees()
    } else {
        0.0
    }
}

/// Computes yaw-relative third-person camera `(position, target, fov)` in Source 2 coordinates
/// (`+X` east / yaw 0°, `+Y` north / yaw 90°, `+Z` up; `forward = [cos ψ, sin ψ, 0]`,
/// `right = forward × up = [sin ψ, -cos ψ, 0]`).
///
/// - `BehindRight`: `-forward*135 + right*48 + up*82`, FOV 75 (Wave 2A default)
/// - `BehindLeft`:  `-forward*135 - right*48 + up*82`, FOV 75
/// - `Front3q`:     `+forward*135 + right*48 + up*82`, FOV 75
pub fn third_person_camera_pose(
    origin: [f64; 3],
    yaw_deg: f64,
    preset: ThirdPersonPreset,
) -> ([f64; 3], [f64; 3], f64) {
    let rad = yaw_deg.to_radians();
    let forward = [rad.cos(), rad.sin()];
    let right = [rad.sin(), -rad.cos()];
    let (fwd_scale, right_scale) = match preset {
        ThirdPersonPreset::BehindRight => (-135.0, 48.0),
        ThirdPersonPreset::BehindLeft => (-135.0, -48.0),
        ThirdPersonPreset::Front3q => (135.0, 48.0),
    };
    let position = [
        origin[0] + forward[0] * fwd_scale + right[0] * right_scale,
        origin[1] + forward[1] * fwd_scale + right[1] * right_scale,
        origin[2] + 82.0,
    ];
    let target = [origin[0], origin[1], origin[2] + 36.0];
    (position, target, 75.0)
}

/// Non-uniform Catmull-Rom spline interpolation over `[tick, x, y, z]` trajectory samples.
/// Passes exactly through every control sample and reduces to the classic Catmull-Rom cubic
/// on uniform tick intervals while staying well-behaved across uneven bounce clusters.
pub fn catmull_rom_position(samples: &[[f64; 4]], tick: f64) -> [f64; 3] {
    let n = samples.len();
    assert!(n >= 2, "catmull_rom_position requires at least 2 samples");
    let first = samples[0];
    if tick <= first[0] {
        return [first[1], first[2], first[3]];
    }
    let last = samples[n - 1];
    if tick >= last[0] {
        return [last[1], last[2], last[3]];
    }
    let idx = samples
        .windows(2)
        .position(|pair| pair[0][0] <= tick && tick <= pair[1][0])
        .unwrap_or(n - 2);
    let p1 = samples[idx];
    let p2 = samples[idx + 1];
    let dt = (p2[0] - p1[0]).max(1e-6);
    let u = ((tick - p1[0]) / dt).clamp(0.0, 1.0);
    let u2 = u * u;
    let u3 = u2 * u;

    let h00 = 2.0 * u3 - 3.0 * u2 + 1.0;
    let h10 = u3 - 2.0 * u2 + u;
    let h01 = -2.0 * u3 + 3.0 * u2;
    let h11 = u3 - u2;

    let mut out = [0.0_f64; 3];
    for c in 0..3 {
        let axis = c + 1;
        let m1 = if idx > 0 {
            let p0 = samples[idx - 1];
            let span = (p2[0] - p0[0]).max(1e-6);
            (p2[axis] - p0[axis]) / span
        } else {
            (p2[axis] - p1[axis]) / dt
        };
        let m2 = if idx + 2 < n {
            let p3 = samples[idx + 2];
            let span = (p3[0] - p1[0]).max(1e-6);
            (p3[axis] - p1[axis]) / span
        } else {
            (p2[axis] - p1[axis]) / dt
        };
        out[c] = h00 * p1[axis] + h10 * (dt * m1) + h01 * p2[axis] + h11 * (dt * m2);
    }
    out
}

fn horizontal_dir_or_fallback(from: [f64; 3], to: [f64; 3], fallback: [f64; 2]) -> [f64; 2] {
    let dx = to[0] - from[0];
    let dy = to[1] - from[1];
    let len = dx.hypot(dy);
    if len > 0.5 {
        [dx / len, dy / len]
    } else {
        fallback
    }
}

/// Builds the initial projectile camera command (set BEFORE `mirv_streams record start`,
/// Trap T-23) plus 1-tick Catmull-Rom chase actions and the elevated landing reveal at detonation.
pub fn projectile_camera_plan(request: &CaptureRequest) -> (String, Vec<String>) {
    let first = request.flight_samples.first().unwrap()[0].floor() as i64;
    let last = request.flight_samples.last().unwrap()[0].ceil() as i64;
    let yaw_rad = resolve_throw_yaw_deg(request).to_radians();
    let mut last_dir = [yaw_rad.cos(), yaw_rad.sin()];

    let mut initial_cmd = None;
    let mut actions = Vec::with_capacity(((last - first).max(0) as usize) + 2);

    for tick in first..=last {
        let here = catmull_rom_position(&request.flight_samples, tick as f64);
        let ahead = catmull_rom_position(&request.flight_samples, (tick + 2).min(last) as f64);
        let behind = catmull_rom_position(&request.flight_samples, (tick - 2).max(first) as f64);
        let dir = horizontal_dir_or_fallback(behind, ahead, last_dir);
        last_dir = dir;
        // Source 2 right vector for unit horizontal `dir`: `[dir_y, -dir_x]`
        let right = [dir[1], -dir[0]];
        let position = [
            here[0] - dir[0] * 105.0 + right[0] * 32.0,
            here[1] - dir[1] * 105.0 + right[1] * 32.0,
            here[2] + 35.0,
        ];
        let target = [here[0] + dir[0] * 16.0, here[1] + dir[1] * 16.0, here[2]];
        if initial_cmd.is_none() {
            initial_cmd = Some(format_camera_command(position, target, 80.0));
        }
        actions.push(camera_action(tick, position, target, 80.0));
    }

    // Elevated landing reveal framed back along the final approach vector.
    let end = request.detonate_position;
    let landing = [end.x, end.y, end.z];
    let right = [last_dir[1], -last_dir[0]];
    let reveal_pos = [
        landing[0] - last_dir[0] * 95.0 + right[0] * 65.0,
        landing[1] - last_dir[1] * 95.0 + right[1] * 65.0,
        landing[2] + 120.0,
    ];
    let reveal_target = [landing[0], landing[1], landing[2] + 24.0];
    let reveal_cmd = format_camera_command(reveal_pos, reveal_target, 78.0);
    let initial = initial_cmd.unwrap_or_else(|| reveal_cmd.clone());
    actions.push(format!("[{},{}]", request.detonate_tick, json(&reveal_cmd)));
    (initial, actions)
}

/// Returns the per-take HUD/stream setup commands executed BEFORE `mirv_streams record start`
/// (ADR-3 / Traps T-13, T-18, T-30).
pub fn hud_setup_commands(role: &str, crosshair_mode: CrosshairMode) -> Vec<&'static str> {
    if role == "player_pov" && crosshair_mode == CrosshairMode::ScreenStream {
        vec![
            "cl_drawhud 1",
            "hidehud 0",
            "cl_draw_only_deathnotices 1",
            "cl_show_observer_crosshair 2",
            "r_show_build_info 0",
            "cl_trueview_show_status 0",
            "cl_hud_telemetry_frametime_show 0",
            "cl_hud_telemetry_net_misdelivery_show 0",
            "cl_hud_telemetry_ping_show 0",
            "cl_hud_telemetry_serverrecvmargin_graph_show 0",
            "voice_modenable 1",
            "mirv_deathmsg filter add block=1",
            "mirv_deathmsg clear",
            "mirv_streams settings edit afxDefault settings dsEdit1080p60",
            "mirv_streams record screen enabled 1",
        ]
    } else {
        vec!["mirv_streams record screen enabled 0", "cl_drawhud 0"]
    }
}

/// Ensures a `cs2_video.txt` payload enforces 1920x1080 borderless windowed settings
/// (`setting.nowindowborder = "1"`, Traps T-54 & T-59).
pub fn resolve_video_cfg_contents(template_path: Option<&Path>) -> Result<String, String> {
    let candidate = template_path
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("DEMOSTRIKE_CS2_VIDEO_TEMPLATE").map(PathBuf::from));
    let Some(path) = candidate.filter(|p| p.is_file()) else {
        return Ok(DEFAULT_CAPTURE_VIDEO_CFG.to_string());
    };
    let raw = std::fs::read_to_string(&path)
        .map_err(|e| format!("cannot read CS2 video template {}: {e}", path.display()))?;
    for required in [
        "setting.nowindowborder",
        "setting.defaultres",
        "setting.defaultresheight",
    ] {
        if !raw.contains(required) {
            return Err(format!(
                "CS2 video template {} is missing required key {required}",
                path.display()
            ));
        }
    }
    Ok(raw)
}

/// Builds the full ADR-3 `demostrike_event_pilot.cfg` contents (Traps T-03, T-52, T-53, T-57).
pub fn build_event_pilot_cfg(runtime_console_path: &Path, script_path: &Path) -> String {
    format!(
        "con_logfile \"{}\"\n\
         echo [DemoStrike] offline event pilot v5 loaded\n\
         sv_cheats 1\n\
         cl_showdemooverlay 0\n\
         spec_show_xray 0\n\
         \n\
         cl_demo_predict 0\n\
         engine_no_focus_sleep 0\n\
         \n\
         volume 1\n\
         snd_mute_losefocus 0\n\
         snd_voipvolume 0\n\
         snd_musicvolume 0\n\
         snd_menumusic_volume 0\n\
         snd_roundstart_volume 0\n\
         snd_roundaction_volume 0\n\
         snd_roundend_volume 0\n\
         snd_mvp_volume 0\n\
         snd_mapobjective_volume 0\n\
         snd_tensecondwarning_volume 0\n\
         snd_deathcamera_volume 0\n\
         \n\
         mirv_fix demoClock 1\n\
         mirv_fix voiceUi 0\n\
         mirv_endofmatch 0\n\
         mirv_endofmatch pause 1\n\
         mirv_snd_timescale 1\n\
         mirv_streams record fps 60\n\
         mirv_streams record startMovieWav 1\n\
         mirv_streams record screen enabled 0\n\
         mirv_streams settings add ffmpeg {BT709_FFMPEG_PRESET_NAME} \"{BT709_FFMPEG_PRESET_ARGS}\"\n\
         mirv_streams add normal dsEventClean\n\
         mirv_streams edit dsEventClean capture beforeUi\n\
         mirv_streams edit dsEventClean settings {BT709_FFMPEG_PRESET_NAME}\n\
         mirv_script_load \"{}\"\n",
        slash(runtime_console_path),
        slash(script_path),
    )
}

/// Builds the Wave 2A HLAE JS controller (`cfg/demostrike_event_pilot.js`).
pub fn build_event_pilot_script(
    request: &CaptureRequest,
    destination: &Path,
    issued_spec_player_value: i64,
) -> Result<String, String> {
    let lead_in_ticks = (request.tick_rate * EVENT_PILOT_LEAD_IN_SECS).round() as i64;
    let throw_yaw = resolve_throw_yaw_deg(request);
    let mut clips = Vec::with_capacity(3);

    for role in ["player_pov", "third_person_reference", "projectile"] {
        let take = request
            .takes
            .iter()
            .find(|take| take.camera_role == role)
            .ok_or_else(|| format!("missing planned {role} take"))?;
        if take.start_tick < 96 || take.start_tick >= take.end_tick {
            return Err("invalid take ticks".into());
        }
        let record_start = take.start_tick - 3;
        let record_end = request.record_end_tick(take);
        let jump = (take.start_tick - lead_in_ticks).max(97);
        let spectate = ((jump + take.start_tick) / 2)
            .max(jump + 1)
            .min((record_start - 1).max(jump + 1));
        if !(jump < spectate && spectate < record_start) {
            return Err(format!(
                "{role} take start tick {} is too early for separated seek/spectate lead-in",
                take.start_tick
            ));
        }

        let name = match role {
            "player_pov" => "pov",
            "projectile" => "projectile",
            _ => "third",
        };
        let record_dir = destination.join(format!("raw-{name}"));
        let record_command = format!("mirv_streams record name \"{}\"", slash(&record_dir));
        let hud_cmds: Vec<String> = hud_setup_commands(role, request.crosshair_mode)
            .into_iter()
            .map(json)
            .collect();

        let (initial_camera, actions) = match role {
            "projectile" => {
                let (initial, actions) = projectile_camera_plan(request);
                (Some(initial), actions)
            }
            "third_person_reference" => {
                let p = request.throw_position;
                let (pos, target, fov) = third_person_camera_pose(
                    [p.x, p.y, p.z],
                    throw_yaw,
                    request.third_person_preset,
                );
                let cmd = format_camera_command(pos, target, fov);
                (Some(cmd), Vec::new())
            }
            _ => (None, Vec::new()),
        };

        let initial_camera_js = match initial_camera {
            Some(cmd) => json(&cmd),
            None => "null".to_string(),
        };

        clips.push(format!(
            "{{role:{},recordName:{},jump:{jump},spectate:{spectate},start:{record_start},end:{record_end},pov:{},hudSetup:[{}],initialCamera:{initial_camera_js},actions:[{}]}}",
            json(role),
            json(&record_command),
            json(&format!(
                "mirv_input end; spec_mode 1; spec_player {issued_spec_player_value}"
            )),
            hud_cmds.join(","),
            actions.join(",")
        ));
    }

    Ok(format!(
        r#"(() => {{
  const listener = "demostrike-event-pilot-v5";
  const clips = [
{clips}
  ];
  let index = 0, phase = "boot", lastTick, sawPreStart = false, actionIndex = 0;
  const current = () => clips[index];
  // Trap T-02: HLAE >= v2.193.1 returns uint32_t handles (0xFFFFFFFF invalid).
  // Every handle lookup MUST pass through mirv.isHandleValid(h).
  const resolveHandle = h => (h !== undefined && h !== null && mirv.isHandleValid(h))
    ? mirv.getEntityFromIndex(mirv.getHandleEntryIndex(h))
    : null;
  const observe = (kind, tick) => {{
    const controller = mirv.getEntityFromIndex({issued});
    const name = controller && controller.isPlayerController()
      ? controller.getSanitizedPlayerName() : "MISSING_CONTROLLER";
    const safeName = name.replace(/[^a-zA-Z0-9_]/g, "_");
    const steamId = controller && controller.isPlayerController() &&
      typeof controller.getSteamId === "function"
      ? String(controller.getSteamId()) : "MISSING_STEAM_ID";
    const localController = mirv.getEntityFromSplitScreenPlayer(0);
    const localName = localController && localController.isPlayerController()
      ? localController.getSanitizedPlayerName() : "NO_LOCAL_CONTROLLER";
    const localSteamId = localController && localController.isPlayerController() &&
      typeof localController.getSteamId === "function"
      ? String(localController.getSteamId()) : "";
    const localPawn = localController ? resolveHandle(localController.getPlayerPawnHandle()) : null;
    const targetPawn = localPawn ? resolveHandle(localPawn.getObserverTargetHandle()) : null;
    const targetController = targetPawn ? resolveHandle(targetPawn.getPlayerControllerHandle()) : null;
    const hasObserverTarget = targetController && targetController.isPlayerController();
    const targetName = hasObserverTarget
      ? targetController.getSanitizedPlayerName()
      : (localSteamId ? localName : "NO_OBSERVER_TARGET");
    const targetSteamId = hasObserverTarget && typeof targetController.getSteamId === "function"
      ? String(targetController.getSteamId())
      : (localSteamId || "MISSING_TARGET_STEAM_ID");
    const extraStart = kind === "record_start_command" ? (" recordStartTick=" + tick) : "";
    const marker = "DEMOSTRIKE_OBSERVE role=" + current().role +
      " kind=" + kind + " tick=" + tick + " entity={issued} name=" + safeName +
      " steamid=" + steamId.replace(/[^0-9]/g, "") +
      " observer=" + targetName.replace(/[^a-zA-Z0-9_]/g, "_") +
      " observerSteamid=" + targetSteamId.replace(/[^0-9]/g, "") +
      " localSteamid=" + localSteamId.replace(/[^0-9]/g, "") +
      extraStart;
    mirv.message(marker + "\n"); mirv.exec("echo " + marker);
    if (kind === "setup" || kind === "release") {{
      mirv.exec("status_json"); mirv.exec("status");
    }}
  }};
  const seek = () => {{
    phase = "seeking"; lastTick = undefined; sawPreStart = false; actionIndex = 0;
    mirv.exec("mirv_input end");
    mirv.exec("demo_gototick " + current().jump);
  }};
  mirv.events.recordEnd.on(listener, () => {{
    if (phase !== "await_record_end") return;
    observe("record_end_callback", mirv.getDemoTick());
    index++;
    if (index === clips.length) {{ phase = "done"; mirv.exec("quit"); }}
    else seek();
  }});
  mirv.events.clientFrameStageNotify.on(listener, event => {{
    if (event.isBefore || phase === "done" || !mirv.isPlayingDemo()) return;
    const tick = mirv.getDemoTick();
    if (tick === undefined || tick < 0 || tick === lastTick) return;
    lastTick = tick; const clip = current();
    if (phase === "boot" && tick >= 96) {{ seek(); return; }}
    if (phase === "seeking") {{
      if (tick < clip.start) sawPreStart = true;
      if (!sawPreStart) return;
      // CSDM #1238: return so spec_player runs on a strictly later tick than demo_gototick.
      phase = "spectating";
      return;
    }}
    if (phase === "spectating" && tick >= clip.spectate) {{
      mirv.exec(clip.pov); phase = "waiting";
      return;
    }}
    if (phase === "waiting" && tick >= clip.start) {{
      // Traps T-13/T-18/T-23/T-30: apply per-take HUD/stream config and initial camera BEFORE record start.
      for (const cmd of clip.hudSetup) {{ mirv.exec(cmd); }}
      if (clip.initialCamera !== null) {{ mirv.exec(clip.initialCamera); }}
      mirv.exec(clip.recordName);
      mirv.exec("mirv_streams record start");
      phase = "recording";
      observe("record_start_command", tick); observe("setup", tick);
    }}
    if (phase === "recording") {{
      if (tick >= {throw_tick} && !clip.releaseObserved) {{
        clip.releaseObserved = true; observe("release", tick);
      }}
      if (tick >= {detonate_tick} && !clip.detonationObserved) {{
        clip.detonationObserved = true; observe("detonation", tick);
      }}
      while (actionIndex < clip.actions.length && clip.actions[actionIndex][0] <= tick) {{
        mirv.exec(clip.actions[actionIndex][1]); actionIndex++;
      }}
      if (tick >= clip.end) {{
        observe("record_end_command", tick);
        phase = "await_record_end"; mirv.exec("mirv_streams record end");
      }}
    }}
  }});
}})();
"#,
        clips = clips.join(",\n"),
        issued = issued_spec_player_value,
        throw_tick = request.throw_tick,
        detonate_tick = request.detonate_tick,
    ))
}

pub fn stage_event_pilot(
    request_path: &Path,
    tools: &CaptureTools,
    destination: &Path,
) -> Result<PathBuf, String> {
    stage_event_pilot_with_options(
        request_path,
        tools,
        destination,
        None,
        &PreflightOptions::default(),
        None,
    )
}

pub fn stage_event_pilot_with_options(
    request_path: &Path,
    tools: &CaptureTools,
    destination: &Path,
    journal: Option<&ConfigJournalGuard>,
    preflight_options: &PreflightOptions,
    video_cfg_template: Option<&Path>,
) -> Result<PathBuf, String> {
    if !destination.is_absolute() || destination.to_string_lossy().contains('"') {
        return Err("event pilot destination must be an absolute path without quotes".into());
    }
    require_pilot_runtime(&tools.cs2_exe, destination, journal)?;
    let preflight = preflight_capture_with_options(request_path, tools, preflight_options)?;
    if !preflight.issues.is_empty() {
        return Err(preflight.issues.join("; "));
    }
    let (Some(cs2_ver), Some(hlae_ver)) = (
        preflight.cs2_patch_version.as_deref(),
        preflight.hlae_version.as_deref(),
    ) else {
        return Err("event pilot requires verified CS2 and HLAE version markers".into());
    };
    if find_compatible_runtime_pair(cs2_ver, hlae_ver).is_none()
        || preflight.documented_pair_reference.is_none()
    {
        return Err(format!(
            "event pilot requires a supported CS2/HLAE pair from COMPATIBILITY_MATRIX (found CS2 {cs2_ver} / HLAE {hlae_ver})"
        ));
    }

    let bytes = std::fs::read(request_path).map_err(|e| e.to_string())?;
    let request: CaptureRequest = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    if !is_supported_capture_request_version(request.version)
        || request.takes.len() != 3
        || !(0..=128).contains(&request.observer_slot_candidate)
        || request.flight_samples.len() < 2
    {
        return Err("unsupported request, flight path, or destination".into());
    }
    if request.player_steamid64.is_empty()
        || !request
            .player_steamid64
            .bytes()
            .all(|byte| byte.is_ascii_digit())
    {
        return Err("capture request player_steamid64 must be an ASCII SteamID64".into());
    }

    let issued = request.observer_slot_candidate + 1;
    let video_cfg = resolve_video_cfg_contents(video_cfg_template)?;
    let script = build_event_pilot_script(&request, destination, issued)?;

    std::fs::create_dir(destination).map_err(|e| format!("destination must be new: {e}"))?;
    let output_root = destination.to_path_buf();

    let stage_result = (|| -> Result<PathBuf, String> {
        std::fs::create_dir(output_root.join("cfg")).map_err(|e| e.to_string())?;
        for name in ["pov", "projectile", "third"] {
            std::fs::create_dir(output_root.join(format!("raw-{name}")))
                .map_err(|e| e.to_string())?;
        }

        // Trap T-07: Stage `<job>/demo.dem` via NTFS hardlink (fallback cross-volume copy) + SHA-256 check.
        let staged_demo = stage_job_demo(
            &request.demo_path,
            &request.demo_sha256,
            request.demo_bytes,
            &output_root,
        )?;

        // Traps T-54 & T-59: Write 1920x1080 borderless high-quality video config into `<job>/cfg/cs2_video.txt`.
        let video_cfg_path = output_root.join("cfg/cs2_video.txt");
        std::fs::write(&video_cfg_path, video_cfg.as_bytes()).map_err(|e| e.to_string())?;

        let script_path = output_root.join("cfg/demostrike_event_pilot.js");
        std::fs::write(&script_path, &script).map_err(|e| e.to_string())?;

        let runtime_console_path = output_root.join("runtime-console.log");
        let cfg = build_event_pilot_cfg(&runtime_console_path, &script_path);
        std::fs::write(output_root.join("cfg/demostrike_event_pilot.cfg"), &cfg)
            .map_err(|e| e.to_string())?;

        let manifest = EventPilotManifest {
            version: EVENT_PILOT_MANIFEST_VERSION,
            request_path: request_path.to_path_buf(),
            request_sha256: sha(&bytes),
            output_root: output_root.clone(),
            staged_demo_path: Some(staged_demo.staged_path),
            source_demo_sha256: Some(request.demo_sha256.clone()),
            cs2_exe: tools.cs2_exe.clone(),
            hlae_exe: tools.hlae_exe.clone(),
            ffmpeg_exe: tools.ffmpeg_exe.clone(),
            ffprobe_exe: tools.ffprobe_exe.clone(),
            issued_spec_player_value: issued,
            mirv_pov_steamid64: Some(request.player_steamid64.clone()),
            pov_screen_stream: request.crosshair_mode == CrosshairMode::ScreenStream,
            lead_in_seconds: EVENT_PILOT_LEAD_IN_SECS,
            cfg_sha256: sha(cfg.as_bytes()),
            script_sha256: sha(script.as_bytes()),
            video_cfg_sha256: Some(sha(video_cfg.as_bytes())),
            runtime_console_path,
        };
        let path = output_root.join("event-pilot-manifest.json");
        std::fs::write(
            &path,
            serde_json::to_vec_pretty(&manifest).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
        Ok(path)
    })();

    if stage_result.is_err() {
        let _ = std::fs::remove_dir_all(&output_root);
    }
    stage_result
}

pub fn event_launch_spec(manifest_path: &Path) -> Result<OwnedLaunch, String> {
    event_launch_spec_with_options(manifest_path, None, &PreflightOptions::default())
}

pub fn event_launch_spec_with_options(
    manifest_path: &Path,
    journal: Option<&ConfigJournalGuard>,
    preflight_options: &PreflightOptions,
) -> Result<OwnedLaunch, String> {
    let manifest: EventPilotManifest =
        serde_json::from_slice(&std::fs::read(manifest_path).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
    match journal {
        Some(g) => {
            require_pilot_runtime(&manifest.cs2_exe, &manifest.output_root, Some(g))?;
        }
        None => {
            require_task_owned_pilot_runtime(&manifest.cs2_exe, &manifest.output_root)?;
        }
    }
    if !manifest.is_supported_version()
        || manifest_path != manifest.output_root.join("event-pilot-manifest.json")
        || hash_source(&manifest.request_path)?.0 != manifest.request_sha256
        || hash_source(&manifest.output_root.join("cfg/demostrike_event_pilot.cfg"))?.0
            != manifest.cfg_sha256
        || hash_source(&manifest.output_root.join("cfg/demostrike_event_pilot.js"))?.0
            != manifest.script_sha256
    {
        return Err("event pilot manifest or staged files changed".into());
    }
    if let Some(expected_video_sha) = &manifest.video_cfg_sha256 {
        if hash_source(&manifest.output_root.join("cfg/cs2_video.txt"))?.0 != *expected_video_sha {
            return Err("staged cfg/cs2_video.txt changed since pilot staging".into());
        }
    }
    let tools = CaptureTools {
        cs2_exe: manifest.cs2_exe.clone(),
        hlae_exe: manifest.hlae_exe.clone(),
        ffmpeg_exe: manifest.ffmpeg_exe.clone(),
        ffprobe_exe: manifest.ffprobe_exe.clone(),
    };
    let preflight =
        preflight_capture_with_options(&manifest.request_path, &tools, preflight_options)?;
    if !preflight.issues.is_empty() {
        return Err(preflight.issues.join("; "));
    }
    let request: CaptureRequest =
        serde_json::from_slice(&std::fs::read(&manifest.request_path).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
    if manifest.issued_spec_player_value != request.observer_slot_candidate + 1 {
        return Err("spectator command no longer matches the source userinfo candidate".into());
    }
    if let Some(expected_demo_sha) = &manifest.source_demo_sha256 {
        if *expected_demo_sha != request.demo_sha256 {
            return Err("event pilot demo identity changed".into());
        }
    }
    let mirv_pov_id = manifest
        .mirv_pov_steamid64
        .as_deref()
        .unwrap_or(&request.player_steamid64);
    if mirv_pov_id.is_empty() || !mirv_pov_id.bytes().all(|b| b.is_ascii_digit()) {
        return Err("invalid SteamID64 for +mirv_pov".into());
    }

    // Trap T-07: Verify and play `<job>/demo.dem` (never the raw source path).
    let staged_demo = match &manifest.staged_demo_path {
        Some(path) => {
            let expected = manifest.output_root.join("demo.dem");
            if *path != expected {
                return Err("staged event pilot demo path must reside at <job>/demo.dem".into());
            }
            let (staged_hash, staged_bytes) = hash_source(path)?;
            if staged_hash != request.demo_sha256 || staged_bytes != request.demo_bytes {
                return Err(
                    "staged job demo.dem bytes differ from the verified capture request".into(),
                );
            }
            path.clone()
        }
        None => request.demo_path.clone(),
    };

    let hook = tools
        .hlae_exe
        .parent()
        .ok_or("HLAE parent missing")?
        .join("x64/AfxHookSource2.dll");
    let playdemo_arg = slash(&staged_demo);
    // Trap T-14: `+mirv_pov x<SteamID64>` MUST precede `+playdemo`.
    let game_args = format!(
        "-steam -insecure +sv_lan 1 -novid -console -condebug -conclearlog -sw -w 1920 -h 1080 -afxDisableSteamStorage +exec demostrike_event_pilot.cfg +mirv_pov x{mirv_pov_id} +playdemo \"{playdemo_arg}\""
    );
    Ok(OwnedLaunch {
        program: tools.hlae_exe.clone(),
        current_dir: tools.hlae_exe.parent().unwrap().to_path_buf(),
        environment: vec![(
            OsString::from("USRLOCALCSGO"),
            manifest.output_root.into_os_string(),
        )],
        args: [
            OsString::from("-customLoader"),
            OsString::from("-noGui"),
            OsString::from("-autoStart"),
            OsString::from("-noConfig"),
            OsString::from("-afxDisableSteamStorage"),
            OsString::from("-hookDllPath"),
            hook.into_os_string(),
            OsString::from("-programPath"),
            tools.cs2_exe.into_os_string(),
            OsString::from("-cmdLine"),
            OsString::from(game_args),
        ]
        .into(),
    })
}

/// CLI entry point: block until the owned process group exits, stalls, or times out.
pub fn launch_event_pilot(manifest_path: &Path) -> Result<String, String> {
    let manifest: EventPilotManifest =
        serde_json::from_slice(&std::fs::read(manifest_path).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
    let request: CaptureRequest =
        serde_json::from_slice(&std::fs::read(&manifest.request_path).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
    let timeout = capture_timeout_for_planned_takes(
        &request.takes,
        request.tick_rate,
        manifest.lead_in_seconds,
    );
    let mut watchdog = StalledLogWatchdog::production(manifest.runtime_console_path.clone());
    let launch = event_launch_spec(manifest_path)?;
    run_owned_with_watchdog(
        launch,
        &AtomicBool::new(false),
        timeout,
        "Three-take event pilot",
        &mut watchdog,
        |_| {},
    )?;
    Ok("event pilot processes exited; all three takes remain unreviewed".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::capture_preflight::{
        FaceitPreflightStatus, WindowsServiceState, build_synthetic_cs2_demo_bytes,
    };
    use crate::capture_request::{CAPTURE_REQUEST_VERSION, PlannedTake, TAKE_END_SPARE_TICKS};
    use crate::config_guard::ConfigJournal;
    use crate::domain::Vec3;
    use crate::steam_guard::{SteamAccount, SteamAccountPolicy, steam_id64};
    use std::fs;

    fn sample_request(demo_path: PathBuf, demo_sha256: String, demo_bytes: u64) -> CaptureRequest {
        CaptureRequest {
            version: CAPTURE_REQUEST_VERSION,
            demo_path,
            demo_sha256,
            demo_bytes,
            match_id: 1001,
            event_id: 1_000_042,
            map: "de_inferno".into(),
            round: 12,
            player_steamid64: "76561198083722517".into(),
            utility_type: "smoke".into(),
            projectile_entity_id: 77,
            observer_slot_candidate: 2,
            tick_rate: 64.0,
            throw_tick: 3200,
            detonate_tick: 3328,
            throw_position: Vec3 {
                x: 100.0,
                y: 200.0,
                z: 32.0,
            },
            detonate_position: Vec3 {
                x: 420.0,
                y: 520.0,
                z: 32.0,
            },
            flight_samples: vec![
                [3200.0, 100.0, 200.0, 96.0],
                [3232.0, 180.0, 280.0, 175.0],
                [3264.0, 260.0, 360.0, 190.0],
                [3296.0, 340.0, 440.0, 130.0],
                [3328.0, 420.0, 520.0, 32.0],
            ],
            takes: vec![
                PlannedTake {
                    camera_role: "player_pov".into(),
                    start_tick: 2976,
                    end_tick: 3232,
                },
                PlannedTake {
                    camera_role: "third_person_reference".into(),
                    start_tick: 3072,
                    end_tick: 3232,
                },
                PlannedTake {
                    camera_role: "projectile".into(),
                    start_tick: 3200,
                    end_tick: 3440, // detonate 3328 + 1.75s (112 ticks)
                },
            ],
            throw_yaw: Some(45.0),
            crosshair_mode: CrosshairMode::ScreenStream,
            third_person_preset: ThirdPersonPreset::BehindRight,
            effect_tail_secs: Some(1.75),
            spare_end_ticks: TAKE_END_SPARE_TICKS,
        }
    }

    #[test]
    fn third_person_camera_uses_exact_yaw_relative_offsets_and_fov_75() {
        let origin = [100.0, 200.0, 32.0];

        // Yaw 0°: forward = (1, 0), right = (0, -1)
        let (br_pos, br_target, br_fov) =
            third_person_camera_pose(origin, 0.0, ThirdPersonPreset::BehindRight);
        assert!((br_pos[0] - (100.0 - 135.0)).abs() < 1e-6);
        assert!((br_pos[1] - (200.0 - 48.0)).abs() < 1e-6);
        assert!((br_pos[2] - (32.0 + 82.0)).abs() < 1e-6);
        assert_eq!(br_target, [100.0, 200.0, 68.0]);
        assert_eq!(br_fov, 75.0);

        let (bl_pos, _, bl_fov) =
            third_person_camera_pose(origin, 0.0, ThirdPersonPreset::BehindLeft);
        assert!((bl_pos[0] - (100.0 - 135.0)).abs() < 1e-6);
        assert!((bl_pos[1] - (200.0 + 48.0)).abs() < 1e-6);
        assert!((bl_pos[2] - (32.0 + 82.0)).abs() < 1e-6);
        assert_eq!(bl_fov, 75.0);

        let (f3q_pos, _, f3q_fov) =
            third_person_camera_pose(origin, 0.0, ThirdPersonPreset::Front3q);
        assert!((f3q_pos[0] - (100.0 + 135.0)).abs() < 1e-6);
        assert!((f3q_pos[1] - (200.0 - 48.0)).abs() < 1e-6);
        assert!((f3q_pos[2] - (32.0 + 82.0)).abs() < 1e-6);
        assert_eq!(f3q_fov, 75.0);

        // Yaw 90°: forward = (0, 1), right = (1, 0)
        let (br90_pos, _, _) =
            third_person_camera_pose(origin, 90.0, ThirdPersonPreset::BehindRight);
        assert!((br90_pos[0] - (100.0 + 48.0)).abs() < 1e-6);
        assert!((br90_pos[1] - (200.0 - 135.0)).abs() < 1e-6);
        assert!((br90_pos[2] - (32.0 + 82.0)).abs() < 1e-6);
    }

    #[test]
    fn catmull_rom_projectile_camera_is_1_tick_smooth_with_endpoints_and_landing_reveal() {
        let req = sample_request(PathBuf::from("demo.dem"), "a".repeat(64), 100);
        // Passes cleanly through every sample point
        for sample in &req.flight_samples {
            let p = catmull_rom_position(&req.flight_samples, sample[0]);
            assert!((p[0] - sample[1]).abs() < 1e-6);
            assert!((p[1] - sample[2]).abs() < 1e-6);
            assert!((p[2] - sample[3]).abs() < 1e-6);
        }
        // Smoothly curves above linear chord on parabolic arc
        let mid = catmull_rom_position(&req.flight_samples, 3248.0);
        assert!(
            mid[2] > 182.5,
            "expected Catmull-Rom arc peak > linear chord 182.5, got {}",
            mid[2]
        );

        let (initial, actions) = projectile_camera_plan(&req);
        assert!(initial.starts_with("mirv_input camera; mirv_input position "));
        // 3200..=3328 inclusive = 129 per-tick actions + 1 landing reveal = 130
        assert_eq!(actions.len(), 130);
        assert!(actions[0].starts_with("[3200,"));
        assert!(actions[1].starts_with("[3201,"));
        assert!(actions[2].starts_with("[3202,"));
        assert!(actions.last().unwrap().starts_with("[3328,"));
        assert!(actions.last().unwrap().contains("mirv_input fov 78.0"));
    }

    #[test]
    fn generated_script_and_cfg_fix_all_wave2a_traps() {
        let temp = tempfile::TempDir::new().unwrap();
        let root = temp.path();

        // Live CS2 1.42.0.2 layout
        let cs2_bin = root.join("cs2_live/game/bin/win64");
        let cs2_csgo = root.join("cs2_live/game/csgo");
        fs::create_dir_all(&cs2_bin).unwrap();
        fs::create_dir_all(cs2_csgo.join("cfg")).unwrap();
        let cs2_exe = cs2_bin.join("cs2.exe");
        fs::write(&cs2_exe, b"synthetic-cs2").unwrap();
        fs::write(
            cs2_csgo.join("steam.inf"),
            "PatchVersion=1.42.0.2\nClientVersion=2000955\n",
        )
        .unwrap();
        fs::write(cs2_csgo.join("cfg/ServerConfig.vdf"), b"orig-server-cfg").unwrap();

        // Staged HLAE 2.194.0 + FFmpeg 9.0
        let ffmpeg_dir = root.join("tools/ffmpeg");
        fs::create_dir_all(&ffmpeg_dir).unwrap();
        let ffmpeg_exe = ffmpeg_dir.join("ffmpeg.exe");
        let ffprobe_exe = ffmpeg_dir.join("ffprobe.exe");
        fs::write(&ffmpeg_exe, b"synthetic-ffmpeg").unwrap();
        fs::write(&ffprobe_exe, b"synthetic-ffprobe").unwrap();
        fs::write(
            ffmpeg_dir.join("ffmpeg-version.txt"),
            "ffmpeg version 9.0\n",
        )
        .unwrap();

        let hlae_dir = root.join("tools/hlae");
        fs::create_dir_all(hlae_dir.join("x64")).unwrap();
        fs::create_dir_all(hlae_dir.join("ffmpeg")).unwrap();
        let hlae_exe = hlae_dir.join("HLAE.exe");
        fs::write(&hlae_exe, b"synthetic-hlae").unwrap();
        fs::write(hlae_dir.join("x64/AfxHookSource2.dll"), b"synthetic-hook").unwrap();
        fs::write(hlae_dir.join("hlae-version.txt"), "2.194.0\n").unwrap();
        fs::write(
            hlae_dir.join("ffmpeg/ffmpeg.ini"),
            format!("[Ffmpeg]\nPath={}\n", ffmpeg_exe.display()),
        )
        .unwrap();

        // Source demo under path with apostrophe & spaces (Trap T-07)
        let tricky_dir = root.join("Player's Room/Demos");
        fs::create_dir_all(&tricky_dir).unwrap();
        let source_demo = tricky_dir.join("match 'test'.dem");
        fs::write(
            &source_demo,
            build_synthetic_cs2_demo_bytes(14_202, "de_inferno"),
        )
        .unwrap();
        let (demo_sha256, demo_bytes) = hash_source(&source_demo).unwrap();

        let request = sample_request(source_demo.clone(), demo_sha256, demo_bytes);
        let request_path = root.join("capture-request.json");
        fs::write(&request_path, serde_json::to_vec_pretty(&request).unwrap()).unwrap();

        let tools = CaptureTools {
            cs2_exe: cs2_exe.clone(),
            hlae_exe,
            ffmpeg_exe,
            ffprobe_exe,
        };
        let capture_acc_id = 123_456_789_u32;
        let capture_id64 = steam_id64(capture_acc_id);
        let preflight_opts = PreflightOptions {
            steam_policy: Some(SteamAccountPolicy::new(
                Some(capture_id64.clone()),
                Some(steam_id64(10_000_001)),
            )),
            steam_account_override: Some(Some(SteamAccount {
                account_id: capture_acc_id,
                steam_id64: capture_id64,
                persona_name: Some("Capture".into()),
                steam_path: None,
            })),
            faceit_override: Some(FaceitPreflightStatus {
                service_state: WindowsServiceState::Stopped,
                driver_state: WindowsServiceState::NotInstalled,
            }),
            process_clear_override: Some(true),
            ffmpeg_version_override: None,
            supervised_14195_approved: false,
        };

        let job_dest = root.join("captures/event-job-01");
        fs::create_dir_all(job_dest.parent().unwrap()).unwrap();
        let journal_dir = root.join("journal");
        let userdata_cfg = root.join("userdata_cfg");
        fs::create_dir_all(&userdata_cfg).unwrap();
        let guard = ConfigJournal::open(&journal_dir, &cs2_exe, Some(&userdata_cfg)).unwrap();

        let manifest_path = stage_event_pilot_with_options(
            &request_path,
            &tools,
            &job_dest,
            Some(&guard),
            &preflight_opts,
            None,
        )
        .unwrap();

        // Trap T-07: `<job>/demo.dem` exists
        assert!(job_dest.join("demo.dem").is_file());

        // Traps T-54 & T-59: `cfg/cs2_video.txt` written with borderless 1920x1080
        let video_cfg = fs::read_to_string(job_dest.join("cfg/cs2_video.txt")).unwrap();
        assert!(video_cfg.contains("\"setting.nowindowborder\"\t\t\"1\""));
        assert!(video_cfg.contains("\"setting.defaultres\"\t\t\"1920\""));
        assert!(video_cfg.contains("\"setting.defaultresheight\"\t\t\"1080\""));

        // Traps T-03, T-52, T-53, T-57: CFG contains exact BT.709 preset, sound/music mutes, TrueView off
        let cfg = fs::read_to_string(job_dest.join("cfg/demostrike_event_pilot.cfg")).unwrap();
        let expected_preset = format!(
            "mirv_streams settings add ffmpeg dsEdit1080p60 \"{BT709_FFMPEG_PRESET_ARGS}\""
        );
        assert!(
            cfg.contains(&expected_preset),
            "missing exact BT.709 preset in cfg:\n{cfg}"
        );
        assert!(cfg.contains("{QUOTE}{AFX_OUTPUT_FILE}{QUOTE}"));
        for required in [
            "cl_demo_predict 0",
            "engine_no_focus_sleep 0",
            "volume 1",
            "snd_mute_losefocus 0",
            "snd_voipvolume 0",
            "snd_musicvolume 0",
            "snd_menumusic_volume 0",
            "snd_roundstart_volume 0",
            "snd_roundaction_volume 0",
            "snd_roundend_volume 0",
            "snd_mvp_volume 0",
            "snd_mapobjective_volume 0",
            "snd_tensecondwarning_volume 0",
            "snd_deathcamera_volume 0",
            "mirv_fix demoClock 1",
            "mirv_fix voiceUi 0",
            "mirv_endofmatch 0",
            "mirv_endofmatch pause 1",
            "mirv_snd_timescale 1",
            "mirv_streams record fps 60",
            "mirv_streams record startMovieWav 1",
        ] {
            assert!(cfg.contains(required), "cfg missing `{required}`");
        }
        // Trap T-18: global cfg must NOT hide HUD globally
        assert!(!cfg.contains("cl_drawhud 0"));
        assert!(!cfg.contains("hidehud 260"));

        // Traps T-02, T-08, T-13, T-18, T-23, T-28, T-30: inspect generated JS
        let js = fs::read_to_string(job_dest.join("cfg/demostrike_event_pilot.js")).unwrap();
        // Trap T-02: every getHandleEntryIndex is guarded by mirv.isHandleValid
        assert_eq!(js.matches("mirv.getHandleEntryIndex").count(), 1);
        assert!(js.contains("mirv.isHandleValid(h)"));
        assert!(js.contains("resolveHandle(localController.getPlayerPawnHandle())"));
        assert!(js.contains("resolveHandle(localPawn.getObserverTargetHandle())"));
        assert!(js.contains("resolveHandle(targetPawn.getPlayerControllerHandle())"));
        // Trap T-28: 5-second lead-in (2976 - 320 = 2656, NOT 2976 - 1920 = 1056)
        assert!(
            js.contains("jump:2656,"),
            "expected 5s lead-in jump:2656 in js"
        );
        // ADR-3: 8 spare ticks past each planned take end (3232 + 8 = 3240, 3440 + 8 = 3448)
        assert!(js.contains("end:3240,"), "expected +8 spare ticks end:3240");
        assert!(js.contains("end:3448,"), "expected +8 spare ticks end:3448");
        // Traps T-13/T-18/T-30: per-take HUD setup for POV screen stream vs non-POV clean
        for cmd in [
            "cl_drawhud 1",
            "hidehud 0",
            "cl_draw_only_deathnotices 1",
            "cl_show_observer_crosshair 2",
            "r_show_build_info 0",
            "cl_trueview_show_status 0",
            "cl_hud_telemetry_frametime_show 0",
            "voice_modenable 1",
            "mirv_deathmsg filter add block=1",
            "mirv_deathmsg clear",
            "mirv_streams settings edit afxDefault settings dsEdit1080p60",
            "mirv_streams record screen enabled 1",
            "mirv_streams record screen enabled 0",
            "cl_drawhud 0",
        ] {
            assert!(js.contains(cmd), "js missing HUD command `{cmd}`");
        }
        // Trap T-23: initial camera executed BEFORE mirv_streams record start
        let hud_pos = js.find("for (const cmd of clip.hudSetup)").unwrap();
        let cam_pos = js.find("if (clip.initialCamera !== null)").unwrap();
        let rec_pos = js.find("mirv.exec(\"mirv_streams record start\")").unwrap();
        assert!(
            hud_pos < cam_pos && cam_pos < rec_pos,
            "HUD and initial camera must precede record start"
        );
        // Trap T-08 & mirv_pov identity
        assert!(js.contains("localSteamid="));
        assert!(js.contains("recordStartTick="));

        // Trap T-14 & T-07: launch line has `+mirv_pov x<SteamID64>` strictly BEFORE `+playdemo "<job>/demo.dem"`
        let launch =
            event_launch_spec_with_options(&manifest_path, Some(&guard), &preflight_opts).unwrap();
        let cmd_idx = launch.args.iter().position(|a| a == "-cmdLine").unwrap();
        let cmd_line = launch.args[cmd_idx + 1].to_string_lossy();
        let pov_flag = format!("+mirv_pov x{}", request.player_steamid64);
        let playdemo_flag = "+playdemo \"";
        let pov_idx = cmd_line.find(&pov_flag).expect("+mirv_pov missing");
        let play_idx = cmd_line.find(playdemo_flag).expect("+playdemo missing");
        assert!(
            pov_idx < play_idx,
            "+mirv_pov must precede +playdemo: {cmd_line}"
        );
        assert!(cmd_line.contains("event-job-01/demo.dem\""));
        assert!(!cmd_line.contains("Player's Room"));

        guard.restore_and_close().unwrap();
    }
}
