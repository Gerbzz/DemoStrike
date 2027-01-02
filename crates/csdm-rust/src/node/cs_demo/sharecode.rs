// Pure-Rust Valve CS:GO / CS2 Match ShareCode encoder & decoder.
// Matches `csgo-sharecode` (`encodeMatch` / `decodeMatchShareCode`) bit-for-bit.

use crate::node::cs_demo::types::ErrorCode;
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Base-57 CS:GO / CS2 sharecode dictionary (excludes visually ambiguous `I`, `l`, `0`, `1`, `g`).
pub const SHARECODE_DICTIONARY: &[u8] =
    b"ABCDEFGHJKLMNOPQRSTUVWXYZabcdefhijkmnopqrstuvwxyz23456789";

const SHARECODE_BYTE_LENGTH: usize = 18;
const SHARECODE_CHAR_COUNT: usize = 25;

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum ShareCodeError {
    #[error("Invalid share code: {0}")]
    InvalidShareCode(String),
}

impl ShareCodeError {
    pub const fn error_code(&self) -> ErrorCode {
        ErrorCode::InvalidShareCode
    }
}

/// Decoded Valve match sharecode payload (`CSGO-xxxxx-xxxxx-xxxxx-xxxxx-xxxxx`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchShareCodeInfo {
    pub match_id: u64,
    pub reservation_id: u64,
    pub tv_port: u16,
}

fn dict_index(ch: u8) -> Option<u8> {
    SHARECODE_DICTIONARY
        .iter()
        .position(|&c| c == ch)
        .map(|i| i as u8)
}

/// Validates sharecode structure: `^CSGO(-?[DICTIONARY]{5}){5}$`.
pub fn is_valid_share_code(code: &str) -> bool {
    let Some(rest) = code.strip_prefix("CSGO") else {
        return false;
    };
    let mut chars_seen = 0usize;
    let mut i = 0usize;
    let bytes = rest.as_bytes();
    for _group in 0..5 {
        if i < bytes.len() && bytes[i] == b'-' {
            i += 1;
        }
        if i + 5 > bytes.len() {
            return false;
        }
        for &b in &bytes[i..i + 5] {
            if dict_index(b).is_none() {
                return false;
            }
            chars_seen += 1;
        }
        i += 5;
    }
    i == bytes.len() && chars_seen == SHARECODE_CHAR_COUNT
}

/// Multiplies an 18-byte big-endian unsigned integer by 57 and adds `digit`.
fn big_mul_add_57(buf: &mut [u8; SHARECODE_BYTE_LENGTH], digit: u8) {
    let mut carry = digit as u32;
    for byte in buf.iter_mut().rev() {
        let val = (*byte as u32) * 57 + carry;
        *byte = (val & 0xff) as u8;
        carry = val >> 8;
    }
}

/// Divides an 18-byte big-endian unsigned integer by 57 in place and returns the remainder (0..57).
fn big_div_mod_57(buf: &mut [u8; SHARECODE_BYTE_LENGTH]) -> usize {
    let mut rem: u32 = 0;
    for byte in buf.iter_mut() {
        let cur = (rem << 8) | (*byte as u32);
        *byte = (cur / 57) as u8;
        rem = cur % 57;
    }
    rem as usize
}

/// Decodes a 25-char CS:GO/CS2 sharecode string into its raw 18 bytes.
pub fn share_code_to_bytes(share_code: &str) -> Result<[u8; SHARECODE_BYTE_LENGTH], ShareCodeError> {
    if !is_valid_share_code(share_code) {
        return Err(ShareCodeError::InvalidShareCode(share_code.to_string()));
    }

    let stripped: Vec<u8> = share_code
        .strip_prefix("CSGO")
        .unwrap_or("")
        .bytes()
        .filter(|&b| b != b'-')
        .collect();

    if stripped.len() != SHARECODE_CHAR_COUNT {
        return Err(ShareCodeError::InvalidShareCode(share_code.to_string()));
    }

    let mut bytes = [0u8; SHARECODE_BYTE_LENGTH];
    for &ch in stripped.iter().rev() {
        let idx = dict_index(ch)
            .ok_or_else(|| ShareCodeError::InvalidShareCode(share_code.to_string()))?;
        big_mul_add_57(&mut bytes, idx);
    }

    Ok(bytes)
}

/// Encodes raw 18 bytes into `CSGO-xxxxx-xxxxx-xxxxx-xxxxx-xxxxx`.
pub fn bytes_to_share_code(mut bytes: [u8; SHARECODE_BYTE_LENGTH]) -> String {
    let mut chars = [0u8; SHARECODE_CHAR_COUNT];
    for slot in chars.iter_mut() {
        let rem = big_div_mod_57(&mut bytes);
        *slot = SHARECODE_DICTIONARY[rem];
    }
    let s = std::str::from_utf8(&chars).unwrap_or("");
    format!(
        "CSGO-{}-{}-{}-{}-{}",
        &s[0..5],
        &s[5..10],
        &s[10..15],
        &s[15..20],
        &s[20..25]
    )
}

/// Encodes a Valve match (`match_id`, `reservation_id`, `tv_port`) into a CS:GO/CS2 sharecode.
/// Note: Matches `csgo-sharecode`'s `encodeMatch`, where `tv_port` is masked to 16 bits (`u16`).
pub fn encode_match_share_code(match_id: u64, reservation_id: u64, tv_port: u32) -> String {
    let mut bytes = [0u8; SHARECODE_BYTE_LENGTH];
    bytes[0..8].copy_from_slice(&match_id.to_le_bytes());
    bytes[8..16].copy_from_slice(&reservation_id.to_le_bytes());
    bytes[16..18].copy_from_slice(&(tv_port as u16).to_le_bytes());
    bytes_to_share_code(bytes)
}

/// Decodes a CS:GO/CS2 match sharecode into `{ match_id, reservation_id, tv_port }`.
pub fn decode_match_share_code(share_code: &str) -> Result<MatchShareCodeInfo, ShareCodeError> {
    let bytes = share_code_to_bytes(share_code)?;
    let match_id = u64::from_le_bytes(bytes[0..8].try_into().unwrap());
    let reservation_id = u64::from_le_bytes(bytes[8..16].try_into().unwrap());
    let tv_port = u16::from_le_bytes(bytes[16..18].try_into().unwrap());
    Ok(MatchShareCodeInfo {
        match_id,
        reservation_id,
        tv_port,
    })
}
