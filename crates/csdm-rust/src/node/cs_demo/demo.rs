// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/demo/analyze-demo.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/demo/create-decompress-stream.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/demo/delete-demos.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/demo/demo-archive-extraction.test.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/demo/demo-archive-extraction.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/demo/errors/invalid-demo-header.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/demo/find-demos-in-folders.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/demo/get-demo-audio-file-path.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/demo/get-demo-checksum-from-demo-path.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/demo/get-demo-checksum-from-file-stats.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/demo/get-demo-from-file-path.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/demo/get-demo-header.test.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/demo/get-demo-header.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/demo/get-demo-info-file-path.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/demo/get-demos-file-paths-to-load.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/demo/load-demo-by-path.ts

use crate::node::cs_demo::crypto_hash::crc64_ecma_hex;
use crate::node::cs_demo::demo_analyzer::{
    run_demo_analyzer, DemoAnalyzerError, DemoAnalyzerOptions,
};
use crate::node::cs_demo::protobuf::{CDemoFileHeader, MatchInfoProtobuf};
use crate::node::cs_demo::types::{
    file_stem_string, unix_timestamp_to_iso8601, windows_to_unix_path_separator, ArchiveFormat,
    Demo, DemoSource, DemoType, ErrorCode, FolderConfig, Game, SingleStreamArchiveFormat,
    SUPPORTED_AUDIO_EXTENSIONS,
};
use crate::node::cs_demo::valve_match::get_valve_match_from_match_info_protobuf_message;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;
use thiserror::Error;

/// Error returned when a `.dem` file header cannot be parsed (`errors/invalid-demo-header.ts`).
#[derive(Debug, Error)]
pub enum DemoError {
    #[error("Invalid demo header: {reason}")]
    InvalidDemoHeader { reason: String },

    #[error("Demo not found")]
    DemoNotFound,

    #[error("Unsupported archive format {0}")]
    UnsupportedArchiveFormat(String),

    #[error("Archive extraction failed: {0}")]
    ArchiveExtraction(String),

    #[error("Analyzer error: {0}")]
    Analyzer(#[from] DemoAnalyzerError),

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}

impl DemoError {
    pub const fn error_code(&self) -> ErrorCode {
        match self {
            Self::InvalidDemoHeader { .. } => ErrorCode::InvalidDemoHeader,
            Self::DemoNotFound => ErrorCode::DemoNotFound,
            Self::Analyzer(e) => e.error_code(),
            Self::UnsupportedArchiveFormat(_) | Self::ArchiveExtraction(_) | Self::Io(_) => {
                ErrorCode::UnknownError
            }
        }
    }
}

/// Source 1 (`HL2DEMO`) header parsed from the first 1072 bytes of a CS:GO `.dem` file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DemoHeaderSource1 {
    pub filestamp: String, // "HL2DEMO"
    pub server_name: String,
    pub client_name: String,
    pub map_name: String,
    pub network_protocol: u32,
    pub playback_time: f32,
    pub playback_ticks: u32,
    pub playback_frames: u32,
    pub signon_length: u32,
}

/// Source 2 (`PBDEMS2`) header parsed from the initial `DEM_FileHeader` protobuf packet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DemoHeaderSource2 {
    pub filestamp: String, // "PBDEMS2"
    pub server_name: String,
    pub client_name: String,
    pub map_name: String,
    pub network_protocol: u32,
    pub build_number: u32,
    pub demo_version_guid: String,
    pub demo_version_name: String,
    pub game: String,
}

/// Unified CS:GO / CS2 demo header (`get-demo-header.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DemoHeader {
    Source1(DemoHeaderSource1),
    Source2(DemoHeaderSource2),
}

impl DemoHeader {
    pub fn filestamp(&self) -> &str {
        match self {
            Self::Source1(h) => &h.filestamp,
            Self::Source2(h) => &h.filestamp,
        }
    }

    pub fn server_name(&self) -> &str {
        match self {
            Self::Source1(h) => &h.server_name,
            Self::Source2(h) => &h.server_name,
        }
    }

    pub fn client_name(&self) -> &str {
        match self {
            Self::Source1(h) => &h.client_name,
            Self::Source2(h) => &h.client_name,
        }
    }

    pub fn map_name(&self) -> &str {
        match self {
            Self::Source1(h) => &h.map_name,
            Self::Source2(h) => &h.map_name,
        }
    }

    pub fn network_protocol(&self) -> u32 {
        match self {
            Self::Source1(h) => h.network_protocol,
            Self::Source2(h) => h.network_protocol,
        }
    }

    pub fn is_source1(&self) -> bool {
        matches!(self, Self::Source1(_))
    }
}

fn remove_null_bytes(value: &str) -> String {
    value.replace('\0', "")
}

fn remove_unicode_replacement_chars(value: &str) -> String {
    value.replace('\u{FFFD}', "")
}

fn read_varint32_from_slice(buf: &[u8], pos: &mut usize) -> Result<u32, DemoError> {
    let mut res: u32 = 0;
    for count in 0..5u32 {
        if *pos >= buf.len() {
            return Err(DemoError::InvalidDemoHeader {
                reason: "Unexpected EOF reading Source 2 varint32".to_string(),
            });
        }
        let b = buf[*pos];
        *pos += 1;
        res |= ((b & 0x7f) as u32) << (7 * count);
        if (b & 0x80) == 0 {
            return Ok(res);
        }
    }
    Ok(res)
}

