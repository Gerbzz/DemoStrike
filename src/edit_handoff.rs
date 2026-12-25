//! Offline editorial handoff for a verified CSthrowback capture request.
//! No clips, media assets, receipts, or recording claims are created here.
use crate::capture_request::{
    CaptureRequest, PlannedTake, build_capture_request, save_request_noclobber,
};
use clipstrike_core::project::{Marker, Project, Track};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

pub const EDIT_HANDOFF_VERSION_V2: u32 = 2;
pub const EDIT_HANDOFF_VERSION: u32 = 3;
pub const DEFAULT_LINEUP_HOLD_MS: i64 = 1_200;
pub const EDITOR_FRAME_RATE: u32 = 60;

pub const CAMERA_ROLES: [&str; 3] = ["player_pov", "third_person_reference", "projectile"];

pub fn frame_at_ms(ms: i64) -> Result<i64, String> {
    if ms < 0 {
        return Err("negative editor timeline time".into());
    }
    i64::try_from((i128::from(ms) * i128::from(EDITOR_FRAME_RATE) + 500) / 1_000)
        .map_err(|_| "editor frame number overflows".into())
}

pub fn ms_at_frame(frame: i64) -> Result<i64, String> {
    if frame < 0 {
        return Err("negative editor frame number".into());
    }
    i64::try_from(
        (i128::from(frame) * 1_000 + i128::from(EDITOR_FRAME_RATE / 2))
            / i128::from(EDITOR_FRAME_RATE),
    )
    .map_err(|_| "editor time overflows".into())
}

