// Pure-Rust Protobuf wire codec for Counter-Strike demo headers (`CDemoFileHeader`)
// and Valve GC match info messages (`CMsgGCCStrike15_v2_MatchList`,
// `CDataGCCStrike15_v2_MatchInfo`, `WatchableMatchInfo`,
// `CMsgGCCStrike15_v2_MatchmakingServerRoundStats`,
// `CMsgGCCStrike15_v2_MatchmakingGC2ServerReserve`, `TournamentTeam`).

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum ProtobufError {
    #[error("unexpected end of protobuf buffer")]
    UnexpectedEof,
    #[error("varint overflow")]
    VarintOverflow,
    #[error("unsupported wire type {0}")]
    UnsupportedWireType(u8),
    #[error("invalid field tag {0}")]
    InvalidTag(u64),
    #[error("invalid utf-8 in protobuf string field")]
    InvalidUtf8,
}

#[derive(Debug, Clone)]
pub struct ProtoReader<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> ProtoReader<'a> {
    pub fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }

    pub fn is_eof(&self) -> bool {
        self.pos >= self.buf.len()
    }

    pub fn read_varint(&mut self) -> Result<u64, ProtobufError> {
        let mut res: u64 = 0;
        let mut shift: u32 = 0;
        for _ in 0..10 {
            if self.pos >= self.buf.len() {
                return Err(ProtobufError::UnexpectedEof);
            }
            let b = self.buf[self.pos];
            self.pos += 1;
            res |= ((b & 0x7f) as u64).checked_shl(shift).ok_or(ProtobufError::VarintOverflow)?;
            if (b & 0x80) == 0 {
                return Ok(res);
            }
            shift += 7;
        }
        Err(ProtobufError::VarintOverflow)
    }

    pub fn read_tag(&mut self) -> Result<Option<(u32, u8)>, ProtobufError> {
        if self.is_eof() {
            return Ok(None);
        }
        let tag = self.read_varint()?;
        let field_number = (tag >> 3) as u32;
        let wire_type = (tag & 0x07) as u8;
        if field_number == 0 {
            return Err(ProtobufError::InvalidTag(tag));
        }
        Ok(Some((field_number, wire_type)))
    }

    pub fn read_bytes(&mut self) -> Result<&'a [u8], ProtobufError> {
        let len = self.read_varint()? as usize;
        if self.pos + len > self.buf.len() {
            return Err(ProtobufError::UnexpectedEof);
        }
        let slice = &self.buf[self.pos..self.pos + len];
        self.pos += len;
        Ok(slice)
    }

    pub fn read_string_lossy(&mut self) -> Result<String, ProtobufError> {
        let bytes = self.read_bytes()?;
        Ok(String::from_utf8_lossy(bytes).into_owned())
    }

    pub fn read_packed_or_single_i32(
        &mut self,
        wire_type: u8,
        target: &mut Vec<i32>,
    ) -> Result<(), ProtobufError> {
        match wire_type {
            0 => {
                target.push(self.read_varint()? as i32);
                Ok(())
            }
            2 => {
                let bytes = self.read_bytes()?;
                let mut sub = ProtoReader::new(bytes);
                while !sub.is_eof() {
                    target.push(sub.read_varint()? as i32);
                }
                Ok(())
            }
            other => Err(ProtobufError::UnsupportedWireType(other)),
        }
    }

    pub fn read_packed_or_single_u32(
        &mut self,
        wire_type: u8,
        target: &mut Vec<u32>,
    ) -> Result<(), ProtobufError> {
        match wire_type {
            0 => {
                target.push(self.read_varint()? as u32);
                Ok(())
            }
            2 => {
                let bytes = self.read_bytes()?;
                let mut sub = ProtoReader::new(bytes);
                while !sub.is_eof() {
                    target.push(sub.read_varint()? as u32);
                }
                Ok(())
            }
            other => Err(ProtobufError::UnsupportedWireType(other)),
        }
    }

    pub fn skip_field(&mut self, wire_type: u8) -> Result<(), ProtobufError> {
        match wire_type {
            0 => {
                let _ = self.read_varint()?;
                Ok(())
            }
            1 => {
                if self.pos + 8 > self.buf.len() {
                    return Err(ProtobufError::UnexpectedEof);
                }
                self.pos += 8;
                Ok(())
            }
            2 => {
                let _ = self.read_bytes()?;
                Ok(())
            }
            5 => {
                if self.pos + 4 > self.buf.len() {
                    return Err(ProtobufError::UnexpectedEof);
                }
                self.pos += 4;
                Ok(())
            }
            other => Err(ProtobufError::UnsupportedWireType(other)),
        }
    }
}

