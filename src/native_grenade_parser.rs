//! Versioned CS2 native-full-v3 parser (ADR-4 / Wave 4A).
//! Decodes rounds, grenades, combat, freeze-end economy, grenade buys, shots
//! with fire mode, victim blind pose, and uncapped compact player positions.
use crate::demo_import::{DemoFactsParser, ImportControl, ParserCapabilities};
use crate::parser::raw::*;
use source2_demo::prelude::*;
use source2_demo::proto::{CMsgPlayerInfo, CSvcMsgServerInfo, Message};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::{BufReader, Read};
use std::path::Path;

pub const PARSER_PROVENANCE: &str = "crates.io source2-demo 0.5.11, cs2 feature";

const COMPACT_FLAG_ALIVE_KNOWN: u8 = 1 << 0;
const COMPACT_FLAG_ALIVE_VALUE: u8 = 1 << 1;
const COMPACT_FLAG_YAW_KNOWN: u8 = 1 << 2;
const COMPACT_FLAG_HEALTH_KNOWN: u8 = 1 << 3;
const COMPACT_SIDE_SHIFT: u8 = 4;
const COMPACT_SIDE_CT: u8 = 1;
const COMPACT_SIDE_T: u8 = 2;
const COMPACT_PLAYER_IDX_BITS: u16 = 10;
const COMPACT_PLAYER_IDX_MASK: u16 = (1 << COMPACT_PLAYER_IDX_BITS) - 1;
const COMPACT_MAX_PLAYERS: usize = 1 << COMPACT_PLAYER_IDX_BITS;

/// Zero-allocation in-memory player frame sample (24 bytes) eliminating the
/// legacy 2M-row `MAX_VIEWER_POSITIONS` cap on 30+ round / overtime demos.
#[derive(Debug, Clone, Copy)]
struct CompactPlayerSample {
    tick: u32,
    player_and_flags: u16,
    health: i16,
    x: f32,
    y: f32,
    z: f32,
    yaw: f32,
}

impl CompactPlayerSample {
    fn new(
        tick: u32,
        player_idx: u16,
        side: &str,
        x: f64,
        y: f64,
        z: f64,
        is_alive: Option<bool>,
        health: Option<i64>,
        yaw: Option<f64>,
    ) -> Self {
        debug_assert!(usize::from(player_idx) < COMPACT_MAX_PLAYERS);
        let mut flags = 0_u8;
        if let Some(alive) = is_alive {
            flags |= COMPACT_FLAG_ALIVE_KNOWN;
            if alive {
                flags |= COMPACT_FLAG_ALIVE_VALUE;
            }
        }
        let health_i16 = match health {
            Some(h) => {
                flags |= COMPACT_FLAG_HEALTH_KNOWN;
                h.clamp(i64::from(i16::MIN), i64::from(i16::MAX)) as i16
            }
            None => 0,
        };
        let yaw_f32 = match yaw.filter(|v| v.is_finite()) {
            Some(v) => {
                flags |= COMPACT_FLAG_YAW_KNOWN;
                v as f32
            }
            None => 0.0,
        };
        let side_code = match side {
            "CT" => COMPACT_SIDE_CT,
            "T" | "TERRORIST" => COMPACT_SIDE_T,
            _ => 0,
        };
        flags |= side_code << COMPACT_SIDE_SHIFT;
        let player_and_flags =
            (player_idx & COMPACT_PLAYER_IDX_MASK) | (u16::from(flags) << COMPACT_PLAYER_IDX_BITS);
        Self {
            tick,
            player_and_flags,
            health: health_i16,
            x: x as f32,
            y: y as f32,
            z: z as f32,
            yaw: yaw_f32,
        }
    }

    fn into_raw_position(self, identities: &[(String, String)]) -> RawPosition {
        let player_idx = self.player_and_flags & COMPACT_PLAYER_IDX_MASK;
        let flags = (self.player_and_flags >> COMPACT_PLAYER_IDX_BITS) as u8;
        let (steamid, name) = &identities[usize::from(player_idx)];
        let is_alive = ((flags & COMPACT_FLAG_ALIVE_KNOWN) != 0)
            .then_some((flags & COMPACT_FLAG_ALIVE_VALUE) != 0);
        let health = ((flags & COMPACT_FLAG_HEALTH_KNOWN) != 0)
            .then_some(i64::from(self.health));
        let yaw = ((flags & COMPACT_FLAG_YAW_KNOWN) != 0).then_some(f64::from(self.yaw));
        let team = match (flags >> COMPACT_SIDE_SHIFT) & 0b11 {
            COMPACT_SIDE_CT => Some("CT".to_owned()),
            COMPACT_SIDE_T => Some("TERRORIST".to_owned()),
            _ => None,
        };
        RawPosition {
            tick: Some(i64::from(self.tick)),
            steamid: Some(steamid.clone()),
            name: Some(name.clone()),
            team,
            x: Some(f64::from(self.x)),
            y: Some(f64::from(self.y)),
            z: Some(f64::from(self.z)),
            is_alive,
            health,
            yaw,
        }
    }
}

pub struct NativeGrenadeParser;

/// Reject broken framing before handing bytes to source2-demo. That library
/// seeks to the file-info offset from the header without checking it first.
fn validate_format(path: &Path, control: &ImportControl) -> Result<(), String> {
    let mut file = File::open(path).map_err(|e| e.to_string())?;
    let length = file.metadata().map_err(|e| e.to_string())?.len();
    if length < 24 {
        return Err("truncated CS2 demo header (less than 24 bytes)".into());
    }
    let mut header = [0_u8; 16];
    file.read_exact(&mut header)
        .map_err(|e| format!("could not read CS2 header: {e}"))?;
    if &header[..8] != b"PBDEMS2\0" {
        return Err("not a CS2 PBDEMS2 demo".into());
    }
    let info_offset = u32::from_le_bytes(header[8..12].try_into().unwrap()) as u64;
    if info_offset < 16 || info_offset >= length.saturating_sub(8) {
        return Err(format!(
            "unsupported or truncated CS2 file-info offset {info_offset} in {length}-byte demo"
        ));
    }
    if control.is_cancelled() {
        return Err("demo import cancelled".into());
    }
    Ok(())
}

impl DemoFactsParser for NativeGrenadeParser {
    fn capabilities(&self) -> ParserCapabilities {
        ParserCapabilities::NativeFullV3
    }

    fn parse(&self, path: &Path, control: &ImportControl) -> Result<RawDemo, String> {
        let path = path.to_path_buf();
        let control = control.clone();
        std::thread::Builder::new()
            .name("source2-demo-0.5.11".into())
            .stack_size(16 * 1024 * 1024)
            .spawn(move || parse_demo(&path, &control))
            .map_err(|e| format!("could not start native demo parser: {e}"))?
            .join()
            .map_err(|_| "native demo parser worker panicked".to_string())?
    }
}

fn parse_demo(path: &Path, control: &ImportControl) -> Result<RawDemo, String> {
    validate_format(path, control)?;
    let mut parser =
        Parser::from_reader(BufReader::new(File::open(path).map_err(|e| e.to_string())?))
            .map_err(|e| format!("unsupported or damaged CS2 file-info record: {e}"))?;
    let ticks = parser.replay_info().playback_ticks.map(i64::from);
    let seconds = parser.replay_info().playback_time.map(f64::from);
    if !matches!((ticks, seconds), (Some(t), Some(s)) if t > 0 && s.is_finite() && s > 0.0 && (1.0..=1024.0).contains(&(t as f64 / s)))
    {
        return Err(format!(
            "unsupported CS2 replay timing: ticks={ticks:?}, seconds={seconds:?}"
        ));
    }
    if let Some(expected) = ticks.and_then(|t| u32::try_from(t).ok()) {
        control.set_expected_ticks(expected);
    }
    let observer = parser.register_observer::<GrenadeObserver>();
    observer.borrow_mut().control = Some(control.clone());
    parser
        .run_to_end()
        .map_err(|e| format!("CS2 stream could not be fully decoded: {e}"))?;
    if control.is_cancelled() {
        return Err("demo import cancelled".into());
    }
    validate_combat_event_schema(parser.context())?;
    let state = observer.borrow();
    if std::env::var_os("DEMO_ROUND_DIAGNOSTICS").is_some() {
        eprintln!(
            "ROUND_TRACE direct_start_ticks={:?} timeout_zero_ticks={:?}",
            state.round_start_game_ticks, state.round_timeout_zero_ticks
        );
        eprintln!("ROUND_TRACE inferred={:?}", state.round_events);
        eprintln!(
            "ROUND_TRACE team_phase_known_at_match_start={} unknown_from_tick={:?}",
            state.team_phase_known_at_match_start, state.team_phase_unknown_from_tick
        );
    }
    if std::env::var_os("DEMO_POSITION_DIAGNOSTICS").is_some() {
        eprintln!(
            "POSITION_TRACE player_samples={} first={:?} last={:?} projectile_paths={} projectile_samples={}",
            state.compact_positions.len(),
            state.compact_positions.first(),
            state.compact_positions.last(),
            state.trajectories.len(),
            state
                .trajectories
                .iter()
                .map(|path| path.points.len())
                .sum::<usize>()
        );
    }
    if !state.errors.is_empty() {
        return Err(format!(
            "native CS2 facts incomplete: {}",
            state.errors.join("; ")
        ));
    }
    let mut round_events = state.round_events.clone();
    align_round_starts_to_observed_ticks(&mut round_events, &state.round_start_game_ticks);
    align_round_starts_to_observed_ticks(&mut round_events, &state.round_timeout_zero_ticks);
    validate_round_outcome_events(
        &round_events,
        &state.bomb_defused_ticks,
        &state.bomb_exploded_ticks,
        &state.ct_death_ticks,
    )?;
    let map_name = state
        .map_name
        .clone()
        .filter(|s| !s.trim().is_empty())
        .ok_or("unsupported CS2 schema: no server map name")?;
    let trajectories = state.trajectories.clone();
    let points: usize = trajectories.iter().map(|t| t.points.len()).sum();
    validate_coverage(&state, &map_name, &trajectories, points)?;
    let positions: Vec<RawPosition> = state
        .compact_positions
        .iter()
        .map(|sample| sample.into_raw_position(&state.position_identities))
        .collect();
    let position_stream_available = !positions.is_empty();
    Ok(RawDemo {
        version: 1,
        header: RawHeader {
            map_name,
            server_name: state.server_name.clone(),
            demo_ticks: ticks,
            playback_time: seconds,
        },
        players: state.players.values().cloned().collect(),
        round_events,
        bomb_events: state.bomb_events.clone(),
        bomb_event_stream_available: true,
        effective_health_damage_available: true,
        observed_match_start: state.observed_match_start,
        team_phase_known_at_match_start: state.team_phase_known_at_match_start,
        team_phase_unknown_from_tick: state.team_phase_unknown_from_tick,
        team_side_switch_ticks: state.team_side_switch_ticks.clone(),
        throws: state.throws.clone(),
        detonations: state.detonations.clone(),
        blinds: state.blinds.clone(),
        hurts: state.hurts.clone(),
        deaths: state.deaths.clone(),
        combat_hurts: state.combat_hurts.clone(),
        combat_deaths: state.combat_deaths.clone(),
        round_sides: state.round_sides.clone(),
        trajectories,
        trajectory_stats: RawTrajectoryStats {
            total_rows: points,
            valid_rows: points,
            skipped_rows: 0,
        },
        economy: state.economy.clone(),
        positions,
        position_stream_available,
        shots: state.shots.clone(),
        grenade_buys: state.grenade_buys.clone(),
        player_match_stats_overrides: Vec::new(),
    })
}