fn read_source1_demo_header(buffer: &[u8]) -> Result<DemoHeader, DemoError> {
    if buffer.len() < 1072 {
        return Err(DemoError::InvalidDemoHeader {
            reason: format!("Source 1 header too short ({} bytes, need 1072)", buffer.len()),
        });
    }
    let network_protocol = u32::from_le_bytes(buffer[12..16].try_into().unwrap());
    let server_name = remove_null_bytes(&String::from_utf8_lossy(&buffer[16..276]));
    let client_name = remove_null_bytes(&String::from_utf8_lossy(&buffer[276..536]));
    let map_name = remove_null_bytes(&String::from_utf8_lossy(&buffer[536..796]));
    let playback_time = f32::from_le_bytes(buffer[1056..1060].try_into().unwrap());
    let playback_ticks = u32::from_le_bytes(buffer[1060..1064].try_into().unwrap());
    let playback_frames = u32::from_le_bytes(buffer[1064..1068].try_into().unwrap());
    let signon_length = u32::from_le_bytes(buffer[1068..1072].try_into().unwrap());

    Ok(DemoHeader::Source1(DemoHeaderSource1 {
        filestamp: "HL2DEMO".to_string(),
        network_protocol,
        server_name,
        client_name,
        map_name,
        playback_time,
        playback_ticks,
        playback_frames,
        signon_length,
    }))
}

fn read_source2_demo_header(buffer: &[u8]) -> Result<DemoHeader, DemoError> {
    // Skip 16 bytes (128 bits): 8-byte filestamp + 8 bytes of metadata/length.
    if buffer.len() < 17 {
        return Err(DemoError::InvalidDemoHeader {
            reason: "Source 2 demo buffer too short".to_string(),
        });
    }
    let mut pos = 16usize;
    let msg_type = read_varint32_from_slice(buffer, &mut pos)?;
    // First proto message must be EDemoCommands.DEM_FileHeader (= 1)
    if msg_type != 1 {
        return Err(DemoError::InvalidDemoHeader {
            reason: "Unexpected first proto message type".to_string(),
        });
    }

    let _tick = read_varint32_from_slice(buffer, &mut pos)?;
    let size = read_varint32_from_slice(buffer, &mut pos)? as usize;
    if pos + size > buffer.len() {
        return Err(DemoError::InvalidDemoHeader {
            reason: format!(
                "CDemoFileHeader length {size} exceeds available buffer ({} bytes)",
                buffer.len().saturating_sub(pos)
            ),
        });
    }

    let msg = CDemoFileHeader::decode(&buffer[pos..pos + size]).map_err(|e| {
        DemoError::InvalidDemoHeader {
            reason: format!("Failed to decode CDemoFileHeader protobuf: {e}"),
        }
    })?;

    if msg.patch_version == 0
        || msg.server_name.is_empty()
        || msg.client_name.is_empty()
        || msg.map_name.is_empty()
        || msg.build_num == 0
        || msg.demo_version_guid.is_empty()
        || msg.demo_version_name.is_empty()
    {
        return Err(DemoError::InvalidDemoHeader {
            reason: "Missing required protobuf fields".to_string(),
        });
    }

    Ok(DemoHeader::Source2(DemoHeaderSource2 {
        filestamp: "PBDEMS2".to_string(),
        network_protocol: msg.patch_version as u32,
        server_name: remove_unicode_replacement_chars(&msg.server_name),
        client_name: remove_unicode_replacement_chars(&msg.client_name),
        map_name: msg.map_name,
        build_number: msg.build_num as u32,
        demo_version_guid: msg.demo_version_guid,
        demo_version_name: msg.demo_version_name,
        game: msg.game,
    }))
}

/// Parses a Source 1 (`HL2DEMO`) or Source 2 (`PBDEMS2`) demo header directly from a byte slice.
pub fn parse_demo_header_bytes(buffer: &[u8]) -> Result<DemoHeader, DemoError> {
    if buffer.len() < 8 {
        return Err(DemoError::InvalidDemoHeader {
            reason: "Demo file shorter than 8-byte filestamp".to_string(),
        });
    }
    let filestamp = remove_null_bytes(&String::from_utf8_lossy(&buffer[0..8]));
    if filestamp == "HL2DEMO" {
        return read_source1_demo_header(buffer);
    }
    if filestamp == "PBDEMS2" {
        return read_source2_demo_header(buffer);
    }
    Err(DemoError::InvalidDemoHeader {
        reason: format!("Invalid filestamp {filestamp}"),
    })
}

/// Reads up to 4096 bytes of a `.dem` file and extracts its [`DemoHeader`] (`get-demo-header.ts`).
pub fn get_demo_header(demo_file_path: &Path) -> Result<DemoHeader, DemoError> {
    let mut file = File::open(demo_file_path)?;
    let mut buffer = vec![0u8; 4096];
    let n = file.read(&mut buffer)?;
    // Pad to 4096 when reading small Source 1 fixtures if >= 1072, or pass full read buffer.
    parse_demo_header_bytes(&buffer[..n])
}

/// Computes the CRC64-ECMA hex checksum of a demo from its parsed header and file size in bytes
/// (`get-demo-checksum-from-file-stats.ts`).
pub fn get_demo_checksum_from_file_stats(header: &DemoHeader, file_size_bytes: u64) -> String {
    let data = match header {
        DemoHeader::Source1(h) => format!(
            "{}{}{}{}{}{}{}{}",
            h.map_name,
            h.server_name,
            h.client_name,
            h.playback_frames,
            h.playback_ticks,
            h.network_protocol,
            h.signon_length,
            file_size_bytes
        ),
        DemoHeader::Source2(h) => format!(
            "{}{}{}{}{}{}{}{}",
            h.map_name,
            h.server_name,
            h.client_name,
            h.network_protocol,
            h.build_number,
            h.demo_version_guid,
            h.demo_version_name,
            file_size_bytes
        ),
    };
    crc64_ecma_hex(&data)
}

