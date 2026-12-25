//! Bounded, task-owned HLAE pilot. This records only a POV diagnostic take;
//! it does not produce a reviewed capture receipt or claim camera identity.
//!
//! Wave 1C upgrades:
//! - Uses the shared compatibility matrix (`find_compatible_runtime_pair`, supporting
//!   CS2 `1.42.0.2` + HLAE `2.194.0` + FFmpeg `9.0` as well as pinned D3 pairs).
//! - Accepts Mode 1 (live Steam CS2 with an open `ConfigJournalGuard`) OR Mode 2
//!   (staged workspace) via `require_pilot_runtime` / `require_task_owned_pilot_runtime` (T-29).
//! - Stages the source demo into `<job>/demo.dem` via NTFS hardlink (fallback copy across
//!   volumes) and verifies SHA-256 both at stage time and before launch so CS2 never
//!   receives paths containing apostrophes, spaces, or non-English Unicode (T-07).
//! - Computes capture timeout dynamically from planned takes + attaches `StalledLogWatchdog` (T-28).

use crate::capture_preflight::{
    CaptureTools, PreflightOptions, find_compatible_runtime_pair, preflight_capture,
    preflight_capture_with_options, require_pilot_runtime, require_task_owned_pilot_runtime,
    stage_job_demo,
};
use crate::capture_request::{CaptureRequest, hash_source, is_supported_capture_request_version};
use crate::config_guard::ConfigJournalGuard;
use crate::owned_capture::{
    OwnedLaunch, StalledLogWatchdog, capture_timeout_for_planned_takes, run_owned_with_watchdog,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

pub const PILOT_MANIFEST_VERSION: u32 = 3;

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PilotManifest {
    pub version: u32,
    pub request_path: PathBuf,
    pub request_sha256: String,
    pub output_root: PathBuf,
    pub staged_demo_path: PathBuf,
    pub runtime_console_path: PathBuf,
    pub cs2_exe: PathBuf,
    pub hlae_exe: PathBuf,
    pub ffmpeg_exe: PathBuf,
    pub ffprobe_exe: PathBuf,
    pub start_tick: i64,
    pub end_tick: i64,
    pub observer_candidate: i64,
    pub issued_spec_player_value: i64,
    pub source_demo_sha256: String,
    pub cfg_sha256: String,
    pub script_sha256: String,
}

fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn game_path(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

pub fn stage_pov_pilot(
    request_path: &Path,
    tools: &CaptureTools,
    destination: &Path,
) -> Result<PathBuf, String> {
    stage_pov_pilot_with_options(
        request_path,
        tools,
        destination,
        None,
        &PreflightOptions::default(),
    )
}

pub fn stage_pov_pilot_with_options(
    request_path: &Path,
    tools: &CaptureTools,
    destination: &Path,
    journal: Option<&ConfigJournalGuard>,
    preflight_options: &PreflightOptions,
) -> Result<PathBuf, String> {
    if !destination.is_absolute() || destination.to_string_lossy().contains('"') {
        return Err("pilot destination must be an absolute path without quotes".into());
    }
    require_pilot_runtime(&tools.cs2_exe, destination, journal)?;
    let preflight = preflight_capture_with_options(request_path, tools, preflight_options)?;
    if !preflight.issues.is_empty() {
        return Err(format!(
            "capture preflight has blocking issues: {}",
            preflight.issues.join("; ")
        ));
    }
    let (Some(cs2_ver), Some(hlae_ver)) = (
        preflight.cs2_patch_version.as_deref(),
        preflight.hlae_version.as_deref(),
    ) else {
        return Err("pilot requires verified CS2 and HLAE version markers".into());
    };
    if find_compatible_runtime_pair(cs2_ver, hlae_ver).is_none()
        || preflight.documented_pair_reference.is_none()
    {
        return Err(format!(
            "pilot requires a supported CS2/HLAE pair from the compatibility matrix (found CS2 {cs2_ver} / HLAE {hlae_ver})"
        ));
    }

    let request_bytes = std::fs::read(request_path).map_err(|e| e.to_string())?;
    let request: CaptureRequest =
        serde_json::from_slice(&request_bytes).map_err(|e| e.to_string())?;
    if !is_supported_capture_request_version(request.version) || request.takes.len() != 3 {
        return Err("unsupported capture request shape".into());
    }
    let pov = request
        .takes
        .iter()
        .find(|take| take.camera_role == "player_pov")
        .ok_or("request has no player POV take")?;
    if pov.start_tick < 96
        || pov.start_tick >= request.throw_tick
        || pov.end_tick <= request.throw_tick
        || !(0..=128).contains(&request.observer_slot_candidate)
    {
        return Err("unsupported POV timing or observer candidate".into());
    }

    // The parser's controller_by_user resolves event userid to controller
    // entity index userid + 1. CS2's spec_player command targets an entity
    // index. This remains a candidate until pixels and live identity agree.
    let issued_spec_player_value = request.observer_slot_candidate + 1;

    std::fs::create_dir(destination).map_err(|e| format!("pilot destination must be new: {e}"))?;
    let output_root = destination.to_path_buf();

    let stage_result = (|| -> Result<PathBuf, String> {
        std::fs::create_dir(output_root.join("cfg")).map_err(|e| e.to_string())?;
        std::fs::create_dir(output_root.join("raw-pov")).map_err(|e| e.to_string())?;

        // Trap T-07: Hardlink (or cross-volume copy) the demo into `<job>/demo.dem` and verify SHA-256.
        let staged_demo = stage_job_demo(
            &request.demo_path,
            &request.demo_sha256,
            request.demo_bytes,
            &output_root,
        )?;

        let jump = (pov.start_tick - (30.0 * request.tick_rate) as i64).max(97);
        let spectate = (jump + pov.start_tick) / 2;
        let record_path = game_path(&output_root.join("raw-pov"));
        let script = format!(
            r#"(() => {{
  const listener = "demostrike-pov-pilot-v1";
  const jump = {jump}, spectate = {spectate};
  const start = {start}, end = {end};
  let phase = "boot", lastTick, sawPreStart = false;
  mirv.events.recordEnd.on(listener, () => {{
    if (phase === "await_record_end") {{ phase = "done"; mirv.exec("quit"); }}
  }});
  mirv.events.clientFrameStageNotify.on(listener, event => {{
    if (event.isBefore || phase === "done" || !mirv.isPlayingDemo()) return;
    const tick = mirv.getDemoTick();
    if (tick === undefined || tick < 0 || tick === lastTick) return;
    lastTick = tick;
    if (phase === "boot" && tick >= 96) {{
      phase = "seeking"; mirv.exec("demo_gototick " + jump); return;
    }}
    if (phase === "seeking") {{
      if (tick < start) sawPreStart = true;
      if (!sawPreStart) return;
      phase = "spectating";
    }}
    if (phase === "spectating" && tick >= spectate) {{
      mirv.exec("mirv_input end; spec_mode 1; spec_player {observer}");
      phase = "waiting";
    }}
    if (phase === "waiting" && tick >= start) {{
      mirv.exec("mirv_streams record name \"{record_path}\"");
      mirv.exec("mirv_streams record start"); phase = "recording";
    }}
    if (phase === "recording" && tick >= end) {{
      phase = "await_record_end"; mirv.exec("mirv_streams record end");
    }}
  }});
}})();
"#,
            start = pov.start_tick,
            end = pov.end_tick,
            observer = issued_spec_player_value
        );
        let script_path = output_root.join("cfg/demostrike_pov_pilot.js");
        std::fs::write(&script_path, &script).map_err(|e| e.to_string())?;
        let runtime_console_path = output_root.join("runtime-console.log");
        let cfg = format!(
            "con_logfile \"{}\"\necho [DemoStrike] offline POV pilot loaded\nsv_cheats 1\ncl_drawhud 0\nhidehud 260\ncl_showdemooverlay 0\nspec_show_xray 0\nmirv_fix demoClock 1\nmirv_endofmatch 0\nmirv_endofmatch pause 1\nmirv_snd_timescale 1\nmirv_streams record fps 60\nmirv_streams record startMovieWav 1\nmirv_streams record screen enabled 0\nmirv_streams settings add ffmpeg dsPilot1080p60 \"-c:v libx264 -pix_fmt yuv420p -preset veryfast -crf 16 -g 30 -bf 0 {{QUOTE}}{{AFX_OUTPUT_FILE}}{{QUOTE}}\"\nmirv_streams add normal dsPilotClean\nmirv_streams edit dsPilotClean capture beforeUi\nmirv_streams edit dsPilotClean settings dsPilot1080p60\nmirv_script_load \"{}\"\n",
            game_path(&runtime_console_path),
            game_path(&script_path)
        );
        let cfg_path = output_root.join("cfg/demostrike_pov_pilot.cfg");
        std::fs::write(&cfg_path, &cfg).map_err(|e| e.to_string())?;
        let manifest = PilotManifest {
            version: PILOT_MANIFEST_VERSION,
            request_path: request_path.to_path_buf(),
            request_sha256: sha(&request_bytes),
            output_root: output_root.clone(),
            staged_demo_path: staged_demo.staged_path,
            runtime_console_path,
            cs2_exe: tools.cs2_exe.clone(),
            hlae_exe: tools.hlae_exe.clone(),
            ffmpeg_exe: tools.ffmpeg_exe.clone(),
            ffprobe_exe: tools.ffprobe_exe.clone(),
            start_tick: pov.start_tick,
            end_tick: pov.end_tick,
            observer_candidate: request.observer_slot_candidate,
            issued_spec_player_value,
            source_demo_sha256: request.demo_sha256,
            cfg_sha256: sha(cfg.as_bytes()),
            script_sha256: sha(script.as_bytes()),
        };
        let manifest_path = output_root.join("pilot-manifest.json");
        std::fs::write(
            &manifest_path,
            serde_json::to_vec_pretty(&manifest).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
        Ok(manifest_path)
    })();

    if stage_result.is_err() {
        let _ = std::fs::remove_dir_all(&output_root);
    }
    stage_result
}

