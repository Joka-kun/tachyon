//! Bounded zlib/DEFLATE and Qt qCompress decoding.
//!
//! The DEFLATE bitstream is handled by the maintained pure-Rust miniz_oxide
//! implementation. This module owns only the application-specific framing,
//! output limit, window sizing, and strict end-of-input checks.

use miniz_oxide::inflate::TINFLStatus;
use miniz_oxide::inflate::core::{
    DecompressorOxide, decompress_with_limit,
    inflate_flags::{TINFL_FLAG_COMPUTE_ADLER32, TINFL_FLAG_PARSE_ZLIB_HEADER},
};

#[inline]
fn is_zlib_cmf_flg(cmf: u8, flg: u8) -> bool {
    (cmf & 0x0f) == 8
        && (cmf >> 4) <= 7
        && (flg & 0x20) == 0
        && ((u16::from(cmf) << 8) | u16::from(flg)).is_multiple_of(31)
}

pub(crate) fn looks_like_zlib_or_qt(data: &[u8]) -> bool {
    (data.len() >= 8 && is_zlib_cmf_flg(data[0], data[1]))
        || (data.len() >= 12 && is_zlib_cmf_flg(data[4], data[5]))
}

pub(crate) fn inflate_zlib_bounded(data: &[u8], max_size: usize) -> Option<Vec<u8>> {
    if max_size == 0 || data.len() < 8 {
        return None;
    }

    let raw_zlib_header = is_zlib_cmf_flg(data[0], data[1]);
    let qt_zlib_header = data.len() >= 12 && is_zlib_cmf_flg(data[4], data[5]);
    let (has_qt_header, size_hint, zlib_slice) = if qt_zlib_header && !raw_zlib_header {
        let declared = u32::from_be_bytes([data[0], data[1], data[2], data[3]]) as usize;
        // Qt treats the four-byte field as a capacity hint, not an exact
        // output-size assertion. Clamp untrusted hints before allocating.
        (
            true,
            Some(declared.min(max_size).min(64 * 1024)),
            &data[4..],
        )
    } else if raw_zlib_header {
        (false, None, data)
    } else {
        return None;
    };

    if zlib_slice.len() < 8 || !is_zlib_cmf_flg(zlib_slice[0], zlib_slice[1]) {
        return None;
    }

    // CINFO defines the LZ77 history window. Using a power-of-two wrapping
    // buffer of exactly that size makes miniz_oxide reject distances outside
    // the stream's advertised window instead of silently accepting up to 32 KiB.
    let window_size = 1usize << (usize::from(zlib_slice[0] >> 4) + 8);
    let output_limit = max_size;
    let initial_capacity = size_hint.unwrap_or_else(|| output_limit.min(4096));
    let mut window = vec![0u8; window_size];
    let mut decompressor = Box::new(DecompressorOxide::new());
    let mut output = Vec::with_capacity(initial_capacity);
    let mut input = zlib_slice;
    let mut window_pos = 0usize;

    loop {
        if window_pos == window.len() {
            window_pos = 0;
        }

        let output_room = window.len().checked_sub(window_pos)?;
        // One sentinel byte distinguishes an exact-size stream from a stream
        // that expands beyond the caller's limit, while keeping each write bounded.
        let remaining_output = output_limit.checked_sub(output.len())?;
        let out_max = output_room.min(remaining_output.checked_add(1)?);
        let (status, in_consumed, out_consumed) = decompress_with_limit(
            &mut decompressor,
            input,
            &mut window,
            window_pos,
            out_max,
            TINFL_FLAG_PARSE_ZLIB_HEADER | TINFL_FLAG_COMPUTE_ADLER32,
        );

        if in_consumed > input.len() || out_consumed > out_max {
            return None;
        }
        let output_end = window_pos.checked_add(out_consumed)?;
        if output_end > window.len() || output.len().checked_add(out_consumed)? > output_limit {
            return None;
        }
        output.extend_from_slice(&window[window_pos..output_end]);
        window_pos = output_end;
        input = input.get(in_consumed..)?;

        match status {
            TINFLStatus::Done => {
                // Accept exactly one zlib stream, not a valid stream followed by
                // arbitrary trailing bytes.
                if !input.is_empty() {
                    return None;
                }
                if has_qt_header && output.is_empty() {
                    return None;
                }
                if output.len() > max_size {
                    return None;
                }
                return Some(output);
            }
            TINFLStatus::HasMoreOutput => {
                if in_consumed == 0 && out_consumed == 0 {
                    return None;
                }
            }
            _ => return None,
        }
    }
}
#[cfg(test)]
mod tests {
    use super::{inflate_zlib_bounded, looks_like_zlib_or_qt};