/// Helper protobuf wire encoder for constructing fixtures and re-encoding messages.
#[derive(Debug, Default, Clone)]
pub struct ProtoWriter {
    pub buf: Vec<u8>,
}

impl ProtoWriter {
    pub fn new() -> Self {
        Self { buf: Vec::new() }
    }

    pub fn write_varint(&mut self, mut val: u64) {
        loop {
            let mut byte = (val & 0x7f) as u8;
            val >>= 7;
            if val != 0 {
                byte |= 0x80;
            }
            self.buf.push(byte);
            if val == 0 {
                break;
            }
        }
    }

    pub fn write_tag(&mut self, field_number: u32, wire_type: u8) {
        self.write_varint(((field_number as u64) << 3) | (wire_type as u64));
    }

    pub fn write_uint64_field(&mut self, field_number: u32, val: u64) {
        self.write_tag(field_number, 0);
        self.write_varint(val);
    }

    pub fn write_int32_field(&mut self, field_number: u32, val: i32) {
        self.write_tag(field_number, 0);
        self.write_varint(val as i64 as u64);
    }

    pub fn write_uint32_field(&mut self, field_number: u32, val: u32) {
        self.write_tag(field_number, 0);
        self.write_varint(val as u64);
    }

    pub fn write_bool_field(&mut self, field_number: u32, val: bool) {
        self.write_tag(field_number, 0);
        self.write_varint(u64::from(val));
    }

    pub fn write_bytes_field(&mut self, field_number: u32, data: &[u8]) {
        self.write_tag(field_number, 2);
        self.write_varint(data.len() as u64);
        self.buf.extend_from_slice(data);
    }

    pub fn write_string_field(&mut self, field_number: u32, s: &str) {
        self.write_bytes_field(field_number, s.as_bytes());
    }
}

/// Source 2 `CDemoFileHeader` (`demo.proto`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CDemoFileHeader {
    pub demo_file_stamp: String,          // field 1
    pub patch_version: i32,               // field 2
    pub server_name: String,              // field 3
    pub client_name: String,              // field 4
    pub map_name: String,                 // field 5
    pub game_directory: String,           // field 6
    pub fullpackets_version: i32,         // field 7
    pub allow_clientside_entities: bool,  // field 8
    pub allow_clientside_particles: bool, // field 9
    pub addons: String,                   // field 10
    pub demo_version_name: String,        // field 11
    pub demo_version_guid: String,        // field 12
    pub build_num: i32,                   // field 13
    pub game: String,                     // field 14
    pub server_start_tick: i32,           // field 15
}

impl CDemoFileHeader {
    pub fn decode(bytes: &[u8]) -> Result<Self, ProtobufError> {
        let mut r = ProtoReader::new(bytes);
        let mut msg = Self::default();
        while let Some((field, wire)) = r.read_tag()? {
            match (field, wire) {
                (1, 2) => msg.demo_file_stamp = r.read_string_lossy()?,
                (2, 0) => msg.patch_version = r.read_varint()? as i32,
                (3, 2) => msg.server_name = r.read_string_lossy()?,
                (4, 2) => msg.client_name = r.read_string_lossy()?,
                (5, 2) => msg.map_name = r.read_string_lossy()?,
                (6, 2) => msg.game_directory = r.read_string_lossy()?,
                (7, 0) => msg.fullpackets_version = r.read_varint()? as i32,
                (8, 0) => msg.allow_clientside_entities = r.read_varint()? != 0,
                (9, 0) => msg.allow_clientside_particles = r.read_varint()? != 0,
                (10, 2) => msg.addons = r.read_string_lossy()?,
                (11, 2) => msg.demo_version_name = r.read_string_lossy()?,
                (12, 2) => msg.demo_version_guid = r.read_string_lossy()?,
                (13, 0) => msg.build_num = r.read_varint()? as i32,
                (14, 2) => msg.game = r.read_string_lossy()?,
                (15, 0) => msg.server_start_tick = r.read_varint()? as i32,
                (_, w) => r.skip_field(w)?,
            }
        }
        Ok(msg)
    }