/// Reads header + file size from disk and returns the demo checksum (`get-demo-checksum-from-demo-path.ts`).
pub fn get_demo_checksum_from_demo_path(demo_file_path: &Path) -> Result<String, DemoError> {
    let header = get_demo_header(demo_file_path)?;
    let stats = fs::metadata(demo_file_path)?;
    Ok(get_demo_checksum_from_file_stats(&header, stats.len()))
}

/// Returns `<demoPath>.info` (`get-demo-info-file-path.ts`).
pub fn get_demo_info_file_path(demo_path: &str) -> String {
    format!("{demo_path}.info")
}

/// Looks for a sibling audio file (`mp3`, `wav`, `flac`, `aac`, `m4a`, `ogg`) next to `demo_path`
/// (`get-demo-audio-file-path.ts`).
pub fn get_demo_audio_file_path(demo_path: &Path) -> Option<PathBuf> {
    let parent = demo_path.parent().unwrap_or_else(|| Path::new(""));
    let stem = demo_path.file_stem()?.to_string_lossy();
    for ext in SUPPORTED_AUDIO_EXTENSIONS {
        let candidate = parent.join(format!("{stem}.{ext}"));
        if candidate.exists() {
            return Some(candidate);
        }
    }
    None
}

fn is_ipv4_with_optional_port(s: &str) -> bool {
    let (ip_part, port_part) = match s.split_once(':') {
        Some((ip, port)) => (ip, Some(port)),
        None => (s, None),
    };
    let octets: Vec<&str> = ip_part.split('.').collect();
    if octets.len() != 4 {
        return false;
    }
    let ip_ok = octets
        .iter()
        .enumerate()
        .all(|(idx, o)| {
            !o.is_empty()
                && o.bytes().all(|b| b.is_ascii_digit())
                && (idx == 3 || o.len() <= 3)
        });
    if !ip_ok {
        return false;
    }
    match port_part {
        None => true,
        Some(p) => !p.is_empty() && p.len() <= 5 && p.bytes().all(|b| b.is_ascii_digit()),
    }
}

/// Matches `=\[[a-zA-Z]:\d+:\d+:\d+\]` anywhere inside `s`.
fn contains_steam_relay_address(s: &str) -> bool {
    let bytes = s.as_bytes();
    for i in 0..bytes.len() {
        if bytes[i..].starts_with(b"=[") {
            if let Some(close_rel) = bytes[i + 2..].iter().position(|&b| b == b']') {
                let inner = &s[i + 2..i + 2 + close_rel];
                let parts: Vec<&str> = inner.split(':').collect();
                if parts.len() == 4
                    && parts[0].len() == 1
                    && parts[0].as_bytes()[0].is_ascii_alphabetic()
                    && parts[1..].iter().all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
                {
                    return true;
                }
            }
        }
    }
    false
}

/// Detects whether a demo is `POV` or `GOTV` (`get-demo-from-file-path.ts`).
pub fn get_demo_type(header: &DemoHeader) -> DemoType {
    let server_name = header.server_name().to_ascii_lowercase();
    if server_name.contains("localhost")
        || is_ipv4_with_optional_port(&server_name)
        || contains_steam_relay_address(&server_name)
    {
        DemoType::Pov
    } else {
        DemoType::Gotv
    }
}

fn matches_faceit_demo_name(file_name: &str) -> bool {
    // Matches `\d+_team[\da-z-]+-team[\da-z-]+_de_[\da-z]+` (with optional `.dem`).
    let Some(underscore_pos) = file_name.find("_team") else {
        return false;
    };
    let prefix = &file_name[..underscore_pos];
    if prefix.is_empty() || !prefix.bytes().all(|b| b.is_ascii_digit()) {
        return false;
    }
    let rest = &file_name[underscore_pos + 5..];
    let Some(sep) = rest.find("-team") else {
        return false;
    };
    let team1 = &rest[..sep];
    let after_team2 = &rest[sep + 5..];
    let Some(map_sep) = after_team2.find("_de_") else {
        return false;
    };
    let team2 = &after_team2[..map_sep];
    let map_rest = &after_team2[map_sep + 4..];
    let map_part = map_rest.strip_suffix(".dem").unwrap_or(map_rest);
    !team1.is_empty()
        && team1.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        && !team2.is_empty()
        && team2.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        && !map_part.is_empty()
        && map_part.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
}

fn matches_ebot_demo_name(file_name: &str) -> bool {
    // Mirrors /(\d*)_(.*?)-(.*?)_(.*?)(.dem)/
    if !file_name.contains(".dem") {
        return false;
    }
    if let Some(u1) = file_name.find('_') {
        let rest = &file_name[u1 + 1..];
        if let Some(dash) = rest.find('-') {
            let after_dash = &rest[dash + 1..];
            return after_dash.contains('_');
        }
    }
    false
}

fn matches_matchzy_demo_name(file_name: &str) -> bool {
    // ^(\d{4}-\d{2}-\d{2}_\d{2}-\d{2}-\d{2})_(\d+)_([a-zA-Z0-9_]+)_(.+?)_vs_(.+)$
    if file_name.len() < 22 {
        return false;
    }
    let bytes = file_name.as_bytes();
    let is_digits = |r: std::ops::Range<usize>| bytes[r].iter().all(|b| b.is_ascii_digit());
    let timestamp_ok = is_digits(0..4)
        && bytes[4] == b'-'
        && is_digits(5..7)
        && bytes[7] == b'-'
        && is_digits(8..10)
        && bytes[10] == b'_'
        && is_digits(11..13)
        && bytes[13] == b'-'
        && is_digits(14..16)
        && bytes[16] == b'-'
        && is_digits(17..19)
        && bytes[19] == b'_';
    if !timestamp_ok {
        return false;
    }
    let rest = &file_name[20..];
    let Some(u1) = rest.find('_') else {
        return false;
    };
    let match_id = &rest[..u1];
    if match_id.is_empty() || !match_id.bytes().all(|b| b.is_ascii_digit()) {
        return false;
    }
    let after_id = &rest[u1 + 1..];
    let Some(vs_pos) = after_id.find("_vs_") else {
        return false;
    };
    let before_vs = &after_id[..vs_pos];
    let team2 = &after_id[vs_pos + 4..];
    before_vs.contains('_') && !team2.is_empty()
}