fn validate_coverage(
    state: &GrenadeObserver,
    map: &str,
    trajectories: &[RawTrajectory],
    points: usize,
) -> Result<(), String> {
    if state.round_events.is_empty() {
        return Err("unsupported CS2 GameRules schema: no round transitions decoded".into());
    }
    // Some valid recordings omit m_nRoundStartCount. The observed freeze/win
    // transitions still establish round boundaries without that counter.
    if !state
        .round_events
        .iter()
        .any(|event| event.kind == "round_start")
        || !state
            .round_events
            .iter()
            .any(|event| event.kind == "round_end")
    {
        return Err(
            "unsupported CS2 GameRules schema: no complete round transitions decoded".into(),
        );
    }
    // Projectile creation is not one-to-one with release game events. Some
    // lifetimes have no usable samples, and extra paths are retained as raw
    // observations. import_demo separately requires every recorded release
    // to link to a usable path before a native match can be saved.
    let orphan_trajectories = trajectories
        .iter()
        .filter(|t| t.steamid.is_none() || t.name.is_none() || t.points.len() < 2)
        .count();
    let orphan_detonations = state
        .detonations
        .iter()
        .filter(|d| d.steamid.is_none())
        .count();
    let invalid_points = trajectories.iter().any(|t| {
        t.points.iter().any(|p| p.iter().any(|v| !v.is_finite()))
            || t.points.windows(2).any(|w| w[0][0] > w[1][0])
    });
    let invalid_positions = state
        .compact_positions
        .iter()
        .any(|p| ![p.x, p.y, p.z].iter().all(|v| v.is_finite()));
    let invalid_releases = state.throws.iter().any(|t| {
        [t.x, t.y, t.z]
            .iter()
            .any(|v| !v.is_some_and(f64::is_finite))
    });
    let invalid_detonations = state.detonations.iter().any(|d| {
        [d.x, d.y, d.z]
            .iter()
            .any(|v| !v.is_some_and(f64::is_finite))
    });
    if orphan_detonations != 0
        || invalid_points
        || invalid_positions
        || invalid_releases
        || invalid_detonations
    {
        // This is diagnostic only. A nearby release is not proof of causality;
        // persisted links are validated separately by the analysis pipeline.
        let unexplained_paths: Vec<_> = trajectories
            .iter()
            .filter(|path| {
                let Some(first_tick) = path.points.first().map(|point| point[0]) else {
                    return true;
                };
                !state.throws.iter().any(|release| {
                    release.steamid == path.steamid
                        && release
                            .tick
                            .is_some_and(|tick| (0.0..=32.0).contains(&(first_tick - tick as f64)))
                })
            })
            .take(5)
            .map(|path| {
                format!(
                    "entity {} class {} first tick {:?} owner {:?}",
                    path.entity_id,
                    path.grenade_type.as_deref().unwrap_or("unknown"),
                    path.points.first().map(|point| point[0] as i64),
                    path.steamid
                )
            })
            .collect();
        return Err(format!(
            "native grenade coverage incomplete on {map}: releases={}, trajectories={}, samples={points}, detonations={}, positions={}, unowned/short trajectories={orphan_trajectories}, unowned detonations={orphan_detonations}, invalid coordinates={}; paths without nearby same-owner releases (diagnostic only): [{}]; no match was saved",
            state.throws.len(),
            trajectories.len(),
            state.detonations.len(),
            state.compact_positions.len(),
            invalid_points || invalid_positions || invalid_releases || invalid_detonations,
            unexplained_paths.join("; ")
        ));
    }
    Ok(())
}

fn origin(entity: &Entity) -> Option<[f64; 3]> {
    let prefix = "CBodyComponent.m_skeletonInstance.m_vecOrigin";
    let axis = |name: &str| -> Option<f64> {
        let cell = match entity
            .get_property(&format!("{prefix}.m_cell{name}"))
            .ok()?
        {
            FieldValue::Unsigned16(v) => f64::from(*v),
            _ => return None,
        };
        let offset = match entity.get_property(&format!("{prefix}.m_vec{name}")).ok()? {
            FieldValue::Float(v) => f64::from(*v),
            _ => return None,
        };
        Some((cell - 32.0) * 512.0 + offset)
    };
    Some([axis("X")?, axis("Y")?, axis("Z")?])
}

fn team(number: u8) -> Option<&'static str> {
    match number {
        2 => Some("TERRORIST"),
        3 => Some("CT"),
        _ => None,
    }
}

fn game_round(ctx: &Context) -> Option<i64> {
    let rules = ctx
        .entities()
        .iter()
        .find(|e| e.class().name().contains("GameRules"))?;
    match rules
        .get_property("m_pGameRules.m_totalRoundsPlayed")
        .ok()?
    {
        FieldValue::Signed32(v) => Some(i64::from(*v) + 1),
        _ => None,
    }
}

/// CS2 game-event user IDs pack a generation in the upper byte and a player
/// slot in the low byte. Slot zero is a real player; 0xffff is the absent actor.
fn source2_user_slot(user: i32) -> Option<u32> {
    // GameEvent 'short' values can be signed after the generation byte sets
    // bit 15. Keep those valid IDs; both signed and unsigned all-bits
    // representations identify the absent actor.
    if user == -1
        || user == i32::from(u16::MAX)
        || user < i32::from(i16::MIN)
        || user > i32::from(u16::MAX)
    {
        return None;
    }
    Some((user as u32) & 0xff)
}

fn controller_by_user(ctx: &Context, user: i32) -> Option<&Entity> {
    let index = source2_user_slot(user)?.checked_add(1)?;
    ctx.entities()
        .iter()
        .find(|e| e.index() == index && e.class().name().contains("PlayerController"))
}

fn user_resolution(ctx: &Context, user: Option<i32>) -> String {
    let Some(user) = user else {
        return "missing".into();
    };
    let Some(slot) = source2_user_slot(user) else {
        return format!("{user}:world-or-invalid");
    };
    let Some(controller) = controller_by_user(ctx, user) else {
        return format!("{user}:slot{slot}:no-controller");
    };
    let steam =
        matches!(controller.get_property("m_steamID"), Ok(FieldValue::Unsigned64(v)) if *v != 0);
    let name = matches!(
        controller.get_property("m_iszPlayerName"),
        Ok(FieldValue::String(_))
    );
    let side = match controller.get_property("m_iTeamNum") {
        Ok(FieldValue::Unsigned8(v)) => v.to_string(),
        _ => "missing".into(),
    };
    format!("{user}:slot{slot}:steam={steam}:name={name}:side={side}")
}

fn controller_by_pawn(ctx: &Context, pawn: u32) -> Option<&Entity> {
    ctx.entities().iter().find(|e| e.class().name().contains("PlayerController") &&
        matches!(e.get_property("m_hPlayerPawn"), Ok(FieldValue::Unsigned32(v)) if *v == pawn))
}

fn controller_identity(controller: &Entity) -> Option<(String, String, String)> {
    let steam = match controller.get_property("m_steamID").ok()? {
        FieldValue::Unsigned64(v) if *v != 0 => v.to_string(),
        _ => return None,
    };
    let name = match controller.get_property("m_iszPlayerName").ok()? {
        FieldValue::String(v) => v.clone(),
        _ => return None,
    };
    let side = match controller.get_property("m_iTeamNum").ok()? {
        FieldValue::Unsigned8(v) => team(*v)?.to_string(),
        _ => return None,
    };
    Some((steam, name, side))
}

fn remember_identity(
    players: &mut BTreeMap<String, RawPlayer>,
    sides: &mut Vec<RawRoundSide>,
    identity: &(String, String, String),
    round: i64,
) {
    let (steamid, name, side) = identity;
    players.entry(steamid.clone()).or_insert_with(|| RawPlayer {
        steamid: steamid.clone(),
        name: name.clone(),
    });
    sides.push(RawRoundSide {
        round,
        steamid: steamid.clone(),
        side: side.clone(),
    });
}

/// The event's userid is accepted as a POV candidate only when the live
/// userinfo table independently binds that index to the same Steam account.
fn userinfo_slot(ctx: &Context, user: i32, steam: &str) -> Option<i64> {
    let slot = source2_user_slot(user)?;
    let row = ctx
        .string_tables()
        .get_by_name("userinfo")
        .ok()?
        .get_row(usize::try_from(slot).ok()?)
        .ok()?;
    let info = CMsgPlayerInfo::decode(row.value()?).ok()?;
    (info
        .userid
        .is_some_and(|value| value != -1 && (value as u32 & 0xff) == slot)
        && info.steamid?.to_string() == steam)
        .then_some(i64::from(slot))
}

fn release_resolution(ctx: &Context, user: Option<i32>) -> String {
    let Some(user) = user else {
        return "user=missing".into();
    };
    let controller = controller_by_user(ctx, user);
    let identity = controller.and_then(controller_identity);
    format!(
        "user={}, userinfo={}, pawn={}, origin={}, round={:?}",
        user_resolution(ctx, Some(user)),
        identity
            .as_ref()
            .is_some_and(|(steam, _, _)| userinfo_slot(ctx, user, steam).is_some()),
        controller.and_then(|value| pawn_of(ctx, value)).is_some(),
        controller
            .and_then(|value| pawn_of(ctx, value))
            .and_then(origin)
            .is_some(),
        game_round(ctx)
    )
}

fn pawn_of<'a>(ctx: &'a Context, controller: &Entity) -> Option<&'a Entity> {
    let handle = match controller.get_property("m_hPlayerPawn").ok()? {
        FieldValue::Unsigned32(v) => *v,
        _ => return None,
    };
    ctx.entities()
        .iter()
        .find(|e| e.handle() == handle && e.class().name().contains("PlayerPawn"))
}

