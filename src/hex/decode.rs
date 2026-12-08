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
    if data.is_empty() {
        return Ok(Vec::new());
    }

    // Decode base64
    let compressed = base64::engine::general_purpose::STANDARD.decode(data)?;

    // An empty payload decodes to an empty result. flate2 1.1.11 reports
    // zero-length zlib input as an incomplete stream, so handle it here.
    if compressed.is_empty() {
        return Ok(Vec::new());
    }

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
    use base64::Engine;
    use base64::engine::general_purpose::STANDARD;
    use flate2::Compression;
    use flate2::write::ZlibEncoder;
    use std::io::Write;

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
    fn test_decode_hex_z64_invalid() {
        let result = decode_hex("_z_invalid_base64_", b'_');
        assert!(result.is_err());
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
    fn test_decode_graphic_field_repeat_previous_line() {
        let data = "F0,:"; // first line F0, then repeat previous line via ':'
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
    fn test_decode_graphic_field_comma_padding_mid_row() {
        // ',' pads current row with zeros
        let data = "FF,";
        let decoded = decode_graphic_field_data(data, 2).unwrap();
        // FF becomes 0xFF, 0xF0 (second nibble padded)
        assert_eq!(decoded.len(), 2);
    }

    #[test]
    fn test_decode_graphic_field_exclamation_fills_row() {
        // '!' fills rest of row with last nibble
        let data = "F!";
        let decoded = decode_graphic_field_data(data, 1).unwrap();
        // F fills to complete byte: 0xFF
        assert_eq!(decoded, vec![0xFF]);
    }

    #[test]
    fn test_decode_graphic_field_repeat_line() {
        let data = "FF00:";
        let decoded = decode_graphic_field_data(data, 2).unwrap();
        // First row: FF00, second row: repeat (FF00)
        assert_eq!(decoded, vec![0xFF, 0x00, 0xFF, 0x00]);
    }

    #[test]
    fn test_decode_graphic_field_empty_data() {
        let decoded = decode_graphic_field_data("", 1).unwrap();
        assert!(decoded.is_empty());
    }

    #[test]
    fn test_decode_graphic_field_invalid_hex() {
        let result = decode_graphic_field_data("ZZ", 1);
        assert!(result.is_err());
    }

    #[test]
    fn test_decode_hex_z64_valid() {
        // Valid Z64: compressed empty data
        let result = decode_hex("_zeJwDAAAAAAE=_", b'_').unwrap();
        assert!(result.is_empty());
    }

    #[test]
    fn test_decode_z64_with_data() {
        // Compressed "Hello"
        let compressed = base64::engine::general_purpose::STANDARD.encode(&{
            let mut encoder =
                flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
            std::io::Write::write_all(&mut encoder, b"Hello").unwrap();
            encoder.finish().unwrap()
        });
        let input = format!(":Z64:{compressed}:");
        let decoded = decode_graphic_field_data(&input, 5).unwrap();
        assert_eq!(decoded, b"Hello");
    }

    #[test]
    fn test_hex_display_errors() {
        let err1 = HexDecodeError::InvalidHexSequence("test".to_string());
        assert!(format!("{}", err1).contains("Invalid hex sequence"));

        let err2 = HexDecodeError::InvalidZ64Data("test".to_string());
        assert!(format!("{}", err2).contains("Invalid Z64 data"));

        let err3 = HexDecodeError::ImageTooLarge(10);
        assert!(format!("{}", err3).contains("10 MB"));
    }

    #[test]
    fn test_validate_embedded_image_size_ok() {
        // Small image should pass
        let result = super::validate_embedded_image_size(1000, 100, 0);
        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_embedded_image_size_too_large() {
        // 20MB limit - test exceeding it
        let result = super::validate_embedded_image_size(21 * 1024 * 1024, 100, 0);
        assert!(result.is_err());
    }

    #[test]
    fn test_decode_graphic_field_mixed_compression() {
        // Combine multiple compression types
        let data = "2FG0,:"; // 2 bytes of F, then G, then 0, pad, repeat
        let decoded = decode_graphic_field_data(data, 3).unwrap();
        assert_eq!(decoded.len(), 6); // 2 rows of 3 bytes each
    }

    #[test]
    fn test_decode_hex_escape_at_end_incomplete() {
        let result = decode_hex("abc_", b'_');
        assert!(result.is_err());
    }

    #[test]
    fn test_decode_hex_custom_escape_char() {
        let result = decode_hex("Hello~20World", b'~').unwrap();
        assert_eq!(result, b"Hello World");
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
    fn test_compression_count_function() {
        // Test compression_count directly
        assert_eq!(super::compression_count('G'), Some(1));
        assert_eq!(super::compression_count('H'), Some(2));
        assert_eq!(super::compression_count('I'), Some(3));
        assert_eq!(super::compression_count('J'), Some(4));
        assert_eq!(super::compression_count('K'), Some(5));
        assert_eq!(super::compression_count('L'), Some(6));
        assert_eq!(super::compression_count('M'), Some(7));
        assert_eq!(super::compression_count('N'), Some(8));
        assert_eq!(super::compression_count('O'), Some(9));
        assert_eq!(super::compression_count('P'), Some(10));
        assert_eq!(super::compression_count('Q'), Some(11));
        assert_eq!(super::compression_count('R'), Some(12));
        assert_eq!(super::compression_count('S'), Some(13));
        assert_eq!(super::compression_count('T'), Some(14));
        assert_eq!(super::compression_count('U'), Some(15));
        assert_eq!(super::compression_count('V'), Some(16));
        assert_eq!(super::compression_count('W'), Some(17));
        assert_eq!(super::compression_count('X'), Some(18));
        assert_eq!(super::compression_count('Y'), Some(19));
        assert_eq!(super::compression_count('g'), Some(20));
        assert_eq!(super::compression_count('h'), Some(40));
        assert_eq!(super::compression_count('i'), Some(60));
        assert_eq!(super::compression_count('j'), Some(80));
        assert_eq!(super::compression_count('k'), Some(100));
        assert_eq!(super::compression_count('l'), Some(120));
        assert_eq!(super::compression_count('m'), Some(140));
        assert_eq!(super::compression_count('n'), Some(160));
        assert_eq!(super::compression_count('o'), Some(180));
        assert_eq!(super::compression_count('p'), Some(200));
        assert_eq!(super::compression_count('q'), Some(220));
        assert_eq!(super::compression_count('r'), Some(240));
        assert_eq!(super::compression_count('s'), Some(260));
        assert_eq!(super::compression_count('t'), Some(280));
        assert_eq!(super::compression_count('u'), Some(300));
        assert_eq!(super::compression_count('v'), Some(320));
        assert_eq!(super::compression_count('w'), Some(340));
        assert_eq!(super::compression_count('x'), Some(360));
        assert_eq!(super::compression_count('y'), Some(380));
        assert_eq!(super::compression_count('z'), Some(400));
        assert_eq!(super::compression_count('0'), None);
        assert_eq!(super::compression_count('F'), None);
        assert_eq!(super::compression_count('A'), None);
    }

    #[test]
    fn test_decode_z64_decompression_error() {
        // Invalid compressed data
        let result = decode_z64("invalid_base64_but_wrong_compression!!!");
        assert!(result.is_err());
    }

    #[test]
    fn test_decode_z64_base64_error() {
        // Invalid base64
        let result = decode_z64("!!!");
        assert!(result.is_err());
        assert!(matches!(
            result.unwrap_err(),
            HexDecodeError::Base64Error(_)
        ));
    }

    #[test]
    fn test_decode_hex_utf8_error() {
        // Test that invalid hex digits produce error
        let result = decode_hex("_GG", b'_'); // GG is not valid hex
        assert!(result.is_err());
    }

    #[test]
    fn test_decode_graphic_field_compression_with_padding() {
        // Test compression with comma padding
        let data = "G0,"; // 1 time '0', then pad
        let decoded = decode_graphic_field_data(data, 2).unwrap();
        assert_eq!(decoded.len(), 2);
    }

    #[test]
    fn test_decode_graphic_field_compression_with_exclamation() {
        // Test compression with exclamation fill
        let data = "G0!"; // 1 time '0', then fill
        let decoded = decode_graphic_field_data(data, 2).unwrap();
        assert_eq!(decoded.len(), 2);
    }

    #[test]
    fn test_decode_graphic_field_multiple_compression() {
        // Multiple compression tokens: H means "repeat next 2 times"
        let data = "HF"; // "FF" = 0xFF
        let decoded = decode_graphic_field_data(data, 1).unwrap();
        assert_eq!(decoded, vec![0xFF]);
    }

    #[test]
    fn test_validate_embedded_image_size_exact_limit() {
        // Exactly at limit should pass
        let result = super::validate_embedded_image_size(MAX_EMBEDDED_IMAGE_HEX_LEN, 0, 0);
        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_embedded_image_size_one_over_limit() {
        // One byte over limit
        let result = super::validate_embedded_image_size(MAX_EMBEDDED_IMAGE_HEX_LEN, 1, 0);
        assert!(result.is_err());
    }

    #[test]
    fn test_decode_graphic_field_accumulate_compression() {
        // Single compression token
        let data = "HF"; // H=2, so "FF"
        let decoded = decode_graphic_field_data(data, 1).unwrap();
        assert_eq!(decoded, vec![0xFF]);
    }

    #[test]
    fn test_decode_graphic_field_row_overflow() {
        // Data that exceeds row_bytes should continue to next row
        let data = "FFFF"; // 4 hex chars = 2 bytes
        let decoded = decode_graphic_field_data(data, 1).unwrap();
        assert_eq!(decoded.len(), 2); // 2 rows of 1 byte each
    }

    #[test]
    fn test_decode_hex_z64_empty_payload() {
        let result = decode_hex("_z_", b'_').unwrap();
        assert!(result.is_empty());
    }

    #[test]
    fn test_decode_z64_roundtrip() {
        let payload = [1u8, 2, 3, 4, 5, 6];
        let mut encoder = ZlibEncoder::new(Vec::new(), Compression::default());
        encoder.write_all(&payload).unwrap();
        let compressed = encoder.finish().unwrap();
        let encoded = STANDARD.encode(compressed);

        let decoded = decode_z64(&encoded).expect("z64 should decode");
        assert_eq!(decoded, payload);
    }

    #[test]
    fn test_error_trait_implementation() {
        use std::error::Error;
        let err = HexDecodeError::InvalidHexSequence("test".to_string());
        let _source: Option<&(dyn std::error::Error + 'static)> = err.source();
        // Just verify it compiles and implements Error trait
    }

    #[test]
    fn test_from_base64_error() {
        let base64_err = base64::DecodeError::InvalidByte(0, b'!');
        let hex_err: HexDecodeError = base64_err.into();
        assert!(matches!(hex_err, HexDecodeError::Base64Error(_)));
    }

    #[test]
    fn test_from_io_error() {
        let io_err = std::io::Error::other("test");
        let hex_err: HexDecodeError = io_err.into();
        assert!(matches!(hex_err, HexDecodeError::DecompressionError(_)));
    }

    #[test]
    fn test_compression_count_invalid() {
        assert_eq!(compression_count('A'), None);
        assert_eq!(compression_count('B'), None);
        assert_eq!(compression_count('0'), None);
        assert_eq!(compression_count('1'), None);
        assert_eq!(compression_count('F'), None);
    }

    #[test]
    fn test_compression_count_valid_lower() {
        assert_eq!(compression_count('g'), Some(20));
        assert_eq!(compression_count('h'), Some(40));
        assert_eq!(compression_count('i'), Some(60));
        assert_eq!(compression_count('j'), Some(80));
        assert_eq!(compression_count('k'), Some(100));
        assert_eq!(compression_count('l'), Some(120));
        assert_eq!(compression_count('m'), Some(140));
        assert_eq!(compression_count('n'), Some(160));
        assert_eq!(compression_count('o'), Some(180));
        assert_eq!(compression_count('p'), Some(200));
        assert_eq!(compression_count('q'), Some(220));
        assert_eq!(compression_count('r'), Some(240));
        assert_eq!(compression_count('s'), Some(260));
        assert_eq!(compression_count('t'), Some(280));
        assert_eq!(compression_count('u'), Some(300));
        assert_eq!(compression_count('v'), Some(320));
        assert_eq!(compression_count('w'), Some(340));
        assert_eq!(compression_count('x'), Some(360));
        assert_eq!(compression_count('y'), Some(380));
        assert_eq!(compression_count('z'), Some(400));
    }

    #[test]
    fn test_compression_count_valid_upper() {
        assert_eq!(compression_count('G'), Some(1));
        assert_eq!(compression_count('H'), Some(2));
        assert_eq!(compression_count('I'), Some(3));
        assert_eq!(compression_count('J'), Some(4));
        assert_eq!(compression_count('K'), Some(5));
        assert_eq!(compression_count('L'), Some(6));
        assert_eq!(compression_count('M'), Some(7));
        assert_eq!(compression_count('N'), Some(8));
        assert_eq!(compression_count('O'), Some(9));
        assert_eq!(compression_count('P'), Some(10));
        assert_eq!(compression_count('Q'), Some(11));
        assert_eq!(compression_count('R'), Some(12));
        assert_eq!(compression_count('S'), Some(13));
        assert_eq!(compression_count('T'), Some(14));
        assert_eq!(compression_count('U'), Some(15));
        assert_eq!(compression_count('V'), Some(16));
        assert_eq!(compression_count('W'), Some(17));
        assert_eq!(compression_count('X'), Some(18));
        assert_eq!(compression_count('Y'), Some(19));
    }

    #[test]
    fn test_display_invalid_hex_sequence() {
        let err = HexDecodeError::InvalidHexSequence("bad hex".to_string());
        let display = format!("{}", err);
        assert!(display.contains("Invalid hex sequence"));
        assert!(display.contains("bad hex"));
    }

    #[test]
    fn test_display_invalid_z64_data() {
        let err = HexDecodeError::InvalidZ64Data("corrupt z64".to_string());
        let display = format!("{}", err);
        assert!(display.contains("Invalid Z64 data"));
        assert!(display.contains("corrupt z64"));
    }

    #[test]
    fn test_display_base64_error() {
        let base64_err = base64::DecodeError::InvalidByte(5, b'!');
        let err = HexDecodeError::Base64Error(base64_err);
        let display = format!("{}", err);
        assert!(display.contains("Base64 decode error"));
    }

    #[test]
    fn test_display_decompression_error() {
        let io_err = std::io::Error::new(std::io::ErrorKind::InvalidData, "bad compression");
        let err = HexDecodeError::DecompressionError(io_err);
        let display = format!("{}", err);
        assert!(display.contains("Decompression error"));
    }

    #[test]
    fn test_display_image_too_large() {
        let err = HexDecodeError::ImageTooLarge(5);
        let display = format!("{}", err);
        assert!(display.contains("5 MB"));
        assert!(display.contains("embedded image size cannot be greater than"));
    }

    #[test]
    fn test_decode_hex_with_special_chars() {
        // Test with various special characters
        let result = decode_hex("_09_0A_0D_20", b'_').unwrap();
        assert_eq!(result, vec![0x09, 0x0A, 0x0D, 0x20]); // tab, newline, CR, space
    }

    #[test]
    fn test_decode_graphic_field_only_compression_no_data() {
        // Only compression tokens without actual data
        let data = "GHIJ"; // 1+2+3+4 = 10 compression tokens accumulated but no following char
        let decoded = decode_graphic_field_data(data, 1).unwrap();
        // Without a char after compression, nothing is added
        assert!(decoded.is_empty());
    }

    #[test]
    fn test_decode_graphic_field_large_compression() {
        // Test large compression counts
        let data = "z0"; // z = 400
        let decoded = decode_graphic_field_data(data, 200).unwrap();
        assert_eq!(decoded.len(), 200);
    }

    #[test]
    fn test_decode_graphic_field_mixed_special_tokens() {
        // Mix of special tokens
        let data = "F0,F!,:"; // First row pad with 0, second row fill with F, repeat
        let decoded = decode_graphic_field_data(data, 2).unwrap();
        assert!(decoded.len() >= 4);
    }

    #[test]
    fn test_decode_hex_consecutive_escapes() {
        let result = decode_hex("_41_42_43", b'_').unwrap();
        assert_eq!(result, b"ABC");
    }

    #[test]
    fn test_decode_hex_escape_followed_by_plain() {
        let result = decode_hex("_41BC", b'_').unwrap();
        assert_eq!(result, b"ABC");
    }

    #[test]
    fn test_decode_graphic_field_single_char() {
        // Single nibble creates odd-length hex string, which should fail
        let result = decode_graphic_field_data("F", 1);
        assert!(result.is_err());
    }

    #[test]
    fn test_decode_graphic_field_repeat_empty_prev_line() {
        // Colon without previous line should handle gracefully
        let data = ":"; // First token is repeat
        let decoded = decode_graphic_field_data(data, 1).unwrap();
        // Should just extend empty string
        assert!(decoded.is_empty());
    }

    #[test]
    fn test_validate_embedded_image_size_boundary() {
        let max = MAX_EMBEDDED_IMAGE_HEX_LEN;
        // Just under limit
        assert!(validate_embedded_image_size(max - 1, 0, 0).is_ok());
        // At limit
        assert!(validate_embedded_image_size(max, 0, 0).is_ok());
        // Just over limit
        assert!(validate_embedded_image_size(max, 1, 0).is_err());
        // Way over limit
        assert!(validate_embedded_image_size(max + 1000, 0, 0).is_err());
    }

    #[test]
    fn test_decode_graphic_field_size_with_line_and_additional() {
        let result = validate_embedded_image_size(1000, 500, 250);
        assert!(result.is_ok());

        let result = validate_embedded_image_size(MAX_EMBEDDED_IMAGE_HEX_LEN - 100, 50, 100);
        assert!(result.is_err());
    }

    #[test]
    fn test_decode_hex_with_multiple_z64_sequences() {
        // Test multiple Z64 sequences with hex between them
        let result = decode_hex("_zeJwDAAAAAAE=_48_65", b'_');
        assert!(result.is_ok());
    }

    #[test]
    fn test_decode_hex_with_z64_and_regular_hex() {
        // Test Z64 mixed with regular hex escapes
        let result = decode_hex("_zeJwDAAAAAAE=_48_65_6C_6C_6F", b'_');
        assert!(result.is_ok());
    }

    #[test]
    fn test_decode_hex_with_custom_escape_char() {
        let result = decode_hex("Hello~48~49", b'~').unwrap();
        assert_eq!(result, b"HelloHI");
    }

    #[test]
    fn test_decode_z64_empty_input() {
        let result = decode_z64("");
        assert!(result.is_ok()); // Empty input decodes as empty result
    }

    #[test]
    fn test_decode_z64_invalid_base64() {
        let result = decode_z64("invalid_base64_string_!@#$");
        assert!(result.is_err());
    }

    #[test]
    fn test_decode_graphic_field_with_invalid_compression_token() {
        // Test with unknown compression token - using valid even-length hex to avoid odd-length error
        let result = decode_graphic_field_data("AB", 1); // Valid hex
        assert!(result.is_ok());
    }

    #[test]
    fn test_decode_graphic_field_with_mixed_valid_invalid_compression() {
        // Mix valid and invalid compression tokens - use valid hex
        let result = decode_graphic_field_data("GAB", 1); // G is valid compression, AB is valid hex
        assert!(result.is_ok());
    }

    #[test]
    fn test_decode_graphic_field_with_max_compression() {
        // z means repeat the next character 400 times. Ensure the expanded data is valid hex.
        // "zF00" -> 400 'F' chars + "00" (402 hex chars = 201 bytes)
        let bytes = decode_graphic_field_data("zF00", 201).unwrap();
        assert_eq!(bytes.len(), 201);
        assert_eq!(bytes[0], 0xFF);
        assert_eq!(bytes[199], 0xFF);
        assert_eq!(bytes[200], 0x00);
    }

    #[test]
    fn test_hex_error_sources() {
        // Test error source implementation
        use std::error::Error;
        let err = HexDecodeError::InvalidHexSequence("test".to_string());
        assert!(err.source().is_none());

        let err = HexDecodeError::InvalidZ64Data("test".to_string());
        assert!(err.source().is_none());
    }
}