    const ZLIB_HELLO: &[u8] = &[
        0x78, 0x9c, 0xf3, 0x48, 0xcd, 0xc9, 0xc9, 0xd7, 0x51, 0xa8, 0xca, 0xc9, 0x4c, 0x52, 0x04,
        0x00, 0x1b, 0x65, 0x04, 0x13,
    ];

    #[test]
    fn looks_like_requires_a_complete_minimum_frame() {
        assert!(!looks_like_zlib_or_qt(&ZLIB_HELLO[..2]));
        assert!(!looks_like_zlib_or_qt(&ZLIB_HELLO[..7]));
        assert!(looks_like_zlib_or_qt(ZLIB_HELLO));

        let mut qt = vec![0, 0, 0, 12];
        qt.extend_from_slice(ZLIB_HELLO);
        assert!(looks_like_zlib_or_qt(&qt));
        assert!(!looks_like_zlib_or_qt(&qt[..11]));
    }

    #[test]
    fn zlib_output_limit_is_enforced_at_the_exact_boundary() {
        assert!(looks_like_zlib_or_qt(ZLIB_HELLO));
        assert_eq!(
            inflate_zlib_bounded(ZLIB_HELLO, 12).as_deref(),
            Some(b"Hello, zlib!".as_slice())
        );
        assert!(inflate_zlib_bounded(ZLIB_HELLO, 11).is_none());
    }

    #[test]
    fn zlib_rejects_trailing_bytes_and_bad_adler32() {
        let mut trailing = ZLIB_HELLO.to_vec();
        trailing.push(0);
        assert!(inflate_zlib_bounded(&trailing, 12).is_none());

        let mut corrupt_adler = ZLIB_HELLO.to_vec();
        *corrupt_adler.last_mut().expect("zlib trailer") ^= 1;
        assert!(inflate_zlib_bounded(&corrupt_adler, 12).is_none());
    }

    #[test]
    fn zlib_enforces_the_advertised_lz77_window() {
        use base64::Engine;

        // This stream uses a 513-byte back-reference. Its original 1024-byte
        // zlib window is valid; changing only CINFO to 512 bytes must reject it.
        let encoded = base64::engine::general_purpose::STANDARD
            .decode("KM+zWWxSdP33wypGTYvJRs9Yfy/IPt2wadsB9XW6Uye/8pjHs2fXmxt6Z/5b3/x9uuX6V54iJ0mT2x88vpXavfzQcHbu17N306d1sgj4vPq1I631x7t/9wSnLHpl9KDleezNrwod//caJl/yesauz/BcK7XOVqxzmz/Tgt+uRZ+cp2hfDXSdc+m4T8oBdrPjqlIbt/Dyfl4++9kyu3/vwv0y7615Va58RjAlQlziecJ3Lqd8t6D44903r2gcmRO/IbLt7b8rk99HLfv22LbHILeMSf/FyguxvFsCtuRZ9OdO63Q2bje8H24mty3ObEGvwtSFQa3NCuyXmq+wyxpWcM+zM9i88KXwuYV5b27Z7m84PnWb7H2eCSun2M24uphrfaqMZbCdjbDD1ll8Nx22XTlysOp6gUMs3+km7xJujt6vV9sXuulGC7evWyTDWvNBttD3zI7y3vVp+7e/fvVpfkLgJb8fTFsvCkdoz9zX7mbMmT9X7OShAFNtj+OrWueJJgZPnT5pm8uxBJavN7aF80cv9Arms2bcr7BnVp5fvYPZ8h9mqofbZtls+vTftm77yw1ayjp/57cXhy27u3Lpn3MLolLeFmzafPFwjv8jxzudK2wWdzxu8+osX+lp3znt1dkz3CsurjH4m31zy0q5MxGsHY1Oq698/r6WTbjAtnM5Z/ar3r0aCawG/isK3maGz9O+6mLO13VNLK7s47r1GxfZjCaA0QQwmgBGcAIAAKbpEzw=")
            .expect("valid 1024-byte-window zlib fixture");
        assert_eq!(
            inflate_zlib_bounded(&encoded, 1539).as_ref().map(Vec::len),
            Some(1539)
        );

        let mut too_small = encoded;
        too_small[0] = 0x18;
        too_small[1] = 0xd3; // Valid FCHECK for CINFO=1 (512-byte window).
        assert!(inflate_zlib_bounded(&too_small, 1539).is_none());
    }

