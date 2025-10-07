//! ^BX (Data Matrix Barcode) command parser.
//!
//! Syntax: ^BXo,h,s,c,r,f,e,a
//! - o: orientation (N, R, I, B)
//! - h: height of individual elements (1-height of label)
//! - s: quality level (200 = ECC 200, default; 0,50,80,100,140 for older ECC levels)
//! - c: columns (1-144)
//! - r: rows (1-144)
//! - f: format ID (1-6)
//! - e: escape character for special functions
//! - a: aspect ratio (1=square, 2=rectangular)

use crate::PrinterState;
use crate::elements::BarcodeSymbology;
use crate::parser::{CommandHandler, CommandOutput, ParserError};

#[derive(Debug, Default)]
pub struct DataMatrixHandler;

impl CommandHandler for DataMatrixHandler {
    fn can_parse(&self, command: &str) -> bool {
        command.len() >= 3 && command[..3].eq_ignore_ascii_case("^BX")
    }

    fn parse(&self, command: &str, state: &mut PrinterState) -> Result<CommandOutput, ParserError> {
        let params = &command[3..]; // Skip "^BX"
        let parts: Vec<&str> = params.split(',').collect();

        // Parse orientation (N=normal, R=90°, I=180°, B=270°)
        let orientation = parts
            .first()
            .filter(|s| !s.is_empty())
            .map(|s| s.to_uppercase())
            .unwrap_or_else(|| "N".to_string());

        // Parse height
        let height = parts
            .get(1)
            .and_then(|s| s.trim().parse::<f64>().ok().map(|v| v.ceil() as u32));

        // Parse quality level (ECC)
        let quality = parts.get(2).and_then(|s| s.parse::<u32>().ok());

        // Parse columns
        let columns = parts.get(3).and_then(|s| s.parse::<u32>().ok());

        // Parse rows
        let rows = parts.get(4).and_then(|s| s.parse::<u32>().ok());

        // Parse format ID (parameter f - stored in mode)
        let format_id = parts
            .get(5)
            .and_then(|s| s.parse::<u32>().ok().filter(|&v| v > 0));

        // Parse escape character (parameter e - skipped for now)
        // Parse aspect ratio (parameter a - skipped for now)

        // Store barcode configuration in state for use by ^FD
        state.pending_barcode_type = Some(BarcodeSymbology::Datamatrix);
        state.barcode_orientation = Some(orientation);
        state.barcode_height = height;
        state.barcode_quality = quality;
        state.barcode_columns = columns;
        state.barcode_rows = rows;

        // Store format ID in mode field (reusing existing field)
        state.barcode_mode = format_id.map(|id| id.to_string());

        Ok(CommandOutput::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_datamatrix_basic() {
        let handler = DataMatrixHandler;
        let mut state = PrinterState::default();

        handler.parse("^BX", &mut state).unwrap();

        assert!(matches!(
            state.pending_barcode_type,
            Some(BarcodeSymbology::Datamatrix)
        ));
        assert_eq!(state.barcode_orientation, Some("N".to_string()));
    }

    #[test]
    fn test_datamatrix_with_height() {
        let handler = DataMatrixHandler;
        let mut state = PrinterState::default();

        handler.parse("^BXN,10", &mut state).unwrap();

        assert_eq!(state.barcode_height, Some(10));
    }

    #[test]
    fn test_datamatrix_full_params() {
        let handler = DataMatrixHandler;
        let mut state = PrinterState::default();

        handler.parse("^BXR,10,200,24,24,6", &mut state).unwrap();

        assert_eq!(state.barcode_orientation, Some("R".to_string()));
        assert_eq!(state.barcode_height, Some(10));
        assert_eq!(state.barcode_quality, Some(200));
        assert_eq!(state.barcode_columns, Some(24));
        assert_eq!(state.barcode_rows, Some(24));
        assert_eq!(state.barcode_mode, Some("6".to_string()));
    }

    #[test]
    fn test_datamatrix_height_ceiling() {
        let handler = DataMatrixHandler;
        let mut state = PrinterState::default();

        handler.parse("^BX,10.7", &mut state).unwrap();
        assert_eq!(state.barcode_height, Some(11)); // Ceiling of 10.7
    }

    #[test]
    fn test_datamatrix_format_id_zero_filtered() {
        let handler = DataMatrixHandler;
        let mut state = PrinterState::default();

        handler.parse("^BX,,,,,0", &mut state).unwrap();
        assert_eq!(state.barcode_mode, None); // Zero filtered out
    }

    #[test]
    fn test_datamatrix_can_parse() {
        let handler = DataMatrixHandler;
        assert!(handler.can_parse("^BX"));
        assert!(handler.can_parse("^bx"));
        assert!(!handler.can_parse("^BO"));
        assert!(!handler.can_parse("^B"));
    }

    #[test]
    fn test_datamatrix_with_all_parameters() {
        let handler = DataMatrixHandler;
        let mut state = PrinterState::default();

        // Test with all parameters provided
        handler.parse("^BXI,20.9,200,32,32,4", &mut state).unwrap();

        assert_eq!(state.barcode_orientation, Some("I".to_string()));
        assert_eq!(state.barcode_height, Some(21)); // Ceiling of 20.9
        assert_eq!(state.barcode_quality, Some(200));
        assert_eq!(state.barcode_columns, Some(32));
        assert_eq!(state.barcode_rows, Some(32));
        assert_eq!(state.barcode_mode, Some("4".to_string()));
    }

    #[test]
    fn test_datamatrix_with_empty_params() {
        let handler = DataMatrixHandler;
        let mut state = PrinterState::default();

        // Test with empty parameters
        handler.parse("^BX,,,,,,", &mut state).unwrap();

        // Should use defaults for orientation
        assert_eq!(state.barcode_orientation, Some("N".to_string()));
        // Other parameters should remain None
        assert_eq!(state.barcode_height, None);
        assert_eq!(state.barcode_quality, None);
        assert_eq!(state.barcode_columns, None);
        assert_eq!(state.barcode_rows, None);
        assert_eq!(state.barcode_mode, None);
    }

    #[test]
    fn test_datamatrix_invalid_height() {
        let handler = DataMatrixHandler;
        let mut state = PrinterState::default();

        // Test with non-numeric height - should be parsed as None
        handler.parse("^BXN,invalid", &mut state).unwrap();
        assert_eq!(state.barcode_height, None);
    }

    #[test]
    fn test_datamatrix_invalid_quality() {
        let handler = DataMatrixHandler;
        let mut state = PrinterState::default();

        // Test with non-numeric quality - should be parsed as None
        handler.parse("^BXN,10,invalid", &mut state).unwrap();
        assert_eq!(state.barcode_quality, None);
    }

    #[test]
    fn test_datamatrix_invalid_columns() {
        let handler = DataMatrixHandler;
        let mut state = PrinterState::default();

        // Test with non-numeric columns - should be parsed as None
        handler.parse("^BXN,10,200,invalid", &mut state).unwrap();
        assert_eq!(state.barcode_columns, None);
    }
}