    pub fn encode(&self) -> Vec<u8> {
        let mut w = ProtoWriter::new();
        if !self.demo_file_stamp.is_empty() {
            w.write_string_field(1, &self.demo_file_stamp);
        }
        if self.patch_version != 0 {
            w.write_int32_field(2, self.patch_version);
        }
        if !self.server_name.is_empty() {
            w.write_string_field(3, &self.server_name);
        }
        if !self.client_name.is_empty() {
            w.write_string_field(4, &self.client_name);
        }
        if !self.map_name.is_empty() {
            w.write_string_field(5, &self.map_name);
        }
        if !self.game_directory.is_empty() {
            w.write_string_field(6, &self.game_directory);
        }
        if self.fullpackets_version != 0 {
            w.write_int32_field(7, self.fullpackets_version);
        }
        if self.allow_clientside_entities {
            w.write_bool_field(8, true);
        }
        if self.allow_clientside_particles {
            w.write_bool_field(9, true);
        }
        if !self.addons.is_empty() {
            w.write_string_field(10, &self.addons);
        }
        if !self.demo_version_name.is_empty() {
            w.write_string_field(11, &self.demo_version_name);
        }
        if !self.demo_version_guid.is_empty() {
            w.write_string_field(12, &self.demo_version_guid);
        }
        if self.build_num != 0 {
            w.write_int32_field(13, self.build_num);
        }
        if !self.game.is_empty() {
            w.write_string_field(14, &self.game);
        }
        if self.server_start_tick != 0 {
            w.write_int32_field(15, self.server_start_tick);
        }
        w.buf
    }
}

/// `TournamentTeam` (`cstrike15_gcmessages.proto`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TournamentTeam {
    pub team_id: i32,      // field 1
    pub team_tag: String,  // field 2
    pub team_flag: String, // field 3
    pub team_name: String, // field 4
}

impl TournamentTeam {
    pub fn decode(bytes: &[u8]) -> Result<Self, ProtobufError> {
        let mut r = ProtoReader::new(bytes);
        let mut msg = Self::default();
        while let Some((field, wire)) = r.read_tag()? {
            match (field, wire) {
                (1, 0) => msg.team_id = r.read_varint()? as i32,
                (2, 2) => msg.team_tag = r.read_string_lossy()?,
                (3, 2) => msg.team_flag = r.read_string_lossy()?,
                (4, 2) => msg.team_name = r.read_string_lossy()?,
                (_, w) => r.skip_field(w)?,
            }
        }
        Ok(msg)
    }

    pub fn encode(&self) -> Vec<u8> {
        let mut w = ProtoWriter::new();
        if self.team_id != 0 {
            w.write_int32_field(1, self.team_id);
        }
        if !self.team_tag.is_empty() {
            w.write_string_field(2, &self.team_tag);
        }
        if !self.team_flag.is_empty() {
            w.write_string_field(3, &self.team_flag);
        }
        if !self.team_name.is_empty() {
            w.write_string_field(4, &self.team_name);
        }
        w.buf
    }
}

/// `WatchableMatchInfo` (`cstrike15_gcmessages.proto`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct WatchableMatchInfo {
    pub server_ip: u32,         // field 1
    pub tv_port: u32,           // field 2
    pub tv_spectators: u32,     // field 3
    pub tv_time: u32,           // field 4
    pub game_type: u32,         // field 8
    pub game_mapgroup: String,  // field 9
    pub game_map: String,       // field 10
    pub server_id: u64,         // field 11
    pub match_id: u64,          // field 12
    pub reservation_id: u64,    // field 13
}

