//! ^FD (Field Data) command parser.
//!
//! Syntax: ^FDtext
//! Stores text data that will be combined with the next ^FS separator to create a text element.

use crate::PrinterState;
use crate::parser::{CommandHandler, CommandOutput, ParserError};

#[derive(Debug, Default)]
pub struct FieldDataHandler;

impl CommandHandler for FieldDataHandler {
    fn can_parse(&self, command: &str) -> bool {
        command.len() >= 3 && command[..3].eq_ignore_ascii_case("^FD")
    }

    fn parse(&self, command: &str, state: &mut PrinterState) -> Result<CommandOutput, ParserError> {
        let raw_text = &command[3..]; // Skip "^FD"

        // Decode hex escape sequences
        // Default escape char is '!' (0x21), can be changed by ^FH command
        let escape_char = state.next_hex_escape_char.unwrap_or(b'!');
        let decoded_text = decode_hex_escapes(raw_text, escape_char);

        // Store the field data in printer state to be consumed by ^FS
        state.pending_field_data = Some(decoded_text);

        Ok(CommandOutput::default())
    }
}

/// Decode ZPL hex escape sequences like _21 (where _ is the escape char)
/// Example: _21 = 0x21 = '!'
fn decode_hex_escapes(text: &str, escape_char: u8) -> String {
    let escape = escape_char as char;
    let mut result = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();

    while let Some(ch) = chars.next() {
        if ch == escape {
            // Try to read two hex digits
            let hex1 = chars.next();
            let hex2 = chars.next();

            if let (Some(h1), Some(h2)) = (hex1, hex2) {
                // Try to parse as hex
                let hex_str = format!("{}{}", h1, h2);
                if let Ok(byte) = u8::from_str_radix(&hex_str, 16) {
                    // Valid hex escape - add the decoded character
                    result.push(byte as char);
                } else {
                    // Invalid hex - keep original characters
                    result.push(escape);
                    result.push(h1);
                    result.push(h2);
                }
            } else {
                // Not enough characters after escape - keep escape char
                result.push(escape);
                if let Some(h1) = hex1 {
                    result.push(h1);
                }
            }
        } else {
            result.push(ch);
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_field_data_simple() {
        let handler = FieldDataHandler;
        let mut state = PrinterState::default();

        handler.parse("^FDHELLO WORLD", &mut state).unwrap();

        assert_eq!(state.pending_field_data, Some("HELLO WORLD".to_string()));
    }

    #[test]
    fn test_field_data_empty() {
        let handler = FieldDataHandler;
        let mut state = PrinterState::default();

        handler.parse("^FD", &mut state).unwrap();

        assert_eq!(state.pending_field_data, Some("".to_string()));
    }

    #[test]
    fn test_field_data_special_chars() {
        let handler = FieldDataHandler;
        let mut state = PrinterState::default();

        handler.parse("^FDPrice: $12.99", &mut state).unwrap();

        assert_eq!(state.pending_field_data, Some("Price: $12.99".to_string()));
    }

    #[test]
    fn test_field_data_hex_escapes() {
        let handler = FieldDataHandler;
        let mut state = PrinterState::default();

        // !21 = 0x21 = '!', !53 = 0x53 = 'S', !53 = 'S', !43 = 0x43 = 'C', !43 = 'C'
        // So "!53!53!43!43" should decode to "SSCC"
        handler.parse("^FD!53!53!43!43", &mut state).unwrap();

        assert_eq!(state.pending_field_data, Some("SSCC".to_string()));
    }

    #[test]
    fn test_decode_hex_escapes() {
        // Test with default escape char '!'
        assert_eq!(decode_hex_escapes("!53!53!43!43", b'!'), "SSCC");
        assert_eq!(decode_hex_escapes("!21", b'!'), "!");
        assert_eq!(decode_hex_escapes("Hello!20World", b'!'), "Hello World");

        // Test with custom escape char '_'
        assert_eq!(decode_hex_escapes("_53_53_43_43", b'_'), "SSCC");
    }
}
