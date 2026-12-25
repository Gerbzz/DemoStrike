//! Legacy CsThrowBack v1 database importer and in-place demo enrichment.
//!
//! Preserves existing annotations and never duplicates throws when linking a
//! legacy match (which lacks `source_sha256` and flight trajectories) to a
//! freshly parsed CS2 demo (ADR-4, Traps T-11, T-25, T-36).

use crate::analysis::AnalyzedMatch;
use crate::db::queries;
use crate::error::{AppError, AppResult};
use rusqlite::{params, Connection, OpenFlags, OptionalExtension, TransactionBehavior};
use std::collections::{HashMap, HashSet};
use std::path::Path;

/// Maximum allowed tick delta when matching a legacy throw to a newly parsed throw.
pub const MAX_ENRICH_TICK_DELTA: i64 = 32;

/// Minimum fraction of legacy throws that must unambiguously match the parsed demo.
pub const MIN_ENRICH_OVERLAP_RATIO: f64 = 0.95;

#[derive(Debug, Clone)]
pub struct LegacyImportReport {
    /// `(old_match_id, new_match_id)` pairs allocated at or above `MIN_NEW_MATCH_ID`.
    pub matches_imported: Vec<(i64, i64)>,
    pub events_imported: usize,
    pub tags_imported: usize,
    pub collections_imported: usize,
    pub render_jobs_imported: usize,
}

#[derive(Debug, Clone)]
pub struct EnrichmentReport {
    pub match_id: i64,
    pub matched_count: usize,
    pub unmatched_existing_ids: Vec<i64>,
    pub extra_parsed_count: usize,
    pub overlap_ratio: f64,
}

fn table_exists(conn: &Connection, table: &str) -> AppResult<bool> {
    let found: Option<String> = conn
        .query_row(
            "SELECT name FROM sqlite_master WHERE type='table' AND name=?1",
            params![table],
            |r| r.get(0),
        )
        .optional()?;
    Ok(found.is_some())
}

fn table_has_column(conn: &Connection, table: &str, column: &str) -> AppResult<bool> {
    let mut stmt = conn.prepare(&format!("PRAGMA table_info({table})"))?;
    let cols = stmt
        .query_map([], |r| r.get::<_, String>(1))?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(cols.iter().any(|c| c == column))
}

