//! ^FH (Field Hex) command parser.
//!
//! Syntax: ^FH[escape_char]
//! Sets the hex escape character for field data (default '_').
//! When enabled, escape sequences like _XX represent hex byte values.

use crate::PrinterState;
use crate::parser::{CommandHandler, CommandOutput, ParserError};

#[derive(Debug, Default)]
pub struct FieldHexHandler;

impl CommandHandler for FieldHexHandler {
    fn can_parse(&self, command: &str) -> bool {
        command.len() >= 3 && command[..3].eq_ignore_ascii_case("^FH")
    }

    fn parse(&self, command: &str, state: &mut PrinterState) -> Result<CommandOutput, ParserError> {
        let params = &command[3..]; // Skip "^FH"

        // Default escape character is underscore
        let escape_char = if params.is_empty() {
            b'_'
        } else {
            // Use first character as escape character
            params.as_bytes()[0]
        };

        state.next_hex_escape_char = Some(escape_char);

        Ok(CommandOutput::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_field_hex_default() {
        let handler = FieldHexHandler;
        let mut state = PrinterState::default();

        handler.parse("^FH", &mut state).unwrap();

        assert_eq!(state.next_hex_escape_char, Some(b'_'));
    }

    #[test]
    fn test_field_hex_custom_char() {
        let handler = FieldHexHandler;
        let mut state = PrinterState::default();

        handler.parse("^FH#", &mut state).unwrap();

        assert_eq!(state.next_hex_escape_char, Some(b'#'));
    }

    #[test]
    fn test_field_hex_asterisk() {
        let handler = FieldHexHandler;
        let mut state = PrinterState::default();

        handler.parse("^FH*", &mut state).unwrap();

        assert_eq!(state.next_hex_escape_char, Some(b'*'));
    }
}
