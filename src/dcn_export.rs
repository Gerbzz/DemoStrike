//! DailyCsNades website catalog handoff and Path B frozen-baseline merge
//! (`PROJECT.md` ADR-6, Wave 6, Traps T-04, T-11, T-21, T-22, T-61).
//!
//! Produces the exact artifacts consumed by `build-catalog.mjs` and can also
//! produce a validated Path B merged `public/catalog/catalog.json` directly:
//! - Dated `VACUUM INTO` clean SQLite snapshot (never exports live WAL DB)
//! - Canonical `file_name` normalization (`<teamA>-vs-<teamB>-m<N>-<map>.dem`)
//! - `capture-manifest*.json` and 10-player `callout-audit-*.json`
//! - `longform-project.json` readback integration with `<= 0.05 s` gate
//! - Path B frozen-baseline `catalog.json` merge preserving every published
//!   match (18), event (7,310, IDs 1..7310), and guide (35) untouched while
//!   appending new DemoStrike records (`matches >= 1001`, `events >= 1_000_001`)
//! - Preflight publish gates: radar bounds, blocked brand terms, zero local
//!   path leaks, timeline reconciliation, and `de_cbble` map-pool support.

use crate::callouts::{
    AuditGenerationOptions, CalloutAudit, CalloutOverride, MapPlaceIndex, audit_relative_path,
    callout_id, extract_map_places, extract_map_places_from_cs2, generate_match_callout_audit,
    persist_resolved_callouts_to_db, short_map_slug, slugify_place,
};
use crate::db::{
    backup_database,
    queries::{MIN_NEW_EVENT_ID, MIN_NEW_MATCH_ID},
};
use crate::domain::Vec3;
use crate::error::{AppError, AppResult};
use crate::film_assembler::{LONGFORM_DURATION_GATE_SECONDS, LongformProject};
use crate::filmstrike_locator::sha256_file;
use crate::replay2d::maps::{RADAR_SIZE, all_calibrated_maps, calibration_for, world_to_radar};
use rusqlite::{Connection, OpenFlags, params};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

/// Internal terms that must never reach any website-facing catalog output
/// (ADR-6, `sources.mjs::BLOCKED_BRAND_TERMS`).
pub const BLOCKED_BRAND_TERMS: &[&str] =
    &["gerbzz", "csthrowback", "original gerbzz identity graphic"];

/// DemoStrike strict duration reconciliation gate between final MP4 and edited
/// timeline (`<= 0.05 s`, `PROJECT.md` §1 & §5.6).
pub const DCN_TIMELINE_GATE_SECONDS: f64 = LONGFORM_DURATION_GATE_SECONDS;

/// Website `build-catalog.mjs` duration reconciliation gate (`<= 0.5 s`).
pub const WEBSITE_TIMELINE_GATE_SECONDS: f64 = 0.5;

/// Schema identifiers for emitted handoff artifacts.
pub const CAPTURE_MANIFEST_SCHEMA: &str = "daily-cs-nades-capture-manifest";
pub const HANDOFF_RECEIPT_SCHEMA: &str = "demostrike-dcn-handoff-receipt";

/// Corrected `de_cbble` overview transform constants (Trap T-04).
pub const DE_CBBLE_POS_X: f64 = -3615.0;
pub const DE_CBBLE_POS_Y: f64 = 2712.0;
pub const DE_CBBLE_SCALE: f64 = 4.724792;

// ---------------------------------------------------------------------------
// Shared map pool (`de_cbble` included, backed by `replay2d::maps`)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DcnMapTransform {
    pub pos_x: f64,
    pub pos_y: f64,
    pub scale: f64,
    pub size: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DcnRadarLayer {
    pub id: String,
    pub label: String,
    pub image: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub altitude_min: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub altitude_max: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DcnCatalogMap {
    pub id: String,
    pub display_name: String,
    pub radar_image: String,
    pub radar_layers: Vec<DcnRadarLayer>,
    pub competitive_status: String,
    pub transform: DcnMapTransform,
}

fn map_display_and_status(map_id: &str) -> (&'static str, &'static str) {
    match map_id {
        "de_ancient" => ("Ancient", "active"),
        "de_anubis" => ("Anubis", "active"),
        "de_cache" => ("Cache", "active"),
        "de_cbble" => ("Cobblestone", "other"),
        "de_dust2" => ("Dust II", "active"),
        "de_inferno" => ("Inferno", "active"),
        "de_mirage" => ("Mirage", "active"),
        "de_nuke" => ("Nuke", "active"),
        "de_overpass" => ("Overpass", "recent"),
        "de_train" => ("Train", "recent"),
        "de_vertigo" => ("Vertigo", "recent"),
        _ => ("Unknown", "other"),
    }
}

/// Returns the complete DailyCsNades map pool (all 10 website maps plus
/// `de_cbble` with the corrected CS2 transform from `replay2d::maps`, Trap T-04).
pub fn dcn_map_pool() -> Vec<DcnCatalogMap> {
    all_calibrated_maps()
        .iter()
        .map(|(id, cal)| {
            let (display_name, status) = map_display_and_status(id);
            let radar_layers = match (cal.threshold_z, cal.lower_radar_name) {
                (Some(z_split), Some(lower)) => vec![
                    DcnRadarLayer {
                        id: "default".to_string(),
                        label: "Upper".to_string(),
                        image: format!("/radars/{id}.png"),
                        altitude_min: Some(z_split),
                        altitude_max: None,
                    },
                    DcnRadarLayer {
                        id: "lower".to_string(),
                        label: "Lower".to_string(),
                        image: format!("/radars/{lower}.png"),
                        altitude_min: None,
                        altitude_max: Some(z_split),
                    },
                ],
                _ => vec![DcnRadarLayer {
                    id: "default".to_string(),
                    label: "Main".to_string(),
                    image: format!("/radars/{id}.png"),
                    altitude_min: None,
                    altitude_max: None,
                }],
            };

            DcnCatalogMap {
                id: (*id).to_string(),
                display_name: display_name.to_string(),
                radar_image: format!("/radars/{id}.png"),
                radar_layers,
                competitive_status: status.to_string(),
                transform: DcnMapTransform {
                    pos_x: cal.pos_x,
                    pos_y: cal.pos_y,
                    scale: cal.scale,
                    size: RADAR_SIZE as u32,
                },
            }
        })
        .collect()
}

/// Returns the `de_cbble` map-pool entry using the shared CS2 transform.
pub fn de_cbble_map_pool_entry() -> DcnCatalogMap {
    dcn_map_pool()
        .into_iter()
        .find(|m| m.id == "de_cbble")
        .expect("de_cbble exists in shared replay2d::maps calibrations")
}

// ---------------------------------------------------------------------------
// Canonical `file_name` normalization (ADR-6, Trap T-22)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ParsedCanonicalMatchName {
    pub slug: String,
    pub series_slug: String,
    pub team_a_slug: String,
    pub team_b_slug: String,
    pub map_order: u32,
    pub short_map: String,
}

/// Formats the canonical demo filename required by `build-catalog.mjs`
/// (`<teamA>-vs-<teamB>-m<mapOrder>-<shortMap>.dem`, Trap T-22).
///
/// The snapshot database stores this canonical `file_name`; the original `.dem`
/// file on disk is never renamed.
pub fn canonical_demo_file_name(
    team_a: &str,
    team_b: &str,
    map_order: u32,
    map_name: &str,
) -> AppResult<String> {
    let a = slugify_place(team_a);
    let b = slugify_place(team_b);
    let short_map = short_map_slug(map_name);
    if a.is_empty() || b.is_empty() {
        return Err(AppError::Invalid(
            "canonical demo filename requires non-empty team_a and team_b names".into(),
        ));
    }
    if map_order == 0 {
        return Err(AppError::Invalid(
            "canonical demo filename requires map_order >= 1".into(),
        ));
    }
    if short_map.is_empty() {
        return Err(AppError::Invalid(format!(
            "canonical demo filename requires a valid map name, got '{map_name}'"
        )));
    }
    Ok(format!("{a}-vs-{b}-m{map_order}-{short_map}.dem"))
}

/// Parses a canonical filename `<teamA>-vs-<teamB>-m<N>-<map>.dem` using the
/// same structure as `build-catalog.mjs::parseMatchFile`.
pub fn parse_canonical_file_name(file_name: &str) -> Option<ParsedCanonicalMatchName> {
    let trimmed = file_name.trim();
    let base = trimmed
        .strip_suffix(".dem")
        .or_else(|| trimmed.strip_suffix(".DEM"))
        .unwrap_or(trimmed);
    let lower = base.to_ascii_lowercase();
    let (team_a, after_vs) = lower.split_once("-vs-")?;
    if team_a.is_empty() {
        return None;
    }

    // Locate the `-m<digits>-` marker separating team_b from short_map.
    let mut split_pos = None;
    let bytes = after_vs.as_bytes();
    let mut i = 0usize;
    while i + 3 < bytes.len() {
        if bytes[i] == b'-' && bytes[i + 1] == b'm' && bytes[i + 2].is_ascii_digit() {
            let mut j = i + 2;
            while j < bytes.len() && bytes[j].is_ascii_digit() {
                j += 1;
            }
            if j < bytes.len() && bytes[j] == b'-' && j + 1 < bytes.len() {
                split_pos = Some((i, j));
                break;
            }
        }
        i += 1;
    }

    let (m_start, m_end) = split_pos?;
    let team_b = &after_vs[..m_start];
    let order_str = &after_vs[m_start + 2..m_end];
    let short_map = &after_vs[m_end + 1..];
    if team_b.is_empty() || short_map.is_empty() {
        return None;
    }
    let map_order: u32 = order_str.parse().ok()?;
    if map_order == 0 {
        return None;
    }

    Some(ParsedCanonicalMatchName {
        slug: lower.clone(),
        series_slug: format!("{team_a}-vs-{team_b}"),
        team_a_slug: team_a.to_string(),
        team_b_slug: team_b.to_string(),
        map_order,
        short_map: short_map.to_string(),
    })
}

pub fn series_slug_from_file_name(file_name: &str) -> Option<String> {
    parse_canonical_file_name(file_name).map(|parsed| parsed.series_slug)
}

pub fn is_canonical_demo_file_name(file_name: &str) -> bool {
    parse_canonical_file_name(file_name).is_some()
}

/// Normalizes a map identifier (`inferno` -> `de_inferno`, `de_cbble` -> `de_cbble`).
pub fn normalize_map_id(raw: &str) -> String {
    let clean: String = raw
        .trim()
        .to_ascii_lowercase()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    if clean.starts_with("de_") || clean.starts_with("cs_") || clean.starts_with("ar_") {
        clean
    } else {
        format!("de_{clean}")
    }
}

// ---------------------------------------------------------------------------
// Dated `VACUUM INTO` clean SQLite snapshot (ADR-6, Trap T-61)
// ---------------------------------------------------------------------------

/// Creates a dated, WAL-free SQLite export snapshot via `VACUUM INTO`, verifies
/// `PRAGMA quick_check`, normalizes `matches.file_name` (and neutralizes local
/// `matches.file_path`) inside the snapshot only, and never mutates the live DB.
pub fn create_clean_export_snapshot(
    source_db_path: &Path,
    snapshot_dir: &Path,
    normalized_file_names: &BTreeMap<i64, String>,
) -> AppResult<PathBuf> {
    if !source_db_path.is_file() {
        return Err(AppError::NotFound(format!(
            "source database not found at {}",
            source_db_path.display()
        )));
    }
    for (match_id, canonical_name) in normalized_file_names {
        if !is_canonical_demo_file_name(canonical_name) {
            return Err(AppError::Invalid(format!(
                "match {match_id} canonical file_name '{canonical_name}' does not match <teamA>-vs-<teamB>-m<N>-<map>.dem"
            )));
        }
    }

    let source_conn = Connection::open_with_flags(
        source_db_path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )?;
    let _ = source_conn.busy_timeout(std::time::Duration::from_secs(5));
    let snapshot_path = backup_database(&source_conn, snapshot_dir, "dcn-export")?;
    drop(source_conn);

    // Apply snapshot-only canonical filename normalization & strip local file paths.
    let snap_conn = Connection::open(&snapshot_path)?;
    snap_conn.execute_batch("PRAGMA foreign_keys = ON; PRAGMA busy_timeout = 5000;")?;

    for (match_id, canonical_name) in normalized_file_names {
        let snapshot_rel = format!("snapshot/{match_id}/{canonical_name}");
        let updated = snap_conn.execute(
            "UPDATE matches SET file_name = ?2, file_path = ?3 WHERE id = ?1",
            params![match_id, canonical_name, snapshot_rel],
        )?;
        if updated == 0 {
            return Err(AppError::NotFound(format!(
                "match {match_id} not found in snapshot {}",
                snapshot_path.display()
            )));
        }
    }

    // Neutralize any remaining local file_path values in the snapshot to their basename.
    let mut path_stmt = snap_conn.prepare("SELECT id, file_name FROM matches")?;
    let match_rows: Vec<(i64, String)> = path_stmt
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect::<Result<_, _>>()?;
    drop(path_stmt);
    for (mid, fname) in match_rows {
        snap_conn.execute(
            "UPDATE matches SET file_path = ?2 WHERE id = ?1",
            params![mid, format!("snapshot/{mid}/{fname}")],
        )?;
    }

    // Ensure snapshot is clean, single-file (no WAL sidecars), and passes quick_check.
    let _mode: String = snap_conn.query_row("PRAGMA journal_mode = DELETE", [], |r| r.get(0))?;
    snap_conn.execute_batch("VACUUM;")?;
    let integrity: String = snap_conn.query_row("PRAGMA quick_check", [], |r| r.get(0))?;
    if !integrity.eq_ignore_ascii_case("ok") {
        return Err(AppError::Invalid(format!(
            "export snapshot failed SQLite quick_check: {integrity}"
        )));
    }
    drop(snap_conn);

    for suffix in ["-wal", "-shm"] {
        let sidecar = PathBuf::from(format!("{}{suffix}", snapshot_path.display()));
        if sidecar.exists() {
            let _ = fs::remove_file(sidecar);
        }
    }

    Ok(snapshot_path)
}

