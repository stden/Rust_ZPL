//! ^PW (Print Width) command parser.
//!
//! Syntax: ^PWwidth
//! Sets the label print width in dots.

use crate::PrinterState;
use crate::parser::{CommandHandler, CommandOutput, ParserError};

#[derive(Debug, Default)]
pub struct PrintWidthHandler;

impl CommandHandler for PrintWidthHandler {
    fn can_parse(&self, command: &str) -> bool {
        command.starts_with("^PW") || command.starts_with("^Pw")
    }

    fn is_pre_label_allowed(&self) -> bool {
        true
    }

    fn parse(&self, command: &str, state: &mut PrinterState) -> Result<CommandOutput, ParserError> {
        let width = command[3..].trim();

        if width.is_empty() {
            // Empty ^PW resets to printer default (treated as None)
            state.print_width = None;
            return Ok(CommandOutput::default());
        }

        match width.parse::<u32>() {
            Ok(value) => state.print_width = Some(value),
            Err(_) => return Err(ParserError::InvalidCommand(command.to_string())),
        }

        Ok(CommandOutput::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_print_width() {
        let handler = PrintWidthHandler;
        let mut state = PrinterState::default();
        handler.parse("^PW812", &mut state).unwrap();
        assert_eq!(state.print_width, Some(812));
    }

    #[test]
    fn resets_print_width() {
        let handler = PrintWidthHandler;
        let mut state = PrinterState {
            print_width: Some(500),
            ..Default::default()
        };
        handler.parse("^PW", &mut state).unwrap();
        assert_eq!(state.print_width, None);
    }

    #[test]
    fn rejects_invalid_width() {
        let handler = PrintWidthHandler;
        let mut state = PrinterState::default();
        let err = handler.parse("^PWabc", &mut state).unwrap_err();
        assert!(matches!(err, ParserError::InvalidCommand(_)));
    }

    #[test]
    fn is_pre_label_allowed() {
        let handler = PrintWidthHandler;
        assert!(handler.is_pre_label_allowed());
    }

    #[test]
    fn can_parse_checks_prefix() {
        let handler = PrintWidthHandler;
        assert!(handler.can_parse("^PW812"));
        assert!(handler.can_parse("^Pw"));
        assert!(!handler.can_parse("^P"));
        assert!(!handler.can_parse("^MM"));
    }
}