/// Import a CsThrowBack v1 (or DemoStrike v1-v11) SQLite database read-only into
/// `target_conn`, allocating every new match ID at `>= MIN_NEW_MATCH_ID` (1001)
/// and every new event ID at `>= MIN_NEW_EVENT_ID` (1,000,001).
pub fn import_csthrowback_db(
    source_db: &Path,
    target_conn: &mut Connection,
) -> AppResult<LegacyImportReport> {
    if !source_db.is_file() {
        return Err(AppError::NotFound(format!(
            "legacy database not found: {}",
            source_db.display()
        )));
    }
    let src = Connection::open_with_flags(source_db, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    for required in ["matches", "players", "rounds", "utility_events"] {
        if !table_exists(&src, required)? {
            return Err(AppError::Invalid(format!(
                "legacy database missing required table '{required}'"
            )));
        }
    }

    let has_observer_slot = table_has_column(&src, "utility_events", "observer_slot")?;
    let has_parser_cap = table_has_column(&src, "matches", "parser_capability")?;
    let has_source_hash = table_has_column(&src, "matches", "source_sha256")?;

    let mut report = LegacyImportReport {
        matches_imported: Vec::new(),
        events_imported: 0,
        tags_imported: 0,
        collections_imported: 0,
        render_jobs_imported: 0,
    };

    let tx = target_conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let mut next_mid = queries::next_match_id(&tx)?;
    let mut next_eid = queries::next_event_id(&tx)?;
    let mut event_id_map: HashMap<i64, i64> = HashMap::new();

    let match_sql = format!(
        "SELECT id, file_path, file_name, map_name, tick_rate, duration_ticks,
                rounds_count, score_ct, score_t, imported_at, {}, {}
         FROM matches ORDER BY id",
        if has_parser_cap {
            "parser_capability"
        } else {
            "'reference-raw-facts'"
        },
        if has_source_hash {
            "source_sha256"
        } else {
            "NULL"
        },
    );
    let mut mstmt = src.prepare(&match_sql)?;
    let old_matches: Vec<(
        i64,
        String,
        String,
        String,
        f64,
        i64,
        i64,
        i64,
        i64,
        String,
        String,
        Option<String>,
    )> = mstmt
        .query_map([], |r| {
            Ok((
                r.get(0)?,
                r.get(1)?,
                r.get(2)?,
                r.get(3)?,
                r.get(4)?,
                r.get(5)?,
                r.get(6)?,
                r.get(7)?,
                r.get(8)?,
                r.get(9)?,
                r.get(10)?,
                r.get(11)?,
            ))
        })?
        .collect::<Result<Vec<_>, _>>()?;

    for (
        old_mid,
        file_path,
        file_name,
        map_name,
        tick_rate,
        duration_ticks,
        rounds_count,
        score_ct,
        score_t,
        imported_at,
        parser_capability,
        source_sha256,
    ) in old_matches
    {
        let new_mid = next_mid;
        next_mid += 1;
        tx.execute(
            "INSERT INTO matches (id, file_path, file_name, map_name, tick_rate,
                duration_ticks, rounds_count, score_ct, score_t, imported_at,
                parser_capability, source_sha256)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12)",
            params![
                new_mid,
                file_path,
                file_name,
                map_name,
                tick_rate,
                duration_ticks,
                rounds_count,
                score_ct,
                score_t,
                imported_at,
                parser_capability,
                source_sha256
            ],
        )?;
        report.matches_imported.push((old_mid, new_mid));

        let mut pstmt = src.prepare("SELECT steamid, name FROM players WHERE match_id = ?1")?;
        let players = pstmt
            .query_map([old_mid], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
            })?
            .collect::<Result<Vec<_>, _>>()?;
        for (steamid, name) in players {
            tx.execute(
                "INSERT OR IGNORE INTO players (match_id, steamid, name) VALUES (?1,?2,?3)",
                params![new_mid, steamid, name],
            )?;
        }

        let mut rstmt = src.prepare(
            "SELECT round_number, start_tick, freeze_end_tick, end_tick,
                    winner, end_reason, ct_equip_value, t_equip_value
             FROM rounds WHERE match_id = ?1",
        )?;
        let rounds = rstmt
            .query_map([old_mid], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, Option<i64>>(1)?,
                    r.get::<_, Option<i64>>(2)?,
                    r.get::<_, Option<i64>>(3)?,
                    r.get::<_, Option<String>>(4)?,
                    r.get::<_, Option<String>>(5)?,
                    r.get::<_, Option<i64>>(6)?,
                    r.get::<_, Option<i64>>(7)?,
                ))
            })?
            .collect::<Result<Vec<_>, _>>()?;
        for (rn, st, ft, et, win, reason, ct_eq, t_eq) in rounds {
            tx.execute(
                "INSERT INTO rounds (match_id, round_number, start_tick, freeze_end_tick,
                    end_tick, winner, end_reason, ct_equip_value, t_equip_value)
                 VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9)",
                params![new_mid, rn, st, ft, et, win, reason, ct_eq, t_eq],
            )?;
        }

        let ev_sql = format!(
            "SELECT id, round_number, utility_type, thrower_steamid, thrower_name, thrower_team,
                    {}, throw_tick, throw_time, throw_x, throw_y, throw_z,
                    detonate_tick, detonate_x, detonate_y, detonate_z,
                    land_x, land_y, land_z, trajectory, bounces,
                    blind_enemy_duration, blind_team_duration, enemies_blinded, teammates_blinded,
                    damage_enemy, damage_team, kills, flash_assists, nearby_players, round_winner, favorite
             FROM utility_events WHERE match_id = ?1 ORDER BY id",
            if has_observer_slot {
                "observer_slot"
            } else {
                "NULL"
            }
        );
        let mut estmt = src.prepare(&ev_sql)?;
        let rows = estmt
            .query_map([old_mid], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, i64>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, String>(4)?,
                    r.get::<_, String>(5)?,
                    r.get::<_, Option<i64>>(6)?,
                    r.get::<_, i64>(7)?,
                    r.get::<_, f64>(8)?,
                    r.get::<_, f64>(9)?,
                    r.get::<_, f64>(10)?,
                    r.get::<_, f64>(11)?,
                    r.get::<_, Option<i64>>(12)?,
                    r.get::<_, Option<f64>>(13)?,
                    r.get::<_, Option<f64>>(14)?,
                    r.get::<_, Option<f64>>(15)?,
                    r.get::<_, Option<f64>>(16)?,
                    r.get::<_, Option<f64>>(17)?,
                    r.get::<_, Option<f64>>(18)?,
                    r.get::<_, String>(19)?,
                    r.get::<_, String>(20)?,
                    r.get::<_, f64>(21)?,
                    r.get::<_, f64>(22)?,
                    r.get::<_, i64>(23)?,
                    r.get::<_, i64>(24)?,
                    r.get::<_, i64>(25)?,
                    r.get::<_, i64>(26)?,
                    r.get::<_, i64>(27)?,
                    r.get::<_, i64>(28)?,
                    r.get::<_, String>(29)?,
                    r.get::<_, Option<String>>(30)?,
                    r.get::<_, i64>(31)?,
                ))
            })?
            .collect::<Result<Vec<_>, _>>()?;

        let mut ins = tx.prepare(
            "INSERT INTO utility_events (
                id, match_id, round_number, utility_type, thrower_steamid, thrower_name,
                thrower_team, observer_slot, throw_tick, throw_time, throw_x, throw_y, throw_z,
                detonate_tick, detonate_x, detonate_y, detonate_z,
                land_x, land_y, land_z, trajectory, bounces,
                blind_enemy_duration, blind_team_duration, enemies_blinded, teammates_blinded,
                damage_enemy, damage_team, kills, flash_assists, nearby_players, round_winner, favorite
             ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17,?18,?19,?20,
                       ?21,?22,?23,?24,?25,?26,?27,?28,?29,?30,?31,?32,?33)",
        )?;
        for row in rows {
            let old_eid = row.0;
            let new_eid = next_eid;
            next_eid += 1;
            ins.execute(params![
                new_eid, new_mid, row.1, row.2, row.3, row.4, row.5, row.6, row.7, row.8, row.9,
                row.10, row.11, row.12, row.13, row.14, row.15, row.16, row.17, row.18, row.19,
                row.20, row.21, row.22, row.23, row.24, row.25, row.26, row.27, row.28, row.29,
                row.30, row.31
            ])?;
            event_id_map.insert(old_eid, new_eid);
            report.events_imported += 1;
        }
    }

    if table_exists(&src, "tags")? && table_exists(&src, "event_tags")? {
        let mut tag_map: HashMap<i64, i64> = HashMap::new();
        let mut stmt = src.prepare("SELECT id, name FROM tags")?;
        let tags = stmt
            .query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))?
            .collect::<Result<Vec<_>, _>>()?;
        for (old_tid, name) in tags {
            tx.execute(
                "INSERT OR IGNORE INTO tags (name) VALUES (?1)",
                params![name],
            )?;
            let new_tid: i64 = tx.query_row(
                "SELECT id FROM tags WHERE name = ?1 COLLATE NOCASE",
                params![name],
                |r| r.get(0),
            )?;
            tag_map.insert(old_tid, new_tid);
            report.tags_imported += 1;
        }
        let mut et_stmt = src.prepare("SELECT event_id, tag_id FROM event_tags")?;
        let links = et_stmt
            .query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?)))?
            .collect::<Result<Vec<_>, _>>()?;
        for (old_eid, old_tid) in links {
            if let (Some(&new_eid), Some(&new_tid)) =
                (event_id_map.get(&old_eid), tag_map.get(&old_tid))
            {
                tx.execute(
                    "INSERT OR IGNORE INTO event_tags (event_id, tag_id) VALUES (?1,?2)",
                    params![new_eid, new_tid],
                )?;
            }
        }
    }

    if table_exists(&src, "collections")? && table_exists(&src, "collection_events")? {
        let mut col_map: HashMap<i64, i64> = HashMap::new();
        let mut stmt = src.prepare("SELECT id, name, created_at FROM collections")?;
        let cols = stmt
            .query_map([], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                ))
            })?
            .collect::<Result<Vec<_>, _>>()?;
        for (old_cid, name, created_at) in cols {
            tx.execute(
                "INSERT INTO collections (name, created_at) VALUES (?1,?2)",
                params![name, created_at],
            )?;
            col_map.insert(old_cid, tx.last_insert_rowid());
            report.collections_imported += 1;
        }
        let mut ce_stmt =
            src.prepare("SELECT collection_id, event_id, position FROM collection_events")?;
        let links = ce_stmt
            .query_map([], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, i64>(1)?,
                    r.get::<_, i64>(2)?,
                ))
            })?
            .collect::<Result<Vec<_>, _>>()?;
        for (old_cid, old_eid, pos) in links {
            if let (Some(&new_cid), Some(&new_eid)) =
                (col_map.get(&old_cid), event_id_map.get(&old_eid))
            {
                tx.execute(
                    "INSERT OR IGNORE INTO collection_events (collection_id, event_id, position)
                     VALUES (?1,?2,?3)",
                    params![new_cid, new_eid, pos],
                )?;
            }
        }
    }

    if table_exists(&src, "render_jobs")? && table_exists(&src, "render_job_events")? {
        let mut job_map: HashMap<i64, i64> = HashMap::new();
        let mut stmt = src.prepare(
            "SELECT id, status, progress, settings, output_dir, error, created_at FROM render_jobs",
        )?;
        let jobs = stmt
            .query_map([], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, f64>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, String>(4)?,
                    r.get::<_, Option<String>>(5)?,
                    r.get::<_, String>(6)?,
                ))
            })?
            .collect::<Result<Vec<_>, _>>()?;
        for (old_jid, status, progress, settings, output_dir, error, created_at) in jobs {
            tx.execute(
                "INSERT INTO render_jobs (status, progress, settings, output_dir, error, created_at)
                 VALUES (?1,?2,?3,?4,?5,?6)",
                params![status, progress, settings, output_dir, error, created_at],
            )?;
            job_map.insert(old_jid, tx.last_insert_rowid());
            report.render_jobs_imported += 1;
        }
        let mut je_stmt = src.prepare("SELECT job_id, event_id, position FROM render_job_events")?;
        let links = je_stmt
            .query_map([], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, i64>(1)?,
                    r.get::<_, i64>(2)?,
                ))
            })?
            .collect::<Result<Vec<_>, _>>()?;
        for (old_jid, old_eid, pos) in links {
            if let (Some(&new_jid), Some(&new_eid)) =
                (job_map.get(&old_jid), event_id_map.get(&old_eid))
            {
                tx.execute(
                    "INSERT OR IGNORE INTO render_job_events (job_id, event_id, position)
                     VALUES (?1,?2,?3)",
                    params![new_jid, new_eid, pos],
                )?;
            }
        }
    }

    tx.commit()?;
    Ok(report)
}

