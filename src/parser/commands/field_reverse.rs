//! ^FR (Field Reverse) command parser.
//!
//! Syntax: ^FR
//! Reverses the colors within a field (black text on white becomes white text on black).

use crate::PrinterState;
use crate::parser::{CommandHandler, CommandOutput, ParserError};

#[derive(Debug, Default)]
pub struct FieldReverseHandler;

impl CommandHandler for FieldReverseHandler {
    fn can_parse(&self, command: &str) -> bool {
        command.len() >= 3 && command[..3].eq_ignore_ascii_case("^FR")
    }

    fn parse(
        &self,
        _command: &str,
        state: &mut PrinterState,
    ) -> Result<CommandOutput, ParserError> {
        // Set field reverse print flag
        state.field_reverse_print = true;

        Ok(CommandOutput::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_field_reverse_sets_flag() {
        let handler = FieldReverseHandler;
        let mut state = PrinterState::default();

        assert!(!state.field_reverse_print);

        handler.parse("^FR", &mut state).unwrap();

        assert!(state.field_reverse_print);
    }

    #[test]
    fn test_field_reverse_case_insensitive() {
        let handler = FieldReverseHandler;
        let mut state = PrinterState::default();

        handler.parse("^fr", &mut state).unwrap();

        assert!(state.field_reverse_print);
    }
}