    #[test]
    fn small_advertised_window_wraps_repeated_output_without_losing_history() {
        use base64::Engine;

        // 4 KiB of repeated bytes, compressed into a tiny stream with distance-1
        // matches. Advertise the smallest legal zlib window to exercise many wraps.
        let mut encoded = base64::engine::general_purpose::STANDARD
            .decode("eJztwQENAAAAwqBs71/KHg4oAAAA4N0A/60QPQ==")
            .expect("valid repeated-data zlib fixture");
        encoded[0] = 0x08;
        encoded[1] = 0x1d; // Valid FCHECK for CINFO=0 (256-byte window).

        let expected = vec![b'A'; 4096];
        assert_eq!(
            inflate_zlib_bounded(&encoded, expected.len()).as_deref(),
            Some(expected.as_slice())
        );
        assert!(inflate_zlib_bounded(&encoded, expected.len() - 1).is_none());
    }

    #[test]
    fn empty_qcompress_payload_is_rejected_at_the_vpn_payload_boundary() {
        let empty_header = [0u8; 4];
        assert!(!looks_like_zlib_or_qt(&empty_header));
        assert!(inflate_zlib_bounded(&empty_header, 1024).is_none());

        // A complete zlib encoding of an empty payload is also rejected when
        // wrapped in Qt's four-byte size header.
        let empty_stream = [0x78, 0x9c, 0x03, 0x00, 0x00, 0x00, 0x00, 0x01];
        let mut framed = empty_header.to_vec();
        framed.extend_from_slice(&empty_stream);
        assert!(looks_like_zlib_or_qt(&framed));
        assert!(inflate_zlib_bounded(&framed, 1024).is_none());
    }

    #[test]
    fn qt_qcompress_size_hint_is_not_an_exact_output_limit() {
        for hint in [0u32, 11, 12, 13, 255, u32::MAX] {
            let mut framed = hint.to_be_bytes().to_vec();
            framed.extend_from_slice(ZLIB_HELLO);
            assert!(looks_like_zlib_or_qt(&framed));
            assert_eq!(
                inflate_zlib_bounded(&framed, 12).as_deref(),
                Some(b"Hello, zlib!".as_slice()),
                "Qt size hint {hint} must not be treated as an exact length"
            );
        }
    }

    #[test]
    fn qt_qcompress_accepts_a_real_255_byte_payload() {
        let mut framed = vec![0, 0, 0, 0xff, 0x78, 0x01, 0x01, 0xff, 0x00, 0x00, 0xff];
        framed.extend([b'A'; 255]);
        framed.extend_from_slice(&[0x62, 0x5f, 0x40, 0xc0]);
        assert_eq!(
            inflate_zlib_bounded(&framed, 255),
            Some(std::iter::repeat_n(b'A', 255).collect())
        );
        assert!(inflate_zlib_bounded(&framed, 254).is_none());
    }
}
