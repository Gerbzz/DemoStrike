// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/player-position/player-position-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/player-position/decode-player-positions.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/player-position/decode-player-positions.test.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/player-position/sample-player-movements.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/player-position/sample-player-movements.test.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/player-position/fetch-players-timelines.ts
//! Binary packed player positions table DTO, decoder, movement sampler, and timeline query.

use serde::{Deserialize, Serialize};

use super::pack_values::BigEndianView;
use super::sql::{DbError, DbRow, QueryBuilder, SqlExecutor, SqlQuery};
use super::types::{PlayerMovement, PlayerState, PlayerTimeline, TeamNumber, WeaponName};

pub const PLAYER_POSITIONS_TABLE: &str = "player_positions";

/// Row DTO mirroring `PlayerPositionTable` (`player-position-table.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerPositionRow {
    pub match_checksum: String,
    pub round_number: i32,
    pub player_steam_id: String,
    pub player_name: String,
    pub ticks: Vec<u8>,
    pub x: Vec<u8>,
    pub y: Vec<u8>,
    pub z: Vec<u8>,
    pub yaw: Vec<u8>,
    pub flash_duration_remaining: Vec<u8>,
    pub is_ducking: Vec<u8>,
    pub is_airborne: Vec<u8>,
    pub state_ticks: Vec<u8>,
    pub is_alive: Vec<u8>,
    pub side: Vec<u8>,
    pub money: Vec<u8>,
    pub health: Vec<u8>,
    pub armor: Vec<u8>,
    pub has_helmet: Vec<u8>,
    pub has_bomb: Vec<u8>,
    pub has_defuse_kit: Vec<u8>,
    pub is_scoping: Vec<u8>,
    pub is_defusing: Vec<u8>,
    pub is_planting: Vec<u8>,
    pub is_grabbing_hostage: Vec<u8>,
    pub active_weapon_name: Vec<String>,
    pub equipments: Vec<String>,
    pub grenades: Vec<String>,
    pub pistols: Vec<String>,
    pub smgs: Vec<String>,
    pub rifles: Vec<String>,
    pub heavy: Vec<String>,
}

/// Packed columns omitting `match_checksum` and `round_number` (`PackedPlayerPositions`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackedPlayerPositions {
    pub player_steam_id: String,
    pub player_name: String,
    pub ticks: Vec<u8>,
    pub x: Vec<u8>,
    pub y: Vec<u8>,
    pub z: Vec<u8>,
    pub yaw: Vec<u8>,
    pub flash_duration_remaining: Vec<u8>,
    pub is_ducking: Vec<u8>,
    pub is_airborne: Vec<u8>,
    pub state_ticks: Vec<u8>,
    pub is_alive: Vec<u8>,
    pub side: Vec<u8>,
    pub money: Vec<u8>,
    pub health: Vec<u8>,
    pub armor: Vec<u8>,
    pub has_helmet: Vec<u8>,
    pub has_bomb: Vec<u8>,
    pub has_defuse_kit: Vec<u8>,
    pub is_scoping: Vec<u8>,
    pub is_defusing: Vec<u8>,
    pub is_planting: Vec<u8>,
    pub is_grabbing_hostage: Vec<u8>,
    pub active_weapon_name: Vec<String>,
    pub equipments: Vec<String>,
    pub grenades: Vec<String>,
    pub pistols: Vec<String>,
    pub smgs: Vec<String>,
    pub rifles: Vec<String>,
    pub heavy: Vec<String>,
}

