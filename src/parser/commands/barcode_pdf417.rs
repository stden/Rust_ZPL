//! ^B7 (PDF417 Barcode) command parser.
//!
//! Syntax: ^B7o,h,s,c,r,t
//! - o: orientation (N, R, I, B)
//! - h: bar code row height in dots (1-label height)
//! - s: security level (0-8, default 0)
//! - c: number of data columns to encode (1-30)
//! - r: number of rows to encode (3-90)
//! - t: truncate flag - generate compact PDF417 (Y/N, default N)

use crate::PrinterState;
use crate::elements::BarcodeSymbology;
use crate::parser::{CommandHandler, CommandOutput, ParserError};

#[derive(Debug, Default)]
pub struct Pdf417Handler;

impl CommandHandler for Pdf417Handler {
    fn can_parse(&self, command: &str) -> bool {
        command.len() >= 3 && command[..3].eq_ignore_ascii_case("^B7")
    }

    fn parse(&self, command: &str, state: &mut PrinterState) -> Result<CommandOutput, ParserError> {
        let params = &command[3..]; // Skip "^B7"
        let parts: Vec<&str> = params.split(',').collect();

        // Parse orientation (N=normal, R=90°, I=180°, B=270°)
        let orientation = parts
            .first()
            .filter(|s| !s.is_empty())
            .map(|s| s.to_uppercase())
            .unwrap_or_else(|| "N".to_string());

        // Parse row height
        let height = parts.get(1).and_then(|s| s.parse::<u32>().ok());

        // Parse security level (0-8)
        let security = parts
            .get(2)
            .and_then(|s| s.parse::<u32>().ok().map(|v| v.min(8)));

        // Parse columns (1-30)
        let columns = parts.get(3).and_then(|s| s.parse::<u32>().ok());

        // Parse rows (3-90)
        let rows = parts.get(4).and_then(|s| s.parse::<u32>().ok());

        // Parse truncate flag
        let truncate = parts
            .get(5)
            .filter(|s| !s.is_empty())
            .map(|s| s.to_uppercase() == "Y")
            .unwrap_or(false);

        // Store barcode configuration in state for use by ^FD
        state.pending_barcode_type = Some(BarcodeSymbology::Pdf417);
        state.barcode_orientation = Some(orientation);
        state.barcode_height = height;
        state.barcode_security_level = security;
        state.barcode_columns = columns;
        state.barcode_rows = rows;
        state.barcode_truncate = Some(truncate);

        Ok(CommandOutput::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pdf417_basic() {
        let handler = Pdf417Handler;
        let mut state = PrinterState::default();

        handler.parse("^B7", &mut state).unwrap();

        assert!(matches!(
            state.pending_barcode_type,
            Some(BarcodeSymbology::Pdf417)
        ));
        assert_eq!(state.barcode_orientation, Some("N".to_string()));
    }

    #[test]
    fn test_pdf417_with_security() {
        let handler = Pdf417Handler;
        let mut state = PrinterState::default();

        handler.parse("^B7N,10,5", &mut state).unwrap();

        assert_eq!(state.barcode_height, Some(10));
        assert_eq!(state.barcode_security_level, Some(5));
    }

    #[test]
    fn test_pdf417_full_params() {
        let handler = Pdf417Handler;
        let mut state = PrinterState::default();

        handler.parse("^B7R,10,3,15,30,Y", &mut state).unwrap();

        assert_eq!(state.barcode_orientation, Some("R".to_string()));
        assert_eq!(state.barcode_height, Some(10));
        assert_eq!(state.barcode_security_level, Some(3));
        assert_eq!(state.barcode_columns, Some(15));
        assert_eq!(state.barcode_rows, Some(30));
        assert_eq!(state.barcode_truncate, Some(true));
    }
}
