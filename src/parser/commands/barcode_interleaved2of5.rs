//! ^B2 (Interleaved 2 of 5 Barcode) command parser.
//!
//! Syntax: ^B2o,h,f,g,e
//! - o: orientation (N, R, I, B)
//! - h: bar code height in dots
//! - f: print interpretation line (Y/N)
//! - g: print interpretation line above code (Y/N)
//! - e: check digit calculation (Y/N)

use crate::PrinterState;
use crate::elements::BarcodeSymbology;
use crate::parser::{CommandHandler, CommandOutput, ParserError};

#[derive(Debug, Default)]
pub struct Interleaved2of5Handler;

impl CommandHandler for Interleaved2of5Handler {
    fn can_parse(&self, command: &str) -> bool {
        command.len() >= 3 && command[..3].eq_ignore_ascii_case("^B2")
    }

    fn parse(&self, command: &str, state: &mut PrinterState) -> Result<CommandOutput, ParserError> {
        let params = &command[3..]; // Skip "^B2"
        let parts: Vec<&str> = params.split(',').collect();

        // Parse orientation (N=normal, R=90°, I=180°, B=270°)
        let orientation = parts
            .first()
            .filter(|s| !s.is_empty())
            .map(|s| s.to_uppercase())
            .unwrap_or_else(|| "N".to_string());

        // Parse barcode height
        let height = parts
            .get(1)
            .and_then(|s| s.trim().parse::<f64>().ok().map(|v| v.ceil() as u32));

        // Parse interpretation line flag (default: Y)
        let print_interpretation = parts
            .get(2)
            .map(|s| {
                let val = s.trim().to_uppercase();
                val != "N" && !val.is_empty()
            })
            .unwrap_or(true);

        // Parse interpretation line above flag
        let print_above = parts
            .get(3)
            .map(|s| s.to_uppercase() == "Y")
            .unwrap_or(false);

        // Parse check digit flag
        let check_digit = parts
            .get(4)
            .filter(|s| !s.is_empty())
            .map(|s| s.to_uppercase() == "Y")
            .unwrap_or(false);

        // Store barcode configuration in state for use by ^FD
        state.pending_barcode_type = Some(BarcodeSymbology::Interleaved2of5);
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
    fn test_interleaved2of5_basic() {
        let handler = Interleaved2of5Handler;
        let mut state = PrinterState::default();

        handler.parse("^B2", &mut state).unwrap();

        assert!(matches!(
            state.pending_barcode_type,
            Some(BarcodeSymbology::Interleaved2of5)
        ));
        assert_eq!(state.barcode_orientation, Some("N".to_string()));
    }

    #[test]
    fn test_interleaved2of5_with_height() {
        let handler = Interleaved2of5Handler;
        let mut state = PrinterState::default();

        handler.parse("^B2N,100", &mut state).unwrap();

        assert_eq!(state.barcode_height, Some(100));
    }

    #[test]
    fn test_interleaved2of5_full_params() {
        let handler = Interleaved2of5Handler;
        let mut state = PrinterState::default();

        handler.parse("^B2R,150,Y,N,Y", &mut state).unwrap();

        assert_eq!(state.barcode_orientation, Some("R".to_string()));
        assert_eq!(state.barcode_height, Some(150));
        assert_eq!(state.barcode_print_interpretation, Some(true));
        assert_eq!(state.barcode_print_above, Some(false));
        assert_eq!(state.barcode_mode, Some("Y".to_string())); // check digit
    }

    #[test]
    fn test_interleaved2of5_interpretation_off() {
        let handler = Interleaved2of5Handler;
        let mut state = PrinterState::default();

        handler.parse("^B2,,N", &mut state).unwrap();
        assert_eq!(state.barcode_print_interpretation, Some(false));
    }

    #[test]
    fn test_interleaved2of5_can_parse() {
        let handler = Interleaved2of5Handler;
        assert!(handler.can_parse("^B2"));
        assert!(handler.can_parse("^b2"));
        assert!(!handler.can_parse("^B3"));
    }
}