fn event_int(event: &GameEvent, name: &str) -> Option<i32> {
    match event.get_value(name).ok()? {
        EventValue::Int(v) => Some(*v),
        _ => None,
    }
}
fn event_health(event: &GameEvent) -> Option<i32> {
    match event.get_value("health").ok()? {
        EventValue::Byte(value) => Some(i32::from(*value)),
        _ => None,
    }
}
fn event_float(event: &GameEvent, name: &str) -> Option<f64> {
    match event.get_value(name).ok()? {
        EventValue::Float(v) => Some(f64::from(*v)),
        _ => None,
    }
}
fn event_string<'a>(event: &'a GameEvent, name: &str) -> Option<&'a str> {
    match event.get_value(name).ok()? {
        EventValue::String(v) => Some(v.as_str()),
        _ => None,
    }
}
fn event_bool(event: &GameEvent, name: &str) -> Option<bool> {
    match event.get_value(name).ok()? {
        EventValue::Bool(v) => Some(*v),
        _ => None,
    }
}

fn warmup(ctx: &Context) -> Option<bool> {
    let rules = ctx
        .entities()
        .iter()
        .find(|e| e.class().name().contains("GameRules"))?;
    match rules.get_property("m_pGameRules.m_bWarmupPeriod").ok()? {
        FieldValue::Boolean(v) => Some(*v),
        _ => None,
    }
}

fn validate_combat_event_schema(ctx: &Context) -> Result<(), String> {
    let definitions: BTreeMap<_, _> = ctx
        .game_events()
        .iter()
        .map(|(_, definition)| (definition.name(), definition))
        .collect();
    for (event, fields) in [
        (
            "player_blind",
            &[
                ("userid", "short"),
                ("attacker", "short"),
                ("entityid", "short"),
                ("blind_duration", "float"),
            ][..],
        ),
        (
            "player_hurt",
            &[
                ("userid", "short"),
                ("attacker", "short"),
                ("weapon", "string"),
                ("dmg_health", "short"),
                ("health", "byte"),
            ][..],
        ),
        (
            "player_death",
            &[
                ("userid", "short"),
                ("attacker", "short"),
                ("assister", "short"),
                ("assistedflash", "bool"),
                ("weapon", "string"),
            ][..],
        ),
    ] {
        let definition = definitions
            .get(event)
            .ok_or_else(|| format!("unsupported CS2 combat schema: missing {event} descriptor"))?;
        let available: BTreeMap<_, _> = definition
            .keys()
            .map(|key| (key.name(), key.type_name()))
            .collect();
        for (field, expected_type) in fields {
            if available.get(field) != Some(expected_type) {
                return Err(format!(
                    "unsupported CS2 combat schema: {event}.{field} must be {expected_type}; found {:?}",
                    available.get(field)
                ));
            }
        }
    }
    Ok(())
}

fn round_outcome(win: i32, reason: i32) -> Option<(&'static str, &'static str)> {
    match (win, reason) {
        (3, 8) => Some(("CT", "t_killed")),
        // Source 2 GameRules can report win=3, reason=7 for a defused bomb.
        (3, 7) => Some(("CT", "bomb_defused")),
        // A round can end because its time limit expired.
        (3, 12) => Some(("CT", "time_ran_out")),
        (2, 1) => Some(("T", "bomb_exploded")),
        (2, 9) => Some(("T", "ct_killed")),
        // Source 2 RoundEndReasonCTSurrender is 18: the terrorist side wins.
        (2, 18) => Some(("T", "ct_surrender")),
        (3, 17) => Some(("CT", "t_surrender")),
        _ => None,
    }
}

fn round_kind(prior: Option<(i32, bool, i32)>, next: (i32, bool, i32)) -> Option<&'static str> {
    let (total, frozen, win) = next;
    match prior {
        None => Some("round_start"),
        Some((_, _, 0)) if win != 0 => Some("round_end"),
        Some((old_total, old_frozen, _))
            if (!old_frozen && frozen)
                || total < old_total
                || (total > old_total && frozen && win == 0) =>
        {
            Some("round_start")
        }
        Some((_, true, _)) if !frozen => Some("round_freeze_end"),
        _ => None,
    }
}

// GameRules can enter a provisional freeze period well before Valve's
// final start, especially during a team timeout. A round_start game event or
// a GameRules timeout reaching zero can refine that start only while the
// inferred round is still frozen. The last observed timeout completion wins.
fn align_round_starts_to_observed_ticks(rounds: &mut [RawRoundEvent], ticks: &[i64]) {
    for &tick in ticks {
        let candidate = rounds
            .iter()
            .filter(|event| event.kind == "round_start")
            .filter_map(|event| Some((event.round?, event.tick?)))
            .filter(|&(round, start)| {
                start <= tick
                    && !rounds.iter().any(|event| {
                        event.round == Some(round)
                            && event.tick.is_some_and(|boundary| boundary < tick)
                            && matches!(event.kind.as_str(), "round_freeze_end" | "round_end")
                    })
            })
            .max_by_key(|&(_, start)| start);
        if let Some((round, _)) = candidate {
            for event in rounds.iter_mut().filter(|event| {
                event.kind == "round_start"
                    && event.round == Some(round)
                    && event.tick.is_some_and(|start| start <= tick)
            }) {
                event.tick = Some(tick);
            }
        }
    }
}

// Mirrors demoinfocs-golang v4 at 5be4d04: nonfatal hits use capped
// dmg_health; a fatal hit uses the last post-hit HP in this tick, or the
// pawn's start-of-tick HP when it is the first hit. Missing inputs stay unknown.
fn effective_health_damage(
    raw: i32,
    post_health: Option<i32>,
    start_health: Option<i32>,
    prior_post_same_tick: Option<i32>,
) -> Option<i64> {
    if raw < 0 {
        return None;
    }
    match post_health? {
        0 => Some(i64::from(prior_post_same_tick.or(start_health)?.max(0))),
        health if health > 0 => Some(i64::from(raw.min(100))),
        _ => None,
    }
}

fn timeout_reached_zero(previous: (f32, f32), current: (f32, f32)) -> bool {
    (previous.0 > 0.0 && current.0 == 0.0) || (previous.1 > 0.0 && current.1 == 0.0)
}

fn known_game_phase(phase: Option<i32>) -> bool {
    phase.is_some_and(|value| (0..=5).contains(&value))
}

fn record_game_phase(
    last: &mut Option<i32>,
    unknown_from: &mut Option<i64>,
    switches: &mut Vec<i64>,
    observed_match_start: bool,
    match_started: Option<bool>,
    warmup: Option<bool>,
    phase: Option<i32>,
    tick: i64,
) -> bool {
    if observed_match_start && !known_game_phase(phase) {
        unknown_from.get_or_insert(tick);
    }
    let changed = phase != *last;
    if changed && phase == Some(3) && observed_match_start {
        if match_started == Some(true) && warmup == Some(false) {
            switches.push(tick);
        } else {
            // A readable side-switch phase with unreadable match/warmup
            // context still cannot establish whether the swap happened.
            unknown_from.get_or_insert(tick);
        }
    }
    if changed {
        *last = phase;
    }
    changed
}

fn validate_round_outcome_events(
    rounds: &[RawRoundEvent],
    defused: &BTreeSet<u32>,
    exploded: &BTreeSet<u32>,
    ct_deaths: &BTreeSet<u32>,
) -> Result<(), String> {
    let ticks_for = |reason: &str| -> BTreeSet<u32> {
        rounds
            .iter()
            .filter(|r| r.kind == "round_end" && r.reason.as_deref() == Some(reason))
            .filter_map(|r| r.tick.and_then(|t| u32::try_from(t).ok()))
            .collect()
    };
    let mapped_defused = ticks_for("bomb_defused");
    if &mapped_defused != defused {
        return Err(format!(
            "bomb_defused game-event ticks {defused:?} do not match round outcomes {mapped_defused:?}"
        ));
    }
    let mapped_exploded = ticks_for("bomb_exploded");
    let unmatched_exploded: Vec<_> = exploded.difference(&mapped_exploded).copied().collect();
    let post_round_explosion = |tick: u32| {
        rounds
            .iter()
            .filter(|r| r.tick.is_some_and(|t| t <= i64::from(tick)))
            .max_by_key(|r| r.tick)
            .is_some_and(|r| r.kind == "round_end")
    };
    if !mapped_exploded.is_subset(exploded)
        || unmatched_exploded.iter().any(|t| !post_round_explosion(*t))
    {
        return Err(format!(
            "bomb_exploded game-event ticks {exploded:?} do not match in-round outcomes {mapped_exploded:?}; unmatched post-round explosions may be ignored"
        ));
    }
    let missing_ct_death: Vec<_> = ticks_for("ct_killed")
        .difference(ct_deaths)
        .copied()
        .collect();
    if !missing_ct_death.is_empty() {
        return Err(format!(
            "ct_killed round outcomes lack same-tick CT death game events: {missing_ct_death:?}"
        ));
    }
    Ok(())
}

fn observed_alive_state(alive_flag: Option<bool>, died_this_tick: bool) -> Option<bool> {
    // On a lethal grenade tick, player_death can precede the tick-end sample
    // while m_bPawnIsAlive still reports true. The event is the newer state.
    if died_this_tick {
        Some(false)
    } else {
        alive_flag
    }
}

fn alive_flag_from_field(value: Option<&FieldValue>) -> Option<bool> {
    match value {
        Some(FieldValue::Boolean(value)) => Some(*value),
        _ => None,
    }
}

fn read_prop_i64(entity: &Entity, names: &[&str]) -> Option<i64> {
    for name in names {
        if let Ok(value) = entity.get_property(name) {
            match value {
                FieldValue::Signed32(v) => return Some(i64::from(*v)),
                FieldValue::Unsigned32(v) => return Some(i64::from(*v)),
                FieldValue::Unsigned16(v) => return Some(i64::from(*v)),
                FieldValue::Signed16(v) => return Some(i64::from(*v)),
                FieldValue::Unsigned8(v) => return Some(i64::from(*v)),
                FieldValue::Signed8(v) => return Some(i64::from(*v)),
                FieldValue::Signed64(v) => return Some(*v),
                FieldValue::Unsigned64(v) => return i64::try_from(*v).ok(),
                _ => {}
            }
        }
    }
    None
}

/// Map a CS2 `weapon_fire` / `item_purchase` weapon name to a normalized utility type.
pub(crate) fn utility_type_from_weapon_name(weapon: &str) -> Option<&'static str> {
    let lower = weapon.trim().to_ascii_lowercase();
    let stripped = lower.strip_prefix("weapon_").unwrap_or(&lower);
    match stripped {
        "smokegrenade" => Some("smoke"),
        "flashbang" => Some("flash"),
        "hegrenade" => Some("he"),
        "molotov" => Some("molotov"),
        "incgrenade" => Some("incendiary"),
        "decoy" => Some("decoy"),
        _ => None,
    }
}

