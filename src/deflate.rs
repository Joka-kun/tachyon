//! Bounded zlib/DEFLATE and Qt qCompress decoding.
//!
//! The DEFLATE bitstream is handled by the maintained pure-Rust miniz_oxide
//! implementation. This module owns only the application-specific framing,
//! output limit, window sizing, and strict end-of-input checks.

use miniz_oxide::inflate::TINFLStatus;
use miniz_oxide::inflate::core::{
    DecompressorOxide, decompress,
    inflate_flags::{TINFL_FLAG_PARSE_ZLIB_HEADER, TINFL_FLAG_USING_NON_WRAPPING_OUTPUT_BUF},
};

#[inline]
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
    if data[0] == 0 {
        return data.len() >= 10 && is_zlib_cmf_flg(data[4], data[5]);
    }
    is_zlib_cmf_flg(data[0], data[1])
}

pub(crate) fn inflate_zlib_bounded(data: &[u8], max_size: usize) -> Option<Vec<u8>> {
    if max_size == 0 || data.len() < 8 {
        return None;
    }

    let (has_qt_header, expected_exact_len, zlib_slice) = if data[0] == 0 {
        if data.len() < 12 {
            return None;
        }
        let declared = u32::from_be_bytes([data[0], data[1], data[2], data[3]]) as usize;
        if declared == 0xFF {
            (true, None, &data[4..])
        } else if declared == 0 || declared > max_size {
            return None;
        } else {
            (true, Some(declared), &data[4..])
        }
    } else {
        (false, None, data)
    };

    if zlib_slice.len() < 8 || !is_zlib_cmf_flg(zlib_slice[0], zlib_slice[1]) {
        return None;
    }

    let output_limit = expected_exact_len.unwrap_or(max_size);
    // Keep one sentinel byte so an over-limit stream is distinguishable from a
    // stream that finishes exactly at the configured bound.
    let max_output = output_limit.checked_add(1)?;
    let initial_capacity = zlib_slice.len().saturating_mul(2).max(1).min(max_output);
    let mut output = vec![0u8; initial_capacity];
    let mut decompressor = Box::new(DecompressorOxide::new());
    let mut input_pos = 0usize;
    let mut output_pos = 0usize;

    loop {
        let remaining_input = zlib_slice.get(input_pos..)?;
        let (status, input_read, output_written) = decompress(
            &mut decompressor,
            remaining_input,
            &mut output,
            output_pos,
            TINFL_FLAG_PARSE_ZLIB_HEADER | TINFL_FLAG_USING_NON_WRAPPING_OUTPUT_BUF,
        );

        if input_read > remaining_input.len()
            || output_written > output.len().checked_sub(output_pos)?
        {
            return None;
        }
        input_pos = input_pos.checked_add(input_read)?;
        output_pos = output_pos.checked_add(output_written)?;
        if output_pos > output_limit {
            return None;
        }

        match status {
            TINFLStatus::Done => {
                // Accept exactly one zlib stream, not a valid stream followed by
                // arbitrary trailing bytes.
                if input_pos != zlib_slice.len() {
                    return None;
                }
                if let Some(exact) = expected_exact_len
                    && output_pos != exact
                {
                    return None;
                }
                if has_qt_header && output_pos == 0 {
                    return None;
                }
                output.truncate(output_pos);
                return Some(output);
            }
            TINFLStatus::HasMoreOutput => {
                if input_read == 0 && output_written == 0 {
                    return None;
                }
                if output.len() >= max_output {
                    return None;
                }
                let next_capacity = output
                    .len()
                    .saturating_mul(2)
                    .max(output_pos.saturating_add(1))
                    .min(max_output);
                if next_capacity <= output.len() {
                    return None;
                }
                output.resize(next_capacity, 0);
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
        0x00, 0x1b, 0x65, 0x04, 0x19,
    ];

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
    fn qt_qcompress_length_and_unknown_length_framing_are_supported() {
        let mut exact = vec![0, 0, 0, 12];
        exact.extend_from_slice(ZLIB_HELLO);
        assert!(looks_like_zlib_or_qt(&exact));
        assert_eq!(
            inflate_zlib_bounded(&exact, 12).as_deref(),
            Some(b"Hello, zlib!".as_slice())
        );

        let mut unknown = vec![0, 0, 0, 0xff];
        unknown.extend_from_slice(ZLIB_HELLO);
        assert_eq!(
            inflate_zlib_bounded(&unknown, 12).as_deref(),
            Some(b"Hello, zlib!".as_slice())
        );

        exact[3] = 13;
        assert!(inflate_zlib_bounded(&exact, 12).is_none());
    }
}