impl WatchableMatchInfo {
    pub fn decode(bytes: &[u8]) -> Result<Self, ProtobufError> {
        let mut r = ProtoReader::new(bytes);
        let mut msg = Self::default();
        while let Some((field, wire)) = r.read_tag()? {
            match (field, wire) {
                (1, 0) => msg.server_ip = r.read_varint()? as u32,
                (2, 0) => msg.tv_port = r.read_varint()? as u32,
                (3, 0) => msg.tv_spectators = r.read_varint()? as u32,
                (4, 0) => msg.tv_time = r.read_varint()? as u32,
                (8, 0) => msg.game_type = r.read_varint()? as u32,
                (9, 2) => msg.game_mapgroup = r.read_string_lossy()?,
                (10, 2) => msg.game_map = r.read_string_lossy()?,
                (11, 0) => msg.server_id = r.read_varint()?,
                (12, 0) => msg.match_id = r.read_varint()?,
                (13, 0) => msg.reservation_id = r.read_varint()?,
                (_, w) => r.skip_field(w)?,
            }
        }
        Ok(msg)
    }

    pub fn encode(&self) -> Vec<u8> {
        let mut w = ProtoWriter::new();
        if self.server_ip != 0 {
            w.write_uint32_field(1, self.server_ip);
        }
        if self.tv_port != 0 {
            w.write_uint32_field(2, self.tv_port);
        }
        if self.tv_spectators != 0 {
            w.write_uint32_field(3, self.tv_spectators);
        }
        if self.tv_time != 0 {
            w.write_uint32_field(4, self.tv_time);
        }
        if self.game_type != 0 {
            w.write_uint32_field(8, self.game_type);
        }
        if !self.game_mapgroup.is_empty() {
            w.write_string_field(9, &self.game_mapgroup);
        }
        if !self.game_map.is_empty() {
            w.write_string_field(10, &self.game_map);
        }
        if self.server_id != 0 {
            w.write_uint64_field(11, self.server_id);
        }
        if self.match_id != 0 {
            w.write_uint64_field(12, self.match_id);
        }
        if self.reservation_id != 0 {
            w.write_uint64_field(13, self.reservation_id);
        }
        w.buf
    }
}

/// `CMsgGCCStrike15_v2_MatchmakingGC2ServerReserve` (`cstrike15_gcmessages.proto`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MatchmakingGc2ServerReserve {
    pub account_ids: Vec<u32>,                // field 1
    pub game_type: u32,                       // field 2
    pub match_id: u64,                        // field 3
    pub server_version: u32,                  // field 4
    pub tournament_teams: Vec<TournamentTeam>, // field 12
}

impl MatchmakingGc2ServerReserve {
    pub fn decode(bytes: &[u8]) -> Result<Self, ProtobufError> {
        let mut r = ProtoReader::new(bytes);
        let mut msg = Self::default();
        while let Some((field, wire)) = r.read_tag()? {
            match (field, wire) {
                (1, w) => r.read_packed_or_single_u32(w, &mut msg.account_ids)?,
                (2, 0) => msg.game_type = r.read_varint()? as u32,
                (3, 0) => msg.match_id = r.read_varint()?,
                (4, 0) => msg.server_version = r.read_varint()? as u32,
                (12, 2) => {
                    let sub = r.read_bytes()?;
                    msg.tournament_teams.push(TournamentTeam::decode(sub)?);
                }
                (_, w) => r.skip_field(w)?,
            }
        }
        Ok(msg)
    }

    pub fn encode(&self) -> Vec<u8> {
        let mut w = ProtoWriter::new();
        for &id in &self.account_ids {
            w.write_uint32_field(1, id);
        }
        if self.game_type != 0 {
            w.write_uint32_field(2, self.game_type);
        }
        if self.match_id != 0 {
            w.write_uint64_field(3, self.match_id);
        }
        if self.server_version != 0 {
            w.write_uint32_field(4, self.server_version);
        }
        for team in &self.tournament_teams {
            w.write_bytes_field(12, &team.encode());
        }
        w.buf
    }
}