fn matches_5eplay_demo_name(file_name: &str) -> bool {
    // ^g\d+-(.*)[a-zA-Z0-9_]*$
    let Some(rest) = file_name.strip_prefix('g') else {
        return false;
    };
    let Some(dash) = rest.find('-') else {
        return false;
    };
    let digits = &rest[..dash];
    !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit())
}

fn matches_esportligaen_server_name(server_name: &str) -> bool {
    // ^\[\d+\] [a-z0-9_]+: .+ vs\. .+$
    let Some(rest) = server_name.strip_prefix('[') else {
        return false;
    };
    let Some(close) = rest.find("] ") else {
        return false;
    };
    let match_id = &rest[..close];
    if match_id.is_empty() || !match_id.bytes().all(|b| b.is_ascii_digit()) {
        return false;
    }
    let after = &rest[close + 2..];
    let Some(colon) = after.find(": ") else {
        return false;
    };
    let map = &after[..colon];
    if map.is_empty()
        || !map
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
    {
        return false;
    }
    let teams = &after[colon + 2..];
    if let Some((t1, t2)) = teams.split_once(" vs. ") {
        !t1.is_empty() && !t2.is_empty()
    } else {
        false
    }
}

/// Detects the recording platform ([`DemoSource`]) from demo header and filename
/// (`get-demo-from-file-path.ts`).
pub fn get_demo_source(demo_header: &DemoHeader, demo_name: &str) -> DemoSource {
    let server_name = demo_header.server_name().to_lowercase();
    let file_name = demo_name.to_lowercase();

    if server_name.contains("faceit")
        || server_name.contains("blast")
        || matches_faceit_demo_name(&file_name)
    {
        return DemoSource::FaceIt;
    }
    if server_name.contains("cevo") {
        return DemoSource::Cevo;
    }
    if server_name.contains("challengermode") || server_name.contains("pgl major cs2") {
        return DemoSource::Challengermode;
    }
    if server_name.contains("esl") {
        return DemoSource::Esl;
    }
    if server_name.contains("ebot") || matches_ebot_demo_name(&file_name) {
        return DemoSource::Ebot;
    }
    if server_name.contains("esea") || file_name.contains("esea") {
        return DemoSource::Esea;
    }
    if server_name.contains("popflash") || file_name.contains("popflash") {
        return DemoSource::Popflash;
    }
    if server_name.contains("esportal") {
        return DemoSource::Esportal;
    }
    if server_name.contains("fastcup") {
        return DemoSource::Fastcup;
    }
    if server_name.contains("gamersclub") {
        return DemoSource::Gamersclub;
    }
    if file_name.contains("renown") || server_name.contains("renown") {
        return DemoSource::Renown;
    }
    if server_name.contains("matchzy") || matches_matchzy_demo_name(&file_name) {
        return DemoSource::MatchZy;
    }
    if server_name.contains("valve") {
        return DemoSource::Valve;
    }
    if server_name.contains("完美世界") {
        return DemoSource::PerfectWorld;
    }
    if server_name.contains("xplay") {
        return DemoSource::Xplay;
    }
    if matches_5eplay_demo_name(&file_name) {
        return DemoSource::FiveEPlay;
    }
    if server_name.contains("esplay") {
        return DemoSource::Esplay;
    }
    if matches_esportligaen_server_name(&server_name) {
        return DemoSource::Esportligaen;
    }
    if server_name.contains("pracc.com") {
        return DemoSource::Pracc;
    }

    DemoSource::Unknown
}

/// Cleans `_scrimmagemap` suffix and `workshop/<digits>/` prefix from the header map name
/// (`getDemoMapNameFromHeader` in `get-demo-from-file-path.ts`).
pub fn get_demo_map_name_from_header(demo_header: &DemoHeader) -> String {
    let cleaned = demo_header.map_name().replace("_scrimmagemap", "");
    if let Some(ws_pos) = cleaned.find("workshop/") {
        let after_ws = &cleaned[ws_pos + "workshop/".len()..];
        if let Some(slash_pos) = after_ws.find('/') {
            let digits = &after_ws[..slash_pos];
            let remainder = &after_ws[slash_pos + 1..];
            if !digits.is_empty()
                && digits.bytes().all(|b| b.is_ascii_digit())
                && !remainder.is_empty()
            {
                return remainder.to_string();
            }
        }
    }
    cleaned
}

