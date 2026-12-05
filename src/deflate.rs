//! Bounded, pure-Rust zlib/DEFLATE and Qt qCompress decoding.
//!
//! Kept separate from proxy/config parsing so the compression boundary can be
//! audited and tested independently. Output allocation is always capped by caller.

fn is_zlib_cmf_flg(cmf: u8, flg: u8) -> bool {
    (cmf & 0x0f) == 8
        && (cmf >> 4) <= 7
        && (flg & 0x20) == 0
        && ((u16::from(cmf) << 8) | u16::from(flg)).is_multiple_of(31)
}

pub(crate) fn looks_like_zlib_or_qt(data: &[u8]) -> bool {
    if data.len() < 6 {
        return false;
    }
    if is_zlib_cmf_flg(data[0], data[1]) {
        return true;
    }
    data.len() >= 10 && is_zlib_cmf_flg(data[4], data[5])
}

fn compute_adler32(bytes: &[u8]) -> u32 {
    const MOD_ADLER: u32 = 65521;
    let mut s1: u32 = 1;
    let mut s2: u32 = 0;
    for chunk in bytes.chunks(5552) {
        for &b in chunk {
            s1 += u32::from(b);
            s2 += s1;
        }
        s1 %= MOD_ADLER;
        s2 %= MOD_ADLER;
    }
    (s2 << 16) | s1
}

struct DeflateReader<'a> {
    bytes: &'a [u8],
    pos: usize,
    bit_buf: u32,
    bit_cnt: u8,
}

impl<'a> DeflateReader<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self {
            bytes,
            pos: 0,
            bit_buf: 0,
            bit_cnt: 0,
        }
    }

    #[inline]
    fn ensure(&mut self, n: u8) -> Option<()> {
        while self.bit_cnt < n {
            if self.pos >= self.bytes.len() {
                return None;
            }
            self.bit_buf |= u32::from(self.bytes[self.pos]) << self.bit_cnt;
            self.pos += 1;
            self.bit_cnt += 8;
        }
        Some(())
    }

    #[inline]
    fn read_bits(&mut self, n: u8) -> Option<u32> {
        if n == 0 {
            return Some(0);
        }
        self.ensure(n)?;
        let mask = (1u32 << n) - 1;
        let val = self.bit_buf & mask;
        self.bit_buf >>= n;
        self.bit_cnt -= n;
        Some(val)
    }

    /// Discard partial bits from the current byte and rewind any full unread bytes
    /// already pulled into `bit_buf`.
    fn align_byte(&mut self) {
        let discard = self.bit_cnt & 7;
        if discard > 0 {
            self.bit_buf >>= discard;
            self.bit_cnt -= discard;
        }
        let whole_bytes = (self.bit_cnt / 8) as usize;
        self.pos = self.pos.saturating_sub(whole_bytes);
        self.bit_buf = 0;
        self.bit_cnt = 0;
    }
}

struct HuffTable {
    max_bits: u8,
    counts: [u16; 16],
    offsets: [u16; 16],
    symbols: Vec<u16>,
}

impl HuffTable {
    fn build(lengths: &[u8]) -> Option<Self> {
        const MAX_BITS: usize = 15;
        let mut counts = [0u16; 16];
        let mut max_bits = 0u8;
        for &len in lengths {
            if len as usize > MAX_BITS {
                return None;
            }
            if len > 0 {
                counts[len as usize] = counts[len as usize].checked_add(1)?;
                if len > max_bits {
                    max_bits = len;
                }
            }
        }
        if max_bits == 0 {
            return Some(Self {
                max_bits: 0,
                counts,
                offsets: [0u16; 16],
                symbols: Vec::new(),
            });
        }
        let mut left: i32 = 1;
        for &cnt in &counts[1..=usize::from(max_bits)] {
            left <<= 1;
            left -= i32::from(cnt);
            if left < 0 {
                return None;
            }
        }
        let mut offsets = [0u16; 16];
        let mut total = 0u16;
        for bits in 1..=MAX_BITS {
            offsets[bits] = total;
            total = total.checked_add(counts[bits])?;
        }
        let mut next_slot = offsets;
        let mut symbols = vec![0u16; total as usize];
        for (sym, &len) in lengths.iter().enumerate() {
            if len > 0 {
                let l = len as usize;
                let slot = next_slot[l] as usize;
                symbols[slot] = sym as u16;
                next_slot[l] += 1;
            }
        }
        Some(Self {
            max_bits,
            counts,
            offsets,
            symbols,
        })
    }

