//! Source-bound plans for offline CS2 capture. Planning never launches a game
//! or marks media accepted. ClipStrike's capture-package v1 remains the output
//! boundary after independently reviewed recording.
use crate::db::queries;
use crate::domain::{ParserCapabilities, TrajPoint, Vec3};
use rusqlite::{Connection, OpenFlags, params};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};

pub const CAPTURE_REQUEST_VERSION_V1: u32 = 1;
pub const CAPTURE_REQUEST_VERSION: u32 = 2;

/// ADR-3: Record 8 spare ticks past each planned take end so 60 fps rounding
/// never leaves a recorded take shorter than its editorial timeline span.
pub const TAKE_END_SPARE_TICKS: i64 = 8;

/// Wave 2A: 1.75 s post-detonation tail for smokes, molotovs, and incendiaries
/// so bloom/spread is clearly visible; 1.0 s for flashes, HE, and decoys.
pub const SMOKE_MOLOTOV_EFFECT_TAIL_SECS: f64 = 1.75;
pub const DEFAULT_EFFECT_TAIL_SECS: f64 = 1.0;

pub fn is_supported_capture_request_version(version: u32) -> bool {
    matches!(
        version,
        CAPTURE_REQUEST_VERSION_V1 | CAPTURE_REQUEST_VERSION
    )
}

pub fn default_effect_tail_secs(utility_type: &str) -> f64 {
    match utility_type.trim().to_ascii_lowercase().as_str() {
        "smoke" | "molotov" | "incendiary" | "incgrenade" => SMOKE_MOLOTOV_EFFECT_TAIL_SECS,
        _ => DEFAULT_EFFECT_TAIL_SECS,
    }
}

fn default_spare_end_ticks() -> i64 {
    TAKE_END_SPARE_TICKS
}

/// Controls how the thrower's crosshair is preserved on the `player_pov` take (ADR-3 / T-13 / T-18).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CrosshairMode {
    /// Capture POV via HLAE's screen stream (`raw-pov/take0000/screen.mp4`) with
    /// the thrower's observer crosshair enabled and killfeed/telemetry/voice overlays stripped.
    #[default]
    ScreenStream,
    /// Legacy `beforeUi` stream (`dsEventClean/video.mp4`), which strips all HUD including crosshair.
    CleanBeforeUi,
    /// Capture clean `beforeUi` video and overlay a vector crosshair during FilmStrike assembly.
    Overlay,
}

