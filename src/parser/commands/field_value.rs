//! ^FV (Field Value) command parser.
//!
//! Syntax: ^FVtext
//! Alternative to ^FD for specifying field data.
//! Stores text data that will be combined with the next ^FS separator to create a text element.

use crate::PrinterState;
use crate::parser::{CommandHandler, CommandOutput, ParserError};

#[derive(Debug, Default)]
pub struct FieldValueHandler;

impl CommandHandler for FieldValueHandler {
    fn can_parse(&self, command: &str) -> bool {
        command.len() >= 3 && command[..3].eq_ignore_ascii_case("^FV")
    }

    fn parse(&self, command: &str, state: &mut PrinterState) -> Result<CommandOutput, ParserError> {
        let text = &command[3..]; // Skip "^FV"

        // Store the field data in printer state to be consumed by ^FS
        state.pending_field_data = Some(text.to_string());

        Ok(CommandOutput::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_field_value_simple() {
        let handler = FieldValueHandler;
        let mut state = PrinterState::default();

        handler.parse("^FVTest Text", &mut state).unwrap();

        assert_eq!(state.pending_field_data, Some("Test Text".to_string()));
    }

    #[test]
    fn test_field_value_empty() {
        let handler = FieldValueHandler;
        let mut state = PrinterState::default();

        handler.parse("^FV", &mut state).unwrap();

        assert_eq!(state.pending_field_data, Some("".to_string()));
    }

    #[test]
    fn test_field_value_special_chars() {
        let handler = FieldValueHandler;
        let mut state = PrinterState::default();

        handler.parse("^FVPrice: $99.99", &mut state).unwrap();

        assert_eq!(state.pending_field_data, Some("Price: $99.99".to_string()));
    }
}