/// Enrich an existing legacy match in place from a freshly parsed demo without
/// creating duplicate matches or utility events, and preserving existing event
/// IDs, favorites, tags, collections, and render-job references.
///
/// Link validation requires matching map, tick rate (within 0.5), player set,
/// and at least 95% unambiguous throw overlap within 32 ticks (ADR-4 / T-25 / T-36).
pub fn enrich_match_in_place(
    conn: &mut Connection,
    match_id: i64,
    source_sha256: &str,
    parser_capability: &str,
    analyzed: &AnalyzedMatch,
) -> AppResult<EnrichmentReport> {
    if source_sha256.len() != 64 || !source_sha256.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(AppError::Invalid(
            "enrichment requires a valid 64-character hex source_sha256".into(),
        ));
    }
    let normalized_hash = source_sha256.to_ascii_lowercase();
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;

    let (existing_map, existing_tick_rate, existing_hash): (String, f64, Option<String>) = tx
        .query_row(
            "SELECT map_name, tick_rate, source_sha256 FROM matches WHERE id = ?1",
            params![match_id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .map_err(|e| match e {
            rusqlite::Error::QueryReturnedNoRows => AppError::NotFound(format!("match {match_id}")),
            other => AppError::Db(other),
        })?;

    if let Some(other_id) = tx
        .query_row(
            "SELECT id FROM matches WHERE source_sha256 = ?1 AND id != ?2",
            params![normalized_hash, match_id],
            |r| r.get::<_, i64>(0),
        )
        .optional()?
    {
        return Err(AppError::Invalid(format!(
            "source_sha256 is already linked to a different match {other_id}"
        )));
    }

    if let Some(old_hash) = existing_hash {
        if old_hash.to_ascii_lowercase() != normalized_hash {
            return Err(AppError::Invalid(format!(
                "match {match_id} is already bound to a different demo hash"
            )));
        }
    }

    if !existing_map.eq_ignore_ascii_case(&analyzed.map_name) {
        return Err(AppError::Invalid(format!(
            "demo map '{}' does not match existing match {match_id} map '{existing_map}'",
            analyzed.map_name
        )));
    }
    if (existing_tick_rate - analyzed.tick_rate).abs() > 0.5 {
        return Err(AppError::Invalid(format!(
            "demo tick rate {} does not match existing match {match_id} tick rate {existing_tick_rate}",
            analyzed.tick_rate
        )));
    }

    let existing_players: HashSet<String> = {
        let mut stmt = tx.prepare("SELECT steamid FROM players WHERE match_id = ?1")?;
        stmt.query_map([match_id], |r| r.get::<_, String>(0))?
            .collect::<Result<HashSet<_>, _>>()?
    };
    let parsed_players: HashSet<&str> =
        analyzed.players.iter().map(|p| p.steamid.as_str()).collect();
    if !existing_players.is_empty()
        && existing_players
            .iter()
            .any(|sid| !parsed_players.contains(sid.as_str()))
    {
        return Err(AppError::Invalid(format!(
            "demo players do not agree with existing match {match_id}; refusing to link"
        )));
    }

    let existing_events: Vec<(i64, i64, String, String, i64)> = {
        let mut stmt = tx.prepare(
            "SELECT id, round_number, thrower_steamid, utility_type, throw_tick
             FROM utility_events WHERE match_id = ?1 ORDER BY round_number, throw_tick, id",
        )?;
        stmt.query_map([match_id], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))
        })?
        .collect::<Result<Vec<_>, _>>()?
    };
    if existing_events.is_empty() {
        return Err(AppError::Invalid(format!(
            "existing match {match_id} has no throws to verify enrichment overlap"
        )));
    }

    // Collect candidate matches within MAX_ENRICH_TICK_DELTA and match greedily by smallest tick diff.
    let mut candidates: Vec<(i64, usize, usize)> = Vec::new();
    for (ei, (_eid, round, steamid, util, tick)) in existing_events.iter().enumerate() {
        for (pi, ev) in analyzed.events.iter().enumerate() {
            if ev.round_number == *round
                && ev.thrower_steamid == *steamid
                && ev.utility_type.as_str() == util.as_str()
            {
                let diff = (ev.throw_tick - *tick).abs();
                if diff <= MAX_ENRICH_TICK_DELTA {
                    candidates.push((diff, ei, pi));
                }
            }
        }
    }
    candidates.sort_by_key(|&(diff, ei, pi)| (diff, ei, pi));

    let mut matched_existing: Vec<Option<usize>> = vec![None; existing_events.len()];
    let mut used_parsed: HashSet<usize> = HashSet::new();
    for (_diff, ei, pi) in candidates {
        if matched_existing[ei].is_none() && used_parsed.insert(pi) {
            matched_existing[ei] = Some(pi);
        }
    }

    let matched_count = matched_existing.iter().filter(|m| m.is_some()).count();
    let overlap_ratio = matched_count as f64 / existing_events.len() as f64;
    if overlap_ratio < MIN_ENRICH_OVERLAP_RATIO {
        return Err(AppError::Invalid(format!(
            "only {matched_count}/{} ({:.1}%) legacy throws matched within {MAX_ENRICH_TICK_DELTA} ticks (need {:.0}%); refusing to link match {match_id}",
            existing_events.len(),
            overlap_ratio * 100.0,
            MIN_ENRICH_OVERLAP_RATIO * 100.0
        )));
    }

    let mut unmatched_existing_ids = Vec::new();
    tx.execute(
        "UPDATE matches SET source_sha256=?1, parser_capability=?2, effect_attribution_version=2,
                duration_ticks=?3, rounds_count=?4, score_ct=?5, score_t=?6
         WHERE id=?7",
        params![
            normalized_hash,
            parser_capability,
            analyzed.duration_ticks,
            analyzed.rounds.len() as i64,
            analyzed.score_ct,
            analyzed.score_t,
            match_id
        ],
    )?;

    {
        let mut p_ins = tx.prepare(
            "INSERT OR IGNORE INTO players (match_id, steamid, name) VALUES (?1,?2,?3)",
        )?;
        for p in &analyzed.players {
            p_ins.execute(params![match_id, p.steamid, p.name])?;
        }
    }

    {
        let mut upd = tx.prepare(
            "UPDATE utility_events SET
                observer_slot=?1, detonate_tick=?2, detonate_x=?3, detonate_y=?4, detonate_z=?5,
                land_x=?6, land_y=?7, land_z=?8, trajectory=?9, bounces=?10,
                projectile_entity_id=?11, stable_event_key=?12,
                throw_pitch=?13, throw_yaw=?14, throw_vel_x=?15, throw_vel_y=?16, throw_vel_z=?17,
                throw_is_ducking=?18, throw_is_airborne=?19, throw_callout_id=?20,
                blind_enemy_duration=?21, blind_team_duration=?22,
                enemies_blinded=?23, teammates_blinded=?24,
                damage_enemy=?25, damage_team=?26, kills=?27, flash_assists=?28,
                blind_attribution_complete=?29, damage_attribution_complete=?30,
                kill_attribution_complete=?31, assist_attribution_complete=?32,
                nearby_players=?33
             WHERE id=?34",
        )?;
        for (ei, (eid, _r, _s, _u, _t)) in existing_events.iter().enumerate() {
            let Some(pi) = matched_existing[ei] else {
                unmatched_existing_ids.push(*eid);
                continue;
            };
            let ev = &analyzed.events[pi];
            let stable_key = queries::stable_event_key(
                &normalized_hash,
                ev.round_number,
                ev.throw_tick,
                &ev.thrower_steamid,
                ev.utility_type.as_str(),
            );
            let callout_id = queries::upsert_callout_if_known_map(
                &tx,
                &analyzed.map_name,
                ev.last_place_name.as_deref(),
            )?;
            upd.execute(params![
                ev.observer_slot,
                ev.detonate_tick,
                ev.detonate_pos.map(|p| p.x),
                ev.detonate_pos.map(|p| p.y),
                ev.detonate_pos.map(|p| p.z),
                ev.land_pos.map(|p| p.x),
                ev.land_pos.map(|p| p.y),
                ev.land_pos.map(|p| p.z),
                serde_json::to_string(&ev.trajectory)?,
                serde_json::to_string(&ev.bounces)?,
                ev.projectile_entity_id,
                stable_key,
                ev.throw_pitch,
                ev.throw_yaw,
                ev.throw_vel_x,
                ev.throw_vel_y,
                ev.throw_vel_z,
                ev.throw_is_ducking.map(i64::from),
                ev.throw_is_airborne.map(i64::from),
                callout_id,
                ev.blind_enemy_duration,
                ev.blind_team_duration,
                ev.enemies_blinded,
                ev.teammates_blinded,
                ev.damage_enemy,
                ev.damage_team,
                ev.kills,
                ev.flash_assists,
                ev.blind_attribution_complete,
                ev.damage_attribution_complete,
                ev.kill_attribution_complete,
                ev.assist_attribution_complete,
                serde_json::to_string(&ev.nearby_players)?,
                eid,
            ])?;
        }
    }

    let extra_parsed_count = analyzed.events.len().saturating_sub(used_parsed.len());
    tx.commit()?;
    Ok(EnrichmentReport {
        match_id,
        matched_count,
        unmatched_existing_ids,
        extra_parsed_count,
        overlap_ratio,
    })
}
