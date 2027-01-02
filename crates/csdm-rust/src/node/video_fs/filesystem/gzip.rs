//! Pure-Rust RFC 1952 GZIP + RFC 1951 DEFLATE decompressor (zero external crates).
//!
//! Powers `maps::read_map_bomb_damage` for `.json.gz` files using only `std`.

use super::errors::FilesystemError;

const LENGTH_BASE: [u16; 29] = [
    3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131,
    163, 195, 227, 258,
];
const LENGTH_EXTRA: [u8; 29] = [
    0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0,
];
const DIST_BASE: [u16; 30] = [
    1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537,
    2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577,
];
const DIST_EXTRA: [u8; 30] = [
    0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13,
    13,
];
const CODE_LEN_ORDER: [usize; 19] = [
    16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15,
];

/// Computes standard IEEE 802.3 CRC-32 checksum used by GZIP.
pub fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xffff_ffffu32;
    for &byte in data {
        crc ^= byte as u32;
        for _ in 0..8 {
            if (crc & 1) != 0 {
                crc = (crc >> 1) ^ 0xedb8_8320;
            } else {
                crc >>= 1;
            }
        }
    }
    !crc
}

/// Encodes `data` into a valid RFC 1952 GZIP stream using stored DEFLATE blocks.
pub fn gzip_stored(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(data.len() + 24);
    // Standard 10-byte GZIP header (method=DEFLATE, flags=0, mtime=0, xfl=0, os=255)
    out.extend_from_slice(&[0x1f, 0x8b, 0x08, 0x00, 0, 0, 0, 0, 0x00, 0xff]);

    if data.is_empty() {
        out.push(0x01); // BFINAL=1, BTYPE=00
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&(!0u16).to_le_bytes());
    } else {
        let chunks: Vec<&[u8]> = data.chunks(65535).collect();
        for (idx, chunk) in chunks.iter().enumerate() {
            let is_last = idx + 1 == chunks.len();
            out.push(if is_last { 0x01 } else { 0x00 });
            let len = chunk.len() as u16;
            out.extend_from_slice(&len.to_le_bytes());
            out.extend_from_slice(&(!len).to_le_bytes());
            out.extend_from_slice(chunk);
        }
    }

    out.extend_from_slice(&crc32(data).to_le_bytes());
    out.extend_from_slice(&(data.len() as u32).to_le_bytes());
    out
}

/// Decompresses an RFC 1952 GZIP payload into raw bytes and verifies CRC-32 + ISIZE.
pub fn gunzip(input: &[u8]) -> Result<Vec<u8>, FilesystemError> {
    if input.len() < 18 {
        return Err(FilesystemError::GzipError("Truncated gzip input".into()));
    }
    if input[0] != 0x1f || input[1] != 0x8b {
        return Err(FilesystemError::GzipError("Invalid gzip magic bytes".into()));
    }
    if input[2] != 0x08 {
        return Err(FilesystemError::GzipError(
            "Unsupported gzip compression method".into(),
        ));
    }

    let flg = input[3];
    let mut pos = 10usize;

    if (flg & 0x04) != 0 {
        // FEXTRA
        if pos + 2 > input.len() {
            return Err(FilesystemError::GzipError("Truncated FEXTRA".into()));
        }
        let xlen = u16::from_le_bytes([input[pos], input[pos + 1]]) as usize;
        pos += 2 + xlen;
    }
    if (flg & 0x08) != 0 {
        // FNAME
        while pos < input.len() && input[pos] != 0 {
            pos += 1;
        }
        pos += 1;
    }
    if (flg & 0x10) != 0 {
        // FCOMMENT
        while pos < input.len() && input[pos] != 0 {
            pos += 1;
        }
        pos += 1;
    }
    if (flg & 0x02) != 0 {
        // FHCRC
        pos += 2;
    }

    if pos + 8 > input.len() {
        return Err(FilesystemError::GzipError(
            "Truncated gzip header/trailer".into(),
        ));
    }

    let mut reader = BitReader::new(&input[pos..input.len() - 8]);
    let out = inflate(&mut reader)?;

    let trailer_start = input.len() - 8;
    let expected_crc = u32::from_le_bytes([
        input[trailer_start],
        input[trailer_start + 1],
        input[trailer_start + 2],
        input[trailer_start + 3],
    ]);
    let expected_size = u32::from_le_bytes([
        input[trailer_start + 4],
        input[trailer_start + 5],
        input[trailer_start + 6],
        input[trailer_start + 7],
    ]);

    if crc32(&out) != expected_crc {
        return Err(FilesystemError::GzipError("Gzip CRC-32 mismatch".into()));
    }
    if (out.len() as u32) != expected_size {
        return Err(FilesystemError::GzipError("Gzip ISIZE mismatch".into()));
    }

    Ok(out)
}