/// `CMsgGCCStrike15_v2_MatchmakingServerRoundStats` (`cstrike15_gcmessages.proto`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MatchmakingServerRoundStats {
    pub reservationid: u64,                                    // field 1
    pub reservation: Option<MatchmakingGc2ServerReserve>,      // field 2
    pub map: String,                                           // field 3 (demo URL in Valve matches)
    pub round: i32,                                            // field 4
    pub kills: Vec<i32>,                                       // field 5
    pub assists: Vec<i32>,                                     // field 6
    pub deaths: Vec<i32>,                                      // field 7
    pub scores: Vec<i32>,                                      // field 8
    pub pings: Vec<i32>,                                       // field 9
    pub round_result: i32,                                     // field 10
    pub match_result: Option<i32>,                             // field 11
    pub team_scores: Vec<i32>,                                 // field 12
    pub reservation_stage: i32,                                // field 14
    pub match_duration: i32,                                   // field 15
    pub enemy_kills: Vec<i32>,                                 // field 16
    pub enemy_headshots: Vec<i32>,                             // field 17
    pub mvps: Vec<i32>,                                        // field 21
    pub b_switched_teams: bool,                                // field 27
    pub max_rounds: u32,                                       // field 31
    pub map_id: i32,                                           // field 32
}

impl MatchmakingServerRoundStats {
    pub fn decode(bytes: &[u8]) -> Result<Self, ProtobufError> {
        let mut r = ProtoReader::new(bytes);
        let mut msg = Self::default();
        while let Some((field, wire)) = r.read_tag()? {
            match (field, wire) {
                (1, 0) => msg.reservationid = r.read_varint()?,
                (2, 2) => {
                    let sub = r.read_bytes()?;
                    msg.reservation = Some(MatchmakingGc2ServerReserve::decode(sub)?);
                }
                (3, 2) => msg.map = r.read_string_lossy()?,
                (4, 0) => msg.round = r.read_varint()? as i32,
                (5, w) => r.read_packed_or_single_i32(w, &mut msg.kills)?,
                (6, w) => r.read_packed_or_single_i32(w, &mut msg.assists)?,
                (7, w) => r.read_packed_or_single_i32(w, &mut msg.deaths)?,
                (8, w) => r.read_packed_or_single_i32(w, &mut msg.scores)?,
                (9, w) => r.read_packed_or_single_i32(w, &mut msg.pings)?,
                (10, 0) => msg.round_result = r.read_varint()? as i32,
                (11, 0) => msg.match_result = Some(r.read_varint()? as i32),
                (12, w) => r.read_packed_or_single_i32(w, &mut msg.team_scores)?,
                (14, 0) => msg.reservation_stage = r.read_varint()? as i32,
                (15, 0) => msg.match_duration = r.read_varint()? as i32,
                (16, w) => r.read_packed_or_single_i32(w, &mut msg.enemy_kills)?,
                (17, w) => r.read_packed_or_single_i32(w, &mut msg.enemy_headshots)?,
                (21, w) => r.read_packed_or_single_i32(w, &mut msg.mvps)?,
                (27, 0) => msg.b_switched_teams = r.read_varint()? != 0,
                (31, 0) => msg.max_rounds = r.read_varint()? as u32,
                (32, 0) => msg.map_id = r.read_varint()? as i32,
                (_, w) => r.skip_field(w)?,
            }
        }
        Ok(msg)
    }

    pub fn encode(&self) -> Vec<u8> {
        let mut w = ProtoWriter::new();
        if self.reservationid != 0 {
            w.write_uint64_field(1, self.reservationid);
        }
        if let Some(ref res) = self.reservation {
            w.write_bytes_field(2, &res.encode());
        }
        if !self.map.is_empty() {
            w.write_string_field(3, &self.map);
        }
        if self.round != 0 {
            w.write_int32_field(4, self.round);
        }
        for &v in &self.kills {
            w.write_int32_field(5, v);
        }
        for &v in &self.assists {
            w.write_int32_field(6, v);
        }
        for &v in &self.deaths {
            w.write_int32_field(7, v);
        }
        for &v in &self.scores {
            w.write_int32_field(8, v);
        }
        for &v in &self.pings {
            w.write_int32_field(9, v);
        }
        if self.round_result != 0 {
            w.write_int32_field(10, self.round_result);
        }
        if let Some(mr) = self.match_result {
            w.write_int32_field(11, mr);
        }
        for &v in &self.team_scores {
            w.write_int32_field(12, v);
        }
        if self.reservation_stage != 0 {
            w.write_int32_field(14, self.reservation_stage);
        }
        if self.match_duration != 0 {
            w.write_int32_field(15, self.match_duration);
        }
        for &v in &self.enemy_kills {
            w.write_int32_field(16, v);
        }
        for &v in &self.enemy_headshots {
            w.write_int32_field(17, v);
        }
        for &v in &self.mvps {
            w.write_int32_field(21, v);
        }
        if self.b_switched_teams {
            w.write_bool_field(27, true);
        }
        if self.max_rounds != 0 {
            w.write_uint32_field(31, self.max_rounds);
        }
        if self.map_id != 0 {
            w.write_int32_field(32, self.map_id);
        }
        w.buf
    }
}