/// Builds a [`Demo`] from parsed header + file metadata without reading disk again.
pub fn build_demo_from_header_and_metadata(
    file_path: &str,
    header: &DemoHeader,
    file_size_bytes: u64,
    mtime_unix_seconds: i64,
) -> Demo {
    let map_name = get_demo_map_name_from_header(header);
    let checksum = get_demo_checksum_from_file_stats(header, file_size_bytes);
    let name = file_stem_string(file_path);
    let date = unix_timestamp_to_iso8601(mtime_unix_seconds);
    let source = get_demo_source(header, &name);
    let demo_type = get_demo_type(header);

    let mut tickrate = 64.0_f64;
    let mut frame_rate = 0.0_f64;
    let mut tick_count = 0u32;
    let mut duration = 0.0_f64;
    let mut build_number = 0u32;
    let game = match header {
        DemoHeader::Source1(h) => {
            tick_count = h.playback_ticks;
            duration = h.playback_time as f64;
            if duration > 0.0 {
                tickrate = tick_count as f64 / duration;
                frame_rate = h.playback_frames as f64 / duration;
            }
            Game::Csgo
        }
        DemoHeader::Source2(h) => {
            build_number = h.build_number;
            if build_number < 9832 {
                Game::Cs2Lt
            } else {
                Game::Cs2
            }
        }
    };

    Demo {
        checksum,
        file_path: windows_to_unix_path_separator(file_path),
        game,
        name,
        source,
        demo_type,
        date,
        server_name: header.server_name().to_string(),
        client_name: header.client_name().to_string(),
        tick_count,
        tickrate,
        frame_rate,
        duration,
        network_protocol: header.network_protocol(),
        build_number,
        map_name,
        comment: String::new(),
        share_code: String::new(),
        tag_ids: Vec::new(),
        valve_match: None,
        analyze_date: None,
    }
}

/// Enriches a [`Demo`] with data from its sibling `.dem.info` Valve protobuf file if present.
pub fn update_demo_from_info_file(demo: &mut Demo, original_path: &Path) {
    let info_path = PathBuf::from(get_demo_info_file_path(&original_path.to_string_lossy()));
    let Ok(bytes) = fs::read(info_path) else {
        return;
    };
    let Ok(match_msg) = MatchInfoProtobuf::decode(&bytes) else {
        return;
    };
    let Ok(mut valve_match) = get_valve_match_from_match_info_protobuf_message(&match_msg, &bytes)
    else {
        return;
    };
    valve_match.map_name = demo.map_name.clone();
    valve_match.demo_checksum = Some(demo.checksum.clone());
    valve_match.game = demo.game;
    demo.date = valve_match.date.clone();
    demo.duration = valve_match.duration_in_seconds as f64;
    demo.share_code = valve_match.sharecode.clone();
    demo.valve_match = Some(valve_match);
}

/// Reads and builds a complete [`Demo`] record from disk (`get-demo-from-file-path.ts`).
pub fn get_demo_from_file_path(file_path: &Path) -> Result<Demo, DemoError> {
    if !file_path.exists() {
        return Err(DemoError::DemoNotFound);
    }
    let header = get_demo_header(file_path)?;
    let meta = fs::metadata(file_path)?;
    let mtime_secs = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);

    let mut demo = build_demo_from_header_and_metadata(
        &file_path.to_string_lossy(),
        &header,
        meta.len(),
        mtime_secs,
    );
    update_demo_from_info_file(&mut demo, file_path);
    Ok(demo)
}

/// Result of deleting a batch of demos (`delete-demos.ts`).
#[derive(Debug, Clone, Default)]
pub struct DeleteDemosResult {
    pub deleted_demos: Vec<Demo>,
    pub not_deleted_demos: Vec<Demo>,
}

/// Deletes each `.dem` file alongside its optional `.dem.info` and `.dem.vdm` sidecar files
/// (`delete-demos.ts`).
pub fn delete_demos(demos: &[Demo]) -> DeleteDemosResult {
    let mut result = DeleteDemosResult::default();
    for demo in demos {
        let path = Path::new(&demo.file_path);
        if !path.exists() {
            result.not_deleted_demos.push(demo.clone());
            continue;
        }
        if fs::remove_file(path).is_err() {
            result.not_deleted_demos.push(demo.clone());
            continue;
        }
        let _ = fs::remove_file(format!("{}.info", demo.file_path));
        let _ = fs::remove_file(format!("{}.vdm", demo.file_path));
        result.deleted_demos.push(demo.clone());
    }
    result
}

/// Describes the single-stream decompressor selected for `.gz`, `.bz2`, or `.zst`
/// (`create-decompress-stream.ts`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DecompressStreamSpec {
    pub format: SingleStreamArchiveFormat,
    pub algorithm: &'static str,
    pub magic_bytes: &'static [u8],
}

/// Returns the decompression specification for a single-stream archive format
/// (`create-decompress-stream.ts`).
pub const fn create_decompress_stream_spec(format: SingleStreamArchiveFormat) -> DecompressStreamSpec {
    match format {
        SingleStreamArchiveFormat::Gz => DecompressStreamSpec {
            format,
            algorithm: "gzip",
            magic_bytes: &[0x1f, 0x8b],
        },
        SingleStreamArchiveFormat::Bz2 => DecompressStreamSpec {
            format,
            algorithm: "bzip2",
            magic_bytes: b"BZh",
        },
        SingleStreamArchiveFormat::Zst => DecompressStreamSpec {
            format,
            algorithm: "zstd",
            magic_bytes: &[0x28, 0xb5, 0x2f, 0xfd],
        },
    }
}

/// Planned demo extraction entry from an archive (`demo-archive-extraction.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DemoArchiveEntry {
    pub entry_name: String,
    pub destination_path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub info_file_name: Option<String>,
}

/// Builds glob patterns for enabled archive formats (`buildArchiveSearchPatterns`).
pub fn build_archive_search_patterns(
    formats: &[ArchiveFormat],
    include_sub_folders: bool,
) -> Vec<String> {
    formats
        .iter()
        .map(|f| {
            if include_sub_folders {
                format!("**/*.{}", f.extension())
            } else {
                format!("*.{}", f.extension())
            }
        })
        .collect()
}