impl PackedPlayerPositions {
    pub fn from_db_row(row: &DbRow) -> Result<Self, DbError> {
        Ok(Self {
            player_steam_id: row.get_string("player_steam_id")?,
            player_name: row.get_string("player_name")?,
            ticks: row.get_bytes("ticks")?,
            x: row.get_bytes("x")?,
            y: row.get_bytes("y")?,
            z: row.get_bytes("z")?,
            yaw: row.get_bytes("yaw")?,
            flash_duration_remaining: row.get_bytes("flash_duration_remaining")?,
            is_ducking: row.get_bytes("is_ducking")?,
            is_airborne: row.get_bytes("is_airborne")?,
            state_ticks: row.get_bytes("state_ticks")?,
            is_alive: row.get_bytes("is_alive")?,
            side: row.get_bytes("side")?,
            money: row.get_bytes("money")?,
            health: row.get_bytes("health")?,
            armor: row.get_bytes("armor")?,
            has_helmet: row.get_bytes("has_helmet")?,
            has_bomb: row.get_bytes("has_bomb")?,
            has_defuse_kit: row.get_bytes("has_defuse_kit")?,
            is_scoping: row.get_bytes("is_scoping")?,
            is_defusing: row.get_bytes("is_defusing")?,
            is_planting: row.get_bytes("is_planting")?,
            is_grabbing_hostage: row.get_bytes("is_grabbing_hostage")?,
            active_weapon_name: row.get_text_array("active_weapon_name")?,
            equipments: row.get_text_array("equipments")?,
            grenades: row.get_text_array("grenades")?,
            pistols: row.get_text_array("pistols")?,
            smgs: row.get_text_array("smgs")?,
            rifles: row.get_text_array("rifles")?,
            heavy: row.get_text_array("heavy")?,
        })
    }
}

fn decode_movements(packed: &PackedPlayerPositions) -> Vec<PlayerMovement> {
    let ticks = BigEndianView::new(&packed.ticks);
    let x = BigEndianView::new(&packed.x);
    let y = BigEndianView::new(&packed.y);
    let z = BigEndianView::new(&packed.z);
    let yaw = BigEndianView::new(&packed.yaw);
    let flash = BigEndianView::new(&packed.flash_duration_remaining);
    let count = packed.ticks.len() / 4;
    let mut movements = Vec::with_capacity(count);

    for index in 0..count {
        let offset = index * 4;
        movements.push(PlayerMovement {
            tick: ticks.get_i32(offset),
            player_steam_id: packed.player_steam_id.clone(),
            player_name: packed.player_name.clone(),
            x: x.get_f32(offset),
            y: y.get_f32(offset),
            z: z.get_f32(offset),
            yaw: yaw.get_f32(offset),
            flash_duration_remaining: flash.get_f32(offset),
            is_ducking: packed.is_ducking[index] == 1,
            is_airborne: packed.is_airborne[index] == 1,
        });
    }

    movements
}

fn decode_states(packed: &PackedPlayerPositions) -> Vec<PlayerState> {
    let ticks = BigEndianView::new(&packed.state_ticks);
    let side = BigEndianView::new(&packed.side);
    let money = BigEndianView::new(&packed.money);
    let health = BigEndianView::new(&packed.health);
    let armor = BigEndianView::new(&packed.armor);
    let count = packed.state_ticks.len() / 4;
    let mut states = Vec::with_capacity(count);

    for index in 0..count {
        let offset = index * 4;
        states.push(PlayerState {
            tick: ticks.get_i32(offset),
            player_steam_id: packed.player_steam_id.clone(),
            player_name: packed.player_name.clone(),
            is_alive: packed.is_alive[index] == 1,
            side: TeamNumber::from_i64(i64::from(side.get_i32(offset))),
            money: money.get_i32(offset),
            health: health.get_i32(offset),
            armor: armor.get_i32(offset),
            has_helmet: packed.has_helmet[index] == 1,
            has_bomb: packed.has_bomb[index] == 1,
            has_defuse_kit: packed.has_defuse_kit[index] == 1,
            is_scoping: packed.is_scoping[index] == 1,
            is_defusing: packed.is_defusing[index] == 1,
            is_planting: packed.is_planting[index] == 1,
            is_grabbing_hostage: packed.is_grabbing_hostage[index] == 1,
            active_weapon_name: WeaponName::new(packed.active_weapon_name[index].clone()),
            equipments: packed.equipments[index].clone(),
            grenades: packed.grenades[index].clone(),
            pistols: packed.pistols[index].clone(),
            smgs: packed.smgs[index].clone(),
            rifles: packed.rifles[index].clone(),
            heavy: packed.heavy[index].clone(),
        });
    }

    states
}

