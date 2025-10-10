//! ^FD (Field Data) command parser.
//!
//! Syntax: ^FDtext
//! Stores text data that will be combined with the next ^FS separator to create a text element.

use crate::zebrash::PrinterState;
use crate::zebrash::parser::{CommandHandler, CommandOutput, ParserError};

#[derive(Debug, Default)]
pub struct FieldDataHandler;

impl CommandHandler for FieldDataHandler {
    fn can_parse(&self, command: &str) -> bool {
        command.len() >= 3 && command[..3].eq_ignore_ascii_case("^FD")
    }

    fn parse(&self, command: &str, state: &mut PrinterState) -> Result<CommandOutput, ParserError> {
        let text = &command[3..]; // Skip "^FD"

        // Store the field data in printer state to be consumed by ^FS
        state.pending_field_data = Some(text.to_string());

        Ok(CommandOutput::default())
    }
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
}
