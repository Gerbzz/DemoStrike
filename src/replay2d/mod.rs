//! Wave 2B synced 2D radar PiP renderer (`radar_pip.mp4`, Track V4).
//!
//! Renders a 512x512, 60 fps radar clip driven by `OfflineEditPlan` timing with
//! the lineup hold pre-rendered directly into the frames using the exact shared
//! pause math from `PROJECT.md` §5.2 (`frame(ms) = floor((ms * 60 + 500) / 1000)`).

pub mod encoder;
pub mod extract_radar;
pub mod frames;
pub mod maps;

use crate::domain::{TrajPoint, UtilityType};
use crate::edit_handoff::OfflineEditPlan;
use crate::error::{AppError, AppResult};
use frames::{Canvas, FrameScene, RADAR_OUTPUT_SIZE, draw_frame, load_radar_canvas};
use maps::calibration_for;
use std::path::{Path, PathBuf};

pub const RADAR_PIP_SIZE: u32 = RADAR_OUTPUT_SIZE;
pub const EDITOR_FRAME_RATE: u32 = 60;

/// Exact shared pause math per `PROJECT.md` §5.2: `floor((ms * 60 + 500) / 1000)`.
pub fn frame_at_ms(ms: i64) -> Result<i64, String> {
    if ms < 0 {
        return Err("negative editor timeline time".into());
    }
    i64::try_from((i128::from(ms) * i128::from(EDITOR_FRAME_RATE) + 500) / 1_000)
        .map_err(|_| "editor frame number overflows".into())
}

/// Converts a demo tick relative to `origin_tick` into rounded timeline milliseconds.
pub fn source_ms(origin_tick: i64, tick: i64, tick_rate: f64) -> Result<i64, String> {
    let value = ((tick - origin_tick) as f64 * 1_000.0 / tick_rate).round();
    if !value.is_finite() || value < 0.0 || value > i64::MAX as f64 {
        return Err("capture timing exceeds the editor timeline".into());
    }
    Ok(value as i64)
}

/// Frame-exact radar timeline derived from an `OfflineEditPlan`.
#[derive(Debug, Clone, PartialEq)]
pub struct RadarTimeline {
    pub origin_tick: i64,
    pub tick_rate: f64,
    pub fps: u32,
    pub hold_tick: i64,
    pub throw_tick: i64,
    pub detonate_tick: i64,
    pub hold_start_frame: i64,
    pub hold_end_frame: i64,
    pub release_frame: i64,
    pub detonate_frame: i64,
    pub total_frames: i64,
}

impl RadarTimeline {
    /// Derives exact Track V4 frame mapping from an `OfflineEditPlan`.
    pub fn from_edit_plan(plan: &OfflineEditPlan) -> Result<Self, String> {
        let req = &plan.capture_request;
        if plan.editor_frame_rate != EDITOR_FRAME_RATE {
            return Err(format!(
                "unsupported editor frame rate {}; expected {EDITOR_FRAME_RATE}",
                plan.editor_frame_rate
            ));
        }
        if !req.tick_rate.is_finite() || !(1.0..=1024.0).contains(&req.tick_rate) {
            return Err("invalid demo tick rate in edit plan".into());
        }
        let hold_span = plan
            .spans
            .iter()
            .find(|span| span.camera_role == "player_pov" && span.kind == "hold")
            .ok_or("edit plan has no player_pov hold span")?;

        let hold_start_frame = hold_span.timeline_start_frame;
        let hold_end_frame = hold_span.timeline_end_frame;
        let expected_hold_frames = frame_at_ms(plan.lineup_hold_ms)?;
        if hold_end_frame - hold_start_frame != expected_hold_frames
            || plan.lineup_hold_frames != expected_hold_frames
        {
            return Err("edit plan hold span does not match shared frame(ms) formula".into());
        }

        let release_frame = plan.throw_timeline_frame;
        let detonate_frame = frame_at_ms(source_ms(
            plan.timeline_origin_tick,
            req.detonate_tick,
            req.tick_rate,
        )?)?
        .checked_add(plan.lineup_hold_frames)
        .ok_or("detonation timeline frame overflow")?;

        let total_frames = plan
            .spans
            .iter()
            .map(|span| span.timeline_end_frame)
            .max()
            .ok_or("edit plan contains no spans")?;

        if total_frames <= 0 {
            return Err("edit plan has zero total frames".into());
        }
        if hold_start_frame < 0 || hold_end_frame > total_frames {
            return Err("edit plan hold span lies outside timeline bounds".into());
        }
        if release_frame < hold_end_frame || release_frame >= total_frames {
            return Err("edit plan release frame lies outside post-hold timeline bounds".into());
        }
        if detonate_frame <= release_frame || detonate_frame >= total_frames {
            return Err(
                "edit plan detonation frame lies outside post-release timeline bounds".into(),
            );
        }

        Ok(Self {
            origin_tick: plan.timeline_origin_tick,
            tick_rate: req.tick_rate,
            fps: plan.editor_frame_rate,
            hold_tick: plan.lineup_hold_tick,
            throw_tick: req.throw_tick,
            detonate_tick: req.detonate_tick,
            hold_start_frame,
            hold_end_frame,
            release_frame,
            detonate_frame,
            total_frames,
        })
    }

