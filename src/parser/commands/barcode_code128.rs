//! ^BC (Code 128 Barcode) command parser.
//!
//! Syntax: ^BCo,h,f,g,e,m
//! - o: orientation (N, R, I, B)
//! - h: bar code height in dots
//! - f: print interpretation line (Y/N)
//! - g: print interpretation line above code (Y/N)
//! - e: UCC check digit (Y/N)
//! - m: mode (N, U, A, D)

use crate::PrinterState;
use crate::elements::BarcodeSymbology;
use crate::parser::{CommandHandler, CommandOutput, ParserError};

#[derive(Debug, Default)]
pub struct Code128Handler;

impl CommandHandler for Code128Handler {
    fn can_parse(&self, command: &str) -> bool {
        command.len() >= 3 && command[..3].eq_ignore_ascii_case("^BC")
    }

    fn parse(&self, command: &str, state: &mut PrinterState) -> Result<CommandOutput, ParserError> {
        let params = &command[3..]; // Skip "^BC"

        let parts: Vec<&str> = params.split(',').collect();

        // Parse orientation (N=normal, R=90°, I=180°, B=270°)
        let orientation = parts
            .first()
            .filter(|s| !s.is_empty())
            .map(|s| s.to_uppercase())
            .unwrap_or_else(|| "N".to_string());

        // Parse barcode height
        let height = parts.get(1).and_then(|s| s.parse::<u32>().ok());

        // Parse interpretation line flags
        // If parameter is missing, default is true (Zebra spec)
        // If parameter is "N", it's false; if "Y" or anything else, it's true
        let print_interpretation = parts
            .get(2)
            .map(|s| {
                let val = s.trim().to_uppercase();
                val != "N" && !val.is_empty() // "N" means No, anything else means Yes
            })
            .unwrap_or(true); // Default: show interpretation line

        let print_above = parts
            .get(3)
            .map(|s| s.to_uppercase() == "Y")
            .unwrap_or(false);

        // UCC check digit
        let _ucc_check = parts
            .get(4)
            .map(|s| s.to_uppercase() == "Y")
            .unwrap_or(false);

        // Mode (N=No mode, U=UCC, A=Auto, D=UCC/EAN)
        let mode = parts
            .get(5)
            .map(|s| s.to_uppercase())
            .unwrap_or_else(|| "N".to_string());

        // Store barcode configuration in state for use by ^FD
        state.pending_barcode_type = Some(BarcodeSymbology::Code128);
        state.barcode_height = height;
        state.barcode_orientation = Some(orientation);
        state.barcode_print_interpretation = Some(print_interpretation);
        state.barcode_print_above = Some(print_above);
        state.barcode_mode = Some(mode);

        Ok(CommandOutput::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_code128_basic() {
        let handler = Code128Handler;
        let mut state = PrinterState::default();

        handler.parse("^BC", &mut state).unwrap();

        assert!(matches!(
            state.pending_barcode_type,
            Some(BarcodeSymbology::Code128)
        ));
        assert_eq!(state.barcode_orientation, Some("N".to_string()));
    }

    #[test]
    fn test_code128_with_height() {
        let handler = Code128Handler;
        let mut state = PrinterState::default();

        handler.parse("^BCN,100", &mut state).unwrap();

        assert_eq!(state.barcode_height, Some(100));
    }

    #[test]
    fn test_code128_full_params() {
        let handler = Code128Handler;
        let mut state = PrinterState::default();

        handler.parse("^BCR,150,Y,N,N,U", &mut state).unwrap();

        assert_eq!(state.barcode_orientation, Some("R".to_string()));
        assert_eq!(state.barcode_height, Some(150));
        assert_eq!(state.barcode_print_interpretation, Some(true));
        assert_eq!(state.barcode_print_above, Some(false));
        assert_eq!(state.barcode_mode, Some("U".to_string()));
    }

    #[test]
    fn test_code128_interpretation_line_no() {
        let handler = Code128Handler;
        let mut state = PrinterState::default();

        handler.parse("^BC,,N", &mut state).unwrap();
        assert_eq!(state.barcode_print_interpretation, Some(false));
    }

    #[test]
    fn test_code128_print_above() {
        let handler = Code128Handler;
        let mut state = PrinterState::default();

        handler.parse("^BC,,,Y", &mut state).unwrap();
        assert_eq!(state.barcode_print_above, Some(true));
    }

    #[test]
    fn test_code128_can_parse() {
        let handler = Code128Handler;
        assert!(handler.can_parse("^BC"));
        assert!(handler.can_parse("^bc"));
        assert!(!handler.can_parse("^B3"));
        assert!(!handler.can_parse("^B"));
    }
}