    fn decode(&self, reader: &mut DeflateReader<'_>) -> Option<u16> {
        if self.max_bits == 0 {
            return None;
        }
        let mut code: i32 = 0;
        let mut first: i32 = 0;
        for len in 1..=self.max_bits as usize {
            let bit = reader.read_bits(1)? as i32;
            code = (code << 1) | bit;
            let count = i32::from(self.counts[len]);
            if code - count < first {
                let idx = usize::from(self.offsets[len]) + (code - first) as usize;
                return self.symbols.get(idx).copied();
            }
            first = (first + count) << 1;
        }
        None
    }
}

fn build_dynamic_huffman_tables(reader: &mut DeflateReader<'_>) -> Option<(HuffTable, HuffTable)> {
    const CL_ORDER: [usize; 19] = [
        16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15,
    ];

    let hlit = (reader.read_bits(5)? as usize) + 257;
    if hlit > 286 {
        return None;
    }
    let hdist = (reader.read_bits(5)? as usize) + 1;
    if hdist > 32 {
        return None;
    }
    let hclen = (reader.read_bits(4)? as usize) + 4;
    let mut cl_lens = [0u8; 19];
    for &slot in CL_ORDER.iter().take(hclen) {
        cl_lens[slot] = reader.read_bits(3)? as u8;
    }
    let cl_table = HuffTable::build(&cl_lens)?;
    let total = hlit + hdist;
    let mut all_lens = Vec::with_capacity(total);
    while all_lens.len() < total {
        let sym = cl_table.decode(reader)?;
        match sym {
            0..=15 => all_lens.push(sym as u8),
            16 => {
                let &prev = all_lens.last()?;
                let rep = (reader.read_bits(2)? as usize) + 3;
                if all_lens.len() + rep > total {
                    return None;
                }
                all_lens.resize(all_lens.len() + rep, prev);
            }
            17 => {
                let rep = (reader.read_bits(3)? as usize) + 3;
                if all_lens.len() + rep > total {
                    return None;
                }
                all_lens.resize(all_lens.len() + rep, 0);
            }
            18 => {
                let rep = (reader.read_bits(7)? as usize) + 11;
                if all_lens.len() + rep > total {
                    return None;
                }
                all_lens.resize(all_lens.len() + rep, 0);
            }
            _ => return None,
        }
    }
    if all_lens.get(256).copied().unwrap_or(0) == 0 {
        return None;
    }

    Some((
        HuffTable::build(&all_lens[..hlit])?,
        HuffTable::build(&all_lens[hlit..])?,
    ))
}

fn fixed_huffman_tables() -> &'static (HuffTable, HuffTable) {
    static TABLES: std::sync::OnceLock<(HuffTable, HuffTable)> = std::sync::OnceLock::new();
    TABLES.get_or_init(|| {
        let mut lit_lens = [0u8; 288];
        lit_lens[..144].fill(8);
        lit_lens[144..256].fill(9);
        lit_lens[256..280].fill(7);
        lit_lens[280..288].fill(8);
        let dist_lens = [5u8; 32];

        (
            HuffTable::build(&lit_lens).expect("RFC 1951 fixed literal table is valid"),
            HuffTable::build(&dist_lens).expect("RFC 1951 fixed distance table is valid"),
        )
    })
}

/// Appends an LZ77 back-reference using geometrically growing slice copies.
///
/// A match may overlap its own output (for example, distance=1 repeats one byte).
/// Copying the already-produced prefix in doubling chunks preserves that semantics
/// while avoiding one bounds check and one push per decompressed byte.
fn append_deflate_match(out: &mut Vec<u8>, distance: usize, copy_len: usize) -> Option<()> {
    let initial_len = out.len();
    if distance == 0 || distance > initial_len {
        return None;
    }
    initial_len.checked_add(copy_len)?;
    out.try_reserve(copy_len).ok()?;

    let source_start = initial_len - distance;
    let mut copied = 0usize;
    while copied < copy_len {
        let available = distance.checked_add(copied)?;
        let chunk = available.min(copy_len - copied);
        let source_end = source_start.checked_add(chunk)?;
        debug_assert!(source_end <= out.len());
        out.extend_from_within(source_start..source_end);
        copied = copied.checked_add(chunk)?;
    }
    Some(())
}