    /// Returns `true` when `frame` falls inside the pre-rendered hold span `[hold_start, hold_end)`.
    pub fn is_hold_frame(&self, frame: i64) -> bool {
        frame >= self.hold_start_frame && frame < self.hold_end_frame
    }

    /// Number of held frames (72 for a 1,200 ms hold at 60 fps).
    pub fn hold_frame_count(&self) -> i64 {
        self.hold_end_frame - self.hold_start_frame
    }

    /// Maps an output timeline frame index to its exact absolute CS2 demo tick.
    ///
    /// Guarantees:
    /// - Every frame in `hold_start_frame..hold_end_frame` maps to exact `hold_tick`.
    /// - `release_frame` maps to exact `throw_tick`, and frames before it stay strictly below.
    /// - `detonate_frame` maps to exact `detonate_tick`, and frames before it stay strictly below.
    pub fn source_tick_for_frame(&self, frame: i64) -> f64 {
        if self.is_hold_frame(frame) {
            return self.hold_tick as f64;
        }
        if frame == self.release_frame {
            return self.throw_tick as f64;
        }
        if frame == self.detonate_frame {
            return self.detonate_tick as f64;
        }

        let unheld_frame = if frame < self.hold_start_frame {
            frame
        } else {
            frame - self.hold_frame_count()
        };
        let mut tick =
            self.origin_tick as f64 + (unheld_frame as f64 / self.fps as f64) * self.tick_rate;

        if frame < self.release_frame
            && frame >= self.hold_end_frame
            && tick >= self.throw_tick as f64
        {
            tick = self.throw_tick as f64 - 1e-4;
        } else if frame > self.release_frame && tick < self.throw_tick as f64 {
            tick = self.throw_tick as f64;
        }

        if frame < self.detonate_frame && tick >= self.detonate_tick as f64 {
            tick = self.detonate_tick as f64 - 1e-4;
        } else if frame > self.detonate_frame && tick < self.detonate_tick as f64 {
            tick = self.detonate_tick as f64;
        }

        tick
    }
}

/// Configuration for rendering `radar_pip.mp4`.
#[derive(Debug, Clone)]
pub struct RadarRenderConfig {
    pub width: u32,
    pub height: u32,
    pub maps_dir: Option<PathBuf>,
    pub vrf_cli: Option<PathBuf>,
    pub ffmpeg_path: Option<PathBuf>,
    pub cs2_install: Option<extract_radar::Cs2Install>,
    pub bounces: Vec<TrajPoint>,
}

impl Default for RadarRenderConfig {
    fn default() -> Self {
        Self {
            width: RADAR_PIP_SIZE,
            height: RADAR_PIP_SIZE,
            maps_dir: None,
            vrf_cli: None,
            ffmpeg_path: None,
            cs2_install: None,
            bounces: Vec::new(),
        }
    }
}