/// `CDataGCCStrike15_v2_MatchInfo` (`cstrike15_gcmessages.proto`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MatchInfoProtobuf {
    pub matchid: u64,                                              // field 1
    pub matchtime: u32,                                            // field 2
    pub watchablematchinfo: Option<WatchableMatchInfo>,            // field 3
    pub roundstats_legacy: Option<MatchmakingServerRoundStats>,    // field 4
    pub roundstatsall: Vec<MatchmakingServerRoundStats>,           // field 5
}

impl MatchInfoProtobuf {
    pub fn decode(bytes: &[u8]) -> Result<Self, ProtobufError> {
        let mut r = ProtoReader::new(bytes);
        let mut msg = Self::default();
        while let Some((field, wire)) = r.read_tag()? {
            match (field, wire) {
                (1, 0) => msg.matchid = r.read_varint()?,
                (2, 0) => msg.matchtime = r.read_varint()? as u32,
                (3, 2) => {
                    let sub = r.read_bytes()?;
                    msg.watchablematchinfo = Some(WatchableMatchInfo::decode(sub)?);
                }
                (4, 2) => {
                    let sub = r.read_bytes()?;
                    msg.roundstats_legacy = Some(MatchmakingServerRoundStats::decode(sub)?);
                }
                (5, 2) => {
                    let sub = r.read_bytes()?;
                    msg.roundstatsall.push(MatchmakingServerRoundStats::decode(sub)?);
                }
                (_, w) => r.skip_field(w)?,
            }
        }
        Ok(msg)
    }

    pub fn encode(&self) -> Vec<u8> {
        let mut w = ProtoWriter::new();
        if self.matchid != 0 {
            w.write_uint64_field(1, self.matchid);
        }
        if self.matchtime != 0 {
            w.write_uint32_field(2, self.matchtime);
        }
        if let Some(ref watch) = self.watchablematchinfo {
            w.write_bytes_field(3, &watch.encode());
        }
        if let Some(ref legacy) = self.roundstats_legacy {
            w.write_bytes_field(4, &legacy.encode());
        }
        for round in &self.roundstatsall {
            w.write_bytes_field(5, &round.encode());
        }
        w.buf
    }
}

/// `CMsgGCCStrike15_v2_MatchList` (`cstrike15_gcmessages.proto`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MatchListProtobuf {
    pub msgrequestid: u32,               // field 1
    pub accountid: u32,                  // field 2
    pub servertime: u32,                 // field 3
    pub matches: Vec<MatchInfoProtobuf>, // field 4
}

impl MatchListProtobuf {
    pub fn decode(bytes: &[u8]) -> Result<Self, ProtobufError> {
        let mut r = ProtoReader::new(bytes);
        let mut msg = Self::default();
        while let Some((field, wire)) = r.read_tag()? {
            match (field, wire) {
                (1, 0) => msg.msgrequestid = r.read_varint()? as u32,
                (2, 0) => msg.accountid = r.read_varint()? as u32,
                (3, 0) => msg.servertime = r.read_varint()? as u32,
                (4, 2) => {
                    let sub = r.read_bytes()?;
                    msg.matches.push(MatchInfoProtobuf::decode(sub)?);
                }
                (_, w) => r.skip_field(w)?,
            }
        }
        Ok(msg)
    }

    pub fn encode(&self) -> Vec<u8> {
        let mut w = ProtoWriter::new();
        if self.msgrequestid != 0 {
            w.write_uint32_field(1, self.msgrequestid);
        }
        if self.accountid != 0 {
            w.write_uint32_field(2, self.accountid);
        }
        if self.servertime != 0 {
            w.write_uint32_field(3, self.servertime);
        }
        for m in &self.matches {
            w.write_bytes_field(4, &m.encode());
        }
        w.buf
    }
}