/// Normalize a `weapon_fire` weapon string for the `shots` table, excluding
/// grenades, C4, knives, and non-firearm items.
pub(crate) fn normalize_shot_weapon(weapon: &str) -> Option<String> {
    let lower = weapon.trim().to_ascii_lowercase();
    let stripped = lower.strip_prefix("weapon_").unwrap_or(&lower);
    if stripped.is_empty()
        || utility_type_from_weapon_name(stripped).is_some()
        || stripped == "c4"
        || stripped.starts_with("knife")
        || stripped.starts_with("bayonet")
        || matches!(
            stripped,
            "fists"
                | "melee"
                | "axe"
                | "hammer"
                | "spanner"
                | "breachcharge"
                | "bumpmine"
                | "tagrenade"
                | "snowball"
                | "healthshot"
                | "shield"
                | "zone_repulsor"
        )
    {
        return None;
    }
    Some(stripped.to_owned())
}

/// Resolve CS2 weapon fire mode (`0` = primary, `1` = secondary/burst, `-1` = unknown).
pub(crate) fn resolve_fire_mode(weapon_mode: Option<i32>, burst_mode: Option<bool>) -> i32 {
    if let Some(mode) = weapon_mode.filter(|m| *m == 0 || *m == 1) {
        mode
    } else if burst_mode == Some(true) {
        1
    } else if burst_mode == Some(false) {
        0
    } else {
        -1
    }
}

fn active_weapon_fire_mode(ctx: &Context, pawn: &Entity) -> i32 {
    let handle = match pawn
        .get_property("m_pWeaponServices.m_hActiveWeapon")
        .or_else(|_| pawn.get_property("m_hActiveWeapon"))
    {
        Ok(FieldValue::Unsigned32(v)) => *v,
        _ => return -1,
    };
    let Some(weapon) = ctx.entities().iter().find(|e| e.handle() == handle) else {
        return -1;
    };
    let mode = read_prop_i64(weapon, &["m_weaponMode"]).and_then(|v| i32::try_from(v).ok());
    let burst = match weapon.get_property("m_bBurstMode") {
        Ok(FieldValue::Boolean(b)) => Some(*b),
        _ => None,
    };
    resolve_fire_mode(mode, burst)
}

fn pawn_eye_pose(pawn: &Entity) -> (Option<[f64; 3]>, Option<f64>, Option<f64>) {
    let ducking = match pawn.get_property("m_fFlags") {
        Ok(FieldValue::Unsigned32(flags)) => (flags & (1 << 1)) != 0,
        Ok(FieldValue::Signed32(flags)) => (flags & (1 << 1)) != 0,
        _ => false,
    };
    let eye_pos = origin(pawn).map(|[x, y, z]| [x, y, z + if ducking { 46.0 } else { 64.0 }]);
    let (pitch, yaw) = match pawn.get_property("m_angEyeAngles") {
        Ok(FieldValue::Vector3D(value)) => (
            Some(f64::from(value[0])).filter(|v| v.is_finite()),
            Some(f64::from(value[1])).filter(|v| v.is_finite()),
        ),
        _ => (None, None),
    };
    (eye_pos, pitch, yaw)
}

fn update_same_tick_deaths(dead_users: &mut BTreeSet<i32>, event: &str, user: i32) {
    match event {
        "player_death" => {
            dead_users.insert(user);
        }
        "player_spawn" => {
            dead_users.remove(&user);
        }
        _ => {}
    }
}

#[derive(Default)]
struct GrenadeObserver {
    control: Option<ImportControl>,
    map_name: Option<String>,
    server_name: Option<String>,
    players: BTreeMap<String, RawPlayer>,
    throws: Vec<RawThrow>,
    detonations: Vec<RawDetonation>,
    blinds: Vec<RawBlind>,
    hurts: Vec<RawHurt>,
    deaths: Vec<RawDeath>,
    combat_hurts: Vec<RawCombatHurt>,
    combat_deaths: Vec<RawCombatDeath>,
    combat_event_order: i64,
    round_sides: Vec<RawRoundSide>,
    trajectories: Vec<RawTrajectory>,
    active_projectiles: BTreeMap<u32, usize>,
    projectile_owners: BTreeMap<u32, (String, String)>,
    compact_positions: Vec<CompactPlayerSample>,
    position_intern: BTreeMap<String, u16>,
    position_identities: Vec<(String, String)>,
    economy: Vec<RawEconomy>,
    shots: Vec<RawShot>,
    grenade_buys: Vec<RawGrenadeBuy>,
    bomb_defused_ticks: BTreeSet<u32>,
    bomb_exploded_ticks: BTreeSet<u32>,
    bomb_events: Vec<RawBombEvent>,
    ct_death_ticks: BTreeSet<u32>,
    dead_users_on_tick: BTreeMap<u32, BTreeSet<i32>>,
    dead_users_until_spawn: BTreeSet<i32>,
    round_events: Vec<RawRoundEvent>,
    round_start_game_ticks: Vec<i64>,
    round_timeout_zero_ticks: Vec<i64>,
    observed_match_start: bool,
    team_phase_known_at_match_start: bool,
    team_phase_unknown_from_tick: Option<i64>,
    team_side_switch_ticks: Vec<i64>,
    last_rules: Option<(i32, bool, i32)>,
    last_timeout: Option<(f32, f32)>,
    last_match_started: Option<bool>,
    last_game_phase: Option<i32>,
    last_victim_health: BTreeMap<String, (u32, i32)>,
    last_start_count: Option<u8>,
    errors: Vec<String>,
}

#[observer]
#[uses_entities]
#[uses_game_events]
#[uses_string_tables]
impl GrenadeObserver {
    #[on_message]
    fn on_server_info(&mut self, msg: CSvcMsgServerInfo) -> ObserverResult {
        if self.map_name.is_none() {
            self.map_name = msg.map_name;
            self.server_name = msg.host_name;
        }
        Ok(())
    }

