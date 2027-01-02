use serde::{Deserialize, Serialize};

use super::binary::{decode_packed_positions, read_i32_be_slice};
use super::sql::{ParamCollector, SqlQuery};
use super::types::{DatabasePart2Error, HostageState, TimelinePosition};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/hostage-position/hostage-position-table.ts
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HostagePositionTableRow {
    pub match_checksum: String,
    pub round_number: i32,
    pub ticks: Vec<u8>,
    pub x: Vec<u8>,
    pub y: Vec<u8>,
    pub z: Vec<u8>,
    pub state_ticks: Vec<u8>,
    pub states: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PackedHostagePositions {
    pub ticks: Vec<u8>,
    pub x: Vec<u8>,
    pub y: Vec<u8>,
    pub z: Vec<u8>,
    pub state_ticks: Vec<u8>,
    pub states: Vec<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct HostageStateEntry {
    pub tick: i32,
    pub state: HostageState,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HostageTimeline {
    pub positions: Vec<TimelinePosition>,
    pub states: Vec<HostageStateEntry>,
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/hostage-position/decode-hostage-positions.ts
pub fn decode_hostage_positions(
    packed: &PackedHostagePositions,
) -> Result<HostageTimeline, DatabasePart2Error> {
    let state_ticks = read_i32_be_slice("state_ticks", &packed.state_ticks)?;
    let raw_states = read_i32_be_slice("states", &packed.states)?;
    if raw_states.len() != state_ticks.len() {
        return Err(DatabasePart2Error::PackedLengthMismatch {
            field: "states",
            expected: state_ticks.len(),
            actual: raw_states.len(),
        });
    }
    let mut hostage_states = Vec::with_capacity(state_ticks.len());
    for (tick, raw_state) in state_ticks.into_iter().zip(raw_states) {
        let state = HostageState::from_int(raw_state).unwrap_or(HostageState::Idle);
        hostage_states.push(HostageStateEntry { tick, state });
    }
    Ok(HostageTimeline {
        positions: decode_packed_positions(&packed.ticks, &packed.x, &packed.y, &packed.z)?,
        states: hostage_states,
    })
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/hostage-position/fetch-hostage-timelines.ts
pub fn build_fetch_hostage_timelines_query(checksum: &str, round_number: i32) -> SqlQuery {
    let mut p = ParamCollector::new();
    let c = p.bind(checksum);
    let r = p.bind(round_number);
    p.finish(format!(
        "SELECT \"ticks\", \"x\", \"y\", \"z\", \"state_ticks\", \"states\" FROM \"hostage_positions\" WHERE \"match_checksum\" = {c} AND \"round_number\" = {r}"
    ))
}

pub fn decode_hostage_timelines(
    rows: &[PackedHostagePositions],
) -> Result<Vec<HostageTimeline>, DatabasePart2Error> {
    rows.iter().map(decode_hostage_positions).collect()
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/hostage-position/decode-hostage-positions.test.ts
#[cfg(test)]
mod tests {
    use super::super::binary::{pack_float32, pack_int32};
    use super::*;

    #[test]
    fn decodes_positions_and_states() {
        let packed = PackedHostagePositions {
            ticks: pack_int32(&[66, 3596, 3597]),
            x: pack_float32(&[1357.5, 1357.5, 1360.0]),
            y: pack_float32(&[-585.0, -585.0, -580.25]),
            z: pack_float32(&[-159.875, -159.875, -159.875]),
            state_ticks: pack_int32(&[66, 3590]),
            states: pack_int32(&[HostageState::Idle.as_i32(), HostageState::BeingUntied.as_i32()]),
        };
        let timeline = decode_hostage_positions(&packed).unwrap();
        assert_eq!(
            timeline,
            HostageTimeline {
                positions: vec![
                    TimelinePosition { tick: 66, x: 1357.5, y: -585.0, z: -159.875 },
                    TimelinePosition { tick: 3596, x: 1357.5, y: -585.0, z: -159.875 },
                    TimelinePosition { tick: 3597, x: 1360.0, y: -580.25, z: -159.875 },
                ],
                states: vec![
                    HostageStateEntry { tick: 66, state: HostageState::Idle },
                    HostageStateEntry { tick: 3590, state: HostageState::BeingUntied },
                ],
            }
        );
    }

    #[test]
    fn fetch_hostage_timelines_query() {
        let q = build_fetch_hostage_timelines_query("chk", 1);
        assert_eq!(
            q.sql,
            "SELECT \"ticks\", \"x\", \"y\", \"z\", \"state_ticks\", \"states\" FROM \"hostage_positions\" WHERE \"match_checksum\" = $1 AND \"round_number\" = $2"
        );
    }
}