/// Computes the 60 fps media source-in frame offset from an observed HLAE
/// record-start tick (Trap T-08, PROJECT.md §5.2):
/// `round((plan_tick - observed_start_tick) * 60 / tick_rate)`.
pub fn source_frame_offset(
    plan_tick: i64,
    observed_start_tick: i64,
    tick_rate: f64,
) -> Result<i64, String> {
    if !tick_rate.is_finite() || !(1.0..=1024.0).contains(&tick_rate) {
        return Err("invalid demo tick rate for source frame offset".into());
    }
    if observed_start_tick > plan_tick {
        return Err(format!(
            "observed start tick {observed_start_tick} is after planned start tick {plan_tick}"
        ));
    }
    let delta_ticks = plan_tick
        .checked_sub(observed_start_tick)
        .ok_or("source tick delta overflow")?;
    let frames = (delta_ticks as f64 * f64::from(EDITOR_FRAME_RATE) / tick_rate).round();
    if !frames.is_finite() || frames < 0.0 || frames > i64::MAX as f64 {
        return Err("source frame offset exceeds editor range".into());
    }
    Ok(frames as i64)
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct EditMediaBindings {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pov: Option<PathBuf>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub third: Option<PathBuf>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub projectile: Option<PathBuf>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub radar_pip: Option<PathBuf>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pov_wav: Option<PathBuf>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub projectile_wav: Option<PathBuf>,
}

impl EditMediaBindings {
    pub fn is_complete(&self) -> bool {
        self.pov.is_some()
            && self.third.is_some()
            && self.projectile.is_some()
            && self.radar_pip.is_some()
            && self.pov_wav.is_some()
            && self.projectile_wav.is_some()
    }

    pub fn validate_complete(&self) -> Result<(), String> {
        let missing: Vec<&str> = [
            ("pov", self.pov.is_none()),
            ("third", self.third.is_none()),
            ("projectile", self.projectile.is_none()),
            ("radar_pip", self.radar_pip.is_none()),
            ("pov_wav", self.pov_wav.is_none()),
            ("projectile_wav", self.projectile_wav.is_none()),
        ]
        .into_iter()
        .filter_map(|(name, is_missing)| is_missing.then_some(name))
        .collect();
        if !missing.is_empty() {
            return Err(format!(
                "capture-edit-plan v3 media bindings missing: {}",
                missing.join(", ")
            ));
        }
        Ok(())
    }

    /// Returns the 6 media files in the exact §5.3 stage-01 `file.import` order:
    /// `[pov, third, projectile, radar_pip, pov_wav, projectile_wav]`.
    pub fn ordered_import_paths(&self) -> Result<[&Path; 6], String> {
        self.validate_complete()?;
        Ok([
            self.pov.as_deref().unwrap(),
            self.third.as_deref().unwrap(),
            self.projectile.as_deref().unwrap(),
            self.radar_pip.as_deref().unwrap(),
            self.pov_wav.as_deref().unwrap(),
            self.projectile_wav.as_deref().unwrap(),
        ])
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct EditPlanOptions {
    /// Explicit pause tick overriding the default 0.75 s pre-release hold (§5.2).
    /// Must fall strictly inside both the POV and third-person takes and before release.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hold_tick: Option<i64>,
    /// Per-camera-role observed record-start ticks from HLAE (`DEMOSTRIKE_OBSERVE`, Trap T-08).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub observed_start_ticks: BTreeMap<String, i64>,
    /// Optional verified media bindings for v3 assembly.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub media_bindings: Option<EditMediaBindings>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct EditSpan {
    pub kind: String,
    pub camera_role: String,
    pub source_start_tick: i64,
    pub source_end_tick: i64,
    pub timeline_start_ms: i64,
    pub timeline_end_ms: i64,
    pub timeline_start_frame: i64,
    pub timeline_end_frame: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OfflineEditPlan {
    pub version: u32,
    pub status: String,
    pub capture_request: CaptureRequest,
    pub timeline_origin_tick: i64,
    pub lineup_hold_tick: i64,
    /// v3 explicit hold tick (§5.2). Mirrors `lineup_hold_tick` for new plans;
    /// `None` when deserialized from a legacy v2 plan.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hold_tick: Option<i64>,
    pub lineup_hold_ms: i64,
    pub lineup_hold_frames: i64,
    pub throw_timeline_ms: i64,
    pub throw_timeline_frame: i64,
    pub editor_frame_rate: u32,
    pub spans: Vec<EditSpan>,
    /// v3 continuous Track V4 radar span (`0 -> total_frames`, hold pre-rendered in).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub radar_span: Option<EditSpan>,
    /// v3 per-role observed record-start ticks (Trap T-08).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub observed_start_ticks: BTreeMap<String, i64>,
    /// v3 verified media file bindings (`pov`, `third`, `projectile`, `radar_pip`, `pov_wav`, `projectile_wav`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub media_bindings: Option<EditMediaBindings>,
    pub editor_project: String,
    pub capture_request_file: String,
    pub filmcraft_project_file: Option<String>,
    pub media_state: String,
}

impl OfflineEditPlan {
    pub fn is_supported_version(&self) -> bool {
        matches!(self.version, EDIT_HANDOFF_VERSION_V2 | EDIT_HANDOFF_VERSION)
    }

    pub fn effective_hold_tick(&self) -> i64 {
        self.hold_tick.unwrap_or(self.lineup_hold_tick)
    }

    pub fn observed_start_tick_for(&self, camera_role: &str) -> Option<i64> {
        self.observed_start_ticks.get(camera_role).copied()
    }

    /// Computes the 60 fps source-in frame offset for `camera_role` using its
    /// recorded `observed_start_tick` when present, or `0` for legacy v2 plans.
    pub fn source_in_frame_for_role(&self, camera_role: &str) -> Result<i64, String> {
        let take = self
            .capture_request
            .takes
            .iter()
            .find(|take| take.camera_role == camera_role)
            .ok_or_else(|| format!("edit plan missing {camera_role} take"))?;
        match self.observed_start_tick_for(camera_role) {
            Some(observed) => {
                source_frame_offset(take.start_tick, observed, self.capture_request.tick_rate)
            }
            None => Ok(0),
        }
    }

    pub fn total_timeline_frames(&self) -> Result<i64, String> {
        self.spans
            .iter()
            .map(|span| span.timeline_end_frame)
            .max()
            .filter(|frames| *frames > 0)
            .ok_or_else(|| "edit plan has no positive timeline span".into())
    }

    pub fn detonation_timeline_frame(&self) -> Result<i64, String> {
        frame_at_ms(source_ms(
            self.timeline_origin_tick,
            self.capture_request.detonate_tick,
            self.capture_request.tick_rate,
        )?)?
        .checked_add(self.lineup_hold_frames)
        .ok_or_else(|| "detonation timeline overflow".into())
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedEditHandoff {
    pub directory: PathBuf,
    pub plan_path: PathBuf,
    pub project_path: PathBuf,
    pub request_path: PathBuf,
    pub filmcraft_project_path: Option<PathBuf>,
    pub event_id: i64,
    pub demo_sha256: String,
    pub throw_timeline_ms: i64,
    pub lineup_hold_ms: i64,
}

pub fn source_ms(origin: i64, tick: i64, rate: f64) -> Result<i64, String> {
    let value = ((tick - origin) as f64 * 1_000.0 / rate).round();
    if !value.is_finite() || value < 0.0 || value > i64::MAX as f64 {
        return Err("capture timing exceeds the editor timeline".into());
    }
    Ok(value as i64)
}

pub fn build_edit_plan(
    request: CaptureRequest,
    lineup_hold_ms: i64,
) -> Result<OfflineEditPlan, String> {
    build_edit_plan_v3(request, lineup_hold_ms, EditPlanOptions::default())
}

pub fn build_edit_plan_v3(
    request: CaptureRequest,
    lineup_hold_ms: i64,
    options: EditPlanOptions,
) -> Result<OfflineEditPlan, String> {
    if !(250..=5_000).contains(&lineup_hold_ms) {
        return Err("lineup pause must be between 250 and 5000 milliseconds".into());
    }
    if !crate::capture_request::is_supported_capture_request_version(request.version)
        || !request.tick_rate.is_finite()
        || !(1.0..=1024.0).contains(&request.tick_rate)
        || request.throw_tick < 0
        || request.detonate_tick <= request.throw_tick
        || request.demo_sha256.len() != 64
        || !request
            .demo_sha256
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit())
    {
        return Err("unsupported or incomplete source-bound capture request".into());
    }
    let roles = CAMERA_ROLES;
    if request.takes.len() != roles.len()
        || roles.iter().any(|role| {
            request
                .takes
                .iter()
                .filter(|take| take.camera_role == *role)
                .count()
                != 1
        })
    {
        return Err(
            "capture request must contain one POV, third-person, and projectile take".into(),
        );
    }
    for (role, observed_tick) in &options.observed_start_ticks {
        let Some(take) = request.takes.iter().find(|take| take.camera_role == *role) else {
            return Err(format!(
                "unknown camera role '{role}' in observedStartTicks"
            ));
        };
        if *observed_tick < 0 {
            return Err(format!(
                "negative observed start tick {observed_tick} for {role}"
            ));
        }
        source_frame_offset(take.start_tick, *observed_tick, request.tick_rate)?;
    }
    let origin = request
        .takes
        .iter()
        .map(|take| take.start_tick)
        .min()
        .unwrap();
    let pov_take = request
        .takes
        .iter()
        .find(|take| take.camera_role == "player_pov")
        .unwrap();
    let third_take = request
        .takes
        .iter()
        .find(|take| take.camera_role == "third_person_reference")
        .unwrap();
    let pre_release = (request.tick_rate * 0.75).round() as i64;
    let hold_tick = match options.hold_tick {
        Some(explicit) => {
            if explicit <= pov_take.start_tick
                || explicit >= pov_take.end_tick
                || explicit <= third_take.start_tick
                || explicit >= third_take.end_tick
                || explicit <= origin
                || explicit >= request.throw_tick
            {
                return Err(
                    "explicit hold_tick must fall inside both POV and third-person takes before release"
                        .into(),
                );
            }
            explicit
        }
        None => request
            .throw_tick
            .saturating_sub(pre_release)
            .max(third_take.start_tick),
    };
    if hold_tick <= origin || hold_tick >= request.throw_tick {
        return Err(
            "throw has no common pre-release lineup moment for synchronized cameras".into(),
        );
    }
    let hold_start = source_ms(origin, hold_tick, request.tick_rate)?;
    let hold_end = hold_start
        .checked_add(lineup_hold_ms)
        .ok_or("lineup hold overflow")?;
    let mut spans = Vec::new();
    for role in roles {
        let take: &PlannedTake = request
            .takes
            .iter()
            .find(|take| take.camera_role == role)
            .unwrap();
        if take.start_tick < 0
            || take.start_tick >= take.end_tick
            || (role != "projectile"
                && (take.start_tick >= hold_tick || take.end_tick <= request.throw_tick))
            || (role == "projectile" && take.start_tick != request.throw_tick)
        {
            return Err(format!("invalid {role} capture take range"));
        }
        let start = source_ms(origin, take.start_tick, request.tick_rate)?;
        let end = source_ms(origin, take.end_tick, request.tick_rate)?;
        if role == "projectile" {
            spans.push(EditSpan {
                kind: "play".into(),
                camera_role: role.into(),
                source_start_tick: take.start_tick,
                source_end_tick: take.end_tick,
                timeline_start_ms: start + lineup_hold_ms,
                timeline_end_ms: end + lineup_hold_ms,
                timeline_start_frame: 0,
                timeline_end_frame: 0,
            });
        } else {
            spans.push(EditSpan {
                kind: "play".into(),
                camera_role: role.into(),
                source_start_tick: take.start_tick,
                source_end_tick: hold_tick,
                timeline_start_ms: start,
                timeline_end_ms: hold_start,
                timeline_start_frame: 0,
                timeline_end_frame: 0,
            });
            spans.push(EditSpan {
                kind: "hold".into(),
                camera_role: role.into(),
                source_start_tick: hold_tick,
                source_end_tick: hold_tick,
                timeline_start_ms: hold_start,
                timeline_end_ms: hold_end,
                timeline_start_frame: 0,
                timeline_end_frame: 0,
            });
            spans.push(EditSpan {
                kind: "play".into(),
                camera_role: role.into(),
                source_start_tick: hold_tick,
                source_end_tick: take.end_tick,
                timeline_start_ms: hold_end,
                timeline_end_ms: end + lineup_hold_ms,
                timeline_start_frame: 0,
                timeline_end_frame: 0,
            });
        }
    }
    // Quantize the pause duration once, then apply that same frame offset to
    // every post-hold span and cue. Independently rounded endpoints can make
    // the displayed pause a full frame shorter or longer than requested.
    let hold_start_frame = frame_at_ms(hold_start)?;
    let lineup_hold_frames = frame_at_ms(lineup_hold_ms)?;
    let hold_end_frame = hold_start_frame
        .checked_add(lineup_hold_frames)
        .ok_or("lineup hold frame overflow")?;
    let shifted_source_frame = |tick: i64, after_hold: bool| -> Result<i64, String> {
        let source_frame = frame_at_ms(source_ms(origin, tick, request.tick_rate)?)?;
        source_frame
            .checked_add(if after_hold { lineup_hold_frames } else { 0 })
            .ok_or_else(|| "editor frame number overflows".into())
    };
    for span in &mut spans {
        if span.kind == "hold" {
            span.timeline_start_frame = hold_start_frame;
            span.timeline_end_frame = hold_end_frame;
        } else {
            let after_hold =
                span.camera_role == "projectile" || span.source_start_tick >= hold_tick;
            span.timeline_start_frame = shifted_source_frame(span.source_start_tick, after_hold)?;
            span.timeline_end_frame = shifted_source_frame(span.source_end_tick, after_hold)?;
        }
        if span.timeline_end_frame <= span.timeline_start_frame {
            return Err(format!(
                "{} {} span is shorter than one editor frame",
                span.camera_role, span.kind
            ));
        }
        span.timeline_start_ms = ms_at_frame(span.timeline_start_frame)?;
        span.timeline_end_ms = ms_at_frame(span.timeline_end_frame)?;
    }
    let total_frames = spans
        .iter()
        .map(|span| span.timeline_end_frame)
        .max()
        .ok_or("edit plan has no spans")?;
    let max_source_end_tick = request
        .takes
        .iter()
        .map(|take| take.end_tick)
        .max()
        .unwrap();
    let radar_span = Some(EditSpan {
        kind: "radar_continuous".into(),
        camera_role: "radar_pip".into(),
        source_start_tick: origin,
        source_end_tick: max_source_end_tick,
        timeline_start_ms: 0,
        timeline_end_ms: ms_at_frame(total_frames)?,
        timeline_start_frame: 0,
        timeline_end_frame: total_frames,
    });
    let throw_timeline_frame = shifted_source_frame(request.throw_tick, true)?;
    let throw_timeline_ms = ms_at_frame(throw_timeline_frame)?;
    let has_complete_media = options
        .media_bindings
        .as_ref()
        .is_some_and(EditMediaBindings::is_complete);
    Ok(OfflineEditPlan {
        version: EDIT_HANDOFF_VERSION,
        status: if has_complete_media {
            "media_bound".into()
        } else {
            "planning_only".into()
        },
        capture_request: request,
        timeline_origin_tick: origin,
        lineup_hold_tick: hold_tick,
        hold_tick: Some(hold_tick),
        lineup_hold_ms,
        lineup_hold_frames,
        throw_timeline_ms,
        throw_timeline_frame,
        editor_frame_rate: EDITOR_FRAME_RATE,
        spans,
        radar_span,
        observed_start_ticks: options.observed_start_ticks,
        media_bindings: options.media_bindings,
        editor_project: "ClipStrike .cstrike with empty editorial lanes and editable cue markers"
            .into(),
        capture_request_file: "capture-request.json".into(),
        filmcraft_project_file: cfg!(feature = "offline-filmcraft")
            .then(|| "offline-edit.fcproj".into()),
        media_state: if has_complete_media {
            "bound to verified capture media".into()
        } else {
            "unrecorded; no accepted capture package, clip, or audio".into()
        },
    })
}

pub fn build_from_library(
    database: &Path,
    event_id: i64,
    lineup_hold_ms: i64,
) -> Result<OfflineEditPlan, String> {
    build_from_library_v3(
        database,
        event_id,
        lineup_hold_ms,
        EditPlanOptions::default(),
    )
}

pub fn build_from_library_v3(
    database: &Path,
    event_id: i64,
    lineup_hold_ms: i64,
    options: EditPlanOptions,
) -> Result<OfflineEditPlan, String> {
    build_edit_plan_v3(
        build_capture_request(database, event_id)?,
        lineup_hold_ms,
        options,
    )
}

/// A real ClipStrike project: its native schema, empty named tracks, and
/// editable markers. The sidecar holds exact source ticks and synchronized
/// editorial spans until reviewed media can be imported through capture_project.
pub fn clipstrike_project(plan: &OfflineEditPlan) -> Project {
    let request = &plan.capture_request;
    let mut project = Project::new(
        &format!(
            "{} round {} {} offline plan",
            request.map, request.round, request.utility_type
        ),
        1920,
        1080,
        60.0,
    );
    project.tracks = vec![
        Track::new(1, "Main view - player POV (unrecorded)"),
        Track::new(2, "Third person reference (unrecorded)"),
        Track::new(3, "Projectile path (unrecorded)"),
    ];
    let hold = plan
        .spans
        .iter()
        .find(|span| span.camera_role == "player_pov" && span.kind == "hold")
        .unwrap();
    let hold_start = hold.timeline_start_ms;
    let detonate_frame = frame_at_ms(
        source_ms(
            plan.timeline_origin_tick,
            request.detonate_tick,
            request.tick_rate,
        )
        .unwrap(),
    )
    .unwrap()
        + plan.lineup_hold_frames;
    let detonate_ms = ms_at_frame(detonate_frame).unwrap();
    let cues = [
        (hold_start, "Lineup pause begins - both cameras"),
        (hold.timeline_end_ms, "Lineup pause ends - both cameras"),
        (plan.throw_timeline_ms, "Grenade release - synchronized"),
        (detonate_ms, "Detonation"),
    ];
    project.markers = cues
        .into_iter()
        .enumerate()
        .map(|(index, (time_ms, label))| Marker {
            id: index + 1,
            time_ms,
            label: label.into(),
            color: [244, 180, 79, 255],
        })
        .collect();
    project
}

#[cfg(feature = "offline-filmcraft")]
pub fn filmcraft_project_bytes(plan: &OfflineEditPlan) -> Result<Vec<u8>, String> {
    use filmcraft_project::{
        ItemKind, Label, Marker as FilmcraftMarker, MarkerId, MarkerKind,
        Project as FilmcraftProject, ProjectView, SequenceSettings, SequenceView,
    };
    use filmcraft_time::{FrameRate, Tick};

    let request = &plan.capture_request;
    let mut project = FilmcraftProject::new(&format!(
        "{} round {} {} offline plan",
        request.map, request.round, request.utility_type
    ));
    project.notes = format!(
        "Unrecorded editorial plan. No approved media or capture receipt. Source SHA-256: {}. \
         Exact camera tick ranges and synchronized lineup hold: capture-edit-plan.json. \
         CSthrowback source request: capture-request.json.",
        request.demo_sha256
    );
    let settings = SequenceSettings {
        frame_rate: FrameRate::FPS_60,
        preset: "HD 1080p 60".into(),
        ..SequenceSettings::default()
    };
    let id = project.new_sequence("Verified throw - editorial cues", settings, 3, 0, None);
    let marker_ids: Vec<_> = (0..4).map(|_| MarkerId(project.alloc_id())).collect();
    let item = project
        .items
        .get_mut(&id)
        .ok_or("FilmCraft sequence was not created")?;
    let ItemKind::Sequence(sequence) = &mut item.kind else {
        return Err("FilmCraft sequence has an unexpected item kind".into());
    };
    let sequence = std::sync::Arc::make_mut(sequence);
    for (track, name) in sequence.video_tracks.iter_mut().zip([
        "Main view - player POV (unrecorded)",
        "Third person reference (unrecorded)",
        "Projectile path (unrecorded)",
    ]) {
        track.name = name.into();
    }
    let hold = plan
        .spans
        .iter()
        .find(|span| span.camera_role == "player_pov" && span.kind == "hold")
        .ok_or("editor plan has no shared lineup hold")?;
    let detonate_frame = frame_at_ms(source_ms(
        plan.timeline_origin_tick,
        request.detonate_tick,
        request.tick_rate,
    )?)?
    .checked_add(plan.lineup_hold_frames)
    .ok_or("detonation timeline overflow")?;
    let detonate_ms = ms_at_frame(detonate_frame)?;
    for ((frame, name), marker_id) in [
        (
            hold.timeline_start_frame,
            "Lineup pause begins - both cameras",
        ),
        (hold.timeline_end_frame, "Lineup pause ends - both cameras"),
        (plan.throw_timeline_frame, "Grenade release - synchronized"),
        (detonate_frame, "Detonation"),
    ]
    .into_iter()
    .zip(marker_ids)
    {
        sequence.markers.push(FilmcraftMarker {
            id: marker_id,
            start: FrameRate::FPS_60.tick_of(frame),
            duration: Tick::ZERO,
            name: name.into(),
            comment: "Planning cue only; no recorded media".into(),
            kind: MarkerKind::Comment,
            color: Label::Mango,
        });
    }
    // An empty sequence normally fits a one-second ruler and hides planning
    // cues several seconds later. Persist a usable initial view without adding
    // fake media to the handoff.
    let cue_end_ms = detonate_ms.max(plan.throw_timeline_ms);
    let cue_pps = (560.0 / (cue_end_ms as f64 / 1_000.0 + 0.75)).clamp(28.0, 100.0);
    let mut view = ProjectView {
        open_sequences: vec![id],
        active_sequence: Some(id),
        ..ProjectView::default()
    };
    view.sequences.insert(
        id,
        SequenceView {
            pps: cue_pps,
            scroll: 0.0,
            v_scroll: 0.0,
            a_scroll: 0.0,
            video_track_h: 52.0,
            audio_track_h: 36.0,
        },
    );
    let bytes = filmcraft_format::encode_with_view(&project, Some(&view), true);
    filmcraft_format::decode(&bytes)
        .map_err(|error| format!("FilmCraft project validation failed: {error}"))?;
    Ok(bytes)
}

fn write_new(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|error| format!("cannot create {}: {error}", path.display()))?;
    file.write_all(bytes)
        .and_then(|_| file.sync_all())
        .map_err(|error| format!("cannot finish {}: {error}", path.display()))
}

/// The manifest is written last, so its presence signals that both files were
/// completed. Any failed, partial folder remains visible for manual review.
pub fn save_handoff_noclobber(
    plan: &OfflineEditPlan,
    directory: &Path,
) -> Result<SavedEditHandoff, String> {
    fs::create_dir(directory).map_err(|error| {
        format!(
            "cannot create new handoff folder {}: {error}",
            directory.display()
        )
    })?;
    let project_path = directory.join("offline-edit.cstrike");
    #[cfg(feature = "offline-filmcraft")]
    let filmcraft_project_path = Some(directory.join("offline-edit.fcproj"));
    #[cfg(not(feature = "offline-filmcraft"))]
    let filmcraft_project_path: Option<PathBuf> = None;
    let request_path = directory.join("capture-request.json");
    let plan_path = directory.join("capture-edit-plan.json");
    let project = clipstrike_project(plan);
    write_new(
        &project_path,
        &project.to_json_bytes().map_err(|error| error.to_string())?,
    )?;
    #[cfg(feature = "offline-filmcraft")]
    write_new(
        filmcraft_project_path.as_ref().unwrap(),
        &filmcraft_project_bytes(plan)?,
    )?;
    save_request_noclobber(&plan.capture_request, &request_path)?;
    let bytes = serde_json::to_vec_pretty(plan).map_err(|error| error.to_string())?;
    write_new(&plan_path, &bytes)?;
    Ok(SavedEditHandoff {
        directory: directory.to_path_buf(),
        plan_path,
        project_path,
        request_path,
        filmcraft_project_path,
        event_id: plan.capture_request.event_id,
        demo_sha256: plan.capture_request.demo_sha256.clone(),
        throw_timeline_ms: plan.throw_timeline_ms,
        lineup_hold_ms: plan.lineup_hold_ms,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::Vec3;
    use std::path::PathBuf;

    fn request() -> CaptureRequest {
        CaptureRequest {
            version: 1,
            demo_path: PathBuf::from("public.dem"),
            demo_sha256: "a".repeat(64),
            demo_bytes: 60_601_900,
            match_id: 1,
            event_id: 9,
            map: "de_mirage".into(),
            round: 2,
            player_steamid64: "76561198000000001".into(),
            utility_type: "smoke".into(),
            projectile_entity_id: 51,
            observer_slot_candidate: 3,
            tick_rate: 64.0,
            throw_tick: 1_000,
            detonate_tick: 1_300,
            throw_position: Vec3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            detonate_position: Vec3 {
                x: 1.0,
                y: 1.0,
                z: 1.0,
            },
            flight_samples: vec![[1000.0, 1.0, 2.0, 3.0], [1300.0, 4.0, 5.0, 6.0]],
            takes: vec![
                PlannedTake {
                    camera_role: "player_pov".into(),
                    start_tick: 776,
                    end_tick: 1032,
                },
                PlannedTake {
                    camera_role: "projectile".into(),
                    start_tick: 1000,
                    end_tick: 1364,
                },
                PlannedTake {
                    camera_role: "third_person_reference".into(),
                    start_tick: 872,
                    end_tick: 1032,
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
    fn two_views_share_one_lineup_pause_and_release_time() {
        let plan = build_edit_plan(request(), DEFAULT_LINEUP_HOLD_MS).unwrap();
        assert_eq!(plan.lineup_hold_tick, 952);
        assert_eq!(plan.throw_timeline_ms, 4700);
        assert_eq!(plan.editor_frame_rate, 60);
        assert_eq!(plan.lineup_hold_frames, 72);
        assert_eq!(plan.throw_timeline_frame, 282);
        let pov: Vec<_> = plan
            .spans
            .iter()
            .filter(|span| span.camera_role == "player_pov")
            .collect();
        let third: Vec<_> = plan
            .spans
            .iter()
            .filter(|span| span.camera_role == "third_person_reference")
            .collect();
        assert_eq!(
            (pov[1].timeline_start_ms, pov[1].timeline_end_ms),
            (third[1].timeline_start_ms, third[1].timeline_end_ms)
        );
        assert_eq!(
            (pov[1].timeline_start_frame, pov[1].timeline_end_frame),
            (third[1].timeline_start_frame, third[1].timeline_end_frame)
        );
        assert_eq!(pov[2].timeline_end_ms, third[2].timeline_end_ms);
        assert_eq!(
            plan.spans.last().unwrap().timeline_start_ms,
            plan.throw_timeline_ms
        );
    }

    #[test]
    fn changing_lineup_pause_moves_all_three_release_cues_together() {
        let standard = build_edit_plan(request(), DEFAULT_LINEUP_HOLD_MS).unwrap();
        let longer = build_edit_plan(request(), 2_000).unwrap();
        assert_eq!(longer.throw_timeline_ms - standard.throw_timeline_ms, 800);
        for role in ["player_pov", "third_person_reference", "projectile"] {
            let end = |plan: &OfflineEditPlan| {
                plan.spans
                    .iter()
                    .filter(|span| span.camera_role == role)
                    .last()
                    .unwrap()
                    .timeline_end_ms
            };
            assert_eq!(end(&longer) - end(&standard), 800);
        }
        assert!(
            build_edit_plan(request(), 0)
                .unwrap_err()
                .contains("lineup pause")
        );
    }

    #[test]
    fn lineup_pause_rounds_duration_once_and_keeps_release_synchronized() {
        let mut capture = request();
        capture.takes[0].start_tick = 800;
        let plan = build_edit_plan(capture, 259).unwrap();
        assert_eq!(
            source_ms(plan.timeline_origin_tick, plan.lineup_hold_tick, 64.0).unwrap(),
            2375
        );
        assert_eq!(plan.lineup_hold_frames, 16);
        let pov: Vec<_> = plan
            .spans
            .iter()
            .filter(|span| span.camera_role == "player_pov")
            .collect();
        let third: Vec<_> = plan
            .spans
            .iter()
            .filter(|span| span.camera_role == "third_person_reference")
            .collect();
        let projectile = plan
            .spans
            .iter()
            .find(|span| span.camera_role == "projectile")
            .unwrap();
        for view in [pov, third] {
            assert_eq!(view[1].timeline_start_frame, 143);
            assert_eq!(
                view[1].timeline_end_frame - view[1].timeline_start_frame,
                16
            );
            assert_eq!(view[1].timeline_end_frame, view[2].timeline_start_frame);
            assert_eq!(view[2].timeline_start_ms, view[1].timeline_end_ms);
        }
        assert_eq!(projectile.timeline_start_frame, plan.throw_timeline_frame);
        assert_eq!(projectile.timeline_start_ms, plan.throw_timeline_ms);
        assert!((i64::from(plan.lineup_hold_frames) * 1_000 - 259 * 60).abs() <= 500);
        let detonate_frame = frame_at_ms(
            source_ms(
                plan.timeline_origin_tick,
                plan.capture_request.detonate_tick,
                64.0,
            )
            .unwrap(),
        )
        .unwrap()
            + plan.lineup_hold_frames;
        let clipstrike = clipstrike_project(&plan);
        assert_eq!(
            clipstrike.markers[3].time_ms,
            ms_at_frame(detonate_frame).unwrap()
        );
        #[cfg(feature = "offline-filmcraft")]
        {
            let filmcraft = filmcraft_project_bytes(&plan).unwrap();
            let loaded = filmcraft_format::decode(&filmcraft).unwrap();
            let sequence = loaded.project.items.values().next().unwrap();
            let filmcraft_project::ItemKind::Sequence(sequence) = &sequence.kind else {
                panic!("FilmCraft handoff is not a sequence");
            };
            assert_eq!(
                sequence.markers[3].start,
                filmcraft_time::FrameRate::FPS_60.tick_of(detonate_frame)
            );
        }
    }

    #[test]
    fn native_clipstrike_project_reopens_without_pretend_media() {
        let plan = build_edit_plan(request(), DEFAULT_LINEUP_HOLD_MS).unwrap();
        let directory = tempfile::tempdir().unwrap();
        let destination = directory.path().join("handoff");
        let saved = save_handoff_noclobber(&plan, &destination).unwrap();
        let reopened = Project::load(&saved.project_path).unwrap();
        assert_eq!(reopened.tracks.len(), 3);
        assert!(
            reopened.assets.is_empty()
                && reopened.clips.is_empty()
                && reopened.capture_sources.is_empty()
        );
        assert_eq!(reopened.markers[2].time_ms, plan.throw_timeline_ms);
        assert_eq!(
            save_handoff_noclobber(&plan, &destination)
                .unwrap_err()
                .contains("cannot create"),
            true
        );
        let loaded: OfflineEditPlan =
            serde_json::from_slice(&fs::read(saved.plan_path).unwrap()).unwrap();
        let request: CaptureRequest =
            serde_json::from_slice(&fs::read(saved.request_path).unwrap()).unwrap();
        assert_eq!(request.event_id, plan.capture_request.event_id);
        #[cfg(feature = "offline-filmcraft")]
        {
            let filmcraft = fs::read(saved.filmcraft_project_path.unwrap()).unwrap();
            let loaded = filmcraft_format::decode(&filmcraft).unwrap();
            assert_eq!(loaded.project.items.len(), 1);
            assert!(loaded.project.notes.contains("Unrecorded editorial plan"));
            let sequence = loaded.project.items.values().next().unwrap();
            let filmcraft_project::ItemKind::Sequence(sequence) = &sequence.kind else {
                panic!("FilmCraft handoff is not a sequence");
            };
            assert_eq!(sequence.video_tracks.len(), 3);
            assert!(
                sequence
                    .video_tracks
                    .iter()
                    .all(|track| track.items.is_empty())
            );
            assert_eq!(sequence.markers.len(), 4);
        }
        assert_eq!(
            loaded.capture_request.demo_sha256,
            plan.capture_request.demo_sha256
        );
    }

    #[test]
    fn v3_edit_plan_supports_explicit_hold_tick_observed_offsets_media_and_radar_span() {
        let mut observed = BTreeMap::new();
        observed.insert("player_pov".into(), 773);
        observed.insert("third_person_reference".into(), 869);
        observed.insert("projectile".into(), 997);

        let bindings = EditMediaBindings {
            pov: Some(PathBuf::from("job/pov.mp4")),
            third: Some(PathBuf::from("job/third.mp4")),
            projectile: Some(PathBuf::from("job/projectile.mp4")),
            radar_pip: Some(PathBuf::from("job/radar_pip.mp4")),
            pov_wav: Some(PathBuf::from("job/pov.wav")),
            projectile_wav: Some(PathBuf::from("job/projectile.wav")),
        };

        let plan = build_edit_plan_v3(
            request(),
            DEFAULT_LINEUP_HOLD_MS,
            EditPlanOptions {
                hold_tick: Some(920),
                observed_start_ticks: observed,
                media_bindings: Some(bindings.clone()),
            },
        )
        .unwrap();

        assert_eq!(plan.version, EDIT_HANDOFF_VERSION);
        assert_eq!(plan.status, "media_bound");
        assert_eq!(plan.hold_tick, Some(920));
        assert_eq!(plan.lineup_hold_tick, 920);
        assert_eq!(plan.effective_hold_tick(), 920);
        assert_eq!(plan.source_in_frame_for_role("player_pov").unwrap(), 3);
        assert_eq!(
            plan.source_in_frame_for_role("third_person_reference")
                .unwrap(),
            3
        );
        assert_eq!(plan.source_in_frame_for_role("projectile").unwrap(), 3);
        assert_eq!(plan.media_bindings.as_ref(), Some(&bindings));

        let radar = plan.radar_span.as_ref().expect("v3 plan has radar_span");
        assert_eq!(radar.camera_role, "radar_pip");
        assert_eq!(radar.kind, "radar_continuous");
        assert_eq!(radar.timeline_start_frame, 0);
        assert_eq!(
            radar.timeline_end_frame,
            plan.total_timeline_frames().unwrap()
        );

        let invalid_hold = build_edit_plan_v3(
            request(),
            DEFAULT_LINEUP_HOLD_MS,
            EditPlanOptions {
                hold_tick: Some(872),
                ..EditPlanOptions::default()
            },
        );
        assert!(invalid_hold.is_err());

        let mut bad_observed = BTreeMap::new();
        bad_observed.insert("player_pov".into(), 780);
        let invalid_observed = build_edit_plan_v3(
            request(),
            DEFAULT_LINEUP_HOLD_MS,
            EditPlanOptions {
                observed_start_ticks: bad_observed,
                ..EditPlanOptions::default()
            },
        );
        assert!(invalid_observed.is_err());
    }

    #[test]
    fn v2_edit_plan_json_remains_backward_compatible() {
        let v3 = build_edit_plan(request(), DEFAULT_LINEUP_HOLD_MS).unwrap();
        let mut value = serde_json::to_value(&v3).unwrap();
        let obj = value.as_object_mut().unwrap();
        obj.insert("version".into(), serde_json::json!(EDIT_HANDOFF_VERSION_V2));
        obj.remove("holdTick");
        obj.remove("radarSpan");
        obj.remove("observedStartTicks");
        obj.remove("mediaBindings");

        let parsed: OfflineEditPlan = serde_json::from_value(value).unwrap();
        assert_eq!(parsed.version, EDIT_HANDOFF_VERSION_V2);
        assert!(parsed.is_supported_version());
        assert_eq!(parsed.hold_tick, None);
        assert_eq!(parsed.effective_hold_tick(), parsed.lineup_hold_tick);
        assert!(parsed.observed_start_ticks.is_empty());
        assert_eq!(parsed.media_bindings, None);
        assert_eq!(parsed.radar_span, None);
        assert_eq!(parsed.source_in_frame_for_role("player_pov").unwrap(), 0);
    }
}