    #[on_game_event]
    fn on_event(&mut self, ctx: &Context, event: &GameEvent) -> ObserverResult {
        let name = event.name();
        if std::env::var_os("DEMO_ROUND_DIAGNOSTICS").is_some()
            && (name.starts_with("round_") || name.contains("match"))
        {
            eprintln!(
                "ROUND_TRACE game={name} tick={} round={:?} warmup={:?}",
                ctx.tick(),
                game_round(ctx),
                warmup(ctx)
            );
        }
        if (name == "round_start" && warmup(ctx) == Some(false))
            || (name == "begin_new_match"
                && game_round(ctx) == Some(1)
                && warmup(ctx) == Some(false))
        {
            self.round_start_game_ticks.push(i64::from(ctx.tick()));
            if name == "begin_new_match" {
                self.observed_match_start = true;
                self.team_phase_known_at_match_start = known_game_phase(self.last_game_phase);
            }
        }
        if name == "bomb_defused" {
            self.bomb_defused_ticks.insert(ctx.tick());
        }
        if name == "bomb_exploded" {
            self.bomb_exploded_ticks.insert(ctx.tick());
        }
        if matches!(name, "bomb_planted" | "bomb_defused" | "bomb_exploded")
            && warmup(ctx) == Some(false)
        {
            let controller =
                event_int(event, "userid").and_then(|user| controller_by_user(ctx, user));
            let actor = controller.and_then(controller_identity);
            let event_position = match (
                event_float(event, "x"),
                event_float(event, "y"),
                event_float(event, "z"),
            ) {
                (Some(x), Some(y), Some(z)) => Some([x, y, z]),
                _ => None,
            };
            let player_position = if name == "bomb_exploded" {
                None
            } else {
                controller
                    .and_then(|value| pawn_of(ctx, value))
                    .and_then(origin)
            };
            let position = event_position.or(player_position);
            self.bomb_events.push(RawBombEvent {
                kind: name.into(),
                tick: i64::from(ctx.tick()),
                round: game_round(ctx),
                actor_steamid: actor.as_ref().map(|value| value.0.clone()),
                actor_name: actor.as_ref().map(|value| value.1.clone()),
                site_id: event_int(event, "site").map(i64::from),
                x: position.map(|value| value[0]),
                y: position.map(|value| value[1]),
                z: position.map(|value| value[2]),
            });
        }
        if matches!(name, "player_death" | "player_spawn") {
            if let Some(user) = event_int(event, "userid") {
                if let Some(slot) =
                    source2_user_slot(user).and_then(|value| i32::try_from(value).ok())
                {
                    update_same_tick_deaths(
                        self.dead_users_on_tick.entry(ctx.tick()).or_default(),
                        name,
                        slot,
                    );
                    update_same_tick_deaths(&mut self.dead_users_until_spawn, name, slot);
                }
                if name == "player_death"
                    && controller_by_user(ctx, user)
                        .and_then(controller_identity)
                        .is_some_and(|(_, _, side)| side == "CT")
                {
                    self.ct_death_ticks.insert(ctx.tick());
                }
            }
        }
        if name == "item_purchase" && warmup(ctx) == Some(false) {
            if let Some(utility) =
                event_string(event, "weapon").and_then(utility_type_from_weapon_name)
            {
                if let (Some(round), Some((steam, player_name, _))) = (
                    game_round(ctx),
                    event_int(event, "userid")
                        .and_then(|user| controller_by_user(ctx, user))
                        .and_then(controller_identity),
                ) {
                    self.players.entry(steam.clone()).or_insert(RawPlayer {
                        steamid: steam.clone(),
                        name: player_name,
                    });
                    self.grenade_buys.push(RawGrenadeBuy {
                        tick: i64::from(ctx.tick()),
                        round,
                        steamid: steam,
                        utility_type: utility.into(),
                    });
                }
            }
        }
        let utility = match name {
            "weapon_fire" => event_string(event, "weapon").and_then(utility_type_from_weapon_name),
            _ => None,
        };
        if name == "weapon_fire" && utility.is_none() && warmup(ctx) == Some(false) {
            if let Some(weapon) = event_string(event, "weapon").and_then(normalize_shot_weapon) {
                if let (Some(round), Some(user)) = (game_round(ctx), event_int(event, "userid")) {
                    if let Some(controller) = controller_by_user(ctx, user) {
                        if let Some((steam, player_name, _)) = controller_identity(controller) {
                            self.players.entry(steam.clone()).or_insert(RawPlayer {
                                steamid: steam.clone(),
                                name: player_name,
                            });
                            let pawn = pawn_of(ctx, controller);
                            let pos = pawn.and_then(origin);
                            let (pitch, yaw) = pawn
                                .map(|p| {
                                    let (_, pitch, yaw) = pawn_eye_pose(p);
                                    (pitch, yaw)
                                })
                                .unwrap_or((None, None));
                            let fire_mode = pawn
                                .map(|p| active_weapon_fire_mode(ctx, p))
                                .unwrap_or(-1);
                            self.shots.push(RawShot {
                                tick: i64::from(ctx.tick()),
                                round,
                                shooter_steamid: steam,
                                weapon,
                                fire_mode,
                                x: pos.map(|p| p[0]),
                                y: pos.map(|p| p[1]),
                                z: pos.map(|p| p[2]),
                                pitch,
                                yaw,
                            });
                        }
                    }
                }
            }
        }
        if let Some(utility) = utility {
            let fact = (|| {
                let user = event_int(event, "userid")?;
                let controller = controller_by_user(ctx, user)?;
                let (steam, player_name, side) = controller_identity(controller)?;
                let slot = userinfo_slot(ctx, user, &steam)?;
                let pawn = pawn_of(ctx, controller)?;
                let [x, y, z] = origin(pawn)?;
                let (throw_pitch, throw_yaw) = match pawn.get_property("m_angEyeAngles") {
                    Ok(FieldValue::Vector3D(value)) => (
                        Some(f64::from(value[0])).filter(|v| v.is_finite()),
                        Some(f64::from(value[1])).filter(|v| v.is_finite()),
                    ),
                    _ => (None, None),
                };
                let (throw_vel_x, throw_vel_y, throw_vel_z) =
                    match pawn.get_property("m_vecAbsVelocity") {
                        Ok(FieldValue::Vector3D(value)) => (
                            Some(f64::from(value[0])).filter(|v| v.is_finite()),
                            Some(f64::from(value[1])).filter(|v| v.is_finite()),
                            Some(f64::from(value[2])).filter(|v| v.is_finite()),
                        ),
                        _ => match pawn.get_property("m_vecVelocity") {
                            Ok(FieldValue::Vector3D(value)) => (
                                Some(f64::from(value[0])).filter(|v| v.is_finite()),
                                Some(f64::from(value[1])).filter(|v| v.is_finite()),
                                Some(f64::from(value[2])).filter(|v| v.is_finite()),
                            ),
                            _ => (None, None, None),
                        },
                    };
                let (throw_is_ducking, throw_is_airborne) = match pawn.get_property("m_fFlags") {
                    Ok(FieldValue::Unsigned32(flags)) => {
                        (Some((flags & (1 << 1)) != 0), Some((flags & (1 << 0)) == 0))
                    }
                    Ok(FieldValue::Signed32(flags)) => {
                        (Some((flags & (1 << 1)) != 0), Some((flags & (1 << 0)) == 0))
                    }
                    _ => (None, None),
                };
                let last_place_name = match pawn.get_property("m_szLastPlaceName") {
                    Ok(FieldValue::String(s)) if !s.trim().is_empty() => {
                        Some(s.trim().to_string())
                    }
                    _ => None,
                };
                Some((
                    slot,
                    steam,
                    player_name,
                    side,
                    x,
                    y,
                    z,
                    game_round(ctx)?,
                    throw_pitch,
                    throw_yaw,
                    throw_vel_x,
                    throw_vel_y,
                    throw_vel_z,
                    throw_is_ducking,
                    throw_is_airborne,
                    last_place_name,
                ))
            })();
            if let Some((
                slot,
                steam,
                player_name,
                side,
                x,
                y,
                z,
                round,
                throw_pitch,
                throw_yaw,
                throw_vel_x,
                throw_vel_y,
                throw_vel_z,
                throw_is_ducking,
                throw_is_airborne,
                last_place_name,
            )) = fact
            {
                self.players.entry(steam.clone()).or_insert(RawPlayer {
                    steamid: steam.clone(),
                    name: player_name.clone(),
                });
                self.throws.push(RawThrow {
                    tick: Some(i64::from(ctx.tick())),
                    round: Some(round),
                    utility: utility.into(),
                    steamid: Some(steam),
                    name: Some(player_name),
                    team: Some(side),
                    observer_slot: Some(slot),
                    x: Some(x),
                    y: Some(y),
                    z: Some(z),
                    throw_pitch,
                    throw_yaw,
                    throw_vel_x,
                    throw_vel_y,
                    throw_vel_z,
                    throw_is_ducking,
                    throw_is_airborne,
                    last_place_name,
                });
            } else {
                self.errors.push(format!(
                    "incomplete {utility} release at tick {} [{}]",
                    ctx.tick(),
                    release_resolution(ctx, event_int(event, "userid"))
                ));
            }
        }
        let kind = match name {
            "smokegrenade_detonate" => Some("smoke"),
            "flashbang_detonate" => Some("flash"),
            "hegrenade_detonate" => Some("he"),
            "decoy_started" => Some("decoy"),
            "inferno_startburn" => Some("fire"),
            _ => None,
        };
        if let Some(kind) = kind {
            let entity = event_int(event, "entityid").and_then(|v| u32::try_from(v).ok());
            let steam = entity
                .and_then(|id| self.projectile_owners.get(&id).map(|p| p.0.clone()))
                .or_else(|| {
                    event_int(event, "userid")
                        .and_then(|u| controller_by_user(ctx, u))
                        .and_then(controller_identity)
                        .map(|p| p.0)
                });
            let fact = (|| {
                Some((
                    game_round(ctx)?,
                    entity?,
                    event_float(event, "x")?,
                    event_float(event, "y")?,
                    event_float(event, "z")?,
                ))
            })();
            if let Some((round, entity_id, x, y, z)) = fact {
                self.detonations.push(RawDetonation {
                    kind: kind.into(),
                    tick: Some(i64::from(ctx.tick())),
                    round: Some(round),
                    entity_id: Some(i64::from(entity_id)),
                    steamid: steam,
                    x: Some(x),
                    y: Some(y),
                    z: Some(z),
                });
            } else {
                self.errors.push(format!(
                    "incomplete {kind} detonation at tick {}",
                    ctx.tick()
                ));
            }
        }
        if matches!(name, "player_blind" | "player_hurt" | "player_death") {
            match warmup(ctx) {
                Some(true) => return Ok(()),
                None => {
                    self.errors.push(format!(
                        "warmup GameRules state unavailable for {name} at tick {}",
                        ctx.tick()
                    ));
                    return Ok(());
                }
                Some(false) => {}
            }
            let round = game_round(ctx);
            let identity = |key: &str| {
                event_int(event, key)
                    .and_then(|user| controller_by_user(ctx, user))
                    .and_then(controller_identity)
            };
            if matches!(name, "player_hurt" | "player_death") {
                let victim = identity("userid");
                let attacker = identity("attacker");
                let expected_attacker = event_int(event, "attacker")
                    .is_some_and(|user| source2_user_slot(user).is_some());
                let assister = if name == "player_death" {
                    identity("assister")
                } else {
                    None
                };
                let expected_assister = name == "player_death"
                    && event_int(event, "assister")
                        .is_some_and(|user| source2_user_slot(user).is_some());
                if let (Some(round), Some(victim)) = (round, victim) {
                    remember_identity(&mut self.players, &mut self.round_sides, &victim, round);
                    if let Some(ref attacker) = attacker {
                        remember_identity(
                            &mut self.players,
                            &mut self.round_sides,
                            attacker,
                            round,
                        );
                    }
                    if let Some(ref assister) = assister {
                        remember_identity(
                            &mut self.players,
                            &mut self.round_sides,
                            assister,
                            round,
                        );
                    }
                    if (expected_attacker && attacker.is_none())
                        || (expected_assister && assister.is_none())
                    {
                        let detail = if self.errors.len() < 8 {
                            format!(
                                " [victim {}, attacker {}, assister {}]",
                                user_resolution(ctx, event_int(event, "userid")),
                                user_resolution(ctx, event_int(event, "attacker")),
                                user_resolution(ctx, event_int(event, "assister"))
                            )
                        } else {
                            String::new()
                        };
                        self.errors.push(format!(
                            "incomplete combat {name} identity at tick {}{detail}",
                            ctx.tick()
                        ));
                    } else if name == "player_hurt" {
                        match event_int(event, "dmg_health") {
                            Some(damage) if damage >= 0 => {
                                self.combat_event_order += 1;
                                let post_health = event_health(event);
                                let start_health = event_int(event, "userid")
                                    .and_then(|user| controller_by_user(ctx, user))
                                    .and_then(|controller| pawn_of(ctx, controller))
                                    .and_then(|pawn| {
                                        match pawn.get_property("m_iHealth").ok()? {
                                            FieldValue::Signed32(value) => Some(*value),
                                            _ => None,
                                        }
                                    });
                                let prior_post_same_tick = self
                                    .last_victim_health
                                    .get(&victim.0)
                                    .filter(|(tick, _)| *tick == ctx.tick())
                                    .map(|(_, health)| *health);
                                let effective_damage = effective_health_damage(
                                    damage,
                                    post_health,
                                    start_health,
                                    prior_post_same_tick,
                                );
                                if let Some(post) = post_health {
                                    self.last_victim_health
                                        .insert(victim.0.clone(), (ctx.tick(), post));
                                }
                                self.combat_hurts.push(RawCombatHurt {
                                    event_order: Some(self.combat_event_order),
                                    tick: i64::from(ctx.tick()),
                                    round,
                                    weapon: event_string(event, "weapon").map(str::to_owned),
                                    attacker_steamid: attacker
                                        .as_ref()
                                        .map(|value| value.0.clone()),
                                    attacker_team: attacker.as_ref().map(|value| value.2.clone()),
                                    victim_steamid: victim.0,
                                    victim_team: Some(victim.2),
                                    damage: i64::from(damage),
                                    post_health,
                                    start_health,
                                    effective_damage,
                                });
                            }
                            _ => self.errors.push(format!(
                                "incomplete combat player_hurt damage at tick {}",
                                ctx.tick()
                            )),
                        }
                    } else {
                        self.combat_event_order += 1;
                        self.combat_deaths.push(RawCombatDeath {
                            event_order: Some(self.combat_event_order),
                            tick: i64::from(ctx.tick()),
                            round,
                            weapon: event_string(event, "weapon").map(str::to_owned),
                            attacker_steamid: attacker.as_ref().map(|value| value.0.clone()),
                            attacker_team: attacker.as_ref().map(|value| value.2.clone()),
                            victim_steamid: victim.0,
                            victim_team: Some(victim.2),
                            assister_steamid: assister.as_ref().map(|value| value.0.clone()),
                            assister_team: assister.as_ref().map(|value| value.2.clone()),
                            headshot: event_bool(event, "headshot"),
                        });
                    }
                } else {
                    let detail = if self.errors.len() < 8 {
                        format!(
                            " [round {round:?}, victim {}]",
                            user_resolution(ctx, event_int(event, "userid"))
                        )
                    } else {
                        String::new()
                    };
                    self.errors.push(format!(
                        "incomplete combat {name} round or victim at tick {}{detail}",
                        ctx.tick()
                    ));
                }
            }
            match name {
                "player_blind" => {
                    let fact = (|| {
                        let (attacker, _, attacker_team) = identity("attacker")?;
                        let (victim, victim_name, victim_team) = identity("userid")?;
                        let duration = event_float(event, "blind_duration")?;
                        if !duration.is_finite() || duration < 0.0 {
                            return None;
                        }
                        let (eye_pos, victim_pitch, victim_yaw) = event_int(event, "userid")
                            .and_then(|user| controller_by_user(ctx, user))
                            .and_then(|controller| pawn_of(ctx, controller))
                            .map(pawn_eye_pose)
                            .unwrap_or((None, None, None));
                        Some(RawBlind {
                            tick: Some(i64::from(ctx.tick())),
                            round,
                            attacker_steamid: Some(attacker),
                            attacker_team: Some(attacker_team),
                            victim_steamid: Some(victim),
                            victim_name: Some(victim_name),
                            victim_team: Some(victim_team),
                            duration,
                            entity_id: event_int(event, "entityid").map(i64::from),
                            victim_x: eye_pos.map(|p| p[0]),
                            victim_y: eye_pos.map(|p| p[1]),
                            victim_z: eye_pos.map(|p| p[2]),
                            victim_pitch,
                            victim_yaw,
                        })
                    })();
                    if let Some(fact) = fact {
                        self.blinds.push(fact);
                    } else {
                        self.errors.push(format!("incomplete player_blind at tick {} [attacker {}, victim {}, round {round:?}]",
                        ctx.tick(), user_resolution(ctx, event_int(event, "attacker")),
                        user_resolution(ctx, event_int(event, "userid"))));
                    }
                }
                "player_hurt" => {
                    let weapon = event_string(event, "weapon");
                    if matches!(
                        weapon,
                        Some("hegrenade" | "inferno" | "molotov" | "incgrenade")
                    ) {
                        let fact = (|| {
                            let (attacker, _, attacker_team) = identity("attacker")?;
                            let (victim, _, victim_team) = identity("userid")?;
                            let damage = i64::from(event_int(event, "dmg_health")?);
                            if damage < 0 {
                                return None;
                            }
                            Some(RawHurt {
                                tick: Some(i64::from(ctx.tick())),
                                round,
                                weapon: weapon.map(str::to_string),
                                attacker_steamid: Some(attacker),
                                attacker_team: Some(attacker_team),
                                victim_steamid: Some(victim),
                                victim_team: Some(victim_team),
                                damage,
                            })
                        })();
                        if let Some(fact) = fact {
                            self.hurts.push(fact);
                        } else {
                            self.errors.push(format!("incomplete utility player_hurt at tick {} [attacker {}, victim {}, round {round:?}]",
                            ctx.tick(), user_resolution(ctx, event_int(event, "attacker")),
                            user_resolution(ctx, event_int(event, "userid"))));
                        }
                    }
                }
                "player_death" => {
                    let weapon = event_string(event, "weapon");
                    let utility_kill = matches!(
                        weapon,
                        Some(
                            "hegrenade"
                                | "inferno"
                                | "molotov"
                                | "incgrenade"
                                | "decoy"
                                | "flashbang"
                                | "smokegrenade"
                        )
                    );
                    let assisted_flash = event_bool(event, "assistedflash");
                    if utility_kill || assisted_flash == Some(true) {
                        let victim = identity("userid");
                        let attacker = identity("attacker");
                        let assister = identity("assister");
                        if victim.is_none()
                            || (utility_kill && attacker.is_none())
                            || (assisted_flash == Some(true) && assister.is_none())
                        {
                            self.errors.push(format!(
                                "incomplete utility player_death at tick {}",
                                ctx.tick()
                            ));
                        } else {
                            self.deaths.push(RawDeath {
                                tick: Some(i64::from(ctx.tick())),
                                round,
                                weapon: weapon.map(str::to_string),
                                attacker_steamid: attacker.map(|v| v.0),
                                victim_steamid: victim.map(|v| v.0),
                                assister_steamid: assister.map(|v| v.0),
                                assisted_flash: assisted_flash.unwrap_or(false),
                                utility_kill,
                            });
                        }
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }

    #[on_entity]
    fn on_entity(&mut self, ctx: &Context, event: EntityEvents, entity: &Entity) -> ObserverResult {
        if event == EntityEvents::Deleted {
            if entity.class().name().contains("Projectile") {
                self.active_projectiles.remove(&entity.index());
            }
            return Ok(());
        }
        if entity.class().name().contains("GameRules") {
            let get_i32 = |n: &str| match entity.get_property(&format!("m_pGameRules.{n}")) {
                Ok(FieldValue::Signed32(v)) => Some(*v),
                _ => None,
            };
            let total = get_i32("m_totalRoundsPlayed");
            let frozen = match entity.get_property("m_pGameRules.m_bFreezePeriod") {
                Ok(FieldValue::Boolean(v)) => Some(*v),
                _ => None,
            };
            let win = get_i32("m_iRoundWinStatus");
            let match_started = match entity.get_property("m_pGameRules.m_bHasMatchStarted") {
                Ok(FieldValue::Boolean(value)) => Some(*value),
                _ => None,
            };
            let phase = get_i32("m_gamePhase");
            let prior_phase = self.last_game_phase;
            if record_game_phase(
                &mut self.last_game_phase,
                &mut self.team_phase_unknown_from_tick,
                &mut self.team_side_switch_ticks,
                self.observed_match_start,
                match_started,
                warmup(ctx),
                phase,
                i64::from(ctx.tick()),
            ) {
                if std::env::var_os("DEMO_ROUND_DIAGNOSTICS").is_some() {
                    eprintln!(
                        "ROUND_TRACE phase tick={} old={:?} new={phase:?} total={total:?} warmup={:?}",
                        ctx.tick(),
                        prior_phase,
                        warmup(ctx)
                    );
                }
            }
            if match_started != self.last_match_started {
                if std::env::var_os("DEMO_ROUND_DIAGNOSTICS").is_some() {
                    eprintln!(
                        "ROUND_TRACE match_started tick={} old={:?} new={match_started:?} total={total:?}",
                        ctx.tick(),
                        self.last_match_started
                    );
                }
                self.last_match_started = match_started;
            }
            let get_float = |n: &str| match entity.get_property(&format!("m_pGameRules.{n}")) {
                Ok(FieldValue::Float(v)) => Some(*v),
                _ => None,
            };
            let timeout =
                get_float("m_flCTTimeOutRemaining").zip(get_float("m_flTerroristTimeOutRemaining"));
            if let Some(values) = timeout {
                if self
                    .last_timeout
                    .is_some_and(|old| timeout_reached_zero(old, values))
                    && frozen == Some(true)
                    && win == Some(0)
                {
                    self.round_timeout_zero_ticks.push(i64::from(ctx.tick()));
                }
                if self.last_timeout != Some(values) {
                    if std::env::var_os("DEMO_ROUND_DIAGNOSTICS").is_some() {
                        eprintln!(
                            "ROUND_TRACE timeout tick={} ct={} t={} total={total:?} frozen={frozen:?} win={win:?}",
                            ctx.tick(),
                            values.0,
                            values.1
                        );
                    }
                    self.last_timeout = Some(values);
                }
            }
            let start_count = match entity.get_property("m_pGameRules.m_nRoundStartCount") {
                Ok(FieldValue::Unsigned8(v)) => Some(*v),
                _ => None,
            };
            if let (Some(total), Some(frozen), Some(win)) = (total, frozen, win) {
                let prior = self.last_rules;
                if prior != Some((total, frozen, win)) {
                    let kind = round_kind(prior, (total, frozen, win));
                    if let Some(kind) = kind {
                        let (winner, reason) = if kind == "round_end" {
                            let reason = get_i32("m_eRoundWinReason");
                            match reason.and_then(|reason| round_outcome(win, reason)) {
                                Some((winner, reason)) => {
                                    (Some(winner.into()), Some(reason.into()))
                                }
                                None => {
                                    self.errors.push(format!(
                                        "unsupported round outcome ({win}, {reason:?}) at {}",
                                        ctx.tick()
                                    ));
                                    (None, None)
                                }
                            }
                        } else {
                            (None, None)
                        };
                        if !self
                            .round_events
                            .iter()
                            .any(|r| r.kind == kind && r.tick == Some(i64::from(ctx.tick())))
                        {
                            self.round_events.push(RawRoundEvent {
                                kind: kind.into(),
                                tick: Some(i64::from(ctx.tick())),
                                // GameRules has already incremented totalRoundsPlayed
                                // when it reports a round win. Start/freeze events
                                // still describe the next round.
                                round: Some(
                                    i64::from(total) + if kind == "round_end" { 0 } else { 1 },
                                ),
                                winner,
                                reason,
                            });
                        }
                        if kind == "round_freeze_end" {
                            let round = i64::from(total) + 1;
                            for controller in ctx
                                .entities()
                                .iter()
                                .filter(|item| item.class().name().contains("PlayerController"))
                            {
                                if let Some(identity) = controller_identity(controller) {
                                    remember_identity(
                                        &mut self.players,
                                        &mut self.round_sides,
                                        &identity,
                                        round,
                                    );
                                    let equip_value = pawn_of(ctx, controller).and_then(|pawn| {
                                        read_prop_i64(
                                            pawn,
                                            &[
                                                "m_unCurrentEquipmentValue",
                                                "m_unFreezetimeEndEquipmentValue",
                                                "m_unRoundStartEquipmentValue",
                                            ],
                                        )
                                    });
                                    let balance = read_prop_i64(
                                        controller,
                                        &[
                                            "m_pInGameMoneyServices.m_iAccount",
                                            "m_iAccount",
                                        ],
                                    );
                                    if let Some(equip_value) = equip_value {
                                        self.economy.push(RawEconomy {
                                            tick: Some(i64::from(ctx.tick())),
                                            steamid: Some(identity.0),
                                            name: Some(identity.1),
                                            team: Some(identity.2),
                                            equip_value,
                                            balance: balance.unwrap_or(0),
                                        });
                                    }
                                }
                            }
                        }
                    }
                    self.last_rules = Some((total, frozen, win));
                }
                if let Some(count) = start_count {
                    if self.last_start_count.is_some_and(|old| old != count)
                        && !self.round_events.iter().any(|r| {
                            r.kind == "round_start" && r.tick == Some(i64::from(ctx.tick()))
                        })
                    {
                        self.round_events.push(RawRoundEvent {
                            kind: "round_start".into(),
                            tick: Some(i64::from(ctx.tick())),
                            round: Some(i64::from(total) + 1),
                            winner: None,
                            reason: None,
                        });
                    }
                    self.last_start_count = Some(count);
                }
            }
        }
        if event == EntityEvents::Created && entity.class().name().contains("Projectile") {
            // Entity indices are reused. Never inherit a prior projectile's
            // thrower when the new lifetime lacks a decodable owner.
            self.projectile_owners.remove(&entity.index());
            if let Ok(FieldValue::Unsigned32(handle)) = entity.get_property("m_hThrower") {
                if let Some(controller) = controller_by_pawn(ctx, *handle) {
                    if let Some((steam, name, _)) = controller_identity(controller) {
                        self.projectile_owners.insert(entity.index(), (steam, name));
                    }
                }
            }
            if matches!(
                entity.class().name(),
                "CDecoyProjectile"
                    | "CFlashbangProjectile"
                    | "CHEGrenadeProjectile"
                    | "CMolotovProjectile"
                    | "CSmokeGrenadeProjectile"
            ) {
                let owner = self.projectile_owners.get(&entity.index());
                let index = self.trajectories.len();
                self.trajectories.push(RawTrajectory {
                    entity_id: i64::from(entity.index()),
                    grenade_type: Some(entity.class().name().into()),
                    steamid: owner.map(|p| p.0.clone()),
                    name: owner.map(|p| p.1.clone()),
                    points: Vec::new(),
                });
                self.active_projectiles.insert(entity.index(), index);
            }
        }
        if event == EntityEvents::Created && entity.class().name() == "CInferno" {
            if let Ok(FieldValue::Unsigned32(handle)) = entity.get_property("m_hOwnerEntity") {
                if let Some(steam) = controller_by_pawn(ctx, *handle)
                    .and_then(controller_identity)
                    .map(|v| v.0)
                {
                    for d in self.detonations.iter_mut().filter(|d| {
                        d.entity_id == Some(i64::from(entity.index()))
                            && d.tick == Some(i64::from(ctx.tick()))
                    }) {
                        d.steamid = Some(steam.clone());
                    }
                }
            }
        }
        Ok(())
    }

    #[on_tick_end]
    fn on_tick_end(&mut self, ctx: &Context) -> ObserverResult {
        if let Some(control) = &self.control {
            control.set_parsed_tick(ctx.tick());
        }
        if self
            .control
            .as_ref()
            .is_some_and(ImportControl::is_cancelled)
        {
            return Err(ParserError::IoError("demo import cancelled".into()).into());
        }
        for entity in ctx.entities().iter().filter(|e| {
            matches!(
                e.class().name(),
                "CDecoyProjectile"
                    | "CFlashbangProjectile"
                    | "CHEGrenadeProjectile"
                    | "CMolotovProjectile"
                    | "CSmokeGrenadeProjectile"
            )
        }) {
            if let Some([x, y, z]) = origin(entity) {
                if let Some(index) = self.active_projectiles.get(&entity.index()) {
                    self.trajectories[*index]
                        .points
                        .push([f64::from(ctx.tick()), x, y, z]);
                }
            }
        }
        let dead_this_tick = self
            .dead_users_on_tick
            .remove(&ctx.tick())
            .unwrap_or_default();
        // The upstream analyzer samples every completed frame after match
        // start. Compact per-sample storage eliminates the legacy 2M-row cap
        // so 30+ round / overtime matches retain every frame without truncation.
        if self.observed_match_start && warmup(ctx) != Some(true) {
            for controller in ctx
                .entities()
                .iter()
                .filter(|e| e.class().name().contains("PlayerController"))
            {
                let Some(user) = controller
                    .index()
                    .checked_sub(1)
                    .and_then(|v| i32::try_from(v).ok())
                else {
                    continue;
                };
                let alive_flag =
                    alive_flag_from_field(controller.get_property("m_bPawnIsAlive").ok());
                let is_alive = observed_alive_state(
                    alive_flag,
                    dead_this_tick.contains(&user) || self.dead_users_until_spawn.contains(&user),
                );
                let Some((steam, name, side)) = controller_identity(controller) else {
                    continue;
                };
                let Some(pawn) = pawn_of(ctx, controller) else {
                    continue;
                };
                let Some([x, y, z]) = origin(pawn) else {
                    continue;
                };
                let health = match pawn.get_property("m_iHealth") {
                    Ok(FieldValue::Signed32(value)) => Some(i64::from(*value)),
                    _ => None,
                };
                // Source 2 QAngle is pitch, yaw, roll. Keep yaw nullable when
                // this decoder/schema cannot expose the eye-angle vector.
                let yaw = match pawn.get_property("m_angEyeAngles") {
                    Ok(FieldValue::Vector3D(value)) => Some(f64::from(value[1])),
                    _ => None,
                };
                let player_idx = if let Some(&idx) = self.position_intern.get(&steam) {
                    idx
                } else if self.position_identities.len() < COMPACT_MAX_PLAYERS {
                    let idx = self.position_identities.len() as u16;
                    self.position_identities.push((steam.clone(), name.clone()));
                    self.position_intern.insert(steam, idx);
                    idx
                } else {
                    continue;
                };
                self.compact_positions.push(CompactPlayerSample::new(
                    ctx.tick(),
                    player_idx,
                    &side,
                    x,
                    y,
                    z,
                    is_alive,
                    health,
                    yaw,
                ));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod round_tests {
    use super::*;

    #[test]
    fn combat_only_demo_can_have_zero_grenade_releases() {
        let mut state = GrenadeObserver::default();
        state.round_events.push(RawRoundEvent {
            kind: "round_start".into(),
            tick: Some(100),
            round: Some(1),
            winner: None,
            reason: None,
        });
        state.round_events.push(RawRoundEvent {
            kind: "round_end".into(),
            tick: Some(500),
            round: Some(1),
            winner: Some("CT".into()),
            reason: Some("t_killed".into()),
        });
        assert!(validate_coverage(&state, "de_test", &[], 0).is_ok());
    }

    #[test]
    fn extra_short_projectile_lifetime_does_not_invent_a_release() {
        let mut state = GrenadeObserver::default();
        state.round_events.push(RawRoundEvent {
            kind: "round_start".into(),
            tick: Some(100),
            round: Some(1),
            winner: None,
            reason: None,
        });
        state.round_events.push(RawRoundEvent {
            kind: "round_end".into(),
            tick: Some(500),
            round: Some(1),
            winner: Some("CT".into()),
            reason: Some("t_killed".into()),
        });
        let paths = vec![RawTrajectory {
            entity_id: 17,
            grenade_type: Some("CSmokeGrenadeProjectile".into()),
            steamid: Some("76561198000000001".into()),
            name: Some("Player".into()),
            points: Vec::new(),
        }];
        assert!(validate_coverage(&state, "de_test", &paths, 0).is_ok());
        assert_eq!(state.throws.len(), 0);
    }

    #[test]
    fn malformed_and_cancelled_headers_fail_before_decode() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("broken.dem");
        std::fs::write(&path, b"PBDEMS2\0").unwrap();
        assert!(validate_format(&path, &ImportControl::new())
            .unwrap_err()
            .contains("truncated"));
        let mut header = [0_u8; 32];
        header[..8].copy_from_slice(b"PBDEMS2\0");
        header[8..12].copy_from_slice(&u32::MAX.to_le_bytes());
        std::fs::write(&path, header).unwrap();
        assert!(validate_format(&path, &ImportControl::new())
            .unwrap_err()
            .contains("file-info offset"));
        header[8..12].copy_from_slice(&16_u32.to_le_bytes());
        std::fs::write(&path, header).unwrap();
        let cancelled = ImportControl::new();
        cancelled.request_cancel();
        assert!(validate_format(&path, &cancelled)
            .unwrap_err()
            .contains("cancelled"));
    }

    #[test]
    fn effective_damage_uses_pinned_decoder_lethal_and_same_tick_rules() {
        assert_eq!(
            effective_health_damage(178, Some(0), Some(31), None),
            Some(31)
        );
        assert_eq!(
            effective_health_damage(88, Some(0), Some(100), Some(12)),
            Some(12)
        );
        assert_eq!(
            effective_health_damage(131, Some(48), Some(100), None),
            Some(100)
        );
        assert_eq!(
            effective_health_damage(7, Some(93), Some(100), None),
            Some(7)
        );
        assert_eq!(effective_health_damage(178, Some(0), None, None), None);
        assert_eq!(effective_health_damage(10, None, Some(100), None), None);
    }

    #[test]
    fn maps_only_observed_round_outcomes() {
        assert_eq!(round_outcome(3, 8), Some(("CT", "t_killed")));
        assert_eq!(round_outcome(3, 7), Some(("CT", "bomb_defused")));
        assert_eq!(round_outcome(3, 12), Some(("CT", "time_ran_out")));
        assert_eq!(round_outcome(2, 9), Some(("T", "ct_killed")));
        assert_eq!(round_outcome(2, 1), Some(("T", "bomb_exploded")));
        assert_eq!(round_outcome(2, 18), Some(("T", "ct_surrender")));
        assert_eq!(round_outcome(3, 17), Some(("CT", "t_surrender")));
        assert_eq!(round_outcome(2, 7), None);
        assert_eq!(round_outcome(3, 6), None);
    }

    #[test]
    fn source2_user_ids_decode_slot_before_controller_offset() {
        assert_eq!(source2_user_slot(1), Some(1));
        assert_eq!(source2_user_slot(0x101), Some(1));
        assert_eq!(source2_user_slot(0x100), Some(0));
        assert_eq!(source2_user_slot(0x201), Some(1));
        assert_eq!(source2_user_slot(-255), Some(1));
        assert_eq!(source2_user_slot(0), Some(0));
        assert_eq!(source2_user_slot(-1), None);
        assert_eq!(source2_user_slot(0xffff), None);
        assert_eq!(source2_user_slot(0x10000), None);
        assert_eq!(source2_user_slot(i32::MIN), None);
        assert_eq!(source2_user_slot(0).unwrap() + 1, 1);
        assert_eq!(source2_user_slot(0x101).unwrap() + 1, 2);
    }

    #[test]
    fn bomb_defuse_requires_matching_game_event_tick() {
        let rounds = [RawRoundEvent {
            kind: "round_end".into(),
            tick: Some(20_760),
            round: Some(4),
            winner: Some("CT".into()),
            reason: Some("bomb_defused".into()),
        }];
        assert!(validate_round_outcome_events(
            &rounds,
            &BTreeSet::from([20_760]),
            &BTreeSet::new(),
            &BTreeSet::new()
        )
        .is_ok());
        assert!(validate_round_outcome_events(
            &rounds,
            &BTreeSet::new(),
            &BTreeSet::new(),
            &BTreeSet::new()
        )
        .is_err());
        assert!(validate_round_outcome_events(
            &rounds,
            &BTreeSet::from([20_761]),
            &BTreeSet::new(),
            &BTreeSet::new()
        )
        .is_err());
    }

    #[test]
    fn final_win_takes_priority_over_freeze_and_midstream_round_jump_starts_round() {
        assert_eq!(
            round_kind(Some((20, false, 0)), (20, true, 2)),
            Some("round_end")
        );
        assert_eq!(
            round_kind(Some((0, true, 0)), (3, true, 0)),
            Some("round_start")
        );
        assert_eq!(
            round_kind(Some((3, true, 0)), (3, false, 0)),
            Some("round_freeze_end")
        );
    }

    #[test]
    fn direct_round_start_refines_provisional_freeze_without_crossing_round_end() {
        let mut rounds = vec![
            RawRoundEvent {
                kind: "round_end".into(),
                tick: Some(14199),
                round: Some(3),
                winner: None,
                reason: None,
            },
            RawRoundEvent {
                kind: "round_start".into(),
                tick: Some(14647),
                round: Some(4),
                winner: None,
                reason: None,
            },
            RawRoundEvent {
                kind: "round_freeze_end".into(),
                tick: Some(23607),
                round: Some(4),
                winner: None,
                reason: None,
            },
            RawRoundEvent {
                kind: "round_end".into(),
                tick: Some(26899),
                round: Some(4),
                winner: None,
                reason: None,
            },
            RawRoundEvent {
                kind: "round_start".into(),
                tick: Some(27347),
                round: Some(5),
                winner: None,
                reason: None,
            },
        ];
        align_round_starts_to_observed_ticks(&mut rounds, &[22327, 29901]);
        assert_eq!(rounds[1].tick, Some(22327));
        assert_eq!(rounds[4].tick, Some(29901));
        align_round_starts_to_observed_ticks(&mut rounds, &[25000]);
        assert_eq!(rounds[1].tick, Some(22327));
    }

    #[test]
    fn begin_new_match_refines_warmup_round_start_without_moving_freeze_end() {
        let mut rounds = vec![
            RawRoundEvent {
                kind: "round_start".into(),
                tick: Some(65),
                round: Some(1),
                winner: None,
                reason: None,
            },
            RawRoundEvent {
                kind: "round_freeze_end".into(),
                tick: Some(1761),
                round: Some(1),
                winner: None,
                reason: None,
            },
        ];
        align_round_starts_to_observed_ticks(&mut rounds, &[67]);
        assert_eq!(rounds[0].tick, Some(67));
        assert_eq!(rounds[1].tick, Some(1761));
    }

    #[test]
    fn timeout_zero_refines_start_within_freeze_and_last_completion_wins() {
        assert!(timeout_reached_zero((31.0, 0.015625), (31.0, 0.0)));
        assert!(!timeout_reached_zero((31.0, 0.0), (31.0, 0.0)));
        let mut rounds = vec![
            RawRoundEvent {
                kind: "round_start".into(),
                tick: Some(37381),
                round: Some(6),
                winner: None,
                reason: None,
            },
            RawRoundEvent {
                kind: "round_freeze_end".into(),
                tick: Some(43077),
                round: Some(6),
                winner: None,
                reason: None,
            },
            RawRoundEvent {
                kind: "round_end".into(),
                tick: Some(45615),
                round: Some(6),
                winner: None,
                reason: None,
            },
        ];
        align_round_starts_to_observed_ticks(&mut rounds, &[39365, 41797, 44000]);
        assert_eq!(rounds[0].tick, Some(41797));
    }

    #[test]
    fn terrorist_outcomes_require_matching_game_events() {
        let rounds = [
            RawRoundEvent {
                kind: "round_end".into(),
                tick: Some(45_707),
                round: Some(10),
                winner: Some("T".into()),
                reason: Some("bomb_exploded".into()),
            },
            RawRoundEvent {
                kind: "round_end".into(),
                tick: Some(52_063),
                round: Some(11),
                winner: Some("T".into()),
                reason: Some("ct_killed".into()),
            },
        ];
        assert!(validate_round_outcome_events(
            &rounds,
            &BTreeSet::new(),
            &BTreeSet::from([45_707]),
            &BTreeSet::from([52_063])
        )
        .is_ok());
        assert!(validate_round_outcome_events(
            &rounds,
            &BTreeSet::new(),
            &BTreeSet::new(),
            &BTreeSet::from([52_063])
        )
        .is_err());
        assert!(validate_round_outcome_events(
            &rounds,
            &BTreeSet::new(),
            &BTreeSet::from([45_707]),
            &BTreeSet::new()
        )
        .is_err());
    }

    #[test]
    fn explosion_after_a_completed_round_does_not_create_another_outcome() {
        let rounds = [RawRoundEvent {
            kind: "round_end".into(),
            tick: Some(100),
            round: Some(1),
            winner: Some("T".into()),
            reason: Some("ct_killed".into()),
        }];
        assert!(validate_round_outcome_events(
            &rounds,
            &BTreeSet::new(),
            &BTreeSet::from([101]),
            &BTreeSet::from([100])
        )
        .is_ok());
        let active = [
            rounds[0].clone(),
            RawRoundEvent {
                kind: "round_start".into(),
                tick: Some(110),
                round: Some(2),
                winner: None,
                reason: None,
            },
        ];
        assert!(validate_round_outcome_events(
            &active,
            &BTreeSet::new(),
            &BTreeSet::from([111]),
            &BTreeSet::from([100])
        )
        .is_err());
    }

    #[test]
    fn same_tick_death_overrides_stale_alive_flag_for_position_sampling() {
        let mut dead = BTreeSet::new();
        assert_eq!(
            observed_alive_state(Some(true), dead.contains(&6)),
            Some(true)
        );
        update_same_tick_deaths(&mut dead, "player_death", 6);
        assert_eq!(
            observed_alive_state(Some(true), dead.contains(&6)),
            Some(false)
        );
        update_same_tick_deaths(&mut dead, "player_spawn", 6);
        assert_eq!(
            observed_alive_state(Some(true), dead.contains(&6)),
            Some(true)
        );
        assert_eq!(observed_alive_state(Some(false), false), Some(false));
    }

    #[test]
    fn absent_or_wrong_type_alive_property_stays_unknown() {
        assert_eq!(alive_flag_from_field(None), None);
        assert_eq!(alive_flag_from_field(Some(&FieldValue::Signed32(1))), None);
        assert_eq!(
            alive_flag_from_field(Some(&FieldValue::Boolean(true))),
            Some(true)
        );
        assert_eq!(observed_alive_state(None, false), None);
        assert_eq!(observed_alive_state(None, true), Some(false));
    }

    #[test]
    fn missing_or_unsupported_game_phase_cannot_prove_team_switch_history() {
        assert!(known_game_phase(Some(2)));
        assert!(known_game_phase(Some(3)));
        assert!(!known_game_phase(None));
        assert!(!known_game_phase(Some(99)));
        let mut last = Some(2);
        let mut unknown = None;
        let mut switches = Vec::new();
        let observe = |phase, tick, last: &mut _, unknown: &mut _, switches: &mut _| {
            record_game_phase(
                last,
                unknown,
                switches,
                true,
                Some(true),
                Some(false),
                phase,
                tick,
            )
        };
        assert!(!observe(
            Some(2),
            10,
            &mut last,
            &mut unknown,
            &mut switches
        ));
        assert!(observe(Some(3), 20, &mut last, &mut unknown, &mut switches));
        assert!(!observe(
            Some(3),
            21,
            &mut last,
            &mut unknown,
            &mut switches
        ));
        assert!(observe(Some(2), 30, &mut last, &mut unknown, &mut switches));
        assert!(observe(Some(3), 40, &mut last, &mut unknown, &mut switches));
        assert_eq!(switches, [20, 40]);
        assert_eq!(unknown, None);
        // Wrong-type GameRules data decodes as None, exactly like a missing
        // property. A later readable notification cannot erase the gap.
        assert!(observe(None, 50, &mut last, &mut unknown, &mut switches));
        assert!(observe(Some(2), 60, &mut last, &mut unknown, &mut switches));
        assert_eq!(unknown, Some(50));
        assert_eq!(switches, [20, 40]);
        let mut last = Some(2);
        let mut unknown = None;
        let mut switches = Vec::new();
        record_game_phase(
            &mut last,
            &mut unknown,
            &mut switches,
            true,
            None,
            Some(false),
            Some(3),
            100,
        );
        assert_eq!(unknown, Some(100));
        assert!(switches.is_empty());
        let mut last = Some(2);
        let mut unknown = None;
        record_game_phase(
            &mut last,
            &mut unknown,
            &mut switches,
            true,
            Some(true),
            None,
            Some(3),
            110,
        );
        assert_eq!(unknown, Some(110));
        assert!(switches.is_empty());
    }

    #[test]
    fn compact_position_stream_has_no_2m_cap_and_roundtrips_player_samples() {
        let identities = vec![("76561198000000001".to_owned(), "alice".to_owned())];
        let sample = CompactPlayerSample::new(
            12_345,
            0,
            "CT",
            -1024.5,
            512.25,
            64.0,
            Some(true),
            Some(87),
            Some(-135.5),
        );
        let raw = sample.into_raw_position(&identities);
        assert_eq!(raw.tick, Some(12_345));
        assert_eq!(raw.steamid.as_deref(), Some("76561198000000001"));
        assert_eq!(raw.name.as_deref(), Some("alice"));
        assert_eq!(raw.team.as_deref(), Some("CT"));
        assert_eq!(raw.is_alive, Some(true));
        assert_eq!(raw.health, Some(87));
        assert!((raw.yaw.unwrap() - (-135.5)).abs() < 1e-4);
        assert!(std::mem::size_of::<CompactPlayerSample>() <= 24);
    }

    #[test]
    fn shot_weapon_filter_utility_mapping_and_fire_mode_resolution() {
        assert_eq!(utility_type_from_weapon_name("weapon_smokegrenade"), Some("smoke"));
        assert_eq!(utility_type_from_weapon_name("incgrenade"), Some("incendiary"));
        assert_eq!(utility_type_from_weapon_name("weapon_ak47"), None);

        assert_eq!(normalize_shot_weapon("weapon_ak47").as_deref(), Some("ak47"));
        assert_eq!(normalize_shot_weapon("weapon_usp_silencer").as_deref(), Some("usp_silencer"));
        assert_eq!(normalize_shot_weapon("weapon_smokegrenade"), None);
        assert_eq!(normalize_shot_weapon("weapon_knife_karambit"), None);
        assert_eq!(normalize_shot_weapon("weapon_c4"), None);

        assert_eq!(resolve_fire_mode(Some(0), None), 0);
        assert_eq!(resolve_fire_mode(Some(1), Some(false)), 1);
        assert_eq!(resolve_fire_mode(None, Some(true)), 1);
        assert_eq!(resolve_fire_mode(None, Some(false)), 0);
        assert_eq!(resolve_fire_mode(None, None), -1);
        assert_eq!(NativeGrenadeParser.capabilities(), ParserCapabilities::NativeFullV3);
    }
}
