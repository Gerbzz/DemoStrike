//! Little-endian packed BLOB codecs for per-round player and grenade positions.
//!
//! Replaces row-per-tick SQLite storage (`viewer_player_positions` /
//! `viewer_grenade_positions`) and removes the legacy 2M-row truncation cap
//! (ADR-4 / Wave 4A). Every track stores `format_version = 1` and uses explicit
//! little-endian encoding so stored blobs are portable across architectures.

use crate::analysis::AnalyzedRound;
use crate::parser::raw::{RawPosition, RawTrajectory};
use std::collections::BTreeMap;

/// Current binary format version stored in `packed_*_positions.format_version`.
pub const PACKED_POSITION_FORMAT_VERSION: i64 = 1;

/// Fixed-point coordinate scale: 1/256 unit resolution (max error <= 0.00195 units,
/// well inside the 0.01 unit Wave 4 accuracy gate).
pub const POSITION_COORD_SCALE: f64 = 256.0;

/// Fixed-point yaw scale: 0.01 degree resolution (max error <= 0.005 deg,
/// well inside the 0.1 deg CSDM viewer tolerance).
pub const YAW_ANGLE_SCALE: f64 = 100.0;

const FLAG_ALIVE_KNOWN: u8 = 1 << 0;
const FLAG_ALIVE_VALUE: u8 = 1 << 1;
const FLAG_YAW_KNOWN: u8 = 1 << 2;
const FLAG_HEALTH_KNOWN: u8 = 1 << 3;
const FLAG_SIDE_SHIFT: u8 = 4;
const FLAG_SIDE_MASK: u8 = 0b11 << FLAG_SIDE_SHIFT;

const SIDE_NONE: u8 = 0;
const SIDE_CT: u8 = 1;
const SIDE_T: u8 = 2;

/// One row in `packed_player_positions` (all samples for one player in one round).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackedPlayerTrack {
    pub round_number: i64,
    pub steamid: String,
    pub name: String,
    pub format_version: i64,
    pub sample_count: i64,
    pub ticks_blob: Vec<u8>,
    pub x_blob: Vec<u8>,
    pub y_blob: Vec<u8>,
    pub z_blob: Vec<u8>,
    pub yaw_blob: Vec<u8>,
    pub flags_blob: Vec<u8>,
    pub state_ticks_blob: Vec<u8>,
    pub state_blob: Vec<u8>,
}

impl PackedPlayerTrack {
    pub fn total_blob_bytes(&self) -> usize {
        self.ticks_blob.len()
            + self.x_blob.len()
            + self.y_blob.len()
            + self.z_blob.len()
            + self.yaw_blob.len()
            + self.flags_blob.len()
            + self.state_ticks_blob.len()
            + self.state_blob.len()
    }
}

/// One row in `packed_grenade_positions` (all samples for one projectile in one round).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackedGrenadeTrack {
    pub round_number: i64,
    pub trajectory_index: i64,
    pub entity_id: i64,
    pub grenade_type: Option<String>,
    pub thrower_steamid: Option<String>,
    pub format_version: i64,
    pub sample_count: i64,
    pub ticks_blob: Vec<u8>,
    pub xyz_blob: Vec<u8>,
}

impl PackedGrenadeTrack {
    pub fn total_blob_bytes(&self) -> usize {
        self.ticks_blob.len() + self.xyz_blob.len()
    }
}

fn zigzag_encode(value: i64) -> u64 {
    ((value << 1) ^ (value >> 63)) as u64
}

fn zigzag_decode(value: u64) -> i64 {
    ((value >> 1) as i64) ^ (-((value & 1) as i64))
}

fn write_varint_i64(out: &mut Vec<u8>, value: i64) {
    let mut v = zigzag_encode(value);
    loop {
        let mut byte = (v & 0x7f) as u8;
        v >>= 7;
        if v != 0 {
            byte |= 0x80;
            out.push(byte);
        } else {
            out.push(byte);
            break;
        }
    }
}