/// Summary report returned after rendering `radar_pip.mp4`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RadarRenderReport {
    pub output_path: PathBuf,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub total_frames: u64,
    pub hold_start_frame: i64,
    pub hold_end_frame: i64,
    pub release_frame: i64,
    pub detonate_frame: i64,
    pub used_radar_image: bool,
    pub used_lower_radar: bool,
}

/// Renders a single timeline frame into `canvas`.
pub fn render_radar_frame(
    scene: &FrameScene<'_>,
    timeline: &RadarTimeline,
    frame: i64,
    canvas: &mut Canvas,
) {
    let tick = timeline.source_tick_for_frame(frame);
    draw_frame(canvas, scene, tick);
}

fn load_optional_radar_canvases(
    map_name: &str,
    config: &RadarRenderConfig,
) -> (Option<Canvas>, Option<Canvas>) {
    let Some(maps_dir) = config.maps_dir.as_deref() else {
        return (None, None);
    };

    let names = maps::radar_image_names_for(map_name);
    let resolve_one = |name: &str| -> Option<Canvas> {
        let local_png = maps_dir.join(format!("{name}.png"));
        let path = if let Some(vrf_cli) = config.vrf_cli.as_deref() {
            if let Some(install) = config.cs2_install.as_ref() {
                extract_radar::extract_radar_from_install(vrf_cli, install, maps_dir, name).ok()
            } else {
                extract_radar::extract_radar(vrf_cli, maps_dir, name).ok()
            }
        } else if local_png.is_file() {
            Some(local_png)
        } else {
            None
        }?;
        load_radar_canvas(&path).ok()
    };

    let upper = resolve_one(&names[0]);
    let lower = names.get(1).and_then(|name| resolve_one(name));
    (upper, lower)
}