/// Minimal pure-Rust ZIP central directory entry descriptor.
#[derive(Debug, Clone)]
struct ZipCentralEntry {
    name: String,
    compression_method: u16,
    compressed_size: u32,
    local_header_offset: u32,
}

fn parse_zip_central_directory(bytes: &[u8]) -> Result<Vec<ZipCentralEntry>, DemoError> {
    // Locate End of Central Directory signature `PK\x05\x06` scanning backwards from end.
    const EOCD_SIG: [u8; 4] = [0x50, 0x4b, 0x05, 0x06];
    const CD_SIG: [u8; 4] = [0x50, 0x4b, 0x01, 0x02];

    if bytes.len() < 22 {
        return Err(DemoError::ArchiveExtraction(
            "Invalid zip archive: too small".to_string(),
        ));
    }

    let search_start = bytes.len().saturating_sub(65_557);
    let mut eocd_pos = None;
    for i in (search_start..=bytes.len() - 22).rev() {
        if bytes[i..i + 4] == EOCD_SIG {
            eocd_pos = Some(i);
            break;
        }
    }
    let Some(eocd) = eocd_pos else {
        return Err(DemoError::ArchiveExtraction(
            "Invalid zip archive: EOCD not found".to_string(),
        ));
    };

    let entry_count = u16::from_le_bytes(bytes[eocd + 10..eocd + 12].try_into().unwrap()) as usize;
    let cd_offset = u32::from_le_bytes(bytes[eocd + 16..eocd + 20].try_into().unwrap()) as usize;

    let mut entries = Vec::with_capacity(entry_count);
    let mut pos = cd_offset;
    for _ in 0..entry_count {
        if pos + 46 > bytes.len() || bytes[pos..pos + 4] != CD_SIG {
            return Err(DemoError::ArchiveExtraction(
                "Invalid zip central directory header".to_string(),
            ));
        }
        let compression_method = u16::from_le_bytes(bytes[pos + 10..pos + 12].try_into().unwrap());
        let compressed_size = u32::from_le_bytes(bytes[pos + 20..pos + 24].try_into().unwrap());
        let name_len = u16::from_le_bytes(bytes[pos + 28..pos + 30].try_into().unwrap()) as usize;
        let extra_len = u16::from_le_bytes(bytes[pos + 30..pos + 32].try_into().unwrap()) as usize;
        let comment_len =
            u16::from_le_bytes(bytes[pos + 32..pos + 34].try_into().unwrap()) as usize;
        let local_header_offset =
            u32::from_le_bytes(bytes[pos + 42..pos + 46].try_into().unwrap());

        if pos + 46 + name_len > bytes.len() {
            return Err(DemoError::ArchiveExtraction(
                "Truncated zip entry name".to_string(),
            ));
        }
        let name = String::from_utf8_lossy(&bytes[pos + 46..pos + 46 + name_len]).into_owned();
        entries.push(ZipCentralEntry {
            name,
            compression_method,
            compressed_size,
            local_header_offset,
        });
        pos += 46 + name_len + extra_len + comment_len;
    }
    Ok(entries)
}

fn extract_zip_stored_entry<'a>(
    bytes: &'a [u8],
    entry: &ZipCentralEntry,
) -> Result<&'a [u8], DemoError> {
    const LOCAL_SIG: [u8; 4] = [0x50, 0x4b, 0x03, 0x04];
    if entry.compression_method != 0 {
        return Err(DemoError::ArchiveExtraction(format!(
            "Unsupported zip compression method {} for entry '{}'",
            entry.compression_method, entry.name
        )));
    }
    let off = entry.local_header_offset as usize;
    if off + 30 > bytes.len() || bytes[off..off + 4] != LOCAL_SIG {
        return Err(DemoError::ArchiveExtraction(
            "Invalid zip local file header".to_string(),
        ));
    }
    let name_len = u16::from_le_bytes(bytes[off + 26..off + 28].try_into().unwrap()) as usize;
    let extra_len = u16::from_le_bytes(bytes[off + 28..off + 30].try_into().unwrap()) as usize;
    let data_start = off + 30 + name_len + extra_len;
    let data_end = data_start + entry.compressed_size as usize;
    if data_end > bytes.len() {
        return Err(DemoError::ArchiveExtraction(
            "Truncated zip entry payload".to_string(),
        ));
    }
    Ok(&bytes[data_start..data_end])
}

/// Lists demos inside an archive that are not yet extracted next to it
/// (`getDemosToExtractFromArchive` in `demo-archive-extraction.ts`).
pub fn get_demos_to_extract_from_archive(
    archive_path: &Path,
    queued_destination_paths: &mut HashSet<String>,
) -> Result<Vec<DemoArchiveEntry>, DemoError> {
    let ext = archive_path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| format!(".{}", e.to_ascii_lowercase()))
        .unwrap_or_default();

    if ext == ".zip" {
        let bytes = fs::read(archive_path)?;
        let entries = parse_zip_central_directory(&bytes)?;
        let entry_names: HashSet<&str> = entries.iter().map(|e| e.name.as_str()).collect();
        let dest_folder = archive_path.parent().unwrap_or_else(|| Path::new(""));
        let mut demos_to_extract = Vec::new();

        for entry in &entries {
            if entry.name.ends_with('/') || !entry.name.to_ascii_lowercase().ends_with(".dem") {
                continue;
            }
            let base_name = Path::new(&entry.name)
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| entry.name.clone());
            let destination_path = dest_folder.join(&base_name);
            let dest_str = destination_path.to_string_lossy().into_owned();

            if queued_destination_paths.contains(&dest_str) || destination_path.exists() {
                continue;
            }
            queued_destination_paths.insert(dest_str.clone());

            let info_candidate = format!("{}.info", entry.name);
            let info_file_name = if entry_names.contains(info_candidate.as_str()) {
                Some(info_candidate)
            } else {
                None
            };

            demos_to_extract.push(DemoArchiveEntry {
                entry_name: entry.name.clone(),
                destination_path: dest_str,
                info_file_name,
            });
        }
        return Ok(demos_to_extract);
    }

    let archive_str = archive_path.to_string_lossy();
    let dest_str = archive_str
        .strip_suffix(&ext)
        .or_else(|| {
            if archive_str.len() >= ext.len() {
                Some(&archive_str[..archive_str.len() - ext.len()])
            } else {
                None
            }
        })
        .unwrap_or(&archive_str)
        .to_string();

    let is_dem = dest_str.to_ascii_lowercase().ends_with(".dem");
    if !is_dem || queued_destination_paths.contains(&dest_str) || Path::new(&dest_str).exists() {
        return Ok(Vec::new());
    }

    queued_destination_paths.insert(dest_str.clone());
    let entry_name = Path::new(&dest_str)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| dest_str.clone());

    Ok(vec![DemoArchiveEntry {
        entry_name,
        destination_path: dest_str,
        info_file_name: None,
    }])
}

