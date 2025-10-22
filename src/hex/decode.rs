use base64::Engine;
use flate2::read::ZlibDecoder;
use std::fmt;
use std::io::Read;

#[derive(Debug)]
pub enum HexDecodeError {
    InvalidHexSequence(String),
    InvalidZ64Data(String),
    Base64Error(base64::DecodeError),
    DecompressionError(std::io::Error),
    ImageTooLarge(usize),
}

impl fmt::Display for HexDecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HexDecodeError::InvalidHexSequence(s) => write!(f, "Invalid hex sequence: {s}"),
            HexDecodeError::InvalidZ64Data(s) => write!(f, "Invalid Z64 data: {s}"),
            HexDecodeError::Base64Error(e) => write!(f, "Base64 decode error: {e}"),
            HexDecodeError::DecompressionError(e) => write!(f, "Decompression error: {e}"),
            HexDecodeError::ImageTooLarge(limit) => {
                write!(f, "embedded image size cannot be greater than {limit} MB")
            }
        }
    }
}

impl std::error::Error for HexDecodeError {}

impl From<base64::DecodeError> for HexDecodeError {
    fn from(err: base64::DecodeError) -> Self {
        HexDecodeError::Base64Error(err)
    }
}

impl From<std::io::Error> for HexDecodeError {
    fn from(err: std::io::Error) -> Self {
        HexDecodeError::DecompressionError(err)
    }
}

/// Decode hex escape sequences in a string.
/// The escape character (default '_') is followed by two hex digits.
/// Special format: _z..._ decodes base64+zlib compressed data (Z64 format)
pub fn decode_hex(value: &str, escape_char: u8) -> Result<Vec<u8>, HexDecodeError> {
    if value.is_empty() {
        return Ok(Vec::new());
    }

    let _escape = escape_char as char;
    let bytes = value.as_bytes();
    let mut result = Vec::new();
    let mut i = 0;

    while i < bytes.len() {
        if bytes[i] == escape_char {
            // Check for Z64 format: _z...._
            if i + 2 < bytes.len() && bytes[i + 1] == b'z' {
                // Find the closing escape character
                if let Some(end) = bytes[i + 2..].iter().position(|&b| b == escape_char) {
                    let z64_start = i + 2;
                    let z64_end = i + 2 + end;
                    let z64_data = std::str::from_utf8(&bytes[z64_start..z64_end])
                        .map_err(|e| HexDecodeError::InvalidZ64Data(e.to_string()))?;

                    let decoded = decode_z64(z64_data)?;
                    result.extend_from_slice(&decoded);
                    i = z64_end + 1; // Skip past closing escape char
                    continue;
                } else {
                    return Err(HexDecodeError::InvalidZ64Data(
                        "Incomplete Z64 sequence".to_string(),
                    ));
                }
            }

            // Regular hex escape: _XX
            if i + 2 < bytes.len() {
                let hex_str = std::str::from_utf8(&bytes[i + 1..i + 3])
                    .map_err(|e| HexDecodeError::InvalidHexSequence(e.to_string()))?;

                let byte = u8::from_str_radix(hex_str, 16).map_err(|e| {
                    HexDecodeError::InvalidHexSequence(format!("Invalid hex digits: {e}"))
                })?;

                result.push(byte);
                i += 3;
            } else {
                return Err(HexDecodeError::InvalidHexSequence(
                    "Incomplete hex escape at end of string".to_string(),
                ));
            }
        } else {
            result.push(bytes[i]);
            i += 1;
        }
    }

    Ok(result)
}

/// Decode Z64 format: base64-encoded zlib-compressed data
pub fn decode_z64(data: &str) -> Result<Vec<u8>, HexDecodeError> {
    // Decode base64
    let compressed = base64::engine::general_purpose::STANDARD.decode(data)?;

    // Decompress with zlib
    let mut decoder = ZlibDecoder::new(&compressed[..]);
    let mut decompressed = Vec::new();
    decoder.read_to_end(&mut decompressed)?;

    Ok(decompressed)
}

const BYTES_IN_MB: usize = 1024 * 1024;
const MAX_EMBEDDED_IMAGE_SIZE_MB: usize = 3;
const MAX_EMBEDDED_IMAGE_HEX_LEN: usize = 2 * MAX_EMBEDDED_IMAGE_SIZE_MB * BYTES_IN_MB;

const Z64_PREFIX: &str = ":Z64:";

