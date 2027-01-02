// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/pack-values.ts
//! Big-endian binary packing and unaligned-safe reading helpers for PostgreSQL `bytea` columns.

/// Packs 32-bit signed integers as big-endian bytes (`int32be`).
pub fn pack_int32(values: &[i32]) -> Vec<u8> {
    let mut buffer = Vec::with_capacity(values.len() * 4);
    for value in values {
        buffer.extend_from_slice(&value.to_be_bytes());
    }
    buffer
}

/// Packs 32-bit IEEE-754 floats as big-endian bytes (`float32be`).
pub fn pack_float32(values: &[f32]) -> Vec<u8> {
    let mut buffer = Vec::with_capacity(values.len() * 4);
    for value in values {
        buffer.extend_from_slice(&value.to_be_bytes());
    }
    buffer
}

/// Packs booleans as single bytes (`1` for `true`, `0` for `false`).
pub fn pack_bool(values: &[bool]) -> Vec<u8> {
    values.iter().map(|&value| u8::from(value)).collect()
}

/// Returns a byte slice shifted by 1 byte inside a backing allocation to exercise unaligned reads.
pub fn unaligned(buffer: &[u8]) -> Vec<u8> {
    let mut shifted = Vec::with_capacity(buffer.len() + 1);
    shifted.push(0);
    shifted.extend_from_slice(buffer);
    shifted.split_off(1)
}

/// Safe unaligned big-endian reader equivalent to `createDataView(buffer)` in upstream TS.
#[derive(Debug, Clone, Copy)]
pub struct BigEndianView<'a> {
    bytes: &'a [u8],
}

impl<'a> BigEndianView<'a> {
    pub fn new(bytes: &'a [u8]) -> Self {
        Self { bytes }
    }

    pub fn byte_len(&self) -> usize {
        self.bytes.len()
    }

    pub fn get_i32(&self, offset: usize) -> i32 {
        let slice = &self.bytes[offset..offset + 4];
        i32::from_be_bytes([slice[0], slice[1], slice[2], slice[3]])
    }

    pub fn get_f32(&self, offset: usize) -> f32 {
        let slice = &self.bytes[offset..offset + 4];
        f32::from_be_bytes([slice[0], slice[1], slice[2], slice[3]])
    }

    pub fn try_get_i32(&self, offset: usize) -> Option<i32> {
        let slice = self.bytes.get(offset..offset + 4)?;
        Some(i32::from_be_bytes([slice[0], slice[1], slice[2], slice[3]]))
    }

    pub fn try_get_f32(&self, offset: usize) -> Option<f32> {
        let slice = self.bytes.get(offset..offset + 4)?;
        Some(f32::from_be_bytes([slice[0], slice[1], slice[2], slice[3]]))
    }
}