/// Renders a complete 512x512, 60 fps BT.709 `radar_pip.mp4` driven by `plan`.
pub fn render_radar_pip(
    plan: &OfflineEditPlan,
    config: &RadarRenderConfig,
    output_path: &Path,
) -> AppResult<RadarRenderReport> {
    let req = &plan.capture_request;
    let calibration = calibration_for(&req.map)
        .ok_or_else(|| AppError::Invalid(format!("no radar calibration for map '{}'", req.map)))?;
    let utility = UtilityType::from_str(&req.utility_type).ok_or_else(|| {
        AppError::Invalid(format!("unsupported utility type '{}'", req.utility_type))
    })?;
    let timeline = RadarTimeline::from_edit_plan(plan).map_err(AppError::Invalid)?;
    let (radar_upper, radar_lower) = load_optional_radar_canvases(&req.map, config);
    let used_radar_image = radar_upper.is_some();
    let used_lower_radar = radar_lower.is_some();

    let scene = FrameScene {
        map_name: &req.map,
        calibration,
        radar_upper: radar_upper.as_ref(),
        radar_lower: radar_lower.as_ref(),
        trajectory: &req.flight_samples,
        bounces: &config.bounces,
        throw_pos: req.throw_position,
        detonate_pos: Some(req.detonate_position),
        detonate_tick: Some(req.detonate_tick),
        utility,
        tick_rate: req.tick_rate,
    };

    let mut canvas = Canvas::new(config.width, config.height).ok_or_else(|| {
        AppError::Invalid(format!(
            "cannot allocate {}x{} radar canvas",
            config.width, config.height
        ))
    })?;
    let mut hold_cache: Option<Vec<u8>> = None;
    let mut current_frame = Vec::with_capacity((config.width * config.height * 4) as usize);

    let ffmpeg_path = config
        .ffmpeg_path
        .clone()
        .unwrap_or_else(encoder::default_ffmpeg_path);

    let mut frame_bufs: Vec<Vec<u8>> = Vec::with_capacity(timeline.total_frames as usize);
    for frame in 0..timeline.total_frames {
        if timeline.is_hold_frame(frame) {
            if let Some(cached) = hold_cache.as_ref() {
                frame_bufs.push(cached.clone());
                continue;
            }
            render_radar_frame(&scene, &timeline, frame, &mut canvas);
            let bytes = canvas.data().to_vec();
            hold_cache = Some(bytes.clone());
            frame_bufs.push(bytes);
        } else {
            render_radar_frame(&scene, &timeline, frame, &mut canvas);
            current_frame.clear();
            current_frame.extend_from_slice(canvas.data());
            frame_bufs.push(current_frame.clone());
        }
    }

    let encoded = encoder::encode_rgba_frames(
        &ffmpeg_path,
        output_path,
        config.width,
        config.height,
        timeline.fps,
        frame_bufs.iter().map(|b| Ok(b.as_slice())),
    )?;

    Ok(RadarRenderReport {
        output_path: output_path.to_path_buf(),
        width: config.width,
        height: config.height,
        fps: timeline.fps,
        total_frames: encoded,
        hold_start_frame: timeline.hold_start_frame,
        hold_end_frame: timeline.hold_end_frame,
        release_frame: timeline.release_frame,
        detonate_frame: timeline.detonate_frame,
        used_radar_image,
        used_lower_radar,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::capture_request::{CaptureRequest, PlannedTake};
    use crate::domain::Vec3;
    use crate::edit_handoff::{DEFAULT_LINEUP_HOLD_MS, build_edit_plan};
    use std::process::Command;

    fn section_5_2_request(map: &str) -> CaptureRequest {
        CaptureRequest {
            version: 1,
            demo_path: PathBuf::from("synthetic.dem"),
            demo_sha256: "a".repeat(64),
            demo_bytes: 1_000_000,
            match_id: 1001,
            event_id: 1_000_001,
            map: map.into(),
            round: 4,
            player_steamid64: "76561198000000001".into(),
            utility_type: "smoke".into(),
            projectile_entity_id: 42,
            observer_slot_candidate: 1,
            tick_rate: 64.0,
            throw_tick: 1_000,
            detonate_tick: 1_192, // 3.0 s flight at 64 tick -> +180 frames after release
            throw_position: Vec3 {
                x: -1600.0,
                y: 250.0,
                z: -160.0,
            },
            detonate_position: Vec3 {
                x: -600.0,
                y: -150.0,
                z: -160.0,
            },
            flight_samples: vec![
                [1000.0, -1600.0, 250.0, -160.0],
                [1064.0, -1250.0, 120.0, -40.0],
                [1128.0, -900.0, -20.0, -120.0],
                [1192.0, -600.0, -150.0, -160.0],
            ],
            takes: vec![
                PlannedTake {
                    camera_role: "player_pov".into(),
                    start_tick: 776, // T - 224
                    end_tick: 1032,  // T + 32
                },
                PlannedTake {
                    camera_role: "third_person_reference".into(),
                    start_tick: 872, // T - 128
                    end_tick: 1032,  // T + 32
                },
                PlannedTake {
                    camera_role: "projectile".into(),
                    start_tick: 1000, // T
                    end_tick: 1256,   // detonate + 64 (1.0 s tail)
                },
            ],
            throw_yaw: None,
            crosshair_mode: crate::capture_request::CrosshairMode::ScreenStream,
            third_person_preset: crate::capture_request::ThirdPersonPreset::BehindRight,
            effect_tail_secs: None,
            spare_end_ticks: crate::capture_request::TAKE_END_SPARE_TICKS,
        }
    }

    #[test]
    fn total_frame_count_matches_edit_plan_formula() {
        let plan =
            build_edit_plan(section_5_2_request("de_mirage"), DEFAULT_LINEUP_HOLD_MS).unwrap();
        let timeline = RadarTimeline::from_edit_plan(&plan).unwrap();

        assert_eq!(timeline.hold_start_frame, 165);
        assert_eq!(timeline.hold_end_frame, 237);
        assert_eq!(timeline.hold_frame_count(), 72);
        assert_eq!(timeline.release_frame, 282);

        let expected_detonate = frame_at_ms(source_ms(776, 1192, 64.0).unwrap()).unwrap() + 72;
        assert_eq!(timeline.detonate_frame, expected_detonate);
        assert_eq!(expected_detonate, 462); // 282 + 180

        let expected_total = frame_at_ms(source_ms(776, 1256, 64.0).unwrap()).unwrap() + 72;
        assert_eq!(timeline.total_frames, expected_total);
        assert_eq!(expected_total, 522); // 462 + 60
    }

    #[test]
    fn every_frame_in_hold_span_is_byte_identical() {
        let plan =
            build_edit_plan(section_5_2_request("de_mirage"), DEFAULT_LINEUP_HOLD_MS).unwrap();
        let timeline = RadarTimeline::from_edit_plan(&plan).unwrap();
        let cal = calibration_for("de_mirage").unwrap();
        let bounces = [[1064.0, -1250.0, 120.0, -40.0]];
        let scene = FrameScene {
            map_name: "de_mirage",
            calibration: cal,
            radar_upper: None,
            radar_lower: None,
            trajectory: &plan.capture_request.flight_samples,
            bounces: &bounces,
            throw_pos: plan.capture_request.throw_position,
            detonate_pos: Some(plan.capture_request.detonate_position),
            detonate_tick: Some(plan.capture_request.detonate_tick),
            utility: UtilityType::Smoke,
            tick_rate: plan.capture_request.tick_rate,
        };

        let mut canvas = Canvas::new(RADAR_PIP_SIZE, RADAR_PIP_SIZE).unwrap();
        render_radar_frame(&scene, &timeline, 165, &mut canvas);
        let reference = canvas.data().to_vec();

        // Check every single frame inside 165..237 rendered fresh (no caching shortcut).
        for frame in 165..237 {
            assert!(timeline.is_hold_frame(frame));
            render_radar_frame(&scene, &timeline, frame, &mut canvas);
            assert_eq!(
                canvas.data(),
                reference.as_slice(),
                "hold frame {frame} differed from hold start frame 165"
            );
        }

        // Frame just after hold advances past hold_tick.
        assert!(!timeline.is_hold_frame(237));
        assert!(timeline.source_tick_for_frame(237) >= timeline.hold_tick as f64);
    }

    #[test]
    fn release_and_detonation_land_on_exact_planned_frames() {
        // Test both exact 64-tick case and an odd detonation tick where naive
        // floating-point tick projection rounds slightly below detonate_tick.
        for detonate_tick in [1192_i64, 1300_i64] {
            let mut req = section_5_2_request("de_mirage");
            req.detonate_tick = detonate_tick;
            req.flight_samples.last_mut().unwrap()[0] = detonate_tick as f64;
            req.takes[2].end_tick = detonate_tick + 64;
            let plan = build_edit_plan(req, DEFAULT_LINEUP_HOLD_MS).unwrap();
            let timeline = RadarTimeline::from_edit_plan(&plan).unwrap();

            let rel = timeline.release_frame;
            assert!(timeline.source_tick_for_frame(rel - 1) < timeline.throw_tick as f64);
            assert_eq!(
                timeline.source_tick_for_frame(rel),
                timeline.throw_tick as f64
            );

            let det = timeline.detonate_frame;
            assert!(
                timeline.source_tick_for_frame(det - 1) < timeline.detonate_tick as f64,
                "detonate triggered early for detonate_tick={detonate_tick}"
            );
            assert_eq!(
                timeline.source_tick_for_frame(det),
                timeline.detonate_tick as f64,
                "detonate missed exact planned frame for detonate_tick={detonate_tick}"
            );
            assert!(timeline.source_tick_for_frame(det + 1) >= timeline.detonate_tick as f64);
        }
    }

    #[test]
    fn end_to_end_synthetic_ffmpeg_encode_verified_by_ffprobe() {
        let ffmpeg_candidates = [
            std::env::var_os("DEMOSTRIKE_FFMPEG").map(PathBuf::from),
            Some(encoder::default_ffmpeg_path()),
        ];
        let ffmpeg = ffmpeg_candidates
            .into_iter()
            .flatten()
            .find(|p| p.is_file() || Command::new(p).arg("-version").output().is_ok());

        let Some(ffmpeg_path) = ffmpeg else {
            panic!("ffmpeg is required for the Wave 2B end-to-end encode test");
        };
        let ffprobe_path = ffmpeg_path
            .parent()
            .map(|dir| {
                dir.join(if cfg!(windows) {
                    "ffprobe.exe"
                } else {
                    "ffprobe"
                })
            })
            .filter(|p| p.is_file())
            .unwrap_or_else(crate::media_tools::ffprobe_program);

        let mut req = section_5_2_request("de_cbble");
        // Keep test fast while exercising full pre-hold, 72-frame hold, release, and detonation.
        req.throw_tick = 1_000;
        req.detonate_tick = 1_064;
        req.flight_samples = vec![
            [1000.0, -2500.0, 1500.0, 0.0],
            [1032.0, -2000.0, 1200.0, 80.0],
            [1064.0, -1500.0, 900.0, 0.0],
        ];
        req.takes = vec![
            PlannedTake {
                camera_role: "player_pov".into(),
                start_tick: 776,
                end_tick: 1032,
            },
            PlannedTake {
                camera_role: "third_person_reference".into(),
                start_tick: 872,
                end_tick: 1032,
            },
            PlannedTake {
                camera_role: "projectile".into(),
                start_tick: 1000,
                end_tick: 1096,
            },
        ];

        let plan = build_edit_plan(req, DEFAULT_LINEUP_HOLD_MS).unwrap();
        let timeline = RadarTimeline::from_edit_plan(&plan).unwrap();
        let temp = tempfile::tempdir().unwrap();
        let out_mp4 = temp.path().join("radar_pip.mp4");

        let report = render_radar_pip(
            &plan,
            &RadarRenderConfig {
                ffmpeg_path: Some(ffmpeg_path),
                bounces: vec![[1032.0, -2000.0, 1200.0, 80.0]],
                ..RadarRenderConfig::default()
            },
            &out_mp4,
        )
        .unwrap();

        assert!(out_mp4.is_file());
        assert_eq!(report.width, 512);
        assert_eq!(report.height, 512);
        assert_eq!(report.fps, 60);
        assert_eq!(report.total_frames, timeline.total_frames as u64);

        let probe = Command::new(&ffprobe_path)
            .args([
                "-v",
                "error",
                "-select_streams",
                "v:0",
                "-count_frames",
                "-show_entries",
                "stream=codec_name,width,height,pix_fmt,r_frame_rate,color_space,color_transfer,color_primaries,color_range,nb_read_frames",
                "-of",
                "json",
            ])
            .arg(&out_mp4)
            .output()
            .expect("ffprobe executes");
        assert!(
            probe.status.success(),
            "ffprobe failed: {}",
            String::from_utf8_lossy(&probe.stderr)
        );
        let parsed: serde_json::Value = serde_json::from_slice(&probe.stdout).unwrap();
        let stream = &parsed["streams"][0];
        assert_eq!(stream["codec_name"].as_str(), Some("h264"));
        assert_eq!(stream["width"].as_u64(), Some(512));
        assert_eq!(stream["height"].as_u64(), Some(512));
        assert_eq!(stream["pix_fmt"].as_str(), Some("yuv420p"));
        assert_eq!(stream["r_frame_rate"].as_str(), Some("60/1"));
        assert_eq!(stream["color_space"].as_str(), Some("bt709"));
        assert_eq!(stream["color_transfer"].as_str(), Some("bt709"));
        assert_eq!(stream["color_primaries"].as_str(), Some("bt709"));
        assert_eq!(stream["color_range"].as_str(), Some("tv"));
        assert_eq!(
            stream["nb_read_frames"].as_str(),
            Some(timeline.total_frames.to_string().as_str())
        );
    }
}