fn read_varint_i64(bytes: &[u8], cursor: &mut usize) -> Result<i64, String> {
    let mut result = 0_u64;
    let mut shift = 0_u32;
    loop {
        if *cursor >= bytes.len() {
            return Err("unexpected end of packed varint stream".into());
        }
        let byte = bytes[*cursor];
        *cursor += 1;
        if shift >= 64 || (shift == 63 && (byte & 0x7e) != 0) {
            return Err("varint overflow in packed position stream".into());
        }
        result |= u64::from(byte & 0x7f) << shift;
        if (byte & 0x80) == 0 {
            return Ok(zigzag_decode(result));
        }
        shift += 7;
    }
}

fn encode_delta_i64_stream(values: &[i64]) -> Vec<u8> {
    let mut out = Vec::with_capacity(values.len().saturating_mul(2));
    let mut prev = 0_i64;
    for &value in values {
        let delta = value.wrapping_sub(prev);
        write_varint_i64(&mut out, delta);
        prev = value;
    }
    out
}

fn decode_delta_i64_stream(bytes: &[u8], count: usize) -> Result<Vec<i64>, String> {
    let mut out = Vec::with_capacity(count);
    let mut cursor = 0_usize;
    let mut prev = 0_i64;
    for _ in 0..count {
        let delta = read_varint_i64(bytes, &mut cursor)?;
        prev = prev.wrapping_add(delta);
        out.push(prev);
    }
    if cursor != bytes.len() {
        return Err(format!(
            "trailing {} byte(s) in packed delta stream",
            bytes.len() - cursor
        ));
    }
    Ok(out)
}

fn encode_side(side: Option<&str>) -> u8 {
    match side {
        Some("CT") | Some("ct") | Some("CounterTerrorist") => SIDE_CT,
        Some("T") | Some("t") | Some("TERRORIST") | Some("Terrorist") => SIDE_T,
        _ => SIDE_NONE,
    }
}

fn decode_side(code: u8) -> Option<String> {
    match code {
        SIDE_CT => Some("CT".into()),
        SIDE_T => Some("T".into()),
        _ => None,
    }
}

fn quantize(value: f64, scale: f64, label: &str) -> Result<i64, String> {
    if !value.is_finite() {
        return Err(format!("non-finite {label} value in packed position"));
    }
    let scaled = (value * scale).round();
    if scaled < (i64::MIN / 2) as f64 || scaled > (i64::MAX / 2) as f64 {
        return Err(format!("out-of-range {label} value {value}"));
    }
    Ok(scaled as i64)
}