/// Yaw-relative third-person camera preset for the stance reference take (Wave 2A).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ThirdPersonPreset {
    /// `-forward*135 + right*48 + up*82`, FOV 75 (default).
    #[default]
    BehindRight,
    /// `-forward*135 - right*48 + up*82`, FOV 75.
    BehindLeft,
    /// `+forward*135 + right*48 + up*82`, FOV 75 (front three-quarter stance view).
    #[serde(rename = "front_3q")]
    Front3q,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct CaptureRequestOptions {
    pub crosshair_mode: CrosshairMode,
    pub third_person_preset: ThirdPersonPreset,
    pub effect_tail_secs_override: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CaptureRequest {
    pub version: u32,
    pub demo_path: PathBuf,
    pub demo_sha256: String,
    pub demo_bytes: u64,
    /// SQLite selectors are local to this database; the hash and source facts
    /// below are required when reconciling a request against another database.
    pub match_id: i64,
    pub event_id: i64,
    pub map: String,
    pub round: i64,
    pub player_steamid64: String,
    pub utility_type: String,
    pub projectile_entity_id: i64,
    /// Raw userinfo ID confirmed at import. The CS2 spectator POV is not yet
    /// verified; recording QC must compare the actual visible player.
    pub observer_slot_candidate: i64,
    pub tick_rate: f64,
    pub throw_tick: i64,
    pub detonate_tick: i64,
    pub throw_position: Vec3,
    pub detonate_position: Vec3,
    /// Only actual projectile samples at or before detonation are included.
    /// Persisted trajectories can continue long after the visible flight.
    pub flight_samples: Vec<TrajPoint>,
    pub takes: Vec<PlannedTake>,
    /// v2: Thrower's view yaw in degrees at release (used for yaw-relative 3rd-person camera).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub throw_yaw: Option<f64>,
    /// v2: How POV preserves the thrower's crosshair (defaults to `screen_stream`).
    #[serde(default)]
    pub crosshair_mode: CrosshairMode,
    /// v2: Third-person camera preset (`behind_right`, `behind_left`, `front_3q`).
    #[serde(default)]
    pub third_person_preset: ThirdPersonPreset,
    /// v2: Post-detonation tail seconds (`1.75` for smoke/molotov/incendiary, `1.0` for others).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effect_tail_secs: Option<f64>,
    /// v2 / ADR-3: Spare ticks recorded past each planned take end (default `8`).
    #[serde(default = "default_spare_end_ticks")]
    pub spare_end_ticks: i64,
}

impl CaptureRequest {
    pub fn is_supported_version(&self) -> bool {
        is_supported_capture_request_version(self.version)
    }

    pub fn effective_effect_tail_secs(&self) -> f64 {
        self.effect_tail_secs
            .filter(|v| v.is_finite() && *v > 0.0)
            .unwrap_or_else(|| default_effect_tail_secs(&self.utility_type))
    }

    pub fn effective_spare_end_ticks(&self) -> i64 {
        self.spare_end_ticks.max(0)
    }

    /// Returns the actual HLAE stop tick for `take`, including the ADR-3 spare
    /// ticks past the planned editorial end (`take.end_tick + spare_end_ticks`).
    pub fn record_end_tick(&self, take: &PlannedTake) -> i64 {
        take.end_tick
            .saturating_add(self.effective_spare_end_ticks())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PlannedTake {
    pub camera_role: String,
    pub start_tick: i64,
    pub end_tick: i64,
}

impl PlannedTake {
    /// Returns `end_tick + TAKE_END_SPARE_TICKS` (8 spare ticks past planned end).
    pub fn record_end_tick(&self) -> i64 {
        self.end_tick.saturating_add(TAKE_END_SPARE_TICKS)
    }
}

pub(crate) fn hash_source(path: &Path) -> Result<(String, u64), String> {
    let mut file =
        File::open(path).map_err(|e| format!("cannot open source demo {}: {e}", path.display()))?;
    let mut hash = Sha256::new();
    let mut count = 0_u64;
    let mut buffer = vec![0_u8; 1024 * 1024];
    loop {
        let read = file
            .read(&mut buffer)
            .map_err(|e| format!("cannot hash source demo: {e}"))?;
        if read == 0 {
            break;
        }
        count += read as u64;
        hash.update(&buffer[..read]);
    }
    Ok((format!("{:x}", hash.finalize()), count))
}

/// Builds an immutable v2 event plan from an existing, independently imported
/// native match. The database is opened read-only and no source file is edited.
pub fn build_capture_request(database: &Path, event_id: i64) -> Result<CaptureRequest, String> {
    build_capture_request_with_options(database, event_id, CaptureRequestOptions::default())
}

pub fn build_capture_request_with_options(
    database: &Path,
    event_id: i64,
    options: CaptureRequestOptions,
) -> Result<CaptureRequest, String> {
    let conn = Connection::open_with_flags(database, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .map_err(|e| format!("cannot open match database read-only: {e}"))?;
    build_request(&conn, event_id, options, &mut HashMap::new())
}

/// All throws in a batch share a SQLite read snapshot and one source hash
/// per demo. Rechecking a multi-GB demo once per grenade stalls large queues.
pub(crate) fn build_batch_requests(
    database: &Path,
    event_ids: &[i64],
    options: CaptureRequestOptions,
) -> Result<Vec<CaptureRequest>, String> {
    let mut conn = Connection::open_with_flags(database, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .map_err(|e| format!("cannot open match database read-only: {e}"))?;
    let tx = conn.transaction().map_err(|e| e.to_string())?;
    let mut seen = HashSet::new();
    let mut hashes = HashMap::new();
    event_ids
        .iter()
        .copied()
        .filter(|id| seen.insert(*id))
        .map(|id| {
            build_request(&tx, id, options, &mut hashes).map_err(|e| format!("throw {id}: {e}"))
        })
        .collect()
}

fn build_request(
    conn: &Connection,
    event_id: i64,
    options: CaptureRequestOptions,
    hashes: &mut HashMap<PathBuf, (String, u64)>,
) -> Result<CaptureRequest, String> {
    let detail = queries::get_event_detail(conn, event_id).map_err(|e| e.to_string())?;
    if !matches!(
        detail.summary.parser_capability,
        ParserCapabilities::NativeCombatFlashV1
            | ParserCapabilities::NativeCombatFullV2
            | ParserCapabilities::NativeFullV3
            | ParserCapabilities::CsDemoAnalyzerV1
            | ParserCapabilities::GrenadeAnalysisOnlyV1
    ) {
        return Err(
            "capture planning requires a natively imported demo with source-bound throw facts"
                .into(),
        );
    }
    let (stored_hash, projectile_entity_id): (Option<String>, Option<i64>) = conn
        .query_row(
            "SELECT m.source_sha256, e.projectile_entity_id FROM utility_events e \
             JOIN matches m ON m.id=e.match_id WHERE e.id=?1",
            params![event_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .map_err(|e| format!("cannot read event provenance: {e}"))?;
    let stored_hash = stored_hash
        .filter(|hash| hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()))
        .ok_or(
            "saved match has no valid demo SHA-256; reimport from verified source before capture",
        )?;
    let projectile_entity_id =
        projectile_entity_id.ok_or("selected event has no causal projectile identity")?;
    let source = PathBuf::from(&detail.demo_path);
    let (actual_hash, demo_bytes) = match hashes.get(&source) {
        Some(identity) => identity.clone(),
        None => {
            let identity = hash_source(&source)?;
            hashes.insert(source.clone(), identity.clone());
            identity
        }
    };
    if actual_hash != stored_hash.to_ascii_lowercase() {
        return Err(
            "source demo bytes differ from the imported match; capture request was not created"
                .into(),
        );
    }
    let event = &detail.summary;
    let throw_tick = event.throw_tick;
    let detonate_tick = detail
        .detonate_tick
        .ok_or("selected throw has no decoded detonation")?;
    let detonate_position = event
        .detonate_pos
        .ok_or("selected throw has no decoded detonation position")?;
    if !(throw_tick >= 0
        && detonate_tick > throw_tick
        && detail.tick_rate.is_finite()
        && (1.0..=1024.0).contains(&detail.tick_rate))
    {
        return Err("selected event has unsupported capture timing".into());
    }
    let observer_slot_candidate = detail
        .observer_slot
        .ok_or("selected throw has no live userinfo observer candidate")?;
    if observer_slot_candidate < 0 {
        return Err("observer candidate is negative".into());
    }
    let flight_samples: Vec<_> = detail
        .trajectory
        .iter()
        .copied()
        .filter(|sample| sample[0] >= throw_tick as f64 && sample[0] <= detonate_tick as f64)
        .collect();
    if flight_samples.len() < 2
        || flight_samples
            .iter()
            .any(|sample| sample.iter().any(|v| !v.is_finite()))
        || flight_samples
            .windows(2)
            .any(|pair| pair[0][0] >= pair[1][0])
        || detonate_tick as f64 - flight_samples.last().unwrap()[0] > 16.0
    {
        return Err("selected throw lacks a complete, ordered pre-detonation flight path".into());
    }
    let pre_roll = (detail.tick_rate * 3.5).round() as i64;
    let release_tail = (detail.tick_rate * 0.5).round() as i64;
    let effect_tail_secs = options
        .effect_tail_secs_override
        .unwrap_or_else(|| default_effect_tail_secs(event.utility_type.as_str()));
    if !effect_tail_secs.is_finite() || effect_tail_secs <= 0.0 {
        return Err("effect tail must be a positive duration".into());
    }
    let effect_tail = (detail.tick_rate * effect_tail_secs).round() as i64;
    let release_end = throw_tick
        .checked_add(release_tail)
        .ok_or("release tick overflow")?;
    let effect_end = detonate_tick
        .checked_add(effect_tail)
        .ok_or("effect tail tick overflow")?;
    let takes = vec![
        PlannedTake {
            camera_role: "player_pov".into(),
            start_tick: throw_tick.saturating_sub(pre_roll).max(0),
            end_tick: release_end,
        },
        PlannedTake {
            camera_role: "projectile".into(),
            start_tick: throw_tick,
            end_tick: effect_end,
        },
        PlannedTake {
            camera_role: "third_person_reference".into(),
            start_tick: throw_tick
                .saturating_sub((detail.tick_rate * 2.0).round() as i64)
                .max(0),
            end_tick: release_end,
        },
    ];
    if takes.iter().any(|take| take.start_tick >= take.end_tick) {
        return Err("capture take has an empty tick range".into());
    }
    Ok(CaptureRequest {
        version: CAPTURE_REQUEST_VERSION,
        demo_path: source,
        demo_sha256: actual_hash,
        demo_bytes,
        match_id: event.match_id,
        event_id,
        map: event.map_name.clone(),
        round: event.round_number,
        player_steamid64: event.thrower_steamid.clone(),
        utility_type: event.utility_type.as_str().into(),
        projectile_entity_id,
        observer_slot_candidate,
        tick_rate: detail.tick_rate,
        throw_tick,
        detonate_tick,
        throw_position: event.throw_pos,
        detonate_position,
        flight_samples,
        takes,
        throw_yaw: detail.throw_yaw.filter(|v| v.is_finite()),
        crosshair_mode: options.crosshair_mode,
        third_person_preset: options.third_person_preset,
        effect_tail_secs: Some(effect_tail_secs),
        spare_end_ticks: TAKE_END_SPARE_TICKS,
    })
}

/// Refuse to overwrite an earlier request, including one that may already
/// have a producer receipt. The caller chooses a fresh local destination.
pub fn save_request_noclobber(request: &CaptureRequest, path: &Path) -> Result<(), String> {
    let bytes = serde_json::to_vec_pretty(request).map_err(|e| e.to_string())?;
    use std::io::Write;
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|e| format!("cannot create new capture request {}: {e}", path.display()))?;
    if let Err(error) = file.write_all(&bytes).and_then(|_| file.sync_all()) {
        return Err(format!(
            "could not finish capture request {}: {error}; inspect the incomplete file before retrying",
            path.display()
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analysis::{AnalyzedEvent, AnalyzedMatch, AnalyzedRound};
    use crate::db::{self, queries};
    use crate::domain::UtilityType;
    use crate::parser::raw::RawPlayer;

    #[test]
    fn v1_request_json_deserializes_cleanly_with_v2_defaults() {
        let v1_json = serde_json::json!({
            "version": 1,
            "demoPath": "fixture.dem",
            "demoSha256": "a".repeat(64),
            "demoBytes": 1024,
            "matchId": 1001,
            "eventId": 1000001,
            "map": "de_inferno",
            "round": 4,
            "playerSteamid64": "76561198000000001",
            "utilityType": "smoke",
            "projectileEntityId": 42,
            "observerSlotCandidate": 3,
            "tickRate": 64.0,
            "throwTick": 1000,
            "detonateTick": 1192,
            "throwPosition": {"x": 10.0, "y": 20.0, "z": 30.0},
            "detonatePosition": {"x": 100.0, "y": 200.0, "z": 30.0},
            "flightSamples": [[1000.0, 10.0, 20.0, 30.0], [1192.0, 100.0, 200.0, 30.0]],
            "takes": [
                {"cameraRole": "player_pov", "startTick": 776, "endTick": 1032},
                {"cameraRole": "projectile", "startTick": 1000, "endTick": 1256},
                {"cameraRole": "third_person_reference", "startTick": 872, "endTick": 1032}
            ]
        });

        let parsed: CaptureRequest = serde_json::from_value(v1_json).unwrap();
        assert_eq!(parsed.version, CAPTURE_REQUEST_VERSION_V1);
        assert!(parsed.is_supported_version());
        assert_eq!(parsed.throw_yaw, None);
        assert_eq!(parsed.crosshair_mode, CrosshairMode::ScreenStream);
        assert_eq!(parsed.third_person_preset, ThirdPersonPreset::BehindRight);
        assert_eq!(parsed.effect_tail_secs, None);
        assert_eq!(parsed.effective_effect_tail_secs(), 1.75);
        assert_eq!(parsed.spare_end_ticks, TAKE_END_SPARE_TICKS);
        assert_eq!(parsed.record_end_tick(&parsed.takes[0]), 1032 + 8);
    }

    #[test]
    fn third_person_preset_and_crosshair_mode_json_names_match_contract() {
        assert_eq!(
            serde_json::to_string(&ThirdPersonPreset::BehindRight).unwrap(),
            "\"behind_right\""
        );
        assert_eq!(
            serde_json::to_string(&ThirdPersonPreset::BehindLeft).unwrap(),
            "\"behind_left\""
        );
        assert_eq!(
            serde_json::to_string(&ThirdPersonPreset::Front3q).unwrap(),
            "\"front_3q\""
        );
        assert_eq!(
            serde_json::from_str::<ThirdPersonPreset>("\"front_3q\"").unwrap(),
            ThirdPersonPreset::Front3q
        );
        assert_eq!(
            serde_json::to_string(&CrosshairMode::ScreenStream).unwrap(),
            "\"screen_stream\""
        );
    }

    #[test]
    fn effect_tail_secs_uses_1_75s_for_smoke_molotov_incendiary_and_1_0s_for_others() {
        assert_eq!(default_effect_tail_secs("smoke"), 1.75);
        assert_eq!(default_effect_tail_secs("molotov"), 1.75);
        assert_eq!(default_effect_tail_secs("incendiary"), 1.75);
        assert_eq!(default_effect_tail_secs("SMOKE"), 1.75);
        assert_eq!(default_effect_tail_secs("flash"), 1.0);
        assert_eq!(default_effect_tail_secs("he"), 1.0);
        assert_eq!(default_effect_tail_secs("decoy"), 1.0);
    }

    #[test]
    fn build_capture_request_emits_v2_with_throw_yaw_effect_tails_and_8_spare_ticks() {
        let dir = tempfile::tempdir().unwrap();
        let demo_path = dir.path().join("synthetic.dem");
        std::fs::write(&demo_path, b"PBDEMS2\0synthetic-demo-bytes").unwrap();
        let (demo_sha256, _) = hash_source(&demo_path).unwrap();

        let db_path = dir.path().join("demostrike.sqlite");
        let mut conn = db::open(&db_path).unwrap();

        let make_event =
            |throw_tick: i64, detonate_tick: i64, utility_type: UtilityType, yaw: f64| {
                AnalyzedEvent {
                    round_number: 1,
                    utility_type,
                    thrower_steamid: "76561198000000001".into(),
                    thrower_name: "Thrower".into(),
                    thrower_team: "T".into(),
                    observer_slot: Some(2),
                    throw_tick,
                    throw_time: throw_tick as f64 / 64.0,
                    throw_pos: Vec3 {
                        x: 100.0,
                        y: 200.0,
                        z: 32.0,
                    },
                    detonate_tick: Some(detonate_tick),
                    detonate_pos: Some(Vec3 {
                        x: 400.0,
                        y: 500.0,
                        z: 32.0,
                    }),
                    land_pos: Some(Vec3 {
                        x: 400.0,
                        y: 500.0,
                        z: 32.0,
                    }),
                    trajectory: vec![
                        [throw_tick as f64, 100.0, 200.0, 32.0],
                        [(throw_tick + 64) as f64, 250.0, 350.0, 120.0],
                        [detonate_tick as f64, 400.0, 500.0, 32.0],
                    ],
                    bounces: Vec::new(),
                    blind_enemy_duration: 0.0,
                    blind_team_duration: 0.0,
                    enemies_blinded: 0,
                    enemies_flashed_facing: None,
                    teammates_blinded: 0,
                    damage_enemy: 0,
                    damage_team: 0,
                    kills: 0,
                    flash_assists: 0,
                    nearby_players: Vec::new(),
                    projectile_entity_id: Some(77),
                    blind_attribution_complete: true,
                    damage_attribution_complete: true,
                    kill_attribution_complete: true,
                    assist_attribution_complete: true,
                    throw_pitch: Some(-18.5),
                    throw_yaw: Some(yaw),
                    throw_vel_x: Some(0.0),
                    throw_vel_y: Some(0.0),
                    throw_vel_z: Some(0.0),
                    throw_is_ducking: Some(false),
                    throw_is_airborne: Some(false),
                    last_place_name: Some("Banana".into()),
                }
            };

        let analyzed = AnalyzedMatch {
            map_name: "de_inferno".into(),
            tick_rate: 64.0,
            duration_ticks: 6400,
            score_ct: 0,
            score_t: 1,
            players: vec![RawPlayer {
                steamid: "76561198000000001".into(),
                name: "Thrower".into(),
            }],
            rounds: vec![AnalyzedRound {
                round_number: 1,
                start_tick: Some(100),
                freeze_end_tick: Some(500),
                end_tick: Some(5000),
                winner: Some("T".into()),
                end_reason: None,
                team_a_side: None,
                team_b_side: None,
                team_a_score: None,
                team_b_score: None,
                team_a_economy_type: None,
                team_b_economy_type: None,
                ct_equip_value: None,
                t_equip_value: None,
            }],
            events: vec![
                make_event(1000, 1192, UtilityType::Smoke, 45.25),
                make_event(2000, 2128, UtilityType::Molotov, -120.5),
                make_event(3000, 3096, UtilityType::Flash, 15.0),
            ],
            effect_facts: Vec::new(),
            player_round_combat: Vec::new(),
            raw_combat_hurts: Vec::new(),
            raw_combat_deaths: Vec::new(),
            position_stream_available: false,
            bomb_event_stream_available: false,
            viewer_positions: Vec::new(),
            viewer_trajectories: Vec::new(),
            shots: Vec::new(),
            grenade_buys: Vec::new(),
            player_match_stats: Vec::new(),
            bomb_events: Vec::new(),
        };

        queries::insert_match_with_source_hash(
            &mut conn,
            &demo_path.to_string_lossy(),
            &analyzed,
            ParserCapabilities::NativeCombatFullV2.key(),
            Some(&demo_sha256),
            || false,
            || Ok(()),
        )
        .unwrap();

        let smoke_req = build_capture_request(&db_path, queries::MIN_NEW_EVENT_ID).unwrap();
        assert_eq!(smoke_req.version, CAPTURE_REQUEST_VERSION);
        assert_eq!(smoke_req.throw_yaw, Some(45.25));
        assert_eq!(smoke_req.crosshair_mode, CrosshairMode::ScreenStream);
        assert_eq!(
            smoke_req.third_person_preset,
            ThirdPersonPreset::BehindRight
        );
        assert_eq!(smoke_req.effect_tail_secs, Some(1.75));
        assert_eq!(smoke_req.spare_end_ticks, 8);
        let smoke_proj = smoke_req
            .takes
            .iter()
            .find(|t| t.camera_role == "projectile")
            .unwrap();
        // 1.75 s at 64 tick = 112 ticks
        assert_eq!(smoke_proj.end_tick, 1192 + 112);
        assert_eq!(smoke_req.record_end_tick(smoke_proj), 1192 + 112 + 8);

        let molly_req = build_capture_request_with_options(
            &db_path,
            queries::MIN_NEW_EVENT_ID + 1,
            CaptureRequestOptions {
                crosshair_mode: CrosshairMode::ScreenStream,
                third_person_preset: ThirdPersonPreset::Front3q,
                effect_tail_secs_override: None,
            },
        )
        .unwrap();
        assert_eq!(molly_req.effect_tail_secs, Some(1.75));
        assert_eq!(molly_req.third_person_preset, ThirdPersonPreset::Front3q);
        let molly_proj = molly_req
            .takes
            .iter()
            .find(|t| t.camera_role == "projectile")
            .unwrap();
        assert_eq!(molly_proj.end_tick, 2128 + 112);
        assert_eq!(molly_req.record_end_tick(molly_proj), 2128 + 112 + 8);

        let flash_req = build_capture_request(&db_path, queries::MIN_NEW_EVENT_ID + 2).unwrap();
        assert_eq!(flash_req.effect_tail_secs, Some(1.0));
        let flash_proj = flash_req
            .takes
            .iter()
            .find(|t| t.camera_role == "projectile")
            .unwrap();
        // 1.0 s at 64 tick = 64 ticks
        assert_eq!(flash_proj.end_tick, 3096 + 64);
        assert_eq!(flash_req.record_end_tick(flash_proj), 3096 + 64 + 8);
    }
}
