//! ^B3 (Code 39 Barcode) command parser.
//!
//! Syntax: ^B3o,e,h,f,g
//! - o: orientation (N, R, I, B)
//! - e: check digit (Y/N)
//! - h: bar code height in dots
//! - f: print interpretation line (Y/N)
//! - g: print interpretation line above code (Y/N)

use crate::PrinterState;
use crate::elements::BarcodeSymbology;
use crate::parser::{CommandHandler, CommandOutput, ParserError};

#[derive(Debug, Default)]
pub struct Code39Handler;

impl CommandHandler for Code39Handler {
    fn can_parse(&self, command: &str) -> bool {
        command.len() >= 3 && command[..3].eq_ignore_ascii_case("^B3")
    }

    fn parse(&self, command: &str, state: &mut PrinterState) -> Result<CommandOutput, ParserError> {
        let params = &command[3..]; // Skip "^B3"
        let parts: Vec<&str> = params.split(',').collect();

        // Parse orientation (N=normal, R=90°, I=180°, B=270°)
        let orientation = parts
            .first()
            .filter(|s| !s.is_empty())
            .map(|s| s.to_uppercase())
            .unwrap_or_else(|| "N".to_string());

        // Parse check digit flag
        let check_digit = parts
            .get(1)
            .filter(|s| !s.is_empty())
            .map(|s| s.to_uppercase() == "Y")
            .unwrap_or(false);

        // Parse barcode height
        let height = parts
            .get(2)
            .and_then(|s| s.trim().parse::<f64>().ok().map(|v| v.ceil() as u32));

        // Parse interpretation line flag (default: Y)
        let print_interpretation = parts
            .get(3)
            .map(|s| {
                let val = s.trim().to_uppercase();
                val != "N" && !val.is_empty()
            })
            .unwrap_or(true);

        // Parse interpretation line above flag
        let print_above = parts
            .get(4)
            .map(|s| s.to_uppercase() == "Y")
            .unwrap_or(false);

        // Store barcode configuration in state for use by ^FD
        state.pending_barcode_type = Some(BarcodeSymbology::Code39);
        state.barcode_height = height;
        state.barcode_orientation = Some(orientation);
        state.barcode_print_interpretation = Some(print_interpretation);
        state.barcode_print_above = Some(print_above);

        // Store check digit in mode field (reusing existing field)
        state.barcode_mode = Some(if check_digit {
            "Y".to_string()
        } else {
            "N".to_string()
        });

        Ok(CommandOutput::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_code39_basic() {
        let handler = Code39Handler;
        let mut state = PrinterState::default();

        handler.parse("^B3", &mut state).unwrap();

        assert!(matches!(
            state.pending_barcode_type,
            Some(BarcodeSymbology::Code39)
        ));
        assert_eq!(state.barcode_orientation, Some("N".to_string()));
    }

    #[test]
    fn test_code39_with_check_digit() {
        let handler = Code39Handler;
        let mut state = PrinterState::default();

        handler.parse("^B3N,Y", &mut state).unwrap();

        assert_eq!(state.barcode_mode, Some("Y".to_string()));
    }

    #[test]
    fn test_code39_full_params() {
        let handler = Code39Handler;
        let mut state = PrinterState::default();

        handler.parse("^B3R,Y,150,Y,N", &mut state).unwrap();

        assert_eq!(state.barcode_orientation, Some("R".to_string()));
        assert_eq!(state.barcode_mode, Some("Y".to_string())); // check digit
        assert_eq!(state.barcode_height, Some(150));
        assert_eq!(state.barcode_print_interpretation, Some(true));
        assert_eq!(state.barcode_print_above, Some(false));
    }

    #[test]
    fn test_code39_no_check_digit() {
        let handler = Code39Handler;
        let mut state = PrinterState::default();

        handler.parse("^B3,N", &mut state).unwrap();
        assert_eq!(state.barcode_mode, Some("N".to_string()));
    }

    #[test]
    fn test_code39_interpretation_line_off() {
        let handler = Code39Handler;
        let mut state = PrinterState::default();

        handler.parse("^B3,,,N", &mut state).unwrap();
        assert_eq!(state.barcode_print_interpretation, Some(false));
    }

    #[test]
    fn test_code39_print_above() {
        let handler = Code39Handler;
        let mut state = PrinterState::default();

        handler.parse("^B3,,,,Y", &mut state).unwrap();
        assert_eq!(state.barcode_print_above, Some(true));
    }

    #[test]
    fn test_code39_can_parse() {
        let handler = Code39Handler;
        assert!(handler.can_parse("^B3"));
        assert!(handler.can_parse("^b3"));
        assert!(!handler.can_parse("^B2"));
        assert!(!handler.can_parse("^B"));
    }
}