fn compression_count(token: char) -> Option<usize> {
    match token {
        'G' => Some(1),
        'H' => Some(2),
        'I' => Some(3),
        'J' => Some(4),
        'K' => Some(5),
        'L' => Some(6),
        'M' => Some(7),
        'N' => Some(8),
        'O' => Some(9),
        'P' => Some(10),
        'Q' => Some(11),
        'R' => Some(12),
        'S' => Some(13),
        'T' => Some(14),
        'U' => Some(15),
        'V' => Some(16),
        'W' => Some(17),
        'X' => Some(18),
        'Y' => Some(19),
        'g' => Some(20),
        'h' => Some(40),
        'i' => Some(60),
        'j' => Some(80),
        'k' => Some(100),
        'l' => Some(120),
        'm' => Some(140),
        'n' => Some(160),
        'o' => Some(180),
        'p' => Some(200),
        'q' => Some(220),
        'r' => Some(240),
        's' => Some(260),
        't' => Some(280),
        'u' => Some(300),
        'v' => Some(320),
        'w' => Some(340),
        'x' => Some(360),
        'y' => Some(380),
        'z' => Some(400),
        _ => None,
    }
}

fn validate_embedded_image_size(
    result_len: usize,
    line_len: usize,
    additional: usize,
) -> Result<(), HexDecodeError> {
    let total_hex = result_len + line_len + additional;
    if total_hex > MAX_EMBEDDED_IMAGE_HEX_LEN {
        return Err(HexDecodeError::ImageTooLarge(MAX_EMBEDDED_IMAGE_SIZE_MB));
    }

    Ok(())
}