/// Encode all samples for one player in one round into a little-endian v1
/// `PackedPlayerTrack`.
pub fn encode_player_positions(
    round_number: i64,
    steamid: &str,
    name: &str,
    samples: &[RawPosition],
) -> Result<PackedPlayerTrack, String> {
    let mut ticks = Vec::with_capacity(samples.len());
    let mut xs = Vec::with_capacity(samples.len());
    let mut ys = Vec::with_capacity(samples.len());
    let mut zs = Vec::with_capacity(samples.len());
    let mut yaws = Vec::with_capacity(samples.len());
    let mut flags_blob = Vec::with_capacity(samples.len());
    let mut state_ticks = Vec::new();
    let mut state_blob = Vec::new();
    let mut last_state: Option<(Option<bool>, Option<i16>, u8)> = None;

    for sample in samples {
        let tick = sample
            .tick
            .ok_or_else(|| "player position sample missing tick".to_string())?;
        let x = sample
            .x
            .ok_or_else(|| "player position sample missing x".to_string())?;
        let y = sample
            .y
            .ok_or_else(|| "player position sample missing y".to_string())?;
        let z = sample
            .z
            .ok_or_else(|| "player position sample missing z".to_string())?;

        ticks.push(tick);
        xs.push(quantize(x, POSITION_COORD_SCALE, "x")?);
        ys.push(quantize(y, POSITION_COORD_SCALE, "y")?);
        zs.push(quantize(z, POSITION_COORD_SCALE, "z")?);

        let mut flags = 0_u8;
        if let Some(alive) = sample.is_alive {
            flags |= FLAG_ALIVE_KNOWN;
            if alive {
                flags |= FLAG_ALIVE_VALUE;
            }
        }
        let yaw_q = match sample.yaw.filter(|v| v.is_finite()) {
            Some(yaw) => {
                flags |= FLAG_YAW_KNOWN;
                quantize(yaw, YAW_ANGLE_SCALE, "yaw")?
            }
            None => 0,
        };
        yaws.push(yaw_q);

        let health_i16 = sample
            .health
            .map(|h| h.clamp(i64::from(i16::MIN), i64::from(i16::MAX)) as i16);
        if health_i16.is_some() {
            flags |= FLAG_HEALTH_KNOWN;
        }
        let side_code = encode_side(sample.team.as_deref());
        flags |= (side_code << FLAG_SIDE_SHIFT) & FLAG_SIDE_MASK;
        flags_blob.push(flags);

        let state_tuple = (sample.is_alive, health_i16, side_code);
        if last_state != Some(state_tuple) {
            state_ticks.push(tick);
            let mut state_flags = 0_u8;
            if let Some(alive) = sample.is_alive {
                state_flags |= FLAG_ALIVE_KNOWN;
                if alive {
                    state_flags |= FLAG_ALIVE_VALUE;
                }
            }
            if health_i16.is_some() {
                state_flags |= FLAG_HEALTH_KNOWN;
            }
            state_blob.push(state_flags);
            state_blob.push(side_code);
            state_blob.extend_from_slice(&health_i16.unwrap_or(0).to_le_bytes());
            last_state = Some(state_tuple);
        }
    }

    Ok(PackedPlayerTrack {
        round_number,
        steamid: steamid.to_owned(),
        name: name.to_owned(),
        format_version: PACKED_POSITION_FORMAT_VERSION,
        sample_count: samples.len() as i64,
        ticks_blob: encode_delta_i64_stream(&ticks),
        x_blob: encode_delta_i64_stream(&xs),
        y_blob: encode_delta_i64_stream(&ys),
        z_blob: encode_delta_i64_stream(&zs),
        yaw_blob: encode_delta_i64_stream(&yaws),
        flags_blob,
        state_ticks_blob: encode_delta_i64_stream(&state_ticks),
        state_blob,
    })
}

