// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/create-data-view.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/decode-packed-positions.ts

use super::types::{DatabaseError, TimelinePosition};

/// Unaligned big-endian byte reader mirroring `createDataView` in `create-data-view.ts`.
#[derive(Debug, Clone, Copy)]
pub struct BigEndianDataView<'a> {
    bytes: &'a [u8],
}

impl<'a> BigEndianDataView<'a> {
    pub fn new(bytes: &'a [u8]) -> Self {
        Self { bytes }
    }

    pub fn byte_len(&self) -> usize {
        self.bytes.len()
    }

    pub fn get_i32(&self, offset: usize) -> Result<i32, DatabaseError> {
        let end = offset.checked_add(4).ok_or_else(|| DatabaseError::InvalidPackedPositions {
            message: format!("offset overflow at {offset}"),
        })?;
        let slice = self
            .bytes
            .get(offset..end)
            .ok_or_else(|| DatabaseError::InvalidPackedPositions {
                message: format!("out-of-bounds read at {offset}..{end} (len={})", self.bytes.len()),
            })?;
        let arr: [u8; 4] = slice
            .try_into()
            .map_err(|_| DatabaseError::InvalidPackedPositions {
                message: "expected 4 bytes for i32".to_owned(),
            })?;
        Ok(i32::from_be_bytes(arr))
    }

    pub fn get_f32(&self, offset: usize) -> Result<f32, DatabaseError> {
        let end = offset.checked_add(4).ok_or_else(|| DatabaseError::InvalidPackedPositions {
            message: format!("offset overflow at {offset}"),
        })?;
        let slice = self
            .bytes
            .get(offset..end)
            .ok_or_else(|| DatabaseError::InvalidPackedPositions {
                message: format!("out-of-bounds read at {offset}..{end} (len={})", self.bytes.len()),
            })?;
        let arr: [u8; 4] = slice
            .try_into()
            .map_err(|_| DatabaseError::InvalidPackedPositions {
                message: "expected 4 bytes for f32".to_owned(),
            })?;
        Ok(f32::from_be_bytes(arr))
    }
}

/// Parallel big-endian binary position buffers stored in PostgreSQL `bytea` columns.
#[derive(Debug, Clone, Copy)]
pub struct PackedPositions<'a> {
    pub ticks: &'a [u8],
    pub x: &'a [u8],
    pub y: &'a [u8],
    pub z: &'a [u8],
}

/// Port of `decodePackedPositions`: reads big-endian `i32` ticks and `f32` x/y/z coordinates.
pub fn decode_packed_positions(
    packed: &PackedPositions<'_>,
) -> Result<Vec<TimelinePosition>, DatabaseError> {
    let ticks_len = packed.ticks.len();
    if ticks_len % 4 != 0
        || packed.x.len() != ticks_len
        || packed.y.len() != ticks_len
        || packed.z.len() != ticks_len
    {
        return Err(DatabaseError::InvalidPackedPositions {
            message: format!(
                "ticks={}, x={}, y={}, z={} must all be equal multiples of 4 bytes",
                packed.ticks.len(),
                packed.x.len(),
                packed.y.len(),
                packed.z.len()
            ),
        });
    }

    let ticks = BigEndianDataView::new(packed.ticks);
    let x = BigEndianDataView::new(packed.x);
    let y = BigEndianDataView::new(packed.y);
    let z = BigEndianDataView::new(packed.z);

    let count = ticks_len / 4;
    let mut positions = Vec::with_capacity(count);
    for index in 0..count {
        let offset = index * 4;
        positions.push(TimelinePosition {
            tick: ticks.get_i32(offset)?,
            x: x.get_f32(offset)?,
            y: y.get_f32(offset)?,
            z: z.get_f32(offset)?,
        });
    }

    Ok(positions)
}

/// Encodes `TimelinePosition` values into big-endian packed buffers (inverse of `decode_packed_positions`).
pub fn encode_packed_positions(
    positions: &[TimelinePosition],
) -> (Vec<u8>, Vec<u8>, Vec<u8>, Vec<u8>) {
    let mut ticks = Vec::with_capacity(positions.len() * 4);
    let mut x = Vec::with_capacity(positions.len() * 4);
    let mut y = Vec::with_capacity(positions.len() * 4);
    let mut z = Vec::with_capacity(positions.len() * 4);
    for pos in positions {
        ticks.extend_from_slice(&pos.tick.to_be_bytes());
        x.extend_from_slice(&pos.x.to_be_bytes());
        y.extend_from_slice(&pos.y.to_be_bytes());
        z.extend_from_slice(&pos.z.to_be_bytes());
    }
    (ticks, x, y, z)
}
