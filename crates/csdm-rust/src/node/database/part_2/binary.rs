use super::types::{DatabasePart2Error, Point, RadarLevel, TimelinePosition};

/// Reads big-endian signed 32-bit integers from an arbitrarily aligned byte slice.
pub fn read_i32_be_slice(field: &'static str, bytes: &[u8]) -> Result<Vec<i32>, DatabasePart2Error> {
    if !bytes.len().is_multiple_of(4) {
        return Err(DatabasePart2Error::UnalignedPackedBuffer {
            field,
            byte_len: bytes.len(),
        });
    }
    let mut out = Vec::with_capacity(bytes.len() / 4);
    for chunk in bytes.chunks_exact(4) {
        out.push(i32::from_be_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]));
    }
    Ok(out)
}

/// Reads big-endian IEEE-754 32-bit floats from an arbitrarily aligned byte slice.
pub fn read_f32_be_slice(field: &'static str, bytes: &[u8]) -> Result<Vec<f32>, DatabasePart2Error> {
    if !bytes.len().is_multiple_of(4) {
        return Err(DatabasePart2Error::UnalignedPackedBuffer {
            field,
            byte_len: bytes.len(),
        });
    }
    let mut out = Vec::with_capacity(bytes.len() / 4);
    for chunk in bytes.chunks_exact(4) {
        out.push(f32::from_be_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]));
    }
    Ok(out)
}

/// Decodes parallel big-endian packed position buffers (`ticks: i32[]`, `x/y/z: f32[]`).
pub fn decode_packed_positions(
    ticks: &[u8],
    x: &[u8],
    y: &[u8],
    z: &[u8],
) -> Result<Vec<TimelinePosition>, DatabasePart2Error> {
    let ticks_vec = read_i32_be_slice("ticks", ticks)?;
    let x_vec = read_f32_be_slice("x", x)?;
    let y_vec = read_f32_be_slice("y", y)?;
    let z_vec = read_f32_be_slice("z", z)?;

    let expected = ticks_vec.len();
    if x_vec.len() != expected {
        return Err(DatabasePart2Error::PackedLengthMismatch {
            field: "x",
            expected,
            actual: x_vec.len(),
        });
    }
    if y_vec.len() != expected {
        return Err(DatabasePart2Error::PackedLengthMismatch {
            field: "y",
            expected,
            actual: y_vec.len(),
        });
    }
    if z_vec.len() != expected {
        return Err(DatabasePart2Error::PackedLengthMismatch {
            field: "z",
            expected,
            actual: z_vec.len(),
        });
    }

    let mut positions = Vec::with_capacity(expected);
    for i in 0..expected {
        positions.push(TimelinePosition {
            tick: ticks_vec[i],
            x: x_vec[i],
            y: y_vec[i],
            z: z_vec[i],
        });
    }
    Ok(positions)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PositionSampleReadOptions {
    pub start_tick: i32,
    pub end_tick: Option<i32>,
    pub threshold_z: Option<f64>,
    pub radar_level: RadarLevel,
}

/// Decodes sampled player positions for heatmap rendering, filtering by tick window and radar level.
pub fn read_position_sample_points(
    ticks: &[u8],
    x: &[u8],
    y: &[u8],
    z: &[u8],
    options: PositionSampleReadOptions,
) -> Result<Vec<Point>, DatabasePart2Error> {
    let samples = decode_packed_positions(ticks, x, y, z)?;
    let mut points = Vec::new();
    for sample in samples {
        if sample.tick < options.start_tick {
            continue;
        }
        if let Some(end_tick) = options.end_tick
            && sample.tick > end_tick
        {
            break;
        }
        if let Some(threshold_z) = options.threshold_z {
            let z_val = f64::from(sample.z);
            let is_visible = match options.radar_level {
                RadarLevel::Upper => z_val >= threshold_z,
                RadarLevel::Lower => z_val < threshold_z,
            };
            if !is_visible {
                continue;
            }
        }
        points.push(Point {
            x: f64::from(sample.x),
            y: f64::from(sample.y),
        });
    }
    Ok(points)
}

#[cfg(test)]
pub(crate) fn pack_int32(values: &[i32]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(values.len() * 4);
    for value in values {
        bytes.extend_from_slice(&value.to_be_bytes());
    }
    bytes
}

#[cfg(test)]
pub(crate) fn pack_float32(values: &[f32]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(values.len() * 4);
    for value in values {
        bytes.extend_from_slice(&value.to_be_bytes());
    }
    bytes
}

/// Wraps bytes with a 1-byte leading offset and returns the unaligned sub-slice, mirroring upstream `unaligned()`.
#[cfg(test)]
pub(crate) fn unaligned_slice(data: &[u8]) -> Vec<u8> {
    let mut buf = Vec::with_capacity(data.len() + 1);
    buf.push(0xAA);
    buf.extend_from_slice(data);
    buf
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn read_position_sample_points_filters_window_and_level() {
        let ticks = pack_int32(&[50, 100, 150, 200]);
        let x = pack_float32(&[1.0, 2.0, 3.0, 4.0]);
        let y = pack_float32(&[10.0, 20.0, 30.0, 40.0]);
        let z = pack_float32(&[100.0, -50.0, 50.0, 100.0]);

        let upper = read_position_sample_points(
            &ticks,
            &x,
            &y,
            &z,
            PositionSampleReadOptions {
                start_tick: 100,
                end_tick: Some(150),
                threshold_z: Some(0.0),
                radar_level: RadarLevel::Upper,
            },
        )
        .unwrap();
        assert_eq!(upper, vec![Point { x: 3.0, y: 30.0 }]);

        let lower = read_position_sample_points(
            &ticks,
            &x,
            &y,
            &z,
            PositionSampleReadOptions {
                start_tick: 100,
                end_tick: None,
                threshold_z: Some(0.0),
                radar_level: RadarLevel::Lower,
            },
        )
        .unwrap();
        assert_eq!(lower, vec![Point { x: 2.0, y: 20.0 }]);
    }

    #[test]
    fn decode_packed_positions_rejects_bad_length() {
        let err = decode_packed_positions(&[0, 0, 0], &[], &[], &[]).unwrap_err();
        assert!(matches!(
            err,
            DatabasePart2Error::UnalignedPackedBuffer {
                field: "ticks",
                byte_len: 3
            }
        ));
    }
}
