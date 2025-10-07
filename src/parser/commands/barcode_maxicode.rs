//! ^BD (MaxiCode Barcode) command parser.
//!
//! Syntax: ^BDm,n,s
//! - m: mode (2-6)
//! - n: number of symbols for structured append (1-8)
//! - s: symbol sequence number

use crate::PrinterState;
use crate::elements::BarcodeSymbology;
use crate::parser::{CommandHandler, CommandOutput, ParserError};

#[derive(Debug, Default)]
pub struct MaxicodeHandler;

impl CommandHandler for MaxicodeHandler {
    fn can_parse(&self, command: &str) -> bool {
        command.len() >= 3 && command[..3].eq_ignore_ascii_case("^BD")
    }

    fn parse(&self, command: &str, state: &mut PrinterState) -> Result<CommandOutput, ParserError> {
        let params = &command[3..]; // Skip "^BD"
        let parts: Vec<&str> = params.split(',').collect();

        // Parse mode (2-6)
        let mode = parts
            .first()
            .and_then(|s| s.parse::<u32>().ok().filter(|&v| (2..=6).contains(&v)));

        // Parse number of symbols (parameter n - skipped for now)
        // Parse symbol sequence (parameter s - skipped for now)

        // Store barcode configuration in state for use by ^FD
        state.pending_barcode_type = Some(BarcodeSymbology::Maxicode);

        // Store mode in mode field
        state.barcode_mode = mode.map(|m| m.to_string());

        Ok(CommandOutput::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_maxicode_basic() {
        let handler = MaxicodeHandler;
        let mut state = PrinterState::default();

        handler.parse("^BD", &mut state).unwrap();

        assert!(matches!(
            state.pending_barcode_type,
            Some(BarcodeSymbology::Maxicode)
        ));
    }

    #[test]
    fn test_maxicode_with_mode() {
        let handler = MaxicodeHandler;
        let mut state = PrinterState::default();

        handler.parse("^BD4", &mut state).unwrap();

        assert_eq!(state.barcode_mode, Some("4".to_string()));
    }

    #[test]
    fn test_maxicode_mode_validation() {
        let handler = MaxicodeHandler;

        // Valid mode
        let mut state = PrinterState::default();
        handler.parse("^BD3", &mut state).unwrap();
        assert_eq!(state.barcode_mode, Some("3".to_string()));

        // Invalid mode (out of range) - should be None
        let mut state = PrinterState::default();
        handler.parse("^BD1", &mut state).unwrap();
        assert_eq!(state.barcode_mode, None);

        // Invalid mode (too high) - should be None
        let mut state = PrinterState::default();
        handler.parse("^BD7", &mut state).unwrap();
        assert_eq!(state.barcode_mode, None);
    }

    #[test]
    fn test_maxicode_can_parse() {
        let handler = MaxicodeHandler;
        assert!(handler.can_parse("^BD"));
        assert!(handler.can_parse("^bd"));
        assert!(!handler.can_parse("^BX"));
    }
}