/// Decodes packed binary movement and state columns into a `PlayerTimeline`.
pub fn decode_player_positions(packed: &PackedPlayerPositions) -> PlayerTimeline {
    PlayerTimeline {
        movements: decode_movements(packed),
        states: decode_states(packed),
    }
}

/// Downsamples player movements to ~16 samples/sec while keeping boundaries around state changes and flashes.
pub fn sample_player_movements(
    movements: Vec<PlayerMovement>,
    states: &[PlayerState],
    tickrate: f64,
) -> Vec<PlayerMovement> {
    let samples_per_second = 16.0_f64;
    let sample_interval = (tickrate / samples_per_second).round().max(1.0) as i32;
    if sample_interval == 1 || movements.is_empty() {
        return movements;
    }

    let len = movements.len();
    let mut should_keep = vec![false; len];
    should_keep[0] = true;
    should_keep[len - 1] = true;
    let mut state_index = 0;

    for index in 1..len {
        let movement = &movements[index];
        let previous = &movements[index - 1];
        if movement.tick.div_euclid(sample_interval) != previous.tick.div_euclid(sample_interval) {
            should_keep[index] = true;
        }

        let mut has_state_changed = false;
        while state_index < states.len() && states[state_index].tick <= movement.tick {
            has_state_changed = has_state_changed || states[state_index].tick > previous.tick;
            state_index += 1;
        }

        let is_flashed = movement.flash_duration_remaining > previous.flash_duration_remaining;
        if has_state_changed || is_flashed {
            should_keep[index - 1] = true;
            should_keep[index] = true;
        }
    }

    movements
        .into_iter()
        .enumerate()
        .filter_map(|(idx, m)| should_keep[idx].then_some(m))
        .collect()
}

/// Builds the SQL query for `fetch_players_timelines` (`fetch-players-timelines.ts`).
pub fn build_fetch_players_timelines_query(checksum: &str, round_number: i32) -> SqlQuery {
    let mut qb = QueryBuilder::new(
        "SELECT COALESCE(steam_account_overrides.name, p.player_name) AS player_name, \
         p.player_steam_id, p.ticks, p.x, p.y, p.z, p.yaw, p.flash_duration_remaining, \
         p.is_ducking, p.is_airborne, p.state_ticks, p.is_alive, p.side, p.money, \
         p.health, p.armor, p.has_helmet, p.has_bomb, p.has_defuse_kit, p.is_scoping, \
         p.is_defusing, p.is_planting, p.is_grabbing_hostage, p.active_weapon_name, \
         p.equipments, p.grenades, p.pistols, p.smgs, p.rifles, p.heavy \
         FROM player_positions AS p",
    );
    qb.add_join("LEFT JOIN steam_account_overrides ON steam_account_overrides.steam_id = p.player_steam_id");
    qb.where_eq("p.match_checksum", checksum);
    qb.where_eq("p.round_number", round_number);
    qb.add_order_by("p.player_steam_id");
    qb.add_order_by("p.player_name");
    qb.build()
}

/// Fetches, decodes, and samples player timelines for a round.
pub fn fetch_players_timelines<E: SqlExecutor>(
    executor: &E,
    checksum: &str,
    round_number: i32,
    tickrate: f64,
) -> Result<Vec<PlayerTimeline>, DbError> {
    let query = build_fetch_players_timelines_query(checksum, round_number);
    let rows = executor.query_all(&query)?;
    rows.iter()
        .map(|row| {
            let packed = PackedPlayerPositions::from_db_row(row)?;
            let timeline = decode_player_positions(&packed);
            Ok(PlayerTimeline {
                movements: sample_player_movements(timeline.movements, &timeline.states, tickrate),
                states: timeline.states,
            })
        })
        .collect()
}