/// Callback interface for single-stream decompression (`.gz` / `.bz2` / `.zst`).
pub trait SingleStreamDecompressor {
    fn decompress(
        &self,
        format: SingleStreamArchiveFormat,
        input: &[u8],
    ) -> Result<Vec<u8>, DemoError>;
}

/// Default magic-byte validating decompressor stub (validates container magic headers;
/// rejects corrupted streams cleanly so atomic temp-file cleanup is enforced).
#[derive(Debug, Default, Clone, Copy)]
pub struct MagicValidatingDecompressor;

impl SingleStreamDecompressor for MagicValidatingDecompressor {
    fn decompress(
        &self,
        format: SingleStreamArchiveFormat,
        input: &[u8],
    ) -> Result<Vec<u8>, DemoError> {
        let spec = create_decompress_stream_spec(format);
        if !input.starts_with(spec.magic_bytes) {
            return Err(DemoError::ArchiveExtraction(format!(
                "Corrupted {} stream: invalid magic header",
                spec.algorithm
            )));
        }
        Err(DemoError::ArchiveExtraction(format!(
            "External {} decompressor required for compressed stream",
            spec.algorithm
        )))
    }
}

/// Extracts planned demos from a `.zip`, `.gz`, `.bz2`, or `.zst` archive atomically via `.tmp`,
/// cleaning up temporary files on any failure (`extractDemosFromArchive`).
pub fn extract_demos_from_archive_with<D: SingleStreamDecompressor>(
    archive_path: &Path,
    demos_to_extract: &[DemoArchiveEntry],
    decompressor: &D,
    mut on_extracting_demo: Option<&mut dyn FnMut()>,
) -> Result<(), DemoError> {
    if demos_to_extract.is_empty() {
        return Ok(());
    }

    let ext = archive_path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| format!(".{}", e.to_ascii_lowercase()))
        .unwrap_or_default();

    if ext == ".zip" {
        let bytes = fs::read(archive_path)?;
        let entries = parse_zip_central_directory(&bytes)?;

        for item in demos_to_extract {
            if let Some(cb) = on_extracting_demo.as_mut() {
                cb();
            }
            let temp_dest = format!("{}.tmp", item.destination_path);
            let info_dest = format!("{}.info", item.destination_path);

            let res: Result<(), DemoError> = (|| {
                let entry = entries
                    .iter()
                    .find(|e| e.name == item.entry_name)
                    .ok_or_else(|| {
                        DemoError::ArchiveExtraction(format!(
                            "Entry '{}' not found in zip",
                            item.entry_name
                        ))
                    })?;
                let payload = extract_zip_stored_entry(&bytes, entry)?;
                fs::write(&temp_dest, payload)?;

                if let Some(ref info_name) = item.info_file_name {
                    if let Some(info_entry) = entries.iter().find(|e| e.name == *info_name) {
                        let info_payload = extract_zip_stored_entry(&bytes, info_entry)?;
                        fs::write(&info_dest, info_payload)?;
                    }
                }
                fs::rename(&temp_dest, &item.destination_path)?;
                Ok(())
            })();

            if let Err(err) = res {
                let _ = fs::remove_file(&temp_dest);
                let _ = fs::remove_file(&info_dest);
                return Err(err);
            }
        }
        return Ok(());
    }

    let first = &demos_to_extract[0];
    if let Some(cb) = on_extracting_demo.as_mut() {
        cb();
    }
    let format_str = ext.trim_start_matches('.');
    let Some(format) = SingleStreamArchiveFormat::from_extension(format_str) else {
        return Err(DemoError::UnsupportedArchiveFormat(ext));
    };

    let temp_dest = format!("{}.tmp", first.destination_path);
    let res: Result<(), DemoError> = (|| {
        let input = fs::read(archive_path)?;
        let decompressed = decompressor.decompress(format, &input)?;
        fs::write(&temp_dest, decompressed)?;
        fs::rename(&temp_dest, &first.destination_path)?;
        Ok(())
    })();

    if let Err(err) = res {
        let _ = fs::remove_file(&temp_dest);
        return Err(err);
    }
    Ok(())
}

fn collect_matching_files(
    dir: &Path,
    include_sub_folders: bool,
    extensions: &[&str],
    out: &mut Vec<String>,
) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if include_sub_folders {
                collect_matching_files(&path, true, extensions, out);
            }
        } else if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
            let ext_lower = ext.to_ascii_lowercase();
            if extensions.iter().any(|e| *e == ext_lower) {
                out.push(windows_to_unix_path_separator(&path.to_string_lossy()));
            }
        }
    }
}