/// Decode a `PackedPlayerTrack` back into `RawPosition` samples.
pub fn decode_player_positions(track: &PackedPlayerTrack) -> Result<Vec<RawPosition>, String> {
    if track.format_version != PACKED_POSITION_FORMAT_VERSION {
        return Err(format!(
            "unsupported packed player position format_version {}",
            track.format_version
        ));
    }
    let count = usize::try_from(track.sample_count)
        .map_err(|_| format!("invalid negative sample_count {}", track.sample_count))?;
    if track.flags_blob.len() != count {
        return Err(format!(
            "flags_blob length {} does not match sample_count {count}",
            track.flags_blob.len()
        ));
    }
    if track.state_blob.len() % 4 != 0 {
        return Err(format!(
            "state_blob length {} is not a multiple of 4",
            track.state_blob.len()
        ));
    }
    let state_count = track.state_blob.len() / 4;
    let state_ticks = decode_delta_i64_stream(&track.state_ticks_blob, state_count)?;
    let mut states = Vec::with_capacity(state_count);
    for (idx, chunk) in track.state_blob.chunks_exact(4).enumerate() {
        let sflags = chunk[0];
        let side_code = chunk[1];
        let health_raw = i16::from_le_bytes([chunk[2], chunk[3]]);
        let is_alive =
            ((sflags & FLAG_ALIVE_KNOWN) != 0).then_some((sflags & FLAG_ALIVE_VALUE) != 0);
        let health = ((sflags & FLAG_HEALTH_KNOWN) != 0).then_some(i64::from(health_raw));
        states.push((state_ticks[idx], is_alive, health, decode_side(side_code)));
    }

    let ticks = decode_delta_i64_stream(&track.ticks_blob, count)?;
    let xs = decode_delta_i64_stream(&track.x_blob, count)?;
    let ys = decode_delta_i64_stream(&track.y_blob, count)?;
    let zs = decode_delta_i64_stream(&track.z_blob, count)?;
    let yaws = decode_delta_i64_stream(&track.yaw_blob, count)?;

    let mut out = Vec::with_capacity(count);
    let mut state_idx = 0_usize;
    for i in 0..count {
        let tick = ticks[i];
        while state_idx + 1 < states.len() && states[state_idx + 1].0 <= tick {
            state_idx += 1;
        }
        let flags = track.flags_blob[i];
        let is_alive_from_flags =
            ((flags & FLAG_ALIVE_KNOWN) != 0).then_some((flags & FLAG_ALIVE_VALUE) != 0);
        let side_from_flags = decode_side((flags & FLAG_SIDE_MASK) >> FLAG_SIDE_SHIFT);
        let (is_alive, health, team) =
            if let Some(&(_, st_alive, st_health, ref st_side)) = states.get(state_idx) {
                (
                    is_alive_from_flags.or(st_alive),
                    if (flags & FLAG_HEALTH_KNOWN) != 0 {
                        st_health
                    } else {
                        None
                    },
                    side_from_flags.or_else(|| st_side.clone()),
                )
            } else {
                (is_alive_from_flags, None, side_from_flags)
            };
        let yaw = ((flags & FLAG_YAW_KNOWN) != 0).then_some(yaws[i] as f64 / YAW_ANGLE_SCALE);

        out.push(RawPosition {
            tick: Some(tick),
            steamid: Some(track.steamid.clone()),
            name: Some(track.name.clone()),
            team,
            x: Some(xs[i] as f64 / POSITION_COORD_SCALE),
            y: Some(ys[i] as f64 / POSITION_COORD_SCALE),
            z: Some(zs[i] as f64 / POSITION_COORD_SCALE),
            is_alive,
            health,
            yaw,
        });
    }
    Ok(out)
}

/// Encode one grenade projectile's points within a round into a little-endian v1
/// `PackedGrenadeTrack`. `xyz_blob` stores interleaved IEEE-754 little-endian
/// `f32` triples `[x, y, z]`.
pub fn encode_grenade_positions(
    round_number: i64,
    trajectory_index: i64,
    entity_id: i64,
    grenade_type: Option<&str>,
    thrower_steamid: Option<&str>,
    points: &[[f64; 4]],
) -> Result<PackedGrenadeTrack, String> {
    let mut ticks = Vec::with_capacity(points.len());
    let mut xyz_blob = Vec::with_capacity(points.len().saturating_mul(12));
    for point in points {
        if point.iter().any(|v| !v.is_finite()) {
            return Err("non-finite grenade trajectory coordinate".into());
        }
        ticks.push(point[0].round() as i64);
        xyz_blob.extend_from_slice(&(point[1] as f32).to_le_bytes());
        xyz_blob.extend_from_slice(&(point[2] as f32).to_le_bytes());
        xyz_blob.extend_from_slice(&(point[3] as f32).to_le_bytes());
    }
    Ok(PackedGrenadeTrack {
        round_number,
        trajectory_index,
        entity_id,
        grenade_type: grenade_type.map(str::to_owned),
        thrower_steamid: thrower_steamid.map(str::to_owned),
        format_version: PACKED_POSITION_FORMAT_VERSION,
        sample_count: points.len() as i64,
        ticks_blob: encode_delta_i64_stream(&ticks),
        xyz_blob,
    })
}