struct BitReader<'a> {
    data: &'a [u8],
    byte_pos: usize,
    bit_buf: u32,
    bit_count: u8,
}

impl<'a> BitReader<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self {
            data,
            byte_pos: 0,
            bit_buf: 0,
            bit_count: 0,
        }
    }

    fn read_bits(&mut self, n: u8) -> Result<u32, FilesystemError> {
        while self.bit_count < n {
            if self.byte_pos >= self.data.len() {
                return Err(FilesystemError::GzipError("Unexpected EOF in DEFLATE".into()));
            }
            self.bit_buf |= (self.data[self.byte_pos] as u32) << self.bit_count;
            self.byte_pos += 1;
            self.bit_count += 8;
        }
        let mask = if n == 32 { u32::MAX } else { (1u32 << n) - 1 };
        let val = self.bit_buf & mask;
        self.bit_buf >>= n;
        self.bit_count -= n;
        Ok(val)
    }

    fn align_byte(&mut self) {
        let discard = self.bit_count % 8;
        self.bit_buf >>= discard;
        self.bit_count -= discard;
    }

    fn read_aligned_u16(&mut self) -> Result<u16, FilesystemError> {
        let lo = self.read_bits(8)? as u8;
        let hi = self.read_bits(8)? as u8;
        Ok(u16::from_le_bytes([lo, hi]))
    }

    fn read_aligned_bytes(&mut self, len: usize, out: &mut Vec<u8>) -> Result<(), FilesystemError> {
        for _ in 0..len {
            out.push(self.read_bits(8)? as u8);
        }
        Ok(())
    }
}

struct HuffmanTree {
    counts: [u16; 16],
    symbols: Vec<u16>,
}

impl HuffmanTree {
    fn from_lengths(lengths: &[u8]) -> Result<Self, FilesystemError> {
        let mut counts = [0u16; 16];
        for &len in lengths {
            if len as usize >= counts.len() {
                return Err(FilesystemError::GzipError("Invalid Huffman code length".into()));
            }
            if len > 0 {
                counts[len as usize] += 1;
            }
        }

        let mut offsets = [0u16; 16];
        let mut total = 0u16;
        for bits in 1..16 {
            offsets[bits] = total;
            total = total
                .checked_add(counts[bits])
                .ok_or_else(|| FilesystemError::GzipError("Huffman table overflow".into()))?;
        }

        let mut symbols = vec![0u16; total as usize];
        for (sym, &len) in lengths.iter().enumerate() {
            if len > 0 {
                let idx = offsets[len as usize] as usize;
                symbols[idx] = sym as u16;
                offsets[len as usize] += 1;
            }
        }

        Ok(Self { counts, symbols })
    }

    fn decode(&self, reader: &mut BitReader<'_>) -> Result<u16, FilesystemError> {
        let mut code = 0i32;
        let mut first = 0i32;
        let mut index = 0i32;
        for bits in 1..16 {
            code |= reader.read_bits(1)? as i32;
            let count = self.counts[bits] as i32;
            if code - count < first {
                return Ok(self.symbols[(index + (code - first)) as usize]);
            }
            index += count;
            first += count;
            first <<= 1;
            code <<= 1;
        }
        Err(FilesystemError::GzipError("Invalid Huffman code".into()))
    }
}

