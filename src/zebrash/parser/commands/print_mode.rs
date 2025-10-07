//! ^MM (Print Mode) command parser.
//!
//! Syntax: ^MMmode
//! Sets the print mode (tear-off, peel-off, rewind, applicator, cutter, etc.).

use crate::zebrash::PrinterState;
use crate::zebrash::parser::{CommandHandler, CommandOutput, ParserError};

#[derive(Debug, Default)]
pub struct PrintModeHandler;

impl CommandHandler for PrintModeHandler {
    fn can_parse(&self, command: &str) -> bool {
        command.starts_with("^MM") || command.starts_with("^Mm")
    }

    fn parse(&self, command: &str, state: &mut PrinterState) -> Result<CommandOutput, ParserError> {
        let param = command[3..].trim();

        if param.is_empty() {
            state.print_mode = None;
            return Ok(CommandOutput::default());
        }

        if param.len() != 1 {
            return Err(ParserError::InvalidCommand(command.to_string()));
        }

        state.print_mode = Some(param.to_uppercase());

        Ok(CommandOutput::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_print_mode() {
        let handler = PrintModeHandler;
        let mut state = PrinterState::default();
        handler.parse("^MMT", &mut state).unwrap();
        assert_eq!(state.print_mode.as_deref(), Some("T"));
    }

    #[test]
    fn resets_print_mode() {
        let handler = PrintModeHandler;
        let mut state = PrinterState {
            print_mode: Some("P".into()),
            ..Default::default()
        };
        handler.parse("^MM", &mut state).unwrap();
        assert!(state.print_mode.is_none());
    }

    #[test]
    fn rejects_invalid_mode() {
        let handler = PrintModeHandler;
        let mut state = PrinterState::default();
        let err = handler.parse("^MMTO", &mut state).unwrap_err();
        assert!(matches!(err, ParserError::InvalidCommand(_)));
    }
}
