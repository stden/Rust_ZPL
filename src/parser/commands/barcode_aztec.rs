//! ^BO (Aztec Barcode) command parser.
//!
//! Syntax: ^BOa,b,c,d,e,f
//! - a: orientation (N, R, I, B)
//! - b: magnification factor (1-10, default 1)
//! - c: extended channel interpretation code (Y/N)
//! - d: error control and symbol size/type (0-99, 100-300, 301)
//! - e: menu symbol (Y/N)
//! - f: number of symbols (1-26)

use crate::PrinterState;
use crate::elements::BarcodeSymbology;
use crate::parser::{CommandHandler, CommandOutput, ParserError};

#[derive(Debug, Default)]
pub struct AztecHandler;

impl CommandHandler for AztecHandler {
    fn can_parse(&self, command: &str) -> bool {
        command.len() >= 3 && command[..3].eq_ignore_ascii_case("^BO")
    }

    fn parse(&self, command: &str, state: &mut PrinterState) -> Result<CommandOutput, ParserError> {
        let params = &command[3..]; // Skip "^BO"
        let parts: Vec<&str> = params.split(',').collect();

        // Parse orientation (N=normal, R=90°, I=180°, B=270°)
        let orientation = parts
            .first()
            .filter(|s| !s.is_empty())
            .map(|s| s.to_uppercase())
            .unwrap_or_else(|| "N".to_string());

        // Parse magnification factor (1-10)
        let magnification = parts
            .get(1)
            .and_then(|s| s.parse::<u32>().ok().map(|v| v.clamp(1, 10)));

        // Parse extended channel interpretation (parameter c - skipped in Go implementation)
        // Parse error control/size (parameter d)
        let error_control = parts.get(3).and_then(|s| s.parse::<u32>().ok());

        // Parse menu symbol flag (parameter e - skipped)
        // Parse number of symbols (parameter f - skipped)

        // Store barcode configuration in state for use by ^FD
        state.pending_barcode_type = Some(BarcodeSymbology::Aztec);
        state.barcode_orientation = Some(orientation);
        state.barcode_magnification = magnification;
        state.barcode_error_correction = error_control;

        Ok(CommandOutput::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_aztec_basic() {
        let handler = AztecHandler;
        let mut state = PrinterState::default();

        handler.parse("^BO", &mut state).unwrap();

        assert!(matches!(
            state.pending_barcode_type,
            Some(BarcodeSymbology::Aztec)
        ));
        assert_eq!(state.barcode_orientation, Some("N".to_string()));
    }

    #[test]
    fn test_aztec_with_magnification() {
        let handler = AztecHandler;
        let mut state = PrinterState::default();

        handler.parse("^BON,5", &mut state).unwrap();

        assert_eq!(state.barcode_magnification, Some(5));
    }

    #[test]
    fn test_aztec_with_error_control() {
        let handler = AztecHandler;
        let mut state = PrinterState::default();

        handler.parse("^BOR,3,Y,23", &mut state).unwrap();

        assert_eq!(state.barcode_orientation, Some("R".to_string()));
        assert_eq!(state.barcode_magnification, Some(3));
        assert_eq!(state.barcode_error_correction, Some(23));
    }
}