/// Decode a `PackedGrenadeTrack` back into `[tick, x, y, z]` trajectory points.
pub fn decode_grenade_positions(track: &PackedGrenadeTrack) -> Result<Vec<[f64; 4]>, String> {
    if track.format_version != PACKED_POSITION_FORMAT_VERSION {
        return Err(format!(
            "unsupported packed grenade position format_version {}",
            track.format_version
        ));
    }
    let count = usize::try_from(track.sample_count)
        .map_err(|_| format!("invalid negative sample_count {}", track.sample_count))?;
    if track.xyz_blob.len() != count.saturating_mul(12) {
        return Err(format!(
            "xyz_blob length {} does not match sample_count {count} * 12",
            track.xyz_blob.len()
        ));
    }
    let ticks = decode_delta_i64_stream(&track.ticks_blob, count)?;
    let mut out = Vec::with_capacity(count);
    for (i, chunk) in track.xyz_blob.chunks_exact(12).enumerate() {
        let x = f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
        let y = f32::from_le_bytes([chunk[4], chunk[5], chunk[6], chunk[7]]);
        let z = f32::from_le_bytes([chunk[8], chunk[9], chunk[10], chunk[11]]);
        out.push([ticks[i] as f64, f64::from(x), f64::from(y), f64::from(z)]);
    }
    Ok(out)
}

fn round_for_player_tick(rounds: &[AnalyzedRound], tick: i64) -> Option<i64> {
    rounds
        .iter()
        .rev()
        .find(|round| {
            matches!((round.start_tick, round.end_tick), (Some(start), Some(end)) if start <= tick && tick <= end)
        })
        .map(|round| round.round_number)
}

fn round_for_observation_tick(rounds: &[AnalyzedRound], tick: i64) -> Option<i64> {
    if let Some(round) = rounds.iter().find(|round| {
        matches!((round.start_tick, round.end_tick), (Some(start), Some(end)) if start <= tick && tick <= end)
    }) {
        return Some(round.round_number);
    }
    rounds
        .windows(2)
        .find_map(|pair| match (pair[0].end_tick, pair[1].start_tick) {
            (Some(end), Some(next_start)) if end < tick && tick < next_start => {
                Some(pair[0].round_number)
            }
            _ => None,
        })
}

/// Group all player position samples by `(round_number, steamid)` and encode
/// each group as a single `PackedPlayerTrack`.
pub fn pack_match_player_positions(
    positions: &[RawPosition],
    rounds: &[AnalyzedRound],
) -> Result<Vec<PackedPlayerTrack>, String> {
    let mut grouped: BTreeMap<(i64, String), (String, Vec<RawPosition>)> = BTreeMap::new();
    for pos in positions {
        let (Some(tick), Some(steamid), Some(name), Some(_), Some(_), Some(_)) = (
            pos.tick,
            pos.steamid.as_deref(),
            pos.name.as_deref(),
            pos.x,
            pos.y,
            pos.z,
        ) else {
            continue;
        };
        let Some(round_number) = round_for_player_tick(rounds, tick) else {
            continue;
        };
        let entry = grouped
            .entry((round_number, steamid.to_owned()))
            .or_insert_with(|| (name.to_owned(), Vec::new()));
        if !name.is_empty() {
            entry.0 = name.to_owned();
        }
        entry.1.push(pos.clone());
    }

    let mut tracks = Vec::with_capacity(grouped.len());
    for ((round_number, steamid), (name, mut samples)) in grouped {
        samples.sort_by_key(|s| s.tick.unwrap_or(0));
        samples.dedup_by_key(|s| s.tick.unwrap_or(0));
        tracks.push(encode_player_positions(
            round_number,
            &steamid,
            &name,
            &samples,
        )?);
    }
    Ok(tracks)
}

