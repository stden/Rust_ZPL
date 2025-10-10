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
}

impl fmt::Display for HexDecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HexDecodeError::InvalidHexSequence(s) => write!(f, "Invalid hex sequence: {s}"),
            HexDecodeError::InvalidZ64Data(s) => write!(f, "Invalid Z64 data: {s}"),
            HexDecodeError::Base64Error(e) => write!(f, "Base64 decode error: {e}"),
            HexDecodeError::DecompressionError(e) => write!(f, "Decompression error: {e}"),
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
pub fn decode_hex(value: &str, escape_char: u8) -> Result<String, HexDecodeError> {
    if value.is_empty() {
        return Ok(String::new());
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

    String::from_utf8(result)
        .map_err(|e| HexDecodeError::InvalidHexSequence(format!("Invalid UTF-8: {e}")))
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_decode_simple() {
        let result = decode_hex("Hello_20World", b'_').unwrap();
        assert_eq!(result, "Hello World");
    }

    #[test]
    fn test_decode_multiple_escapes() {
        let result = decode_hex("_48_65_6C_6C_6F", b'_').unwrap();
        assert_eq!(result, "Hello");
    }

    #[test]
    fn test_decode_no_escapes() {
        let result = decode_hex("PlainText", b'_').unwrap();
        assert_eq!(result, "PlainText");
    }

    #[test]
    fn test_decode_empty() {
        let result = decode_hex("", b'_').unwrap();
        assert_eq!(result, "");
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
}