// ---------------------------------------------------------------------------
// `capture-manifest*.json` generation (ADR-6)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DcnCaptureFiles {
    pub finalized_segment: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DcnCaptureManifestEvent {
    pub event_id: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub landing_tick: Option<i64>,
    pub capture_files: DcnCaptureFiles,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DcnCaptureManifestPlayer {
    #[serde(rename = "steamId64")]
    pub steam_id_64: String,
    pub display_name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DcnCaptureManifestSet {
    pub set_id: String,
    pub round: i64,
    pub player: DcnCaptureManifestPlayer,
    pub events: Vec<DcnCaptureManifestEvent>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DcnCaptureManifest {
    pub schema: String,
    pub version: u32,
    pub match_id: i64,
    pub match_slug: String,
    pub map_id: String,
    pub sets: Vec<DcnCaptureManifestSet>,
}

fn ensure_relative_segment_path(path: &str, event_id: i64) -> AppResult<String> {
    let trimmed = path.trim().replace('\\', "/");
    if trimmed.is_empty() {
        return Err(AppError::Invalid(format!(
            "event {event_id} finalizedSegment cannot be empty"
        )));
    }
    if !scan_local_path_leaks(&trimmed).is_empty() || trimmed.starts_with('/') {
        return Err(AppError::Invalid(format!(
            "event {event_id} finalizedSegment must be a relative path with no local drive prefix: '{trimmed}'"
        )));
    }
    Ok(trimmed)
}

/// Generates a `capture-manifest-<match_slug>.json` compatible with
/// `build-catalog.mjs::loadCapturedEventIds`.
pub fn generate_capture_manifest(
    conn: &Connection,
    match_id: i64,
    match_slug: &str,
    extra_finalized_segments: &BTreeMap<i64, String>,
) -> AppResult<DcnCaptureManifest> {
    let map_id: String = conn
        .query_row(
            "SELECT map_name FROM matches WHERE id = ?1",
            params![match_id],
            |r| r.get(0),
        )
        .map_err(|err| match err {
            rusqlite::Error::QueryReturnedNoRows => AppError::NotFound(format!("match {match_id}")),
            other => AppError::Db(other),
        })?;

    // Collect approved capture_clips from SQLite.
    let mut segment_by_event: BTreeMap<i64, String> = BTreeMap::new();
    let mut clip_stmt = conn.prepare(
        "SELECT c.event_id, c.finalized_segment_relpath
         FROM capture_clips c
         JOIN utility_events e ON e.id = c.event_id
         WHERE e.match_id = ?1
           AND c.qc_status = 'approved'
           AND c.finalized_segment_relpath IS NOT NULL
           AND TRIM(c.finalized_segment_relpath) != ''
         ORDER BY c.event_id, c.id",
    )?;
    let clip_rows = clip_stmt.query_map(params![match_id], |row| {
        Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
    })?;
    for row in clip_rows {
        let (event_id, relpath) = row?;
        segment_by_event
            .entry(event_id)
            .or_insert(ensure_relative_segment_path(&relpath, event_id)?);
    }

    for (&event_id, relpath) in extra_finalized_segments {
        segment_by_event.insert(event_id, ensure_relative_segment_path(relpath, event_id)?);
    }

    // Group captured events by (round, player_steamid).
    let mut grouped: BTreeMap<(i64, String), (String, Vec<DcnCaptureManifestEvent>)> =
        BTreeMap::new();
    let mut ev_stmt = conn.prepare(
        "SELECT id, round_number, thrower_steamid, thrower_name, detonate_tick
         FROM utility_events
         WHERE match_id = ?1
         ORDER BY round_number, throw_tick, id",
    )?;
    let ev_rows = ev_stmt.query_map(params![match_id], |row| {
        Ok((
            row.get::<_, i64>(0)?,
            row.get::<_, i64>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, String>(3)?,
            row.get::<_, Option<i64>>(4)?,
        ))
    })?;
    for row in ev_rows {
        let (event_id, round, steamid, name, detonate_tick) = row?;
        let Some(finalized_segment) = segment_by_event.get(&event_id) else {
            continue;
        };
        let entry = grouped
            .entry((round, steamid))
            .or_insert_with(|| (name, Vec::new()));
        entry.1.push(DcnCaptureManifestEvent {
            event_id,
            landing_tick: detonate_tick,
            capture_files: DcnCaptureFiles {
                finalized_segment: finalized_segment.clone(),
            },
        });
    }

    let sets = grouped
        .into_iter()
        .enumerate()
        .map(
            |(idx, ((round, steamid), (display_name, events)))| DcnCaptureManifestSet {
                set_id: format!("r{round}-{steamid}-{}", idx + 1),
                round,
                player: DcnCaptureManifestPlayer {
                    steam_id_64: steamid,
                    display_name,
                },
                events,
            },
        )
        .collect();

    Ok(DcnCaptureManifest {
        schema: CAPTURE_MANIFEST_SCHEMA.to_string(),
        version: 1,
        match_id,
        match_slug: slugify_place(match_slug),
        map_id,
        sets,
    })
}

// ---------------------------------------------------------------------------
// `longform-project.json` readback integration (§5.6, ADR-6)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DcnLongformCards {
    pub intro_duration: f64,
    pub outro_duration: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DcnLongformEvent {
    pub event_id: i64,
    pub rendered_duration_seconds: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DcnLongformOutput {
    pub sha256: String,
    pub planned_duration_seconds: f64,
}

/// Website `build-catalog.mjs`-compatible `longform-project.json` shape.
/// Never carries local machine paths.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DcnLongformProject {
    pub player: String,
    pub map: String,
    #[serde(rename = "match")]
    pub match_name: String,
    pub cards: DcnLongformCards,
    pub events: Vec<DcnLongformEvent>,
    pub output: DcnLongformOutput,
}

/// Converts a Wave 3A `film_assembler::LongformProject` (read back from
/// `Guide 16x9` `sequence.inspect`) into the exact website `DcnLongformProject`
/// shape with local MP4 paths stripped.
pub fn convert_film_assembler_longform(project: &LongformProject) -> DcnLongformProject {
    DcnLongformProject {
        player: project.player.display_name.clone(),
        map: normalize_map_id(&project.map.id),
        match_name: project.match_info.display_name.clone(),
        cards: DcnLongformCards {
            intro_duration: project.cards.intro.duration_seconds,
            outro_duration: project.cards.outro.duration_seconds,
        },
        events: project
            .events
            .iter()
            .map(|ev| DcnLongformEvent {
                event_id: ev.event_id,
                rendered_duration_seconds: ev.duration_seconds,
            })
            .collect(),
        output: DcnLongformOutput {
            sha256: project.output.sha256.trim().to_ascii_lowercase(),
            planned_duration_seconds: project.output.timeline_duration_seconds,
        },
    }
}

/// Parses a `longform-project.json` file accepting either the DemoStrike
/// `film_assembler::LongformProject` shape or the website `DcnLongformProject` shape.
pub fn parse_longform_project_json(bytes: &[u8]) -> AppResult<DcnLongformProject> {
    if let Ok(dcn) = serde_json::from_slice::<DcnLongformProject>(bytes) {
        return Ok(dcn);
    }
    if let Ok(assembled) = serde_json::from_slice::<LongformProject>(bytes) {
        return Ok(convert_film_assembler_longform(&assembled));
    }
    Err(AppError::Invalid(
        "could not parse longform-project.json as either website DcnLongformProject or film_assembler::LongformProject".into(),
    ))
}

pub fn load_longform_project(path: &Path) -> AppResult<DcnLongformProject> {
    let bytes = fs::read(path)?;
    parse_longform_project_json(&bytes)
}

fn is_valid_sha256_hex(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Publishing metadata supplied after the operator uploads the finished 16:9 guide to YouTube (ADR-6).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GuidePublishInput {
    pub youtube_video_id: String,
    #[serde(default = "default_public_privacy")]
    pub privacy_status: String,
    #[serde(default = "default_long_duration_class")]
    pub duration_class: String,
    #[serde(default = "default_utility_content_class")]
    pub content_class: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selected_title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub published_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub team_at_match_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_mp4_sha256: Option<String>,
    /// Optional local path to the exported MP4 for live SHA-256 verification
    /// (verified at export time and NEVER emitted to public website JSON).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub verify_mp4_path: Option<PathBuf>,
    #[serde(default = "default_true_bool")]
    pub visible: bool,
}

fn default_public_privacy() -> String {
    "public".to_string()
}

fn default_long_duration_class() -> String {
    "long".to_string()
}

fn default_utility_content_class() -> String {
    "utility".to_string()
}

fn default_true_bool() -> bool {
    true
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ValidatedLongformGuide {
    pub id: String,
    pub youtube_id: String,
    pub title: String,
    pub published_at: Option<String>,
    pub player_id: String,
    pub player_name: String,
    pub match_id: i64,
    pub match_slug: String,
    pub match_display_name: String,
    pub map_id: String,
    pub map_order: u32,
    pub team_id: String,
    pub event_ids: Vec<i64>,
    pub event_starts: BTreeMap<String, i64>,
    pub utility_counts: BTreeMap<String, usize>,
    pub longform_project: DcnLongformProject,
}

/// Validates a long-form guide against ALL Wave 6 / ADR-6 / §5.6 rules:
/// - Long-form utility video only (`durationClass == "long"`), public YouTube ID
/// - Exact MP4 SHA-256 match (refuses changed MP4)
/// - Timeline reconciliation within `<= 0.05 s`
/// - Every event belongs to ONE player and ONE match (`match_id >= 1001`, `event_id >= 1_000_001`)
/// - Zero repeated throws; monotonically non-decreasing deep-link timestamps
pub fn validate_longform_guide(
    conn: &Connection,
    project: &DcnLongformProject,
    publish: &GuidePublishInput,
    match_slug_by_id: &BTreeMap<i64, (String, String, u32)>,
    team_at_match: &BTreeMap<(i64, String), String>,
) -> AppResult<ValidatedLongformGuide> {
    if publish.duration_class != "long" {
        return Err(AppError::Invalid(format!(
            "guide '{}' has durationClass '{}'; website catalog only accepts 'long' guides (ADR-6)",
            publish.youtube_video_id, publish.duration_class
        )));
    }
    if publish.content_class != "utility" {
        return Err(AppError::Invalid(format!(
            "guide '{}' has contentClass '{}'; expected 'utility'",
            publish.youtube_video_id, publish.content_class
        )));
    }
    if publish.youtube_video_id.trim().is_empty() {
        return Err(AppError::Invalid(
            "guide requires a non-empty public YouTube videoId (ADR-6)".into(),
        ));
    }
    if publish.privacy_status != "public" {
        return Err(AppError::Invalid(format!(
            "guide '{}' has privacyStatus '{}'; only 'public' videos may enter the public catalog (ADR-6)",
            publish.youtube_video_id, publish.privacy_status
        )));
    }
    if !publish.visible {
        return Err(AppError::Invalid(format!(
            "guide '{}' has website.visible = false",
            publish.youtube_video_id
        )));
    }

    let project_hash = project.output.sha256.trim().to_ascii_lowercase();
    if !is_valid_sha256_hex(&project_hash) {
        return Err(AppError::Invalid(format!(
            "longform-project.json has invalid output.sha256 '{}'",
            project.output.sha256
        )));
    }
    if let Some(expected_hash) = publish.expected_mp4_sha256.as_deref() {
        let expected_norm = expected_hash.trim().to_ascii_lowercase();
        if expected_norm != project_hash {
            return Err(AppError::Invalid(format!(
                "MP4 SHA-256 mismatch for guide '{}': publishing manifest expects {}, longform-project.json has {} (re-export requires regenerating both; ADR-6)",
                publish.youtube_video_id, expected_norm, project_hash
            )));
        }
    }
    if let Some(mp4_path) = publish.verify_mp4_path.as_deref() {
        let actual_hash = sha256_file(mp4_path).map_err(AppError::Invalid)?;
        if actual_hash != project_hash {
            return Err(AppError::Invalid(format!(
                "exported MP4 bytes changed for guide '{}': on-disk SHA-256 {} != longform-project.json {} (ADR-6)",
                publish.youtube_video_id, actual_hash, project_hash
            )));
        }
    }

    if project.events.is_empty() {
        return Err(AppError::Invalid(format!(
            "longform-project.json for guide '{}' contains no utility events",
            publish.youtube_video_id
        )));
    }

    let intro = project.cards.intro_duration;
    let outro = project.cards.outro_duration;
    if !intro.is_finite() || intro < 0.0 || !outro.is_finite() || outro < 0.0 {
        return Err(AppError::Invalid(
            "longform-project.json intro/outro durations must be finite and non-negative".into(),
        ));
    }

    let mut total_events_duration = 0.0_f64;
    let mut seen_event_ids = HashSet::new();
    for ev in &project.events {
        if ev.event_id <= 0 {
            return Err(AppError::Invalid(format!(
                "longform-project.json contains invalid eventId {}",
                ev.event_id
            )));
        }
        if ev.event_id < MIN_NEW_EVENT_ID {
            return Err(AppError::Invalid(format!(
                "longform-project.json eventId {} is below the DemoStrike floor {MIN_NEW_EVENT_ID} (Trap T-11)",
                ev.event_id
            )));
        }
        if !seen_event_ids.insert(ev.event_id) {
            return Err(AppError::Invalid(format!(
                "guide '{}' contains repeated throw eventId {}; website exporter refuses duplicate events (ADR-6)",
                publish.youtube_video_id, ev.event_id
            )));
        }
        if !ev.rendered_duration_seconds.is_finite() || ev.rendered_duration_seconds <= 0.0 {
            return Err(AppError::Invalid(format!(
                "event {} in longform-project.json has non-positive renderedDurationSeconds {}",
                ev.event_id, ev.rendered_duration_seconds
            )));
        }
        total_events_duration += ev.rendered_duration_seconds;
    }

    let planned = project.output.planned_duration_seconds;
    if !planned.is_finite() || planned <= 0.0 {
        return Err(AppError::Invalid(
            "longform-project.json plannedDurationSeconds must be finite and positive".into(),
        ));
    }
    let drift = ((intro + total_events_duration + outro) - planned).abs();
    if drift > DCN_TIMELINE_GATE_SECONDS {
        return Err(AppError::Invalid(format!(
            "guide '{}' timeline does not reconcile: intro({:.3}) + events({:.3}) + outro({:.3}) = {:.3}s vs planned {:.3}s (drift {:.3}s > gate {:.2}s)",
            publish.youtube_video_id,
            intro,
            total_events_duration,
            outro,
            intro + total_events_duration + outro,
            planned,
            drift,
            DCN_TIMELINE_GATE_SECONDS
        )));
    }

    // Verify one player, one match in SQLite, and compute deep-link offsets.
    let mut guide_match_id: Option<i64> = None;
    let mut guide_player_id: Option<String> = None;
    let mut guide_player_name: Option<String> = None;
    let mut guide_map_id: Option<String> = None;
    let mut event_ids = Vec::with_capacity(project.events.len());
    let mut event_starts = BTreeMap::new();
    let mut utility_counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut cursor = intro;

    for ev in &project.events {
        let row: (i64, String, String, String, String) = conn
            .query_row(
                "SELECT e.match_id, e.thrower_steamid, e.thrower_name, e.utility_type, m.map_name
                 FROM utility_events e
                 JOIN matches m ON m.id = e.match_id
                 WHERE e.id = ?1",
                params![ev.event_id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
            )
            .map_err(|err| match err {
                rusqlite::Error::QueryReturnedNoRows => AppError::NotFound(format!(
                    "longform-project.json references unknown eventId {}",
                    ev.event_id
                )),
                other => AppError::Db(other),
            })?;

        let (ev_match_id, ev_steamid, ev_player_name, ev_util_type, ev_map_name) = row;
        if ev_match_id < MIN_NEW_MATCH_ID {
            return Err(AppError::Invalid(format!(
                "event {} belongs to match {ev_match_id} below DemoStrike floor {MIN_NEW_MATCH_ID} (Trap T-11)",
                ev.event_id
            )));
        }

        if let Some(existing_match) = guide_match_id {
            if existing_match != ev_match_id {
                return Err(AppError::Invalid(format!(
                    "guide '{}' mixes events from multiple matches ({existing_match} and {ev_match_id}); ADR-6 requires one player in one match",
                    publish.youtube_video_id
                )));
            }
        } else {
            guide_match_id = Some(ev_match_id);
            guide_map_id = Some(normalize_map_id(&ev_map_name));
        }

        if let Some(existing_player) = guide_player_id.as_deref() {
            if existing_player != ev_steamid {
                return Err(AppError::Invalid(format!(
                    "guide '{}' mixes events from multiple players ({existing_player} and {ev_steamid}); ADR-6 requires one player in one match",
                    publish.youtube_video_id
                )));
            }
        } else {
            guide_player_id = Some(ev_steamid);
            guide_player_name = Some(ev_player_name);
        }

        event_ids.push(ev.event_id);
        event_starts.insert(ev.event_id.to_string(), cursor.floor() as i64);
        *utility_counts.entry(ev_util_type).or_insert(0) += 1;
        cursor += ev.rendered_duration_seconds;
    }

    let match_id = guide_match_id.expect("events is non-empty");
    let player_id = guide_player_id.expect("events is non-empty");
    let player_name = guide_player_name.expect("events is non-empty");
    let map_id = guide_map_id.expect("events is non-empty");

    let expected_map = normalize_map_id(&project.map);
    if expected_map != map_id {
        return Err(AppError::Invalid(format!(
            "guide '{}' declares map '{}' but its events are on '{}'",
            publish.youtube_video_id, expected_map, map_id
        )));
    }
    if slugify_place(&project.player) != slugify_place(&player_name) {
        return Err(AppError::Invalid(format!(
            "guide '{}' declares player '{}' but its events belong to '{}'",
            publish.youtube_video_id, project.player, player_name
        )));
    }

    let (match_slug, match_display_name, map_order) =
        match_slug_by_id.get(&match_id).cloned().ok_or_else(|| {
            AppError::Invalid(format!(
                "match {match_id} for guide '{}' is not in the export match set",
                publish.youtube_video_id
            ))
        })?;

    let team_id = publish
        .team_at_match_id
        .as_deref()
        .map(slugify_place)
        .filter(|s| !s.is_empty())
        .or_else(|| team_at_match.get(&(match_id, player_id.clone())).cloned())
        .ok_or_else(|| {
            AppError::Invalid(format!(
                "guide '{}' has no resolved teamAtMatchId for player {} in match {match_id}",
                publish.youtube_video_id, player_name
            ))
        })?;

    let id = format!("{}-{match_slug}", slugify_place(&player_name));
    let (map_display, _) = map_display_and_status(&map_id);
    let title = publish
        .selected_title
        .clone()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| format!("{player_name} — every utility on {map_display}"));

    Ok(ValidatedLongformGuide {
        id,
        youtube_id: publish.youtube_video_id.trim().to_string(),
        title,
        published_at: publish.published_at.clone(),
        player_id,
        player_name,
        match_id,
        match_slug,
        match_display_name,
        map_id: map_id.clone(),
        map_order,
        team_id,
        event_ids,
        event_starts,
        utility_counts,
        longform_project: DcnLongformProject {
            player: project.player.clone(),
            map: map_id,
            match_name: project.match_name.clone(),
            cards: project.cards.clone(),
            events: project.events.clone(),
            output: DcnLongformOutput {
                sha256: project_hash,
                planned_duration_seconds: planned,
            },
        },
    })
}

/// Builds a publishing-catalog entry matching ADR-6 (`publishing/catalog.json`).
pub fn build_publishing_catalog_entry(
    guide: &ValidatedLongformGuide,
    relative_mp4_path: &str,
    relative_longform_project_path: &str,
) -> Value {
    json!({
        "id": guide.id,
        "format": {
            "durationClass": "long",
            "contentClass": "utility"
        },
        "player": {
            "displayName": guide.player_name,
            "teamAtMatchId": guide.team_id
        },
        "map": {
            "id": guide.map_id
        },
        "source": {
            "matchDisplayName": guide.match_display_name,
            "mapNumber": guide.map_order
        },
        "file": {
            "relativePath": relative_mp4_path,
            "longformProjectPath": relative_longform_project_path,
            "sha256": guide.longform_project.output.sha256
        },
        "youtube": {
            "videoId": guide.youtube_id,
            "privacyStatus": "public",
            "selectedTitle": guide.title
        },
        "publishing": {
            "ready": true,
            "publishedAt": guide.published_at
        },
        "approval": {
            "status": "gerbzz-approved"
        },
        "website": {
            "visible": true
        }
    })
}

// ---------------------------------------------------------------------------
// Preflight publish gates (radar bounds, brand terms, local paths, timestamps)
// ---------------------------------------------------------------------------

fn round_5(value: f64) -> f64 {
    (value * 100_000.0).round() / 100_000.0
}

/// Projects a world `(x, y)` coordinate onto normalized `[0.0, 1.0]` radar
/// space using the shared `replay2d::maps` calibration and fails loudly if
/// either axis falls outside `[0, 1024]` (`build-catalog.mjs` lines 724–735).
pub fn check_radar_bounds(map_id: &str, pos: Vec3) -> AppResult<[f64; 2]> {
    let cal = calibration_for(map_id).ok_or_else(|| {
        AppError::Invalid(format!(
            "no radar transform configured for map '{map_id}' in shared replay2d::maps"
        ))
    })?;
    let (px, py) = world_to_radar(&cal, pos.x, pos.y);
    if !px.is_finite()
        || !py.is_finite()
        || px < 0.0
        || py < 0.0
        || px > RADAR_SIZE
        || py > RADAR_SIZE
    {
        return Err(AppError::Invalid(format!(
            "coordinate ({:.2}, {:.2}) on {map_id} projects outside radar bounds [0..{RADAR_SIZE:.0}]: ({px:.2}, {py:.2})",
            pos.x, pos.y
        )));
    }
    Ok([round_5(px / RADAR_SIZE), round_5(py / RADAR_SIZE)])
}

/// Scans serialized website JSON for any blocked internal brand term (ADR-6).
pub fn scan_blocked_brand_terms(json_text: &str) -> Vec<String> {
    let lower = json_text.to_ascii_lowercase();
    BLOCKED_BRAND_TERMS
        .iter()
        .filter(|term| lower.contains(**term))
        .map(|term| (*term).to_string())
        .collect()
}

/// Scans serialized website JSON for any local filesystem path leak (Windows
/// drive letters like `C:\` / `C:\\` / `C:/`, `/users/`, `\users\`, `/home/`,
/// `appdata`, `file://`, or UNC paths `\\\\host\\`).
pub fn scan_local_path_leaks(json_text: &str) -> Vec<String> {
    let mut leaks = Vec::new();
    let lower = json_text.to_ascii_lowercase();

    for needle in ["/users/", "\\users\\", "/home/", "appdata", "file://"] {
        if lower.contains(needle) {
            leaks.push(format!("contains forbidden local path marker '{needle}'"));
        }
    }

    // Detect Windows drive-letter paths like `C:\`, `C:\\`, or `C:/` while
    // ignoring URL schemes such as `https://` where the drive char is preceded
    // by an ASCII letter or digit.
    let bytes = json_text.as_bytes();
    for i in 0..bytes.len().saturating_sub(2) {
        if bytes[i].is_ascii_alphabetic() && bytes[i + 1] == b':' {
            let preceded_by_ident = i > 0 && bytes[i - 1].is_ascii_alphanumeric();
            let next = bytes[i + 2];
            if !preceded_by_ident && (next == b'\\' || next == b'/') {
                let end = (i + 32).min(bytes.len());
                let snippet = String::from_utf8_lossy(&bytes[i..end]);
                leaks.push(format!("contains Windows drive path near '{snippet}'"));
                break;
            }
        }
    }

    // Detect JSON-escaped UNC path `\\\\<host>` (4 consecutive backslashes followed by alnum).
    if let Some(pos) = json_text.find("\\\\\\\\")
        && json_text[pos + 4..]
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphanumeric())
    {
        leaks.push("contains UNC network path '\\\\\\\\...'".to_string());
    }

    leaks
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PreflightGateReport {
    pub maps_count: usize,
    pub de_cbble_supported: bool,
    pub matches_count: usize,
    pub utility_events_count: usize,
    pub videos_count: usize,
    pub radar_points_checked: usize,
    pub blocked_brand_terms_found: usize,
    pub local_path_leaks_found: usize,
}

fn validate_video_timestamps(video: &Value) -> AppResult<()> {
    let format = video.get("format").and_then(Value::as_str).unwrap_or("");
    if format != "longform" {
        return Ok(());
    }
    let label = video
        .get("id")
        .or_else(|| video.get("youtubeId"))
        .and_then(Value::as_str)
        .unwrap_or("<unknown>");
    let event_ids = video
        .get("eventIds")
        .and_then(Value::as_array)
        .ok_or_else(|| AppError::Invalid(format!("video '{label}' missing eventIds array")))?;
    if event_ids.is_empty() {
        return Err(AppError::Invalid(format!(
            "video '{label}' has no linked utility events"
        )));
    }
    let starts = video
        .get("eventStarts")
        .and_then(Value::as_object)
        .ok_or_else(|| AppError::Invalid(format!("video '{label}' missing eventStarts object")))?;

    let mut seen = HashSet::new();
    let mut prev = -1_i64;
    for id_val in event_ids {
        let eid = id_val.as_i64().ok_or_else(|| {
            AppError::Invalid(format!("video '{label}' has non-integer eventId {id_val}"))
        })?;
        if !seen.insert(eid) {
            return Err(AppError::Invalid(format!(
                "video '{label}' has duplicate eventId {eid}"
            )));
        }
        let key = eid.to_string();
        let start = starts.get(&key).and_then(Value::as_i64).ok_or_else(|| {
            AppError::Invalid(format!(
                "video '{label}' missing integer timestamp for event {eid}"
            ))
        })?;
        if start < 0 {
            return Err(AppError::Invalid(format!(
                "video '{label}' has negative timestamp {start} for event {eid}"
            )));
        }
        if start < prev {
            return Err(AppError::Invalid(format!(
                "video '{label}' timestamps out of order at event {eid} ({start}s < {prev}s)"
            )));
        }
        prev = start;
    }

    if starts.len() != seen.len() {
        return Err(AppError::Invalid(format!(
            "video '{label}' has {} eventStarts keys for {} unique eventIds",
            starts.len(),
            seen.len()
        )));
    }

    Ok(())
}

// ---------------------------------------------------------------------------
// Path B Frozen-Baseline `catalog.json` Merge (ADR-6, Trap T-11)
// ---------------------------------------------------------------------------

/// Public website `catalog.json` document matching `release-20261029/public/catalog/catalog.json`.
///
/// Baseline entries are held as `serde_json::Value` so merging appends new
/// DemoStrike records (`matches >= 1001`, `events >= 1_000_001`) while keeping
/// every published match, event, and guide 100% lossless and untouched.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PublicCatalog {
    pub generated_at: String,
    pub channel_id: Option<String>,
    pub maps: Vec<Value>,
    pub teams: Vec<Value>,
    pub players: Vec<Value>,
    pub player_teams: Vec<Value>,
    pub matches: Vec<Value>,
    pub callouts: Vec<Value>,
    pub utility_events: Vec<Value>,
    pub videos: Vec<Value>,
}

/// New DemoStrike records to append onto a frozen Path B baseline catalog
/// (or emit as a fresh standalone catalog).
#[derive(Debug, Clone, Default)]
pub struct CatalogAddition {
    pub channel_id: Option<String>,
    pub include_de_cbble_in_map_pool: bool,
    pub maps: Vec<DcnCatalogMap>,
    pub teams: Vec<Value>,
    pub players: Vec<Value>,
    pub player_teams: Vec<Value>,
    pub matches: Vec<Value>,
    pub callouts: Vec<Value>,
    pub utility_events: Vec<Value>,
    pub videos: Vec<Value>,
}

/// Validates all Wave 6 / ADR-6 preflight publish gates against a `PublicCatalog`:
/// 1. Radar bounds check (0..1 normalized minimap coords, plus recomputed projection
///    for every DemoStrike event `>= 1_000_001`)
/// 2. `de_cbble` transform accuracy check when present (Trap T-04)
/// 3. Long-form video timestamp validation (1-to-1 ordered non-negative starts)
/// 4. Blocked brand terms scan (`gerbzz`, `csthrowback`, `original gerbzz identity graphic`)
/// 5. Zero local filesystem path leak gate
pub fn validate_public_catalog_gates(catalog: &PublicCatalog) -> AppResult<PreflightGateReport> {
    let mut de_cbble_supported = false;
    for map_val in &catalog.maps {
        if map_val.get("id").and_then(Value::as_str) == Some("de_cbble") {
            let transform = map_val.get("transform").ok_or_else(|| {
                AppError::Invalid("de_cbble map entry is missing transform".into())
            })?;
            let pos_x = transform
                .get("posX")
                .and_then(Value::as_f64)
                .unwrap_or(f64::NAN);
            let pos_y = transform
                .get("posY")
                .and_then(Value::as_f64)
                .unwrap_or(f64::NAN);
            let scale = transform
                .get("scale")
                .and_then(Value::as_f64)
                .unwrap_or(f64::NAN);
            if (pos_x - DE_CBBLE_POS_X).abs() > 1e-6
                || (pos_y - DE_CBBLE_POS_Y).abs() > 1e-6
                || (scale - DE_CBBLE_SCALE).abs() > 1e-6
            {
                return Err(AppError::Invalid(format!(
                    "de_cbble radar transform ({pos_x}, {pos_y}, {scale}) does not match corrected CS2 values ({DE_CBBLE_POS_X}, {DE_CBBLE_POS_Y}, {DE_CBBLE_SCALE}) (Trap T-04)"
                )));
            }
            de_cbble_supported = true;
        }
    }

    let mut radar_points_checked = 0usize;
    for ev in &catalog.utility_events {
        let ev_id = ev.get("id").and_then(Value::as_i64).unwrap_or(0);
        let map_id = ev.get("mapId").and_then(Value::as_str).unwrap_or("");

        for field in ["throwMinimap", "landingMinimap"] {
            if let Some(arr) = ev.get(field).and_then(Value::as_array) {
                if arr.len() != 2 {
                    return Err(AppError::Invalid(format!(
                        "event {ev_id} {field} must have 2 elements"
                    )));
                }
                let x = arr[0].as_f64().unwrap_or(f64::NAN);
                let y = arr[1].as_f64().unwrap_or(f64::NAN);
                if !x.is_finite()
                    || !y.is_finite()
                    || !(0.0..=1.0).contains(&x)
                    || !(0.0..=1.0).contains(&y)
                {
                    return Err(AppError::Invalid(format!(
                        "event {ev_id} on {map_id} has out-of-bounds {field}: [{x}, {y}]"
                    )));
                }
                radar_points_checked += 1;
            }
        }

        // For every new DemoStrike event (`>= MIN_NEW_EVENT_ID`), also re-verify
        // raw 3D coordinates against the shared `replay2d::maps` calibration.
        if ev_id >= MIN_NEW_EVENT_ID {
            for pos_field in ["throwPosition", "landingPosition"] {
                if let Some(arr) = ev.get(pos_field).and_then(Value::as_array)
                    && arr.len() >= 3
                    && let (Some(x), Some(y), Some(z)) =
                        (arr[0].as_f64(), arr[1].as_f64(), arr[2].as_f64())
                {
                    let _ = check_radar_bounds(map_id, Vec3 { x, y, z })?;
                }
            }
        }
    }

    for video in &catalog.videos {
        validate_video_timestamps(video)?;
    }

    let serialized = serde_json::to_string(catalog)?;
    let brand_hits = scan_blocked_brand_terms(&serialized);
    if !brand_hits.is_empty() {
        return Err(AppError::Invalid(format!(
            "blocked brand term(s) reached public catalog.json: {}",
            brand_hits.join(", ")
        )));
    }
    let path_leaks = scan_local_path_leaks(&serialized);
    if !path_leaks.is_empty() {
        return Err(AppError::Invalid(format!(
            "local filesystem path leak detected in public catalog.json: {}",
            path_leaks.join("; ")
        )));
    }

    Ok(PreflightGateReport {
        maps_count: catalog.maps.len(),
        de_cbble_supported,
        matches_count: catalog.matches.len(),
        utility_events_count: catalog.utility_events.len(),
        videos_count: catalog.videos.len(),
        radar_points_checked,
        blocked_brand_terms_found: 0,
        local_path_leaks_found: 0,
    })
}

/// Path B frozen-baseline merge (ADR-6, Trap T-11).
///
/// Preserves EVERY baseline match, utility event, and video guide untouched
/// while appending new DemoStrike records (`matches >= 1001`,
/// `events >= 1_000_001`) and running all preflight publish gates.
pub fn merge_path_b_catalog(
    baseline: &PublicCatalog,
    addition: &CatalogAddition,
) -> AppResult<(PublicCatalog, PreflightGateReport)> {
    let mut merged = baseline.clone();
    merged.generated_at = chrono::Utc::now().to_rfc3339();
    if merged.channel_id.is_none() {
        merged.channel_id = addition.channel_id.clone();
    }

    // 1. Maps: preserve all baseline maps untouched, append missing maps (including de_cbble).
    let mut existing_map_ids: HashSet<String> = merged
        .maps
        .iter()
        .filter_map(|m| m.get("id").and_then(Value::as_str).map(ToString::to_string))
        .collect();
    let mut maps_to_add = addition.maps.clone();
    if addition.include_de_cbble_in_map_pool && !existing_map_ids.contains("de_cbble") {
        maps_to_add.push(de_cbble_map_pool_entry());
    }
    for map_entry in maps_to_add {
        if existing_map_ids.insert(map_entry.id.clone()) {
            merged.maps.push(serde_json::to_value(map_entry)?);
        }
    }

    // 2. Teams: preserve all baseline teams untouched, append new team IDs.
    let mut existing_team_ids: HashSet<String> = merged
        .teams
        .iter()
        .filter_map(|t| t.get("id").and_then(Value::as_str).map(ToString::to_string))
        .collect();
    for team in &addition.teams {
        let Some(tid) = team.get("id").and_then(Value::as_str) else {
            return Err(AppError::Invalid("new team entry missing 'id'".into()));
        };
        if existing_team_ids.insert(tid.to_string()) {
            merged.teams.push(team.clone());
        }
    }

    // 3. Matches: preserve all baseline matches verbatim; enforce id >= 1001 & no collisions.
    let mut existing_match_ids: HashSet<i64> = merged
        .matches
        .iter()
        .filter_map(|m| m.get("id").and_then(Value::as_i64))
        .collect();
    let mut existing_match_slugs: HashSet<String> = merged
        .matches
        .iter()
        .filter_map(|m| {
            m.get("slug")
                .and_then(Value::as_str)
                .map(ToString::to_string)
        })
        .collect();
    for m in &addition.matches {
        let mid = m
            .get("id")
            .and_then(Value::as_i64)
            .ok_or_else(|| AppError::Invalid("appended match missing integer 'id'".into()))?;
        if mid < MIN_NEW_MATCH_ID {
            return Err(AppError::Invalid(format!(
                "Path B merge refuses match id {mid} below floor {MIN_NEW_MATCH_ID} (ADR-6 / Trap T-11)"
            )));
        }
        if !existing_match_ids.insert(mid) {
            return Err(AppError::Invalid(format!(
                "Path B merge match id {mid} collides with an existing catalog match"
            )));
        }
        if let Some(slug) = m.get("slug").and_then(Value::as_str)
            && !existing_match_slugs.insert(slug.to_string())
        {
            return Err(AppError::Invalid(format!(
                "Path B merge match slug '{slug}' collides with an existing catalog match"
            )));
        }
        merged.matches.push(m.clone());
    }

    // 4. Callouts: preserve all baseline callouts verbatim; append new IDs.
    let mut existing_callout_ids: HashSet<String> = merged
        .callouts
        .iter()
        .filter_map(|c| c.get("id").and_then(Value::as_str).map(ToString::to_string))
        .collect();
    for callout in &addition.callouts {
        let Some(cid) = callout.get("id").and_then(Value::as_str) else {
            return Err(AppError::Invalid("new callout entry missing 'id'".into()));
        };
        if existing_callout_ids.insert(cid.to_string()) {
            merged.callouts.push(callout.clone());
        }
    }

    // 5. PlayerTeams: preserve all baseline rows verbatim; append new `(matchId, playerId)`.
    let mut existing_pt: HashSet<(i64, String)> = merged
        .player_teams
        .iter()
        .filter_map(|pt| {
            Some((
                pt.get("matchId")?.as_i64()?,
                pt.get("playerId")?.as_str()?.to_string(),
            ))
        })
        .collect();
    for pt in &addition.player_teams {
        let mid = pt
            .get("matchId")
            .and_then(Value::as_i64)
            .ok_or_else(|| AppError::Invalid("new playerTeam missing matchId".into()))?;
        let pid = pt
            .get("playerId")
            .and_then(Value::as_str)
            .ok_or_else(|| AppError::Invalid("new playerTeam missing playerId".into()))?;
        if mid < MIN_NEW_MATCH_ID {
            return Err(AppError::Invalid(format!(
                "Path B merge refuses playerTeam for matchId {mid} below floor {MIN_NEW_MATCH_ID}"
            )));
        }
        if existing_pt.insert((mid, pid.to_string())) {
            merged.player_teams.push(pt.clone());
        }
    }

    // 6. Players: preserve baseline players; merge new matchIds/teamIds if player already exists.
    let mut player_index_by_id: HashMap<String, usize> = merged
        .players
        .iter()
        .enumerate()
        .filter_map(|(idx, p)| Some((p.get("id")?.as_str()?.to_string(), idx)))
        .collect();
    for player in &addition.players {
        let pid = player
            .get("id")
            .and_then(Value::as_str)
            .ok_or_else(|| AppError::Invalid("new player entry missing 'id'".into()))?;
        if let Some(&idx) = player_index_by_id.get(pid) {
            if let Some(existing_obj) = merged.players[idx].as_object_mut() {
                merge_unique_i64_array(existing_obj, "matchIds", player.get("matchIds"));
                merge_unique_str_array(existing_obj, "teamIds", player.get("teamIds"));
            }
        } else {
            let new_idx = merged.players.len();
            player_index_by_id.insert(pid.to_string(), new_idx);
            merged.players.push(player.clone());
        }
    }

    // 7. Utility events: preserve all 7,310 baseline events verbatim; enforce id >= 1_000_001.
    let mut existing_event_ids: HashSet<i64> = merged
        .utility_events
        .iter()
        .filter_map(|e| e.get("id").and_then(Value::as_i64))
        .collect();
    for ev in &addition.utility_events {
        let eid = ev.get("id").and_then(Value::as_i64).ok_or_else(|| {
            AppError::Invalid("appended utilityEvent missing integer 'id'".into())
        })?;
        if eid < MIN_NEW_EVENT_ID {
            return Err(AppError::Invalid(format!(
                "Path B merge refuses event id {eid} below floor {MIN_NEW_EVENT_ID} (ADR-6 / Trap T-11)"
            )));
        }
        if !existing_event_ids.insert(eid) {
            return Err(AppError::Invalid(format!(
                "Path B merge event id {eid} collides with an existing catalog event"
            )));
        }
        merged.utility_events.push(ev.clone());
    }

    // 8. Videos (guides): preserve all 35 baseline guides verbatim; append new guides.
    let mut existing_video_ids: HashSet<String> = merged
        .videos
        .iter()
        .filter_map(|v| v.get("id").and_then(Value::as_str).map(ToString::to_string))
        .collect();
    let mut existing_youtube_ids: HashSet<String> = merged
        .videos
        .iter()
        .filter_map(|v| {
            v.get("youtubeId")
                .and_then(Value::as_str)
                .map(ToString::to_string)
        })
        .collect();
    for video in &addition.videos {
        let vid = video
            .get("id")
            .and_then(Value::as_str)
            .ok_or_else(|| AppError::Invalid("appended video missing 'id'".into()))?;
        let ytid = video
            .get("youtubeId")
            .and_then(Value::as_str)
            .ok_or_else(|| AppError::Invalid("appended video missing 'youtubeId'".into()))?;
        if !existing_video_ids.insert(vid.to_string()) {
            return Err(AppError::Invalid(format!(
                "Path B merge video id '{vid}' collides with an existing guide"
            )));
        }
        if !existing_youtube_ids.insert(ytid.to_string()) {
            return Err(AppError::Invalid(format!(
                "Path B merge youtubeId '{ytid}' collides with an existing guide"
            )));
        }
        if let Some(arr) = video.get("eventIds").and_then(Value::as_array) {
            for id_val in arr {
                let eid = id_val.as_i64().unwrap_or(0);
                if eid < MIN_NEW_EVENT_ID {
                    return Err(AppError::Invalid(format!(
                        "Path B merge refuses guide '{vid}' linking event {eid} below floor {MIN_NEW_EVENT_ID}"
                    )));
                }
            }
        }
        merged.videos.push(video.clone());
    }

    let report = validate_public_catalog_gates(&merged)?;
    Ok((merged, report))
}

fn merge_unique_i64_array(target: &mut Map<String, Value>, field: &str, source: Option<&Value>) {
    let Some(src_arr) = source.and_then(Value::as_array) else {
        return;
    };
    let entry = target
        .entry(field.to_string())
        .or_insert_with(|| Value::Array(Vec::new()));
    if let Some(dest_arr) = entry.as_array_mut() {
        let mut seen: HashSet<i64> = dest_arr.iter().filter_map(Value::as_i64).collect();
        for item in src_arr {
            if let Some(n) = item.as_i64()
                && seen.insert(n)
            {
                dest_arr.push(Value::from(n));
            }
        }
    }
}

fn merge_unique_str_array(target: &mut Map<String, Value>, field: &str, source: Option<&Value>) {
    let Some(src_arr) = source.and_then(Value::as_array) else {
        return;
    };
    let entry = target
        .entry(field.to_string())
        .or_insert_with(|| Value::Array(Vec::new()));
    if let Some(dest_arr) = entry.as_array_mut() {
        let mut seen: HashSet<String> = dest_arr
            .iter()
            .filter_map(|v| v.as_str().map(ToString::to_string))
            .collect();
        for item in src_arr {
            if let Some(s) = item.as_str()
                && seen.insert(s.to_string())
            {
                dest_arr.push(Value::from(s));
            }
        }
    }
}

// ---------------------------------------------------------------------------
// End-to-end `export-dcn-handoff` orchestrator
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchHandoffSpec {
    pub match_id: i64,
    pub team_a: String,
    pub team_b: String,
    pub map_order: u32,
    /// Verified `steamid -> organization display name` mapping covering all 10 players.
    #[serde(default)]
    pub player_organizations: BTreeMap<String, String>,
    /// Optional manual landing callout overrides for throws > 128 units from any `env_cs_place`.
    #[serde(default)]
    pub landing_overrides: BTreeMap<i64, CalloutOverride>,
    /// Optional manual throw callout overrides.
    #[serde(default)]
    pub throw_overrides: BTreeMap<i64, CalloutOverride>,
    /// Optional inline pre-extracted `MapPlaceIndex` (useful for offline/cached runs & tests).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub place_index: Option<MapPlaceIndex>,
    /// Optional path to a cached `MapPlaceIndex` JSON file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub place_index_path: Option<PathBuf>,
    /// Optional explicit relative `finalizedSegment` paths keyed by `event_id`.
    #[serde(default)]
    pub finalized_segments: BTreeMap<i64, String>,
    /// Enforce all 10 players have verified organizations (default: true).
    #[serde(default = "default_true_bool")]
    pub require_full_ten_players: bool,
    /// Enforce 100% landing callout resolution (default: true).
    #[serde(default = "default_true_bool")]
    pub require_all_landings_resolved: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GuideHandoffSpec {
    /// Path to `longform-project.json` (either DemoStrike `film_assembler::LongformProject`
    /// or website `DcnLongformProject`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub longform_project_path: Option<PathBuf>,
    /// Optional inline `DcnLongformProject` (useful for programmatic callers & tests).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub longform_project: Option<DcnLongformProject>,
    pub publish: GuidePublishInput,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DcnHandoffRequest {
    #[serde(default)]
    pub source_db_path: PathBuf,
    #[serde(default)]
    pub output_dir: PathBuf,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub channel_id: Option<String>,
    /// Optional frozen Path B baseline `catalog.json` (e.g. `catalog-release-20261029.json`).
    /// Read-only; never modified in place.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub baseline_catalog_path: Option<PathBuf>,
    /// Optional `Source2Viewer-CLI.exe` (21.2) path for live `env_cs_place` extraction.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vrf_cli_path: Option<PathBuf>,
    /// Optional CS2 root folder (`.../Counter-Strike Global Offensive`) for live map VPK lookup.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cs2_root: Option<PathBuf>,
    /// Optional explicit map VPK paths keyed by map id (e.g. `"de_cbble"` -> `.../de_cbble.vpk`).
    #[serde(default)]
    pub map_vpks: BTreeMap<String, PathBuf>,
    #[serde(default = "default_true_bool")]
    pub include_de_cbble_in_map_pool: bool,
    pub matches: Vec<MatchHandoffSpec>,
    #[serde(default)]
    pub guides: Vec<GuideHandoffSpec>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportedMatchSummary {
    pub match_id: i64,
    pub map_id: String,
    pub canonical_file_name: String,
    pub match_slug: String,
    pub series_slug: String,
    pub player_count: usize,
    pub resolved_event_count: usize,
    pub nearest_fallback_count: usize,
    pub capture_manifest_path: PathBuf,
    pub callout_audit_path: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DcnHandoffReceipt {
    pub schema: String,
    pub version: u32,
    pub snapshot_db_path: PathBuf,
    pub publishing_catalog_path: PathBuf,
    pub public_catalog_path: PathBuf,
    pub path_b_baseline_used: bool,
    pub baseline_matches_preserved: usize,
    pub baseline_events_preserved: usize,
    pub baseline_videos_preserved: usize,
    pub appended_matches: usize,
    pub appended_events: usize,
    pub appended_videos: usize,
    pub matches: Vec<ExportedMatchSummary>,
    pub longform_project_paths: Vec<PathBuf>,
    pub gates: PreflightGateReport,
}

fn resolve_map_place_index(
    request: &DcnHandoffRequest,
    spec: &MatchHandoffSpec,
    map_id: &str,
) -> AppResult<Option<MapPlaceIndex>> {
    if let Some(inline) = &spec.place_index {
        return Ok(Some(inline.clone()));
    }
    if let Some(path) = &spec.place_index_path {
        let bytes = fs::read(path)?;
        let parsed: MapPlaceIndex = serde_json::from_slice(&bytes)?;
        return Ok(Some(parsed));
    }
    if let Some(vrf_cli) = request.vrf_cli_path.as_deref() {
        if let Some(vpk) = request.map_vpks.get(map_id) {
            return Ok(Some(extract_map_places(vrf_cli, vpk, map_id)?));
        }
        if let Some(cs2_root) = request.cs2_root.as_deref() {
            return Ok(Some(extract_map_places_from_cs2(
                vrf_cli, cs2_root, map_id,
            )?));
        }
    }
    Ok(None)
}

fn write_json_pretty(path: &Path, value: &impl Serialize) -> AppResult<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let bytes = serde_json::to_vec_pretty(value)?;
    fs::write(path, bytes)?;
    Ok(())
}

/// Executes the complete Wave 6 DailyCsNades handoff pipeline.
pub fn export_dcn_handoff(request: &DcnHandoffRequest) -> AppResult<DcnHandoffReceipt> {
    if request.matches.is_empty() {
        return Err(AppError::Invalid(
            "export-dcn-handoff requires at least one match to export".into(),
        ));
    }
    if !request.source_db_path.is_file() {
        return Err(AppError::NotFound(format!(
            "source database not found at {}",
            request.source_db_path.display()
        )));
    }

    // Read match map names from source DB (read-only) to build canonical filenames.
    let probe_conn = Connection::open_with_flags(
        &request.source_db_path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )?;
    let mut canonical_names: BTreeMap<i64, String> = BTreeMap::new();
    let mut match_meta: BTreeMap<i64, (String, String, String, u32, String)> = BTreeMap::new();

    for spec in &request.matches {
        if match_meta.contains_key(&spec.match_id) {
            return Err(AppError::Invalid(format!(
                "match {} selected twice",
                spec.match_id
            )));
        }
        if spec.match_id < MIN_NEW_MATCH_ID {
            return Err(AppError::Invalid(format!(
                "match {} is below the DemoStrike ID floor {MIN_NEW_MATCH_ID} (ADR-6 / Trap T-11)",
                spec.match_id
            )));
        }
        let map_name: String = probe_conn
            .query_row(
                "SELECT map_name FROM matches WHERE id = ?1",
                params![spec.match_id],
                |r| r.get(0),
            )
            .map_err(|err| match err {
                rusqlite::Error::QueryReturnedNoRows => {
                    AppError::NotFound(format!("match {}", spec.match_id))
                }
                other => AppError::Db(other),
            })?;
        let map_id = normalize_map_id(&map_name);
        let canonical_file =
            canonical_demo_file_name(&spec.team_a, &spec.team_b, spec.map_order, &map_id)?;
        let parsed = parse_canonical_file_name(&canonical_file).ok_or_else(|| {
            AppError::Invalid(format!("invalid canonical filename: {canonical_file}"))
        })?;
        if canonical_names.values().any(|name| name == &canonical_file) {
            return Err(AppError::Invalid(format!(
                "duplicate canonical match filename: {canonical_file}"
            )));
        }
        let display_name = format!("{} vs {}", spec.team_a.trim(), spec.team_b.trim());
        canonical_names.insert(spec.match_id, canonical_file);
        match_meta.insert(
            spec.match_id,
            (
                map_id,
                parsed.slug,
                parsed.series_slug,
                spec.map_order,
                display_name,
            ),
        );
    }
    drop(probe_conn);

    // 1. Dated VACUUM INTO clean SQLite snapshot with canonical `file_name`s.
    let snapshots_dir = request.output_dir.join("snapshots");
    let snapshot_db_path =
        create_clean_export_snapshot(&request.source_db_path, &snapshots_dir, &canonical_names)?;

    // Open the snapshot (never the live DB!) for audit enrichment & catalog extraction.
    let snap_conn = Connection::open(&snapshot_db_path)?;
    snap_conn.execute_batch("PRAGMA foreign_keys = ON; PRAGMA busy_timeout = 5000;")?;

    let outputs_root = request.output_dir.join("outputs");
    let work_root = request.output_dir.join("work");
    let publishing_root = request.output_dir.join("publishing");
    let public_catalog_dir = request.output_dir.join("public").join("catalog");

    let mut exported_matches = Vec::with_capacity(request.matches.len());
    let mut audits_by_match: BTreeMap<i64, CalloutAudit> = BTreeMap::new();
    let mut team_at_match: BTreeMap<(i64, String), String> = BTreeMap::new();
    let mut teams_map: BTreeMap<String, String> = BTreeMap::new();
    let mut captured_event_ids: BTreeSet<i64> = BTreeSet::new();
    let mut match_slug_lookup: BTreeMap<i64, (String, String, u32)> = BTreeMap::new();

    // Pre-collect extra finalized event IDs referenced by guides so capture manifests
    // mark them if not already in `capture_clips`.
    let mut guide_projects: Vec<(DcnLongformProject, &GuideHandoffSpec)> =
        Vec::with_capacity(request.guides.len());
    for gspec in &request.guides {
        let project = if let Some(inline) = &gspec.longform_project {
            inline.clone()
        } else if let Some(path) = &gspec.longform_project_path {
            load_longform_project(path)?
        } else {
            return Err(AppError::Invalid(
                "guide handoff spec must set longform_project_path or longform_project".into(),
            ));
        };
        guide_projects.push((project, gspec));
    }

    // 2. Per-match callout audits (10 players) + capture manifests.
    for spec in &request.matches {
        let (map_id, match_slug, series_slug, map_order, display_name) = match_meta
            .get(&spec.match_id)
            .expect("match metadata populated")
            .clone();
        match_slug_lookup.insert(
            spec.match_id,
            (match_slug.clone(), display_name.clone(), map_order),
        );

        let team_a_id = slugify_place(&spec.team_a);
        let team_b_id = slugify_place(&spec.team_b);
        teams_map
            .entry(team_a_id)
            .or_insert_with(|| spec.team_a.trim().to_string());
        teams_map
            .entry(team_b_id)
            .or_insert_with(|| spec.team_b.trim().to_string());

        let places = resolve_map_place_index(request, spec, &map_id)?;
        let audit_options = AuditGenerationOptions {
            series_slug: series_slug.clone(),
            match_slug: match_slug.clone(),
            map_order,
            player_organizations: spec.player_organizations.clone(),
            landing_overrides: spec.landing_overrides.clone(),
            throw_overrides: spec.throw_overrides.clone(),
            require_full_ten_players: spec.require_full_ten_players,
            require_all_landings_resolved: spec.require_all_landings_resolved,
        };
        let audit = generate_match_callout_audit(
            &snap_conn,
            spec.match_id,
            places.as_ref(),
            &audit_options,
        )?;
        let _ = persist_resolved_callouts_to_db(&snap_conn, &map_id, &audit)?;

        for set in &audit.sets {
            if let Some(org) = set.player.organization.as_deref() {
                let tid = slugify_place(org);
                teams_map
                    .entry(tid.clone())
                    .or_insert_with(|| org.trim().to_string());
                team_at_match.insert((spec.match_id, set.player.steam_id_64.clone()), tid);
            }
        }

        let rel_audit = audit_relative_path(&series_slug, map_order, &map_id);
        let audit_path = work_root.join(&rel_audit);
        write_json_pretty(&audit_path, &audit)?;

        let manifest = generate_capture_manifest(
            &snap_conn,
            spec.match_id,
            &match_slug,
            &spec.finalized_segments,
        )?;
        for set in &manifest.sets {
            for ev in &set.events {
                captured_event_ids.insert(ev.event_id);
            }
        }
        let manifest_path = outputs_root
            .join(&match_slug)
            .join(format!("capture-manifest-{match_slug}.json"));
        write_json_pretty(&manifest_path, &manifest)?;

        exported_matches.push(ExportedMatchSummary {
            match_id: spec.match_id,
            map_id,
            canonical_file_name: canonical_names
                .get(&spec.match_id)
                .cloned()
                .unwrap_or_default(),
            match_slug,
            series_slug,
            player_count: audit.player_count,
            resolved_event_count: audit.resolved_event_count,
            nearest_fallback_count: audit.nearest_fallback_count,
            capture_manifest_path: manifest_path,
            callout_audit_path: audit_path,
        });
        audits_by_match.insert(spec.match_id, audit);
    }

    // 3. Validate guides, emit `longform-project.json` files and `publishing/catalog.json`.
    let mut validated_guides = Vec::with_capacity(guide_projects.len());
    let mut longform_project_paths = Vec::with_capacity(guide_projects.len());
    let mut publishing_videos = Vec::with_capacity(guide_projects.len());
    let mut video_ids_by_event: BTreeMap<i64, Vec<String>> = BTreeMap::new();

    for (project, gspec) in &guide_projects {
        let guide = validate_longform_guide(
            &snap_conn,
            project,
            &gspec.publish,
            &match_slug_lookup,
            &team_at_match,
        )?;

        let player_slug = slugify_place(&guide.player_name);
        let rel_dir = format!("longform/{player_slug}/{}", guide.match_slug);
        let rel_longform = format!("{rel_dir}/longform-project.json");
        let rel_mp4 = format!("{rel_dir}/guide.mp4");
        let longform_dest = outputs_root.join(&rel_longform);
        write_json_pretty(&longform_dest, &guide.longform_project)?;
        longform_project_paths.push(longform_dest);

        publishing_videos.push(build_publishing_catalog_entry(
            &guide,
            &rel_mp4,
            "longform-project.json",
        ));

        for &eid in &guide.event_ids {
            captured_event_ids.insert(eid);
            video_ids_by_event
                .entry(eid)
                .or_default()
                .push(guide.id.clone());
        }
        validated_guides.push(guide);
    }

    let publishing_catalog_path = publishing_root.join("catalog.json");
    write_json_pretty(
        &publishing_catalog_path,
        &json!({
            "channelId": request.channel_id,
            "videos": publishing_videos,
        }),
    )?;

    // 4. Build `CatalogAddition` from the clean snapshot + audits + validated guides.
    let addition = build_catalog_addition_from_snapshot(
        &snap_conn,
        request,
        &match_meta,
        &audits_by_match,
        &team_at_match,
        &teams_map,
        &captured_event_ids,
        &video_ids_by_event,
        &validated_guides,
    )?;

    // 5. Path B frozen-baseline merge (or fresh standalone catalog) + preflight publish gates.
    let (final_catalog, gates, baseline_counts) =
        if let Some(baseline_path) = request.baseline_catalog_path.as_deref() {
            let baseline_bytes = fs::read(baseline_path)?;
            let baseline: PublicCatalog = serde_json::from_slice(&baseline_bytes)?;
            let counts = (
                baseline.matches.len(),
                baseline.utility_events.len(),
                baseline.videos.len(),
            );
            let (merged, report) = merge_path_b_catalog(&baseline, &addition)?;
            (merged, report, Some(counts))
        } else {
            let empty_base = PublicCatalog {
                generated_at: chrono::Utc::now().to_rfc3339(),
                channel_id: request.channel_id.clone(),
                maps: dcn_map_pool()
                    .into_iter()
                    .map(|m| serde_json::to_value(m).expect("serialize map"))
                    .collect(),
                teams: Vec::new(),
                players: Vec::new(),
                player_teams: Vec::new(),
                matches: Vec::new(),
                callouts: Vec::new(),
                utility_events: Vec::new(),
                videos: Vec::new(),
            };
            let (catalog, report) = merge_path_b_catalog(&empty_base, &addition)?;
            (catalog, report, None)
        };

    let public_catalog_path = public_catalog_dir.join("catalog.json");
    write_json_pretty(&public_catalog_path, &final_catalog)?;

    let (base_matches, base_events, base_videos) = baseline_counts.unwrap_or((0, 0, 0));
    let receipt = DcnHandoffReceipt {
        schema: HANDOFF_RECEIPT_SCHEMA.to_string(),
        version: 1,
        snapshot_db_path,
        publishing_catalog_path,
        public_catalog_path,
        path_b_baseline_used: baseline_counts.is_some(),
        baseline_matches_preserved: base_matches,
        baseline_events_preserved: base_events,
        baseline_videos_preserved: base_videos,
        appended_matches: addition.matches.len(),
        appended_events: addition.utility_events.len(),
        appended_videos: addition.videos.len(),
        matches: exported_matches,
        longform_project_paths,
        gates,
    };

    let receipt_path = request.output_dir.join("dcn-handoff-receipt.json");
    write_json_pretty(&receipt_path, &receipt)?;
    Ok(receipt)
}

#[allow(clippy::too_many_arguments)]
fn build_catalog_addition_from_snapshot(
    snap_conn: &Connection,
    request: &DcnHandoffRequest,
    match_meta: &BTreeMap<i64, (String, String, String, u32, String)>,
    audits_by_match: &BTreeMap<i64, CalloutAudit>,
    team_at_match: &BTreeMap<(i64, String), String>,
    teams_map: &BTreeMap<String, String>,
    captured_event_ids: &BTreeSet<i64>,
    video_ids_by_event: &BTreeMap<i64, Vec<String>>,
    validated_guides: &[ValidatedLongformGuide],
) -> AppResult<CatalogAddition> {
    let pool_by_id: HashMap<String, DcnCatalogMap> = dcn_map_pool()
        .into_iter()
        .map(|m| (m.id.clone(), m))
        .collect();

    let mut maps_needed: BTreeMap<String, DcnCatalogMap> = BTreeMap::new();
    let mut matches_json = Vec::new();
    let mut player_teams_json = Vec::new();
    let mut players_acc: BTreeMap<String, (String, BTreeSet<i64>, BTreeSet<String>)> =
        BTreeMap::new();
    let mut callouts_map: BTreeMap<String, Value> = BTreeMap::new();
    let mut utility_events_json = Vec::new();

    for spec in &request.matches {
        let (map_id, match_slug, _series_slug, map_order, display_name) = match_meta
            .get(&spec.match_id)
            .expect("match metadata populated");

        if let Some(map_entry) = pool_by_id.get(map_id) {
            maps_needed
                .entry(map_id.clone())
                .or_insert_with(|| map_entry.clone());
        } else {
            return Err(AppError::Invalid(format!(
                "map '{map_id}' has no calibrated transform in dcn_map_pool()"
            )));
        }

        let (rounds_count, score_ct, score_t, imported_at): (i64, i64, i64, String) = snap_conn
            .query_row(
                "SELECT rounds_count, score_ct, score_t, imported_at FROM matches WHERE id = ?1",
                params![spec.match_id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
            )?;

        matches_json.push(json!({
            "id": spec.match_id,
            "slug": match_slug,
            "mapId": map_id,
            "displayName": display_name,
            "mapOrder": map_order,
            "teamAId": slugify_place(&spec.team_a),
            "teamBId": slugify_place(&spec.team_b),
            "rounds": rounds_count,
            "scoreCt": score_ct,
            "scoreT": score_t,
            "importedAt": imported_at,
        }));

        // Build callout lookup from audit for this match.
        let mut audit_event_callouts: HashMap<i64, (Option<String>, Option<String>)> =
            HashMap::new();
        if let Some(audit) = audits_by_match.get(&spec.match_id) {
            for set in &audit.sets {
                let steamid = &set.player.steam_id_64;
                let tid = team_at_match
                    .get(&(spec.match_id, steamid.clone()))
                    .cloned();
                player_teams_json.push(json!({
                    "playerId": steamid,
                    "matchId": spec.match_id,
                    "teamId": tid,
                    "source": if tid.is_some() { "capture-audit" } else { "unresolved" },
                }));
                let entry = players_acc.entry(steamid.clone()).or_insert_with(|| {
                    (
                        set.player.display_name.clone(),
                        BTreeSet::new(),
                        BTreeSet::new(),
                    )
                });
                entry.1.insert(spec.match_id);
                if let Some(t) = tid {
                    entry.2.insert(t);
                }

                for ev in &set.events {
                    let throw_cid = ev.throw_callout.as_ref().map(|c| {
                        let cid = callout_id(map_id, &c.place_name);
                        callouts_map.entry(cid.clone()).or_insert_with(|| {
                            json!({
                                "id": cid,
                                "mapId": map_id,
                                "placeName": c.place_name,
                                "displayName": c.display_name,
                                "broadArea": c.broad_area,
                            })
                        });
                        cid
                    });
                    let land_cid = ev.landing_callout.as_ref().map(|c| {
                        let cid = callout_id(map_id, &c.place_name);
                        callouts_map.entry(cid.clone()).or_insert_with(|| {
                            json!({
                                "id": cid,
                                "mapId": map_id,
                                "placeName": c.place_name,
                                "displayName": c.display_name,
                                "broadArea": c.broad_area,
                            })
                        });
                        cid
                    });
                    audit_event_callouts.insert(ev.event_id, (throw_cid, land_cid));
                }
            }
        }

        // Round winners lookup.
        let mut round_winners: HashMap<i64, Option<String>> = HashMap::new();
        let mut rstmt =
            snap_conn.prepare("SELECT round_number, winner FROM rounds WHERE match_id = ?1")?;
        let rrows = rstmt.query_map(params![spec.match_id], |r| {
            Ok((r.get::<_, i64>(0)?, r.get::<_, Option<String>>(1)?))
        })?;
        for r in rrows {
            let (rn, w) = r?;
            round_winners.insert(rn, w);
        }

        // Utility events for this match.
        let mut estmt = snap_conn.prepare(
            "SELECT id, round_number, utility_type, thrower_steamid, thrower_name, thrower_team,
                    throw_x, throw_y, throw_z,
                    detonate_x, detonate_y, detonate_z,
                    land_x, land_y, land_z
             FROM utility_events
             WHERE match_id = ?1
             ORDER BY id",
        )?;
        let erows = estmt.query_map(params![spec.match_id], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, String>(4)?,
                r.get::<_, String>(5)?,
                r.get::<_, f64>(6)?,
                r.get::<_, f64>(7)?,
                r.get::<_, f64>(8)?,
                r.get::<_, Option<f64>>(9)?,
                r.get::<_, Option<f64>>(10)?,
                r.get::<_, Option<f64>>(11)?,
                r.get::<_, Option<f64>>(12)?,
                r.get::<_, Option<f64>>(13)?,
                r.get::<_, Option<f64>>(14)?,
            ))
        })?;

        for row in erows {
            let (
                eid,
                round,
                util_type,
                steamid,
                player_name,
                side,
                tx,
                ty,
                tz,
                dx,
                dy,
                dz,
                lx,
                ly,
                lz,
            ) = row?;

            if eid < MIN_NEW_EVENT_ID {
                return Err(AppError::Invalid(format!(
                    "event {eid} in match {} is below DemoStrike floor {MIN_NEW_EVENT_ID} (Trap T-11)",
                    spec.match_id
                )));
            }

            let throw_minimap = check_radar_bounds(
                map_id,
                Vec3 {
                    x: tx,
                    y: ty,
                    z: tz,
                },
            )?;
            let (landing_pos, landing_source) = match (lx, ly, lz) {
                (Some(x), Some(y), Some(z)) => (Some(Vec3 { x, y, z }), Some("landing")),
                _ => match (dx, dy, dz) {
                    (Some(x), Some(y), Some(z)) => (Some(Vec3 { x, y, z }), Some("detonation")),
                    _ => (None, None),
                },
            };
            let landing_minimap = match landing_pos {
                Some(p) => Some(check_radar_bounds(map_id, p)?),
                None => None,
            };

            let (throw_callout_id, landing_callout_id) = audit_event_callouts
                .get(&eid)
                .cloned()
                .unwrap_or((None, None));
            let team_id = team_at_match
                .get(&(spec.match_id, steamid.clone()))
                .cloned();
            let round_winner = round_winners.get(&round).cloned().flatten();
            let vids = video_ids_by_event.get(&eid).cloned().unwrap_or_default();

            utility_events_json.push(json!({
                "id": eid,
                "matchId": spec.match_id,
                "mapId": map_id,
                "round": round,
                "utilityType": util_type,
                "playerId": steamid,
                "playerName": player_name,
                "teamId": team_id,
                "side": side,
                "throwPosition": [tx, ty, tz],
                "landingPosition": landing_pos.map(|p| vec![p.x, p.y, p.z]),
                "landingSource": landing_source,
                "throwMinimap": throw_minimap,
                "landingMinimap": landing_minimap,
                "throwCalloutId": throw_callout_id,
                "landingCalloutId": landing_callout_id,
                "roundWinner": round_winner,
                "hasClip": captured_event_ids.contains(&eid),
                "videoIds": vids,
            }));
        }
    }

    let teams_json: Vec<Value> = teams_map
        .iter()
        .map(|(id, name)| json!({ "id": id, "name": name }))
        .collect();

    let players_json: Vec<Value> = players_acc
        .into_iter()
        .map(|(id, (name, match_ids, team_ids))| {
            json!({
                "id": id,
                "name": name,
                "slug": slugify_place(&name),
                "matchIds": match_ids.into_iter().collect::<Vec<_>>(),
                "teamIds": team_ids.into_iter().collect::<Vec<_>>(),
            })
        })
        .collect();

    let videos_json: Vec<Value> = validated_guides
        .iter()
        .map(|g| {
            json!({
                "id": g.id,
                "youtubeId": g.youtube_id,
                "url": format!("https://www.youtube.com/watch?v={}", g.youtube_id),
                "thumbnail": format!("https://i.ytimg.com/vi/{}/maxresdefault.jpg", g.youtube_id),
                "format": "longform",
                "publishedAt": g.published_at,
                "title": g.title,
                "playerId": g.player_id,
                "playerName": g.player_name,
                "matchId": g.match_id,
                "matchIds": [g.match_id],
                "mapId": g.map_id,
                "teamId": g.team_id,
                "eventIds": g.event_ids,
                "eventStarts": g.event_starts,
                "utilityCounts": g.utility_counts,
                "approvalState": "published",
            })
        })
        .collect();

    Ok(CatalogAddition {
        channel_id: request.channel_id.clone(),
        include_de_cbble_in_map_pool: request.include_de_cbble_in_map_pool,
        maps: maps_needed.into_values().collect(),
        teams: teams_json,
        players: players_json,
        player_teams: player_teams_json,
        matches: matches_json,
        callouts: callouts_map.into_values().collect(),
        utility_events: utility_events_json,
        videos: videos_json,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analysis::{AnalyzedEvent, AnalyzedMatch, AnalyzedRound};
    use crate::callouts::{Aabb, ConvexHull, EXPECTED_VRF_LABEL, PlaceVolume};
    use crate::db::{open, queries::insert_match};
    use crate::domain::UtilityType;
    use crate::film_assembler::{
        LongformCard, LongformCards, LongformEventTiming, LongformMap, LongformMatch,
        LongformOutput, LongformPlayer,
    };
    use crate::parser::raw::RawPlayer;

    fn build_ten_player_db(
        db_path: &Path,
        map_name: &str,
        raw_demo_path: &str,
    ) -> (i64, Vec<i64>, BTreeMap<String, String>) {
        let mut conn = open(db_path).expect("open sqlite db");
        let mut players = Vec::new();
        let mut orgs = BTreeMap::new();
        for i in 1..=10 {
            let sid = format!("765611989000000{:02}", i);
            let name = if i == 1 {
                "KSCERATO".to_string()
            } else {
                format!("ProPlayer{i}")
            };
            players.push(RawPlayer {
                steamid: sid.clone(),
                name,
            });
            let org = if i <= 5 { "FURIA" } else { "FALCONS" };
            orgs.insert(sid, org.to_string());
        }

        // Coordinates valid inside de_inferno (-2087..2930, -1147..3870) and de_cbble (-3615..1223, -2126..2712).
        let (tx, ty, tz, lx, ly, lz) = if map_name == "de_cbble" {
            (-1200.0, 200.0, 64.0, 16.0, -944.0, 48.0)
        } else {
            (-350.0, -100.0, 254.0, 2000.0, 400.0, 160.0)
        };

        let analyzed = AnalyzedMatch {
            map_name: map_name.into(),
            tick_rate: 64.0,
            duration_ticks: 120_000,
            players,
            rounds: vec![
                AnalyzedRound {
                    round_number: 1,
                    start_tick: Some(1000),
                    freeze_end_tick: Some(2000),
                    end_tick: Some(8000),
                    winner: Some("CT".into()),
                    end_reason: Some("ct_win_elimination".into()),
                    team_a_side: Some("CT".into()),
                    team_b_side: Some("T".into()),
                    team_a_score: None,
                    team_b_score: None,
                    team_a_economy_type: None,
                    team_b_economy_type: None,
                    ct_equip_value: None,
                    t_equip_value: None,
                },
                AnalyzedRound {
                    round_number: 2,
                    start_tick: Some(9000),
                    freeze_end_tick: Some(10000),
                    end_tick: Some(16000),
                    winner: Some("T".into()),
                    end_reason: Some("t_win_bomb".into()),
                    team_a_side: Some("CT".into()),
                    team_b_side: Some("T".into()),
                    team_a_score: None,
                    team_b_score: None,
                    team_a_economy_type: None,
                    team_b_economy_type: None,
                    ct_equip_value: None,
                    t_equip_value: None,
                },
            ],
            events: vec![
                AnalyzedEvent {
                    round_number: 1,
                    utility_type: UtilityType::Smoke,
                    thrower_steamid: "76561198900000001".into(),
                    thrower_name: "KSCERATO".into(),
                    thrower_team: "CT".into(),
                    observer_slot: Some(1),
                    throw_tick: 3000,
                    throw_time: 15.0,
                    throw_pos: Vec3 {
                        x: tx,
                        y: ty,
                        z: tz,
                    },
                    detonate_tick: Some(3200),
                    detonate_pos: Some(Vec3 {
                        x: lx,
                        y: ly,
                        z: lz,
                    }),
                    land_pos: Some(Vec3 {
                        x: lx,
                        y: ly,
                        z: lz,
                    }),
                    throw_pitch: None,
                    throw_yaw: None,
                    throw_vel_x: None,
                    throw_vel_y: None,
                    throw_vel_z: None,
                    throw_is_ducking: None,
                    throw_is_airborne: None,
                    last_place_name: Some("Bridge".into()),
                    trajectory: vec![],
                    bounces: vec![],
                    projectile_entity_id: Some(101),
                    blind_enemy_duration: 0.0,
                    blind_team_duration: 0.0,
                    enemies_blinded: 0,
                    enemies_flashed_facing: None,
                    teammates_blinded: 0,
                    damage_enemy: 0,
                    damage_team: 0,
                    kills: 0,
                    flash_assists: 0,
                    blind_attribution_complete: true,
                    damage_attribution_complete: true,
                    kill_attribution_complete: true,
                    assist_attribution_complete: true,
                    nearby_players: vec![],
                },
                AnalyzedEvent {
                    round_number: 2,
                    utility_type: UtilityType::Flash,
                    thrower_steamid: "76561198900000001".into(),
                    thrower_name: "KSCERATO".into(),
                    thrower_team: "CT".into(),
                    observer_slot: Some(1),
                    throw_tick: 11000,
                    throw_time: 18.0,
                    throw_pos: Vec3 {
                        x: tx,
                        y: ty,
                        z: tz,
                    },
                    detonate_tick: Some(11120),
                    detonate_pos: Some(Vec3 {
                        x: lx + 10.0,
                        y: ly + 10.0,
                        z: lz,
                    }),
                    land_pos: Some(Vec3 {
                        x: lx + 10.0,
                        y: ly + 10.0,
                        z: lz,
                    }),
                    throw_pitch: None,
                    throw_yaw: None,
                    throw_vel_x: None,
                    throw_vel_y: None,
                    throw_vel_z: None,
                    throw_is_ducking: None,
                    throw_is_airborne: None,
                    last_place_name: Some("Bridge".into()),
                    trajectory: vec![],
                    bounces: vec![],
                    projectile_entity_id: Some(102),
                    blind_enemy_duration: 0.0,
                    blind_team_duration: 0.0,
                    enemies_blinded: 0,
                    enemies_flashed_facing: None,
                    teammates_blinded: 0,
                    damage_enemy: 0,
                    damage_team: 0,
                    kills: 0,
                    flash_assists: 0,
                    blind_attribution_complete: true,
                    damage_attribution_complete: true,
                    kill_attribution_complete: true,
                    assist_attribution_complete: true,
                    nearby_players: vec![],
                },
            ],
            effect_facts: vec![],
            player_round_combat: vec![],
            raw_combat_hurts: vec![],
            raw_combat_deaths: vec![],
            bomb_events: vec![],
            bomb_event_stream_available: false,
            position_stream_available: false,
            viewer_positions: vec![],
            viewer_trajectories: vec![],
            shots: vec![],
            grenade_buys: vec![],
            player_match_stats: vec![],
            score_ct: 13,
            score_t: 9,
        };

        let match_id = insert_match(&mut conn, raw_demo_path, &analyzed).expect("insert match");
        let mut stmt = conn
            .prepare("SELECT id FROM utility_events WHERE match_id = ?1 ORDER BY id")
            .unwrap();
        let event_ids: Vec<i64> = stmt
            .query_map(params![match_id], |r| r.get(0))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        (match_id, event_ids, orgs)
    }

    fn sample_place_index(map_id: &str) -> MapPlaceIndex {
        let (lx, ly, lz, name) = if map_id == "de_cbble" {
            (16.0, -944.0, 48.0, "BombsiteB")
        } else {
            (2000.0, 400.0, 160.0, "BombsiteA")
        };
        MapPlaceIndex {
            map_id: map_id.to_string(),
            extractor: EXPECTED_VRF_LABEL.to_string(),
            places: vec![PlaceVolume {
                place_name: name.to_string(),
                display_name: if name == "BombsiteB" {
                    "B Site".to_string()
                } else {
                    "A Site".to_string()
                },
                broad_area: Some(if name == "BombsiteB" {
                    "B".to_string()
                } else {
                    "A".to_string()
                }),
                origin: Vec3 {
                    x: lx,
                    y: ly,
                    z: lz,
                },
                angles: [0.0, 0.0, 0.0],
                scales: [1.0, 1.0, 1.0],
                model_path: None,
                hulls: vec![ConvexHull {
                    bounds: Aabb {
                        min: Vec3 {
                            x: -250.0,
                            y: -250.0,
                            z: -120.0,
                        },
                        max: Vec3 {
                            x: 250.0,
                            y: 250.0,
                            z: 120.0,
                        },
                    },
                    planes: vec![],
                }],
                world_bounds: None,
            }],
        }
    }

    fn synthetic_baseline_catalog() -> PublicCatalog {
        PublicCatalog {
            generated_at: "2026-10-18T20:52:27.978Z".to_string(),
            channel_id: Some("UCEC4IiWQg2-Ft1U1sZG9vnQ".to_string()),
            maps: dcn_map_pool()
                .into_iter()
                .filter(|m| m.id != "de_cbble")
                .map(|m| serde_json::to_value(m).unwrap())
                .collect(),
            teams: vec![
                json!({ "id": "faze", "name": "FaZe" }),
                json!({ "id": "betboom", "name": "BetBoom" }),
            ],
            players: vec![json!({
                "id": "76561198146207066",
                "name": "Boombl4",
                "slug": "boombl4",
                "matchIds": [1],
                "teamIds": ["betboom"]
            })],
            player_teams: vec![json!({
                "playerId": "76561198146207066",
                "matchId": 1,
                "teamId": "betboom",
                "source": "capture-audit"
            })],
            matches: vec![json!({
                "id": 1,
                "slug": "faze-vs-betboom-m1-cache",
                "mapId": "de_cache",
                "displayName": "FaZe vs BetBoom",
                "mapOrder": 1,
                "teamAId": "faze",
                "teamBId": "betboom",
                "rounds": 16,
                "scoreCt": 10,
                "scoreT": 5,
                "importedAt": "2026-07-20T00:24:41Z"
            })],
            callouts: vec![json!({
                "id": "de_cache:connector",
                "mapId": "de_cache",
                "placeName": "Connector",
                "displayName": "Connector",
                "broadArea": "Mid"
            })],
            utility_events: vec![json!({
                "id": 1,
                "matchId": 1,
                "mapId": "de_cache",
                "round": 1,
                "utilityType": "smoke",
                "playerId": "76561198146207066",
                "playerName": "Boombl4",
                "teamId": "betboom",
                "side": "T",
                "throwPosition": [1315.96875, 1587.945556640625, 1704.03125],
                "landingPosition": [-65.5625, 1372.0625, 1868.1875],
                "landingSource": "landing",
                "throwMinimap": [0.58877, 0.29511],
                "landingMinimap": [0.34347, 0.33344],
                "throwCalloutId": null,
                "landingCalloutId": null,
                "roundWinner": null,
                "hasClip": false,
                "videoIds": []
            })],
            videos: vec![json!({
                "id": "boombl4-faze-vs-betboom-m1-cache",
                "youtubeId": "BaselineVid1",
                "url": "https://www.youtube.com/watch?v=BaselineVid1",
                "thumbnail": "https://i.ytimg.com/vi/BaselineVid1/maxresdefault.jpg",
                "format": "longform",
                "publishedAt": null,
                "title": "Boombl4 — every utility on Cache",
                "playerId": "76561198146207066",
                "playerName": "Boombl4",
                "matchId": 1,
                "matchIds": [1],
                "mapId": "de_cache",
                "teamId": "betboom",
                "eventIds": [1],
                "eventStarts": { "1": 4 },
                "utilityCounts": { "smoke": 1 },
                "approvalState": "published"
            })],
        }
    }

    #[test]
    fn canonical_file_name_normalizes_and_parses() {
        let name = canonical_demo_file_name("FURIA", "FALCONS", 3, "de_inferno").unwrap();
        assert_eq!(name, "furia-vs-falcons-m3-inferno.dem");
        let parsed = parse_canonical_file_name(&name).unwrap();
        assert_eq!(parsed.series_slug, "furia-vs-falcons");
        assert_eq!(parsed.map_order, 3);
        assert_eq!(parsed.short_map, "inferno");

        let cbble = canonical_demo_file_name("100 Thieves", "Team Spirit", 2, "de_cbble").unwrap();
        assert_eq!(cbble, "100-thieves-vs-team-spirit-m2-cbble.dem");
        assert_eq!(
            series_slug_from_file_name(&cbble).as_deref(),
            Some("100-thieves-vs-team-spirit")
        );
    }

    #[test]
    fn de_cbble_map_pool_uses_corrected_transform_and_radar_bounds_gate() {
        let cbble = de_cbble_map_pool_entry();
        assert_eq!(cbble.id, "de_cbble");
        assert_eq!(cbble.display_name, "Cobblestone");
        assert_eq!(cbble.transform.pos_x, DE_CBBLE_POS_X);
        assert_eq!(cbble.transform.pos_y, DE_CBBLE_POS_Y);
        assert_eq!(cbble.transform.scale, DE_CBBLE_SCALE);
        assert_eq!(cbble.transform.size, 1024);

        let inside = check_radar_bounds(
            "de_cbble",
            Vec3 {
                x: 16.0,
                y: -944.0,
                z: 48.0,
            },
        )
        .expect("de_cbble B site projects inside radar");
        assert!((0.0..=1.0).contains(&inside[0]));
        assert!((0.0..=1.0).contains(&inside[1]));

        let outside = check_radar_bounds(
            "de_cbble",
            Vec3 {
                x: -99999.0,
                y: 99999.0,
                z: 0.0,
            },
        );
        assert!(outside.is_err());
    }

    #[test]
    fn brand_and_local_path_gates_reject_leaks_and_allow_https_urls() {
        let clean = r#"{"url":"https://www.youtube.com/watch?v=abc123","radarImage":"/radars/de_cbble.png"}"#;
        assert!(scan_blocked_brand_terms(clean).is_empty());
        assert!(scan_local_path_leaks(clean).is_empty());

        assert_eq!(
            scan_blocked_brand_terms(r#"{"note":"Made by CsThrowBack for Gerbzz"}"#),
            vec!["gerbzz".to_string(), "csthrowback".to_string()]
        );
        assert!(!scan_local_path_leaks(r#"{"path":"C:\\Users\\demo\\guide.mp4"}"#).is_empty());
        assert!(!scan_local_path_leaks(r#"{"path":"/Users/operator/guide.mp4"}"#).is_empty());
        assert!(!scan_local_path_leaks(r#"{"path":"D:/captures/clip.mp4"}"#).is_empty());
    }

    #[test]
    fn converts_film_assembler_longform_project_without_local_path_leaks() {
        let assembled = LongformProject {
            version: 1,
            sequence_name: "Guide 16x9".into(),
            fps: 60,
            total_frames: 1200,
            player: LongformPlayer {
                display_name: "KSCERATO".into(),
                steamid64: "76561198900000001".into(),
                team_at_match_id: "furia".into(),
            },
            map: LongformMap {
                id: "de_inferno".into(),
            },
            match_info: LongformMatch {
                match_id: 1001,
                display_name: "FURIA vs FALCONS".into(),
                map_number: Some(3),
                demo_sha256: "a".repeat(64),
            },
            cards: LongformCards {
                intro: LongformCard {
                    start_frame: 0,
                    end_frame: 240,
                    start_seconds: 0.0,
                    duration_seconds: 4.0,
                },
                outro: LongformCard {
                    start_frame: 1080,
                    end_frame: 1200,
                    start_seconds: 18.0,
                    duration_seconds: 2.0,
                },
            },
            events: vec![LongformEventTiming {
                event_id: 1_000_001,
                item_id: 10,
                sequence_name: "Throw 1000001".into(),
                start_frame: 240,
                end_frame: 1080,
                start_seconds: 4.0,
                duration_seconds: 14.0,
            }],
            output: LongformOutput {
                path: PathBuf::from(r"C:\Users\Secret\Desktop\guide.mp4"),
                sha256: "b".repeat(64),
                duration_seconds: 20.0,
                timeline_duration_seconds: 20.0,
                drift_seconds: 0.0,
            },
        };

        let converted = convert_film_assembler_longform(&assembled);
        let json_text = serde_json::to_string(&converted).unwrap();
        assert!(scan_local_path_leaks(&json_text).is_empty());
        assert_eq!(converted.player, "KSCERATO");
        assert_eq!(converted.cards.intro_duration, 4.0);
        assert_eq!(converted.cards.outro_duration, 2.0);
        assert_eq!(converted.output.planned_duration_seconds, 20.0);
    }

    #[test]
    fn refuses_changed_mp4_duplicate_throws_and_mixed_player_guides() {
        let dir = tempfile::tempdir().unwrap();
        let db_path = dir.path().join("demostrike.sqlite");
        let (match_id, event_ids, orgs) =
            build_ten_player_db(&db_path, "de_inferno", r"D:\demos\raw_inferno_demo.dem");
        let conn = open(&db_path).unwrap();
        let mut match_slug_by_id = BTreeMap::new();
        match_slug_by_id.insert(
            match_id,
            (
                "furia-vs-falcons-m3-inferno".to_string(),
                "FURIA vs FALCONS".to_string(),
                3,
            ),
        );
        let mut team_at_match = BTreeMap::new();
        for (sid, org) in &orgs {
            team_at_match.insert((match_id, sid.clone()), slugify_place(org));
        }

        let mp4_path = dir.path().join("guide.mp4");
        fs::write(&mp4_path, b"original-guide-bytes").unwrap();
        let original_hash = sha256_file(&mp4_path).unwrap();

        // 1. Changed MP4 must be refused.
        let project = DcnLongformProject {
            player: "KSCERATO".into(),
            map: "de_inferno".into(),
            match_name: "FURIA vs FALCONS".into(),
            cards: DcnLongformCards {
                intro_duration: 4.0,
                outro_duration: 2.0,
            },
            events: vec![DcnLongformEvent {
                event_id: event_ids[0],
                rendered_duration_seconds: 8.0,
            }],
            output: DcnLongformOutput {
                sha256: original_hash.clone(),
                planned_duration_seconds: 14.0,
            },
        };
        fs::write(&mp4_path, b"modified-guide-bytes").unwrap();
        let err = validate_longform_guide(
            &conn,
            &project,
            &GuidePublishInput {
                youtube_video_id: "NewYtId0001".into(),
                privacy_status: "public".into(),
                duration_class: "long".into(),
                content_class: "utility".into(),
                selected_title: None,
                published_at: None,
                team_at_match_id: Some("furia".into()),
                expected_mp4_sha256: None,
                verify_mp4_path: Some(mp4_path.clone()),
                visible: true,
            },
            &match_slug_by_id,
            &team_at_match,
        )
        .unwrap_err();
        assert!(err.to_string().contains("MP4 bytes changed"));

        // 2. Repeated throw eventId must be refused.
        let dup_project = DcnLongformProject {
            events: vec![
                DcnLongformEvent {
                    event_id: event_ids[0],
                    rendered_duration_seconds: 8.0,
                },
                DcnLongformEvent {
                    event_id: event_ids[0],
                    rendered_duration_seconds: 8.0,
                },
            ],
            output: DcnLongformOutput {
                sha256: original_hash.clone(),
                planned_duration_seconds: 22.0,
            },
            ..project.clone()
        };
        let err = validate_longform_guide(
            &conn,
            &dup_project,
            &GuidePublishInput {
                youtube_video_id: "NewYtId0002".into(),
                privacy_status: "public".into(),
                duration_class: "long".into(),
                content_class: "utility".into(),
                selected_title: None,
                published_at: None,
                team_at_match_id: Some("furia".into()),
                expected_mp4_sha256: None,
                verify_mp4_path: None,
                visible: true,
            },
            &match_slug_by_id,
            &team_at_match,
        )
        .unwrap_err();
        assert!(err.to_string().contains("repeated throw"));

        // 3. Second player in the same guide must be refused.
        conn.execute(
            "UPDATE utility_events SET thrower_steamid = '76561198900000002', thrower_name = 'ProPlayer2' WHERE id = ?1",
            params![event_ids[1]],
        )
        .unwrap();
        let mixed_project = DcnLongformProject {
            events: vec![
                DcnLongformEvent {
                    event_id: event_ids[0],
                    rendered_duration_seconds: 8.0,
                },
                DcnLongformEvent {
                    event_id: event_ids[1],
                    rendered_duration_seconds: 8.0,
                },
            ],
            output: DcnLongformOutput {
                sha256: original_hash,
                planned_duration_seconds: 22.0,
            },
            ..project
        };
        let err = validate_longform_guide(
            &conn,
            &mixed_project,
            &GuidePublishInput {
                youtube_video_id: "NewYtId0003".into(),
                privacy_status: "public".into(),
                duration_class: "long".into(),
                content_class: "utility".into(),
                selected_title: None,
                published_at: None,
                team_at_match_id: Some("furia".into()),
                expected_mp4_sha256: None,
                verify_mp4_path: None,
                visible: true,
            },
            &match_slug_by_id,
            &team_at_match,
        )
        .unwrap_err();
        assert!(err.to_string().contains("multiple players"));
    }

    #[test]
    fn export_dcn_handoff_end_to_end_with_synthetic_path_b_baseline_and_de_cbble() {
        let dir = tempfile::tempdir().unwrap();
        let db_path = dir.path().join("demostrike.sqlite");
        let (match_id, event_ids, orgs) =
            build_ten_player_db(&db_path, "de_cbble", r"D:\demos\raw_cbble_demo.dem");

        let baseline = synthetic_baseline_catalog();
        let baseline_path = dir.path().join("baseline-catalog.json");
        fs::write(
            &baseline_path,
            serde_json::to_vec_pretty(&baseline).unwrap(),
        )
        .unwrap();

        let mp4_path = dir.path().join("kscerato-cbble.mp4");
        fs::write(&mp4_path, b"final-16x9-guide-mp4").unwrap();
        let mp4_hash = sha256_file(&mp4_path).unwrap();

        let longform = DcnLongformProject {
            player: "KSCERATO".into(),
            map: "de_cbble".into(),
            match_name: "FURIA vs FALCONS".into(),
            cards: DcnLongformCards {
                intro_duration: 4.0,
                outro_duration: 2.0,
            },
            events: vec![
                DcnLongformEvent {
                    event_id: event_ids[0],
                    rendered_duration_seconds: 8.5,
                },
                DcnLongformEvent {
                    event_id: event_ids[1],
                    rendered_duration_seconds: 7.5,
                },
            ],
            output: DcnLongformOutput {
                sha256: mp4_hash.clone(),
                planned_duration_seconds: 22.0,
            },
        };

        let out_dir = dir.path().join("handoff");
        let receipt = export_dcn_handoff(&DcnHandoffRequest {
            source_db_path: db_path.clone(),
            output_dir: out_dir.clone(),
            channel_id: None,
            baseline_catalog_path: Some(baseline_path),
            vrf_cli_path: None,
            cs2_root: None,
            map_vpks: BTreeMap::new(),
            include_de_cbble_in_map_pool: true,
            matches: vec![MatchHandoffSpec {
                match_id,
                team_a: "FURIA".into(),
                team_b: "FALCONS".into(),
                map_order: 2,
                player_organizations: orgs,
                landing_overrides: BTreeMap::new(),
                throw_overrides: BTreeMap::new(),
                place_index: Some(sample_place_index("de_cbble")),
                place_index_path: None,
                finalized_segments: BTreeMap::from([(
                    event_ids[0],
                    "clips/r1-smoke.mp4".to_string(),
                )]),
                require_full_ten_players: true,
                require_all_landings_resolved: true,
            }],
            guides: vec![GuideHandoffSpec {
                longform_project_path: None,
                longform_project: Some(longform),
                publish: GuidePublishInput {
                    youtube_video_id: "CbbleGuide01".into(),
                    privacy_status: "public".into(),
                    duration_class: "long".into(),
                    content_class: "utility".into(),
                    selected_title: Some("KSCERATO — Cobblestone Utility Guide".into()),
                    published_at: Some("2026-12-25T18:00:00Z".into()),
                    team_at_match_id: Some("furia".into()),
                    expected_mp4_sha256: Some(mp4_hash),
                    verify_mp4_path: Some(mp4_path),
                    visible: true,
                },
            }],
        })
        .expect("end-to-end Path B handoff succeeds");

        assert!(receipt.path_b_baseline_used);
        assert!(receipt.snapshot_db_path.is_file());
        assert!(receipt.public_catalog_path.is_file());
        assert!(receipt.gates.de_cbble_supported);
        assert_eq!(receipt.baseline_matches_preserved, 1);
        assert_eq!(receipt.baseline_events_preserved, 1);
        assert_eq!(receipt.baseline_videos_preserved, 1);
        assert_eq!(receipt.appended_matches, 1);
        assert_eq!(receipt.appended_events, 2);
        assert_eq!(receipt.appended_videos, 1);

        // Live DB still holds the original un-normalized filename (never mutated).
        let live_conn = open(&db_path).unwrap();
        let live_fname: String = live_conn
            .query_row(
                "SELECT file_name FROM matches WHERE id = ?1",
                params![match_id],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(live_fname, "raw_cbble_demo.dem");

        // Clean snapshot holds canonical filename and no local drive path.
        let snap_conn = Connection::open_with_flags(
            &receipt.snapshot_db_path,
            OpenFlags::SQLITE_OPEN_READ_ONLY,
        )
        .unwrap();
        let (snap_fname, snap_fpath): (String, String) = snap_conn
            .query_row(
                "SELECT file_name, file_path FROM matches WHERE id = ?1",
                params![match_id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        assert_eq!(snap_fname, "furia-vs-falcons-m2-cbble.dem");
        assert!(scan_local_path_leaks(&snap_fpath).is_empty());

        // Public catalog passes brand & zero-local-path gates and preserves baseline verbatim.
        let merged_text = fs::read_to_string(&receipt.public_catalog_path).unwrap();
        assert!(scan_blocked_brand_terms(&merged_text).is_empty());
        assert!(scan_local_path_leaks(&merged_text).is_empty());
        let merged: PublicCatalog = serde_json::from_str(&merged_text).unwrap();
        assert_eq!(merged.matches[0], baseline.matches[0]);
        assert_eq!(merged.utility_events[0], baseline.utility_events[0]);
        assert_eq!(merged.videos[0], baseline.videos[0]);
        assert_eq!(merged.matches.len(), 2);
        assert_eq!(merged.utility_events.len(), 3);
        assert_eq!(merged.videos.len(), 2);
        assert_eq!(
            merged.videos[1]["eventStarts"][event_ids[0].to_string().as_str()],
            4
        );
        assert_eq!(
            merged.videos[1]["eventStarts"][event_ids[1].to_string().as_str()],
            12
        );
    }

    #[test]
    fn path_b_merge_preserves_archived_release_20261029_baseline_verbatim() {
        // Reads archived baseline catalog path from `DCN_BASELINE_CATALOG_PATH`
        // (falling back to local dev archive copy when present) and copies it
        // into a scratch temp dir so the archive is never mutated (§2.5).
        let env_path = std::env::var_os("DCN_BASELINE_CATALOG_PATH").map(PathBuf::from);
        let fallback_paths = [
            PathBuf::from(r"C:\Dev\archive\catalogs\catalog-release-20261029.json"),
            PathBuf::from(r"C:\Dev\archive\catalog-release-20261029.json"),
        ];
        let Some(archive_src) = env_path
            .into_iter()
            .chain(fallback_paths)
            .find(|p| p.is_file())
        else {
            // Skip cleanly in CI environments without local archive files (§2.5).
            return;
        };

        let dir = tempfile::tempdir().unwrap();
        let scratch_baseline = dir.path().join("catalog-release-20261029.json");
        fs::copy(archive_src, &scratch_baseline).expect("copy archived baseline to scratch");

        let baseline_bytes = fs::read(&scratch_baseline).unwrap();
        let baseline: PublicCatalog = serde_json::from_slice(&baseline_bytes).unwrap();
        assert_eq!(baseline.matches.len(), 18);
        assert_eq!(baseline.utility_events.len(), 7310);
        assert_eq!(baseline.videos.len(), 35);

        let db_path = dir.path().join("demostrike.sqlite");
        let (match_id, event_ids, orgs) = build_ten_player_db(
            &db_path,
            "de_inferno",
            r"D:\demos\furia-vs-falcons-m3-inferno.dem",
        );
        assert!(match_id >= MIN_NEW_MATCH_ID);
        assert!(event_ids.iter().all(|&id| id >= MIN_NEW_EVENT_ID));

        let mp4_path = dir.path().join("kscerato-inferno.mp4");
        fs::write(&mp4_path, b"published-inferno-guide-mp4").unwrap();
        let mp4_hash = sha256_file(&mp4_path).unwrap();

        let longform = DcnLongformProject {
            player: "KSCERATO".into(),
            map: "de_inferno".into(),
            match_name: "FURIA vs FALCONS".into(),
            cards: DcnLongformCards {
                intro_duration: 4.0,
                outro_duration: 2.0,
            },
            events: vec![
                DcnLongformEvent {
                    event_id: event_ids[0],
                    rendered_duration_seconds: 8.0,
                },
                DcnLongformEvent {
                    event_id: event_ids[1],
                    rendered_duration_seconds: 7.0,
                },
            ],
            output: DcnLongformOutput {
                sha256: mp4_hash.clone(),
                planned_duration_seconds: 21.0,
            },
        };

        let out_dir = dir.path().join("handoff-release-test");
        let receipt = export_dcn_handoff(&DcnHandoffRequest {
            source_db_path: db_path,
            output_dir: out_dir,
            channel_id: None,
            baseline_catalog_path: Some(scratch_baseline),
            vrf_cli_path: None,
            cs2_root: None,
            map_vpks: BTreeMap::new(),
            include_de_cbble_in_map_pool: true,
            matches: vec![MatchHandoffSpec {
                match_id,
                team_a: "FURIA".into(),
                team_b: "FALCONS".into(),
                map_order: 3,
                player_organizations: orgs,
                landing_overrides: BTreeMap::new(),
                throw_overrides: BTreeMap::new(),
                place_index: Some(sample_place_index("de_inferno")),
                place_index_path: None,
                finalized_segments: BTreeMap::from([(
                    event_ids[0],
                    "clips/r1-smoke.mp4".to_string(),
                )]),
                require_full_ten_players: true,
                require_all_landings_resolved: true,
            }],
            guides: vec![GuideHandoffSpec {
                longform_project_path: None,
                longform_project: Some(longform),
                publish: GuidePublishInput {
                    youtube_video_id: "Wave6Inferno01".into(),
                    privacy_status: "public".into(),
                    duration_class: "long".into(),
                    content_class: "utility".into(),
                    selected_title: Some("KSCERATO — every utility on Inferno".into()),
                    published_at: Some("2026-12-25T18:00:00Z".into()),
                    team_at_match_id: Some("furia".into()),
                    expected_mp4_sha256: Some(mp4_hash),
                    verify_mp4_path: Some(mp4_path),
                    visible: true,
                },
            }],
        })
        .expect("Path B merge against archived release-20261029 succeeds");

        assert_eq!(receipt.baseline_matches_preserved, 18);
        assert_eq!(receipt.baseline_events_preserved, 7310);
        assert_eq!(receipt.baseline_videos_preserved, 35);
        assert_eq!(receipt.appended_matches, 1);
        assert_eq!(receipt.appended_events, 2);
        assert_eq!(receipt.appended_videos, 1);
        assert!(receipt.gates.de_cbble_supported);
        assert_eq!(receipt.gates.blocked_brand_terms_found, 0);
        assert_eq!(receipt.gates.local_path_leaks_found, 0);

        let merged_text = fs::read_to_string(&receipt.public_catalog_path).unwrap();
        assert!(scan_blocked_brand_terms(&merged_text).is_empty());
        assert!(scan_local_path_leaks(&merged_text).is_empty());

        let merged: PublicCatalog = serde_json::from_str(&merged_text).unwrap();
        assert_eq!(merged.matches.len(), 19);
        assert_eq!(merged.utility_events.len(), 7312);
        assert_eq!(merged.videos.len(), 36);

        // Every single published baseline match (18), event (7,310 IDs 1..7310),
        // and guide (35) remains 100% untouched.
        assert_eq!(&merged.matches[..18], &baseline.matches[..]);
        assert_eq!(&merged.utility_events[..7310], &baseline.utility_events[..]);
        assert_eq!(&merged.videos[..35], &baseline.videos[..]);

        // Appended DemoStrike records respect the >= 1001 and >= 1_000_001 floors.
        assert!(merged.matches[18]["id"].as_i64().unwrap() >= MIN_NEW_MATCH_ID);
        assert!(merged.utility_events[7310]["id"].as_i64().unwrap() >= MIN_NEW_EVENT_ID);
        assert!(merged.utility_events[7311]["id"].as_i64().unwrap() >= MIN_NEW_EVENT_ID);
        assert_eq!(merged.videos[35]["youtubeId"], "Wave6Inferno01");
    }
}