fn inflate(reader: &mut BitReader<'_>) -> Result<Vec<u8>, FilesystemError> {
    let mut out = Vec::new();
    loop {
        let bfinal = reader.read_bits(1)?;
        let btype = reader.read_bits(2)?;
        match btype {
            0 => {
                reader.align_byte();
                let len = reader.read_aligned_u16()?;
                let nlen = reader.read_aligned_u16()?;
                if len != !nlen {
                    return Err(FilesystemError::GzipError(
                        "Invalid stored block length complement".into(),
                    ));
                }
                reader.read_aligned_bytes(len as usize, &mut out)?;
            }
            1 => {
                let mut lit_lengths = [0u8; 288];
                lit_lengths[0..=143].fill(8);
                lit_lengths[144..=255].fill(9);
                lit_lengths[256..=279].fill(7);
                lit_lengths[280..=287].fill(8);
                let dist_lengths = [5u8; 32];
                let lit_tree = HuffmanTree::from_lengths(&lit_lengths)?;
                let dist_tree = HuffmanTree::from_lengths(&dist_lengths)?;
                decode_huffman_block(reader, &lit_tree, &dist_tree, &mut out)?;
            }
            2 => {
                let hlit = reader.read_bits(5)? as usize + 257;
                let hdist = reader.read_bits(5)? as usize + 1;
                let hclen = reader.read_bits(4)? as usize + 4;

                let mut cl_lengths = [0u8; 19];
                for i in 0..hclen {
                    cl_lengths[CODE_LEN_ORDER[i]] = reader.read_bits(3)? as u8;
                }
                let cl_tree = HuffmanTree::from_lengths(&cl_lengths)?;

                let mut lengths = Vec::with_capacity(hlit + hdist);
                while lengths.len() < hlit + hdist {
                    let sym = cl_tree.decode(reader)?;
                    match sym {
                        0..=15 => lengths.push(sym as u8),
                        16 => {
                            let prev = *lengths.last().ok_or_else(|| {
                                FilesystemError::GzipError("Repeat with no previous length".into())
                            })?;
                            let repeat = reader.read_bits(2)? as usize + 3;
                            for _ in 0..repeat {
                                lengths.push(prev);
                            }
                        }
                        17 => {
                            let repeat = reader.read_bits(3)? as usize + 3;
                            lengths.extend(std::iter::repeat_n(0, repeat));
                        }
                        18 => {
                            let repeat = reader.read_bits(7)? as usize + 11;
                            lengths.extend(std::iter::repeat_n(0, repeat));
                        }
                        _ => {
                            return Err(FilesystemError::GzipError(
                                "Invalid code-length symbol".into(),
                            ));
                        }
                    }
                }
                if lengths.len() > hlit + hdist {
                    return Err(FilesystemError::GzipError(
                        "Code length repeat overflow".into(),
                    ));
                }
                let lit_tree = HuffmanTree::from_lengths(&lengths[..hlit])?;
                let dist_tree = HuffmanTree::from_lengths(&lengths[hlit..])?;
                decode_huffman_block(reader, &lit_tree, &dist_tree, &mut out)?;
            }
            _ => {
                return Err(FilesystemError::GzipError(
                    "Invalid DEFLATE block type 3".into(),
                ));
            }
        }
        if bfinal != 0 {
            break;
        }
    }
    Ok(out)
}

fn decode_huffman_block(
    reader: &mut BitReader<'_>,
    lit_tree: &HuffmanTree,
    dist_tree: &HuffmanTree,
    out: &mut Vec<u8>,
) -> Result<(), FilesystemError> {
    loop {
        let sym = lit_tree.decode(reader)?;
        match sym {
            0..=255 => out.push(sym as u8),
            256 => break,
            257..=285 => {
                let len_idx = (sym - 257) as usize;
                let extra_len = if LENGTH_EXTRA[len_idx] > 0 {
                    reader.read_bits(LENGTH_EXTRA[len_idx])? as usize
                } else {
                    0
                };
                let length = LENGTH_BASE[len_idx] as usize + extra_len;

                let dist_sym = dist_tree.decode(reader)? as usize;
                if dist_sym >= DIST_BASE.len() {
                    return Err(FilesystemError::GzipError("Invalid distance symbol".into()));
                }
                let extra_dist = if DIST_EXTRA[dist_sym] > 0 {
                    reader.read_bits(DIST_EXTRA[dist_sym])? as usize
                } else {
                    0
                };
                let dist = DIST_BASE[dist_sym] as usize + extra_dist;
                if dist == 0 || dist > out.len() {
                    return Err(FilesystemError::GzipError(
                        "Distance exceeds output buffer".into(),
                    ));
                }
                for _ in 0..length {
                    let b = out[out.len() - dist];
                    out.push(b);
                }
            }
            _ => {
                return Err(FilesystemError::GzipError("Invalid literal/length symbol".into()));
            }
        }
    }
    Ok(())
}