/// Scans configured folders for `.dem` files, deduplicating results (`find-demos-in-folders.ts`).
pub fn find_demos_in_folders(
    folders: &[FolderConfig],
    auto_extract_formats: &[ArchiveFormat],
    decompressor: Option<&dyn SingleStreamDecompressor>,
) -> Vec<String> {
    if !auto_extract_formats.is_empty() {
        let archive_exts: Vec<&str> = auto_extract_formats.iter().map(|f| f.extension()).collect();
        let mut archive_paths = Vec::new();
        let mut seen_archives = HashSet::new();
        for folder in folders {
            let mut found = Vec::new();
            collect_matching_files(
                Path::new(&folder.path),
                folder.include_sub_folders,
                &archive_exts,
                &mut found,
            );
            for p in found {
                if seen_archives.insert(p.clone()) {
                    archive_paths.push(p);
                }
            }
        }

        let mut queued = HashSet::new();
        let default_decomp = MagicValidatingDecompressor;
        for archive_str in archive_paths {
            let archive_path = Path::new(&archive_str);
            if let Ok(entries) = get_demos_to_extract_from_archive(archive_path, &mut queued) {
                if !entries.is_empty() {
                    if let Some(d) = decompressor {
                        let _ = extract_demos_from_archive_dyn(archive_path, &entries, d);
                    } else {
                        let _ = extract_demos_from_archive_with(
                            archive_path,
                            &entries,
                            &default_decomp,
                            None,
                        );
                    }
                }
            }
        }
    }

    let mut demo_paths = Vec::new();
    let mut seen = HashSet::new();
    for folder in folders {
        let mut found = Vec::new();
        collect_matching_files(
            Path::new(&folder.path),
            folder.include_sub_folders,
            &["dem"],
            &mut found,
        );
        for p in found {
            if seen.insert(p.clone()) {
                demo_paths.push(p);
            }
        }
    }
    demo_paths
}

fn extract_demos_from_archive_dyn(
    archive_path: &Path,
    entries: &[DemoArchiveEntry],
    decompressor: &dyn SingleStreamDecompressor,
) -> Result<(), DemoError> {
    struct DynRef<'a>(&'a dyn SingleStreamDecompressor);
    impl SingleStreamDecompressor for DynRef<'_> {
        fn decompress(
            &self,
            format: SingleStreamArchiveFormat,
            input: &[u8],
        ) -> Result<Vec<u8>, DemoError> {
            self.0.decompress(format, input)
        }
    }
    extract_demos_from_archive_with(archive_path, entries, &DynRef(decompressor), None)
}

/// Resolves which folders to scan based on `show_all_folders` and `current_folder_path`, then lists demos
/// (`get-demos-file-paths-to-load.ts`).
pub fn get_demos_file_paths_to_load(
    folders: &[FolderConfig],
    show_all_folders: bool,
    current_folder_path: &str,
    auto_extract_formats: &[ArchiveFormat],
) -> Vec<String> {
    let selected: Vec<FolderConfig> = if !show_all_folders && !current_folder_path.is_empty() {
        match folders.iter().find(|f| f.path == current_folder_path) {
            Some(f) => vec![f.clone()],
            None => folders.to_vec(),
        }
    } else {
        folders.to_vec()
    };
    find_demos_in_folders(&selected, auto_extract_formats, None)
}

/// Merges a demo read from disk with an existing database record (preserving the requested `file_path`)
/// (`load-demo-by-path.ts`).
pub fn merge_demo_with_database_record(from_disk: Demo, from_db: Option<Demo>) -> Demo {
    match from_db {
        Some(mut db_demo) => {
            db_demo.file_path = from_disk.file_path;
            if db_demo.valve_match.is_none() {
                db_demo.valve_match = from_disk.valve_match;
            }
            db_demo
        }
        None => from_disk,
    }
}

/// Loads a demo from disk and optionally merges it with a cached database entry (`load-demo-by-path.ts`).
pub fn load_demo_by_path<F>(demo_path: &Path, fetch_by_checksum: F) -> Result<Demo, DemoError>
where
    F: FnOnce(&str) -> Option<Demo>,
{
    let disk_demo = get_demo_from_file_path(demo_path)?;
    let db_demo = fetch_by_checksum(&disk_demo.checksum);
    Ok(merge_demo_with_database_record(disk_demo, db_demo))
}

/// Options for high-level demo analysis (`analyze-demo.ts`).
#[derive(Debug, Clone)]
pub struct AnalyzeDemoRequest {
    pub demo_path: PathBuf,
    pub output_folder_path: PathBuf,
    pub source: DemoSource,
    pub analyze_positions: bool,
    pub executable_path: PathBuf,
    pub map_geometry_folder_path: Option<PathBuf>,
}

/// Validates demo existence and invokes the demo analyzer (`analyze-demo.ts`).
pub fn analyze_demo(request: &AnalyzeDemoRequest) -> Result<(), DemoError> {
    if !request.demo_path.exists() {
        return Err(DemoError::DemoNotFound);
    }

    let options = DemoAnalyzerOptions {
        demo_path: request.demo_path.clone(),
        output_folder_path: request.output_folder_path.clone(),
        executable_path: request.executable_path.clone(),
        source: Some(request.source),
        analyze_positions: request.analyze_positions,
        minify: false,
        map_geometry_folder_path: request.map_geometry_folder_path.clone(),
        format: "csdm".to_string(),
    };
    run_demo_analyzer(&options)?;
    Ok(())
}
