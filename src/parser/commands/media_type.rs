//! ^MT (Media Type) command parser.
//!
//! Syntax: `^MTa`
//! - `a = T` selects thermal-transfer media (default).
//! - `a = D` selects direct-thermal media.

use crate::PrinterState;
use crate::elements::MediaType;
use crate::parser::{CommandHandler, CommandOutput, ParserError};

#[derive(Debug, Default)]
pub struct MediaTypeParser;

impl CommandHandler for MediaTypeParser {
    fn can_parse(&self, command: &str) -> bool {
        command.starts_with("^MT") || command.starts_with("^Mt")
    }

    fn is_pre_label_allowed(&self) -> bool {
        true
    }

    fn parse(&self, command: &str, state: &mut PrinterState) -> Result<CommandOutput, ParserError> {
        let params = command[3..].trim();

        let media_type = if params.is_empty() {
            MediaType::ThermalTransfer
        } else {
            MediaType::from_zpl(params)
                .ok_or_else(|| ParserError::InvalidCommand(command.to_string()))?
        };

        state.media_type = Some(media_type);
        Ok(CommandOutput::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_to_thermal_transfer() {
        let parser = MediaTypeParser;
        let mut state = PrinterState::default();

        parser.parse("^MT", &mut state).unwrap();
        assert_eq!(state.media_type, Some(MediaType::ThermalTransfer));
    }

    #[test]
    fn parses_direct_thermal() {
        let parser = MediaTypeParser;
        let mut state = PrinterState::default();

        parser.parse("^MTD", &mut state).unwrap();
        assert_eq!(state.media_type, Some(MediaType::DirectThermal));
    }

    #[test]
    fn accepts_lowercase_parameter() {
        let parser = MediaTypeParser;
        let mut state = PrinterState::default();

        parser.parse("^MTt", &mut state).unwrap();
        assert_eq!(state.media_type, Some(MediaType::ThermalTransfer));
    }

    #[test]
    fn rejects_unknown_media_type() {
        let parser = MediaTypeParser;
        let mut state = PrinterState::default();

        let err = parser.parse("^MTX", &mut state).unwrap_err();
        assert!(matches!(err, ParserError::InvalidCommand(_)));
    }

    #[test]
    fn can_parse_helpers() {
        let parser = MediaTypeParser;
        assert!(parser.can_parse("^MT"));
        assert!(parser.can_parse("^MtD"));
        assert!(!parser.can_parse("^PO"));
    }

    #[test]
    fn is_pre_label_allowed() {
        let parser = MediaTypeParser;
        assert!(parser.is_pre_label_allowed());
    }
}
