//! ^LL (Label Length) command parser.
//!
//! Syntax: ^LLlength
//! Sets the label length (printable area) in dots.

use crate::zebrash::PrinterState;
use crate::zebrash::parser::{CommandHandler, CommandOutput, ParserError};

#[derive(Debug, Default)]
pub struct LabelLengthHandler;

impl CommandHandler for LabelLengthHandler {
    fn can_parse(&self, command: &str) -> bool {
        command.starts_with("^LL") || command.starts_with("^Ll")
    }

    fn parse(&self, command: &str, state: &mut PrinterState) -> Result<CommandOutput, ParserError> {
        let param = command[3..].trim();

        if param.is_empty() {
            state.label_length = None;
            return Ok(CommandOutput::default());
        }

        match param.parse::<u32>() {
            Ok(value) => state.label_length = Some(value),
            Err(_) => return Err(ParserError::InvalidCommand(command.to_string())),
        }

        Ok(CommandOutput::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_label_length() {
        let handler = LabelLengthHandler;
        let mut state = PrinterState::default();
        handler.parse("^LL1218", &mut state).unwrap();
        assert_eq!(state.label_length, Some(1218));
    }

    #[test]
    fn resets_label_length() {
        let handler = LabelLengthHandler;
        let mut state = PrinterState {
            label_length: Some(1000),
            ..Default::default()
        };
        handler.parse("^LL", &mut state).unwrap();
        assert_eq!(state.label_length, None);
    }

    #[test]
    fn rejects_invalid_length() {
        let handler = LabelLengthHandler;
        let mut state = PrinterState::default();
        let err = handler.parse("^LLabc", &mut state).unwrap_err();
        assert!(matches!(err, ParserError::InvalidCommand(_)));
    }
}