/// Revalidates a staged POV pilot and constructs its task-owned launch spec.
pub fn pov_launch_spec(manifest_path: &Path) -> Result<OwnedLaunch, String> {
    pov_launch_spec_with_options(manifest_path, None, &PreflightOptions::default())
}

pub fn pov_launch_spec_with_options(
    manifest_path: &Path,
    journal: Option<&ConfigJournalGuard>,
    preflight_options: &PreflightOptions,
) -> Result<OwnedLaunch, String> {
    let manifest: PilotManifest =
        serde_json::from_slice(&std::fs::read(manifest_path).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
    if manifest.version != PILOT_MANIFEST_VERSION
        || manifest_path != manifest.output_root.join("pilot-manifest.json")
    {
        return Err("pilot manifest path or version is unsupported".into());
    }
    match journal {
        Some(g) => {
            require_pilot_runtime(&manifest.cs2_exe, &manifest.output_root, Some(g))?;
        }
        None => {
            require_task_owned_pilot_runtime(&manifest.cs2_exe, &manifest.output_root)?;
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
        return Err(format!(
            "preflight blocked launch: {}",
            preflight.issues.join("; ")
        ));
    }
    if hash_source(&manifest.request_path)?.0 != manifest.request_sha256
        || hash_source(&manifest.output_root.join("cfg/demostrike_pov_pilot.cfg"))?.0
            != manifest.cfg_sha256
        || hash_source(&manifest.output_root.join("cfg/demostrike_pov_pilot.js"))?.0
            != manifest.script_sha256
    {
        return Err("staged pilot source files changed".into());
    }
    let request: CaptureRequest =
        serde_json::from_slice(&std::fs::read(&manifest.request_path).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
    if request.demo_sha256 != manifest.source_demo_sha256 {
        return Err("pilot demo identity changed".into());
    }

    // Trap T-07: Verify the staged `<job>/demo.dem` sits inside `output_root` and matches `demo_sha256`.
    let expected_staged_demo = manifest.output_root.join("demo.dem");
    if manifest.staged_demo_path != expected_staged_demo {
        return Err("staged pilot demo path must reside at <job>/demo.dem".into());
    }
    let (staged_hash, staged_bytes) = hash_source(&manifest.staged_demo_path)?;
    if staged_hash != request.demo_sha256 || staged_bytes != request.demo_bytes {
        return Err("staged job demo.dem bytes differ from the verified capture request".into());
    }

    let hook = tools
        .hlae_exe
        .parent()
        .ok_or("HLAE path has no parent")?
        .join("x64/AfxHookSource2.dll");
    let playdemo_arg = game_path(&manifest.staged_demo_path);
    let game_args = format!(
        "-steam -insecure +sv_lan 1 -novid -console -condebug -conclearlog -sw -w 1920 -h 1080 -afxDisableSteamStorage +exec demostrike_pov_pilot.cfg +playdemo \"{playdemo_arg}\""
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

pub fn launch_staged_pilot(manifest_path: &Path) -> Result<String, String> {
    let manifest: PilotManifest =
        serde_json::from_slice(&std::fs::read(manifest_path).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
    let tools = CaptureTools {
        cs2_exe: manifest.cs2_exe.clone(),
        hlae_exe: manifest.hlae_exe.clone(),
        ffmpeg_exe: manifest.ffmpeg_exe.clone(),
        ffprobe_exe: manifest.ffprobe_exe.clone(),
    };
    let preflight = preflight_capture(&manifest.request_path, &tools)?;
    if !preflight.issues.is_empty() {
        return Err(format!(
            "preflight blocked launch: {}",
            preflight.issues.join("; ")
        ));
    }
    let request: CaptureRequest =
        serde_json::from_slice(&std::fs::read(&manifest.request_path).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
    let timeout = capture_timeout_for_planned_takes(&request.takes, request.tick_rate, 30.0);
    let mut watchdog = StalledLogWatchdog::production(manifest.runtime_console_path.clone());
    let launch = pov_launch_spec(manifest_path)?;
    run_owned_with_watchdog(
        launch,
        &AtomicBool::new(false),
        timeout,
        "POV capture pilot",
        &mut watchdog,
        |_| {},
    )?;
    Ok("POV pilot processes exited; output remains unreviewed".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::capture_preflight::{
        FaceitPreflightStatus, WindowsServiceState, build_synthetic_cs2_demo_bytes,
    };
    use crate::capture_request::{
        CAPTURE_REQUEST_VERSION, CrosshairMode, PlannedTake, TAKE_END_SPARE_TICKS,
        ThirdPersonPreset,
    };
    use crate::config_guard::ConfigJournal;
    use crate::domain::Vec3;
    use crate::steam_guard::{SteamAccount, SteamAccountPolicy, steam_id64};
    use std::fs;

    #[test]
    fn stage_and_launch_spec_use_job_folder_hardlink_for_apostrophe_space_unicode_demo_under_mode1_guard()
     {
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

        // Source demo under a path containing an apostrophe, spaces, and non-English letters!
        let tricky_dir = root.join("Player's Replay Folder — Café Матч 練習");
        fs::create_dir_all(&tricky_dir).unwrap();
        let source_demo = tricky_dir.join("furia vs falcons 'm3' 練習.dem");
        fs::write(
            &source_demo,
            build_synthetic_cs2_demo_bytes(14_202, "de_inferno"),
        )
        .unwrap();
        let (demo_sha256, demo_bytes) = hash_source(&source_demo).unwrap();

        let capture_acc_id = 123_456_789_u32;
        let capture_id64 = steam_id64(capture_acc_id);
        let blocked_main_id64 = steam_id64(10_000_001);

        let request = CaptureRequest {
            version: CAPTURE_REQUEST_VERSION,
            demo_path: source_demo.clone(),
            demo_sha256: demo_sha256.clone(),
            demo_bytes,
            match_id: 1001,
            event_id: 1_000_001,
            map: "de_inferno".into(),
            round: 5,
            player_steamid64: capture_id64.clone(),
            utility_type: "smoke".into(),
            projectile_entity_id: 77,
            observer_slot_candidate: 2,
            tick_rate: 64.0,
            throw_tick: 3200,
            detonate_tick: 3328,
            throw_position: Vec3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            detonate_position: Vec3 {
                x: 100.0,
                y: 100.0,
                z: 0.0,
            },
            flight_samples: vec![
                [3200.0, 0.0, 0.0, 0.0],
                [3264.0, 50.0, 50.0, 50.0],
                [3328.0, 100.0, 100.0, 0.0],
            ],
            takes: vec![
                PlannedTake {
                    camera_role: "player_pov".into(),
                    start_tick: 2976,
                    end_tick: 3232,
                },
                PlannedTake {
                    camera_role: "projectile".into(),
                    start_tick: 3200,
                    end_tick: 3392,
                },
                PlannedTake {
                    camera_role: "third_person_reference".into(),
                    start_tick: 3072,
                    end_tick: 3232,
                },
            ],
            throw_yaw: None,
            crosshair_mode: CrosshairMode::ScreenStream,
            third_person_preset: ThirdPersonPreset::BehindRight,
            effect_tail_secs: Some(1.75),
            spare_end_ticks: TAKE_END_SPARE_TICKS,
        };
        let request_path = root.join("request.json");
        fs::write(&request_path, serde_json::to_vec_pretty(&request).unwrap()).unwrap();

        let tools = CaptureTools {
            cs2_exe: cs2_exe.clone(),
            hlae_exe,
            ffmpeg_exe,
            ffprobe_exe,
        };
        let preflight_opts = PreflightOptions {
            steam_policy: Some(SteamAccountPolicy::new(
                Some(capture_id64.clone()),
                Some(blocked_main_id64),
            )),
            steam_account_override: Some(Some(SteamAccount {
                account_id: capture_acc_id,
                steam_id64: capture_id64,
                persona_name: Some("Capture Smurf".into()),
                steam_path: None,
            })),
            faceit_override: Some(FaceitPreflightStatus {
                service_state: WindowsServiceState::Stopped,
                driver_state: WindowsServiceState::Running, // driver loaded only warns!
            }),
            process_clear_override: Some(true),
            ffmpeg_version_override: None,
            supervised_14195_approved: false,
        };

        let job_dest = root.join("captures/job-pilot-01");
        fs::create_dir_all(job_dest.parent().unwrap()).unwrap();

        // Without an open ConfigJournalGuard, Mode 1 staging MUST be refused!
        assert!(
            stage_pov_pilot_with_options(&request_path, &tools, &job_dest, None, &preflight_opts,)
                .is_err()
        );

        // With an open ConfigJournalGuard, Mode 1 staging and launch spec generation succeed!
        let journal_dir = root.join("journal");
        let userdata_cfg = root.join("userdata_cfg");
        fs::create_dir_all(&userdata_cfg).unwrap();
        let guard = ConfigJournal::open(&journal_dir, &cs2_exe, Some(&userdata_cfg)).unwrap();

        let manifest_path = stage_pov_pilot_with_options(
            &request_path,
            &tools,
            &job_dest,
            Some(&guard),
            &preflight_opts,
        )
        .unwrap();
        assert!(job_dest.join("demo.dem").is_file());

        // Original request still records the original tricky demo path untouched.
        let saved_req: CaptureRequest =
            serde_json::from_slice(&fs::read(&request_path).unwrap()).unwrap();
        assert_eq!(saved_req.demo_path, source_demo);

        // Launch spec plays `<job>/demo.dem`, never the tricky filename `furia vs falcons 'm3' 練習.dem`!
        let launch =
            pov_launch_spec_with_options(&manifest_path, Some(&guard), &preflight_opts).unwrap();
        let cmd_line_idx = launch
            .args
            .iter()
            .position(|a| a == "-cmdLine")
            .expect("-cmdLine flag");
        let cmd_line = launch.args[cmd_line_idx + 1].to_string_lossy();
        assert!(
            cmd_line.contains("job-pilot-01/demo.dem\""),
            "expected +playdemo pointing to <job>/demo.dem, got: {cmd_line}"
        );
        assert!(
            !cmd_line.contains("furia vs falcons") && !cmd_line.contains("練習"),
            "tricky source filename must never reach CS2 -cmdLine: {cmd_line}"
        );
        assert!(cmd_line.contains("-insecure"));

        // Dropping the ConfigJournalGuard causes pov_launch_spec to refuse launch immediately!
        guard.restore_and_close().unwrap();
        assert!(pov_launch_spec_with_options(&manifest_path, None, &preflight_opts).is_err());
    }
}