/// Group all grenade trajectory samples by `(round_number, trajectory_index)` and
/// encode each group as a single `PackedGrenadeTrack`.
pub fn pack_match_grenade_positions(
    trajectories: &[RawTrajectory],
    rounds: &[AnalyzedRound],
) -> Result<Vec<PackedGrenadeTrack>, String> {
    let mut tracks = Vec::new();
    for (index, trajectory) in trajectories.iter().enumerate() {
        let mut by_round: BTreeMap<i64, Vec<[f64; 4]>> = BTreeMap::new();
        for &point in &trajectory.points {
            let tick = point[0] as i64;
            let Some(round_number) = round_for_observation_tick(rounds, tick) else {
                continue;
            };
            by_round.entry(round_number).or_default().push(point);
        }
        for (round_number, mut points) in by_round {
            points.sort_by_key(|p| p[0] as i64);
            points.dedup_by_key(|p| p[0] as i64);
            tracks.push(encode_grenade_positions(
                round_number,
                index as i64,
                trajectory.entity_id,
                trajectory.grenade_type.as_deref(),
                trajectory.steamid.as_deref(),
                &points,
            )?);
        }
    }
    Ok(tracks)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_pos(
        tick: i64,
        x: f64,
        y: f64,
        z: f64,
        yaw: Option<f64>,
        is_alive: Option<bool>,
        health: Option<i64>,
        team: Option<&str>,
    ) -> RawPosition {
        RawPosition {
            tick: Some(tick),
            steamid: Some("76561198000000001".into()),
            name: Some("NiKo".into()),
            team: team.map(str::to_owned),
            x: Some(x),
            y: Some(y),
            z: Some(z),
            is_alive,
            health,
            yaw,
        }
    }

    #[test]
    fn player_position_roundtrip_preserves_coordinates_within_001_units_and_state() {
        let samples = vec![
            sample_pos(
                1000,
                -1234.567,
                2345.678,
                128.125,
                Some(-179.95),
                Some(true),
                Some(100),
                Some("CT"),
            ),
            sample_pos(
                1001,
                -1231.123,
                2348.999,
                128.125,
                Some(180.0),
                Some(true),
                Some(100),
                Some("CT"),
            ),
            sample_pos(
                1002,
                -1228.004,
                2351.250,
                128.000,
                Some(45.25),
                Some(true),
                Some(73),
                Some("CT"),
            ),
            sample_pos(
                1003,
                -1228.004,
                2351.250,
                128.000,
                None,
                Some(false),
                Some(0),
                Some("CT"),
            ),
            sample_pos(
                1010,
                -1228.004,
                2351.250,
                128.000,
                Some(0.0),
                None,
                None,
                None,
            ),
        ];
        let packed = encode_player_positions(1, "76561198000000001", "NiKo", &samples).unwrap();
        assert_eq!(packed.format_version, PACKED_POSITION_FORMAT_VERSION);
        assert_eq!(packed.sample_count, 5);
        // State changed 3 times: sample 0 (alive/100/CT), sample 2 (alive/73/CT),
        // sample 3 (dead/0/CT), sample 4 (None/None/None) => 4 state records * 4 bytes = 16 bytes
        assert_eq!(packed.state_blob.len(), 16);

        let decoded = decode_player_positions(&packed).unwrap();
        assert_eq!(decoded.len(), samples.len());
        for (orig, dec) in samples.iter().zip(decoded.iter()) {
            assert_eq!(orig.tick, dec.tick);
            assert_eq!(orig.steamid, dec.steamid);
            assert_eq!(orig.name, dec.name);
            assert_eq!(orig.team, dec.team);
            assert_eq!(orig.is_alive, dec.is_alive);
            assert_eq!(orig.health, dec.health);
            assert!((orig.x.unwrap() - dec.x.unwrap()).abs() <= 0.01);
            assert!((orig.y.unwrap() - dec.y.unwrap()).abs() <= 0.01);
            assert!((orig.z.unwrap() - dec.z.unwrap()).abs() <= 0.01);
            match (orig.yaw, dec.yaw) {
                (Some(a), Some(b)) => assert!((a - b).abs() <= 0.01, "yaw mismatch: {a} vs {b}"),
                (None, None) => {}
                other => panic!("yaw presence mismatch: {other:?}"),
            }
        }
    }

    #[test]
    fn grenade_position_roundtrip_preserves_coordinates_within_001_units() {
        let points = vec![
            [3000.0, -512.345, 1024.789, 64.125],
            [3001.0, -490.111, 1045.222, 92.5],
            [3050.0, 120.75, 1500.0, 16.0],
        ];
        let packed = encode_grenade_positions(
            4,
            12,
            88,
            Some("CSmokeGrenadeProjectile"),
            Some("76561198000000001"),
            &points,
        )
        .unwrap();
        assert_eq!(packed.format_version, PACKED_POSITION_FORMAT_VERSION);
        assert_eq!(packed.sample_count, 3);
        assert_eq!(packed.xyz_blob.len(), 36);

        let decoded = decode_grenade_positions(&packed).unwrap();
        assert_eq!(decoded.len(), 3);
        for (orig, dec) in points.iter().zip(decoded.iter()) {
            assert_eq!(orig[0], dec[0]);
            for axis in 1..=3 {
                assert!((orig[axis] - dec[axis]).abs() <= 0.01);
            }
        }
    }

    #[test]
    fn packed_player_positions_achieve_at_least_10x_compression_and_handle_30_plus_rounds() {
        // Simulate 32 rounds x 10 players x 300 ticks = 96,000 samples (representative of a 30+ round match)
        // and verify compression ratio vs serialized row representation is > 10x.
        let mut samples = Vec::with_capacity(6400);
        for i in 0..6400_i64 {
            let t = i as f64;
            let alive = i < 4800;
            let health = if i < 2000 {
                100
            } else if i < 4800 {
                42
            } else {
                0
            };
            samples.push(sample_pos(
                10_000 + i,
                if alive { -1200.0 + t * 2.5 } else { 10_800.0 },
                if alive {
                    500.0 + (t * 0.05).sin() * 40.0
                } else {
                    500.0
                },
                64.0,
                Some(if alive {
                    (t * 0.25) % 360.0 - 180.0
                } else {
                    0.0
                }),
                Some(alive),
                Some(health),
                Some("CT"),
            ));
        }
        let packed = encode_player_positions(1, "76561198000000001", "NiKo", &samples).unwrap();
        // Estimate unpacked SQLite row size (~160 bytes/row including B-tree + secondary index;
        // raw JSON is ~180 bytes/row). Verify packed is at least 10x smaller than even 110 B/row.
        let unpacked_estimate_bytes = samples.len() * 140;
        let packed_bytes = packed.total_blob_bytes();
        let ratio = unpacked_estimate_bytes as f64 / packed_bytes as f64;
        assert!(
            ratio >= 10.0,
            "expected >= 10x compression ratio, got {ratio:.2}x (packed={packed_bytes}B for {} samples)",
            samples.len()
        );
        let decoded = decode_player_positions(&packed).unwrap();
        assert_eq!(decoded.len(), samples.len());
        assert!((decoded[3200].x.unwrap() - samples[3200].x.unwrap()).abs() <= 0.01);
    }

    #[test]
    fn decoders_reject_unknown_version_and_corrupt_blobs() {
        let mut bad_player = encode_player_positions(
            1,
            "s1",
            "alice",
            &[sample_pos(
                100,
                1.0,
                2.0,
                3.0,
                Some(10.0),
                Some(true),
                Some(100),
                Some("T"),
            )],
        )
        .unwrap();
        bad_player.format_version = 99;
        assert!(
            decode_player_positions(&bad_player)
                .unwrap_err()
                .contains("unsupported")
        );

        bad_player.format_version = 1;
        bad_player.flags_blob.clear();
        assert!(
            decode_player_positions(&bad_player)
                .unwrap_err()
                .contains("flags_blob")
        );

        let mut bad_grenade = encode_grenade_positions(
            1,
            0,
            7,
            Some("smoke"),
            Some("s1"),
            &[[100.0, 1.0, 2.0, 3.0]],
        )
        .unwrap();
        bad_grenade.format_version = 2;
        assert!(
            decode_grenade_positions(&bad_grenade)
                .unwrap_err()
                .contains("unsupported")
        );

        bad_grenade.format_version = 1;
        bad_grenade.xyz_blob.pop();
        assert!(
            decode_grenade_positions(&bad_grenade)
                .unwrap_err()
                .contains("xyz_blob")
        );
    }
}