/// Pure-Rust RFC 1950 zlib + RFC 1951 DEFLATE (stored/fixed/dynamic) + Qt `qCompress`
/// decompressor with strict uncompressed upper-bound enforcement (`max_size`).
pub(crate) fn inflate_zlib_bounded(data: &[u8], max_size: usize) -> Option<Vec<u8>> {
    if max_size == 0 || data.len() < 8 {
        return None;
    }

    let raw_zlib_header = is_zlib_cmf_flg(data[0], data[1]);
    let qt_zlib_header = data.len() >= 12 && is_zlib_cmf_flg(data[4], data[5]);
    let (has_qt_header, size_hint, zlib_slice) =
        if !raw_zlib_header && qt_zlib_header {
            let declared = u32::from_be_bytes([data[0], data[1], data[2], data[3]]) as usize;
            // Qt treats this field as an initial output-buffer size hint, not an
            // exact length assertion. Never trust it for an unbounded allocation.
            (
                true,
                Some(declared.min(max_size).min(64 * 1024)),
                &data[4..],
            )
        } else {
            (false, None, data)
        };

    if zlib_slice.len() < 8 {
        return None;
    }
    let cmf = zlib_slice[0];
    let flg = zlib_slice[1];
    if !is_zlib_cmf_flg(cmf, flg) {
        return None;
    }
    let window_size = 1usize << (usize::from(cmf >> 4) + 8);
    let out_limit = max_size;
    let expected_adler = u32::from_be_bytes([
        zlib_slice[zlib_slice.len() - 4],
        zlib_slice[zlib_slice.len() - 3],
        zlib_slice[zlib_slice.len() - 2],
        zlib_slice[zlib_slice.len() - 1],
    ]);
    let deflate_bytes = &zlib_slice[2..zlib_slice.len() - 4];

    const LENGTH_BASE: [u16; 29] = [
        3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115,
        131, 163, 195, 227, 258,
    ];
    const LENGTH_EXTRA: [u8; 29] = [
        0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0,
    ];
    const DIST_BASE: [u16; 30] = [
        1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537,
        2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577,
    ];
    const DIST_EXTRA: [u8; 30] = [
        0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12,
        13, 13,
    ];

    let mut reader = DeflateReader::new(deflate_bytes);
    let initial_capacity = size_hint.unwrap_or_else(|| out_limit.min(4096));
    let mut out = Vec::with_capacity(initial_capacity);

    loop {
        let bfinal = reader.read_bits(1)?;
        let btype = reader.read_bits(2)?;
        match btype {
            0 => {
                reader.align_byte();
                if reader.pos.checked_add(4)? > deflate_bytes.len() {
                    return None;
                }
                let len =
                    u16::from_le_bytes([deflate_bytes[reader.pos], deflate_bytes[reader.pos + 1]]);
                let nlen = u16::from_le_bytes([
                    deflate_bytes[reader.pos + 2],
                    deflate_bytes[reader.pos + 3],
                ]);
                reader.pos += 4;
                if (len ^ nlen) != 0xFFFF {
                    return None;
                }
                let n = usize::from(len);
                if out.len().checked_add(n)? > out_limit {
                    return None;
                }
                if reader.pos.checked_add(n)? > deflate_bytes.len() {
                    return None;
                }
                out.extend_from_slice(&deflate_bytes[reader.pos..reader.pos + n]);
                reader.pos += n;
            }
            1 | 2 => {
                let dynamic_tables = if btype == 2 {
                    Some(build_dynamic_huffman_tables(&mut reader)?)
                } else {
                    None
                };
                let (lit_table, dist_table): (&HuffTable, &HuffTable) =
                    match dynamic_tables.as_ref() {
                        Some((lit_table, dist_table)) => (lit_table, dist_table),
                        None => {
                            let tables = fixed_huffman_tables();
                            (&tables.0, &tables.1)
                        }
                    };

                loop {
                    let sym = lit_table.decode(&mut reader)?;
                    if sym < 256 {
                        if out.len() >= out_limit {
                            return None;
                        }
                        out.push(sym as u8);
                    } else if sym == 256 {
                        break;
                    } else if sym <= 285 {
                        let idx = usize::from(sym - 257);
                        let copy_len = usize::from(LENGTH_BASE[idx])
                            + (reader.read_bits(LENGTH_EXTRA[idx])? as usize);
                        let dist_sym = dist_table.decode(&mut reader)?;
                        if dist_sym >= 30 {
                            return None;
                        }
                        let didx = usize::from(dist_sym);
                        let distance = usize::from(DIST_BASE[didx])
                            + (reader.read_bits(DIST_EXTRA[didx])? as usize);
                        if distance == 0 || distance > out.len() || distance > window_size {
                            return None;
                        }
                        if out.len().checked_add(copy_len)? > out_limit {
                            return None;
                        }
                        append_deflate_match(&mut out, distance, copy_len)?;
                    } else {
                        return None;
                    }
                }
            }
            _ => return None,
        }
        if bfinal == 1 {
            break;
        }
    }

    reader.align_byte();
    if reader.pos != deflate_bytes.len() {
        return None;
    }
    if has_qt_header && out.is_empty() {
        return None;
    }
    if out.len() > max_size {
        return None;
    }
    if compute_adler32(&out) != expected_adler {
        return None;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::{append_deflate_match, inflate_zlib_bounded, looks_like_zlib_or_qt};

    const ZLIB_HELLO: &[u8] = &[
        0x78, 0x9c, 0xf3, 0x48, 0xcd, 0xc9, 0xc9, 0xd7, 0x51, 0xa8, 0xca, 0xc9, 0x4c, 0x52, 0x04,
        0x00, 0x1b, 0x65, 0x04, 0x13,
    ];

    #[test]
    fn qt_qcompress_size_field_is_only_a_bounded_capacity_hint() {
        for hint in [0u32, 11, 12, 13, 255, 0x00ff_ffff, 0x0100_0000] {
            let mut framed = hint.to_be_bytes().to_vec();
            framed.extend_from_slice(ZLIB_HELLO);
            assert!(looks_like_zlib_or_qt(&framed));
            assert_eq!(
                inflate_zlib_bounded(&framed, 12).as_deref(),
                Some(b"Hello, zlib!".as_slice()),
                "Qt size hint {hint} must not be treated as an exact length"
            );
        }

        let mut oversized_hint = 0x00ff_ffffu32.to_be_bytes().to_vec();
        oversized_hint.extend_from_slice(ZLIB_HELLO);
        let output = inflate_zlib_bounded(&oversized_hint, 4 * 1024 * 1024)
            .expect("oversized Qt hint must not reject a small payload");
        assert_eq!(output, b"Hello, zlib!");
        assert!(output.capacity() <= 64 * 1024);
    }

    #[test]
    fn qt_qcompress_size_hint_255_does_not_break_real_255_byte_payloads() {
        let mut framed = vec![0, 0, 0, 0xff, 0x78, 0x01, 0x01, 0xff, 0x00, 0x00, 0xff];
        framed.extend_from_slice(&[b'A'; 255]);
        framed.extend_from_slice(&[0x62, 0x5f, 0x40, 0xc0]);
        assert_eq!(inflate_zlib_bounded(&framed, 255), Some(vec![b'A'; 255]));
        assert!(inflate_zlib_bounded(&framed, 254).is_none());
    }

    #[test]
    fn overlapping_matches_copy_in_geometric_chunks() {
        let mut distance_one = vec![b'A'];
        append_deflate_match(&mut distance_one, 1, 257).expect("distance-one match");
        assert_eq!(distance_one, vec![b'A'; 258]);

        let mut distance_two = b"AB".to_vec();
        append_deflate_match(&mut distance_two, 2, 7).expect("distance-two match");
        assert_eq!(distance_two, b"ABABABABA");

        let mut distance_three = b"abc".to_vec();
        append_deflate_match(&mut distance_three, 3, 10).expect("distance-three match");
        assert_eq!(distance_three, b"abcabcabcabca");
    }

    #[test]
    fn rejects_invalid_back_reference_distances() {
        let mut output = b"abc".to_vec();
        assert!(append_deflate_match(&mut output, 0, 3).is_none());
        assert!(append_deflate_match(&mut output, 4, 3).is_none());
        assert_eq!(output, b"abc");
    }

    #[test]
    fn fixed_huffman_tables_are_cached_and_well_formed() {
        let first = super::fixed_huffman_tables();
        let second = super::fixed_huffman_tables();

        assert!(std::ptr::eq(first, second));
        assert_eq!(first.0.max_bits, 9);
        assert_eq!(first.1.max_bits, 5);
    }
}