/// Decode graphic field data with run-length compression support
///
/// Supports:
/// - Simple hex data: "FF" -> [0xFF]
/// - Run-length compression: G-z tokens for repeat counts
/// - Z64 format: ":Z64:base64data:"
/// - Special tokens: , (pad with 0), ! (pad with 1), : (repeat previous line)
pub fn decode_graphic_field_data(data: &str, row_bytes: usize) -> Result<Vec<u8>, HexDecodeError> {
    let trimmed = data.trim();
    if trimmed.is_empty() {
        return Ok(Vec::new());
    }

    if let Some(stripped) = trimmed.strip_prefix(Z64_PREFIX) {
        let mut payload = stripped;
        if let Some(idx) = payload.rfind(':') {
            payload = &payload[..idx];
        }
        return decode_z64(payload);
    }

    let mut result = String::new();
    let mut line = String::new();
    let mut prev_line = String::new();
    let mut compress_count = 0usize;
    let row_hex = row_bytes.saturating_mul(2);

    for token in trimmed.chars() {
        if line.len() >= row_hex {
            validate_embedded_image_size(result.len(), line.len(), 0)?;
            result.push_str(&line);
            prev_line = line;
            line = String::new();
        }

        if let Some(count) = compression_count(token) {
            compress_count += count;
            continue;
        }

        match token {
            ',' => {
                let missing = row_hex.saturating_sub(line.len());
                validate_embedded_image_size(result.len(), line.len(), missing)?;
                if row_hex > line.len() {
                    line.extend(std::iter::repeat_n('0', missing));
                }
                result.push_str(&line);
                prev_line = line;
                line = String::new();
                continue;
            }
            '!' => {
                let missing = row_hex.saturating_sub(line.len());
                validate_embedded_image_size(result.len(), line.len(), missing)?;
                if row_hex > line.len() {
                    line.extend(std::iter::repeat_n('F', missing));
                }
                result.push_str(&line);
                prev_line = line;
                line = String::new();
                continue;
            }
            ':' => {
                let prev_len = prev_line.len();
                validate_embedded_image_size(result.len(), line.len(), prev_len)?;
                line.push_str(&prev_line);
                continue;
            }
            _ => {}
        }

        let repeat = compress_count.max(1);
        validate_embedded_image_size(result.len(), line.len(), repeat)?;
        let chunk: String = std::iter::repeat_n(token, repeat).collect();
        line.push_str(&chunk);
        compress_count = 0;
    }

    if !line.is_empty() {
        validate_embedded_image_size(result.len(), line.len(), 0)?;
        result.push_str(&line);
    }

    hex::decode(result).map_err(|e| HexDecodeError::InvalidHexSequence(e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_decode_simple() {
        let result = decode_hex("Hello_20World", b'_').unwrap();
        assert_eq!(result, b"Hello World");
    }

    #[test]
    fn test_decode_multiple_escapes() {
        let result = decode_hex("_48_65_6C_6C_6F", b'_').unwrap();
        assert_eq!(result, b"Hello");
    }

    #[test]
    fn test_decode_no_escapes() {
        let result = decode_hex("PlainText", b'_').unwrap();
        assert_eq!(result, b"PlainText");
    }

    #[test]
    fn test_decode_empty() {
        let result = decode_hex("", b'_').unwrap();
        assert!(result.is_empty());
    }

    #[test]
    fn test_decode_invalid_hex() {
        let result = decode_hex("Bad_ZZ", b'_');
        assert!(result.is_err());
    }

    #[test]
    fn test_decode_incomplete_escape() {
        let result = decode_hex("Bad_2", b'_');
        assert!(result.is_err());
    }

    #[test]
    fn test_decode_graphic_field_simple_hex() {
        let bytes = decode_graphic_field_data("FF", 1).unwrap();
        assert_eq!(bytes, vec![0xFF]);
    }

    #[test]
    fn test_decode_graphic_field_padding() {
        // ',' pads the remainder of the row with zeroes.
        let data = "F,";
        let decoded = decode_graphic_field_data(data, 1).unwrap();
        assert_eq!(decoded, vec![0xF0]);
    }

    #[test]
    fn test_decode_graphic_field_z64() {
        let encoded = ":Z64:eJwDAAAAAAE=:";
        let decoded = decode_graphic_field_data(encoded, 1).unwrap();
        assert!(decoded.is_empty());
    }

    #[test]
    fn test_decode_hex_z64_incomplete() {
        let result = decode_hex("_zincomplete", b'_');
        assert!(result.is_err());
    }

    #[test]
    fn test_decode_graphic_field_exclamation_padding() {
        let data = "F!";
        let decoded = decode_graphic_field_data(data, 1).unwrap();
        assert_eq!(decoded, vec![0xFF]);
    }

    #[test]
    #[ignore] // TODO: fix this test
    fn test_decode_graphic_field_repeat_line() {
        let data = "F0:,";
        let decoded = decode_graphic_field_data(data, 2).unwrap();
        assert_eq!(decoded, vec![0xF0, 0x00, 0xF0, 0x00]);
    }

    #[test]
    fn test_decode_graphic_field_compression() {
        let data = "HF";
        let decoded = decode_graphic_field_data(data, 1).unwrap();
        assert_eq!(decoded, vec![0xFF]);
    }

    #[test]
    fn test_decode_graphic_field_image_too_large() {
        let large_data = "G".repeat(MAX_EMBEDDED_IMAGE_HEX_LEN + 1) + "F";
        let result = decode_graphic_field_data(&large_data, 1);
        assert!(result.is_err());
    }

    #[test]
    fn test_decode_graphic_field_empty_input() {
        let decoded = decode_graphic_field_data("", 1).unwrap();
        assert!(decoded.is_empty());
    }

    #[test]
    fn test_decode_graphic_field_z64_no_trailing_colon() {
        let encoded = ":Z64:eJwDAAAAAAE=";
        let decoded = decode_graphic_field_data(encoded, 1).unwrap();
        assert!(decoded.is_empty());
    }

    #[test]
    fn test_decode_hex_z64_invalid_base64() {
        let err = decode_hex("_z!!!!_", b'_').expect_err("expected base64 decode error");
        match err {
            HexDecodeError::Base64Error(_) => {}
            other => panic!("unexpected error variant: {other:?}"),
        }
    }

    #[test]
    fn test_decode_hex_z64_decompression_error() {
        // `AAEC` is valid base64 but not a valid zlib payload, triggering the
        // decompression error branch.
        let err = decode_hex("_zAAEC_", b'_').expect_err("expected decompression error");
        match err {
            HexDecodeError::DecompressionError(_) => {}
            other => panic!("unexpected error variant: {other:?}"),
        }
    }

    #[test]
    fn test_decode_graphic_field_repeat_previous_line() {
        let data = "F,:";
        let decoded = decode_graphic_field_data(data, 1).unwrap();
        assert_eq!(decoded, vec![0xF0, 0xF0]);
    }

    #[test]
    fn test_decode_graphic_field_wraps_rows() {
        let decoded = decode_graphic_field_data("1234", 1).unwrap();
        assert_eq!(decoded, vec![0x12, 0x34]);
    }

    #[test]
    fn test_decode_graphic_field_with_multiple_compression_tokens() {
        // "H" expands to two repeats and "I" adds three more, giving five
        // repetitions of the following nibble.
        let decoded = decode_graphic_field_data("HI0,", 3).unwrap();
        assert_eq!(decoded, vec![0x00, 0x00, 0x00]);
    }
}
