//! ^BQ (QR Code Barcode) command parser.
//!
//! Syntax: ^BQa,b,c,d,e
//! - a: orientation (N, R, I, B)
//! - b: model (1=original, 2=enhanced - default)
//! - c: magnification factor (1-10, default 1)
//! - d: error correction level (H, Q, M, L - default Q)
//! - e: mask value (0-7)

use crate::PrinterState;
use crate::elements::BarcodeSymbology;
use crate::parser::{CommandHandler, CommandOutput, ParserError};

#[derive(Debug, Default)]
pub struct QrCodeHandler;

impl CommandHandler for QrCodeHandler {
    fn can_parse(&self, command: &str) -> bool {
        command.len() >= 3 && command[..3].eq_ignore_ascii_case("^BQ")
    }

    fn parse(&self, command: &str, state: &mut PrinterState) -> Result<CommandOutput, ParserError> {
        let params = &command[3..]; // Skip "^BQ"
        let parts: Vec<&str> = params.split(',').collect();

        // Parse orientation (N=normal, R=90°, I=180°, B=270°)
        let orientation = parts
            .first()
            .filter(|s| !s.is_empty())
            .map(|s| s.to_uppercase())
            .unwrap_or_else(|| "N".to_string());

        // Parse model (1 or 2)
        let model = parts
            .get(1)
            .and_then(|s| s.parse::<u32>().ok().filter(|&v| v == 1 || v == 2));

        // Parse magnification factor (1-10, clamped to 1-100 in Go)
        let magnification = parts
            .get(2)
            .and_then(|s| s.parse::<u32>().ok().map(|v| v.clamp(1, 100)));

        // Parse error correction level (H, Q, M, L)
        let error_correction = parts.get(3).filter(|s| !s.is_empty()).map(|s| {
            match s.to_uppercase().chars().next() {
                Some('H') => 0,
                Some('Q') => 1,
                Some('M') => 2,
                Some('L') => 3,
                _ => 1, // Default to Q
            }
        });

        // Parse mask value (0-7)
        let mask = parts
            .get(4)
            .and_then(|s| s.parse::<u32>().ok().filter(|&v| v <= 7));

        // Store barcode configuration in state for use by ^FD
        state.pending_barcode_type = Some(BarcodeSymbology::QR);
        state.barcode_orientation = Some(orientation);
        state.barcode_model = model;
        state.barcode_magnification = magnification;
        state.barcode_error_correction = error_correction;
        state.barcode_mask = mask;

        Ok(CommandOutput::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_qr_basic() {
        let handler = QrCodeHandler;
        let mut state = PrinterState::default();

        handler.parse("^BQ", &mut state).unwrap();

        assert!(matches!(
            state.pending_barcode_type,
            Some(BarcodeSymbology::QR)
        ));
        assert_eq!(state.barcode_orientation, Some("N".to_string()));
    }

    #[test]
    fn test_qr_with_magnification() {
        let handler = QrCodeHandler;
        let mut state = PrinterState::default();

        handler.parse("^BQN,2,5", &mut state).unwrap();

        assert_eq!(state.barcode_model, Some(2));
        assert_eq!(state.barcode_magnification, Some(5));
    }

    #[test]
    fn test_qr_full_params() {
        let handler = QrCodeHandler;
        let mut state = PrinterState::default();

        handler.parse("^BQR,2,3,H,4", &mut state).unwrap();

        assert_eq!(state.barcode_orientation, Some("R".to_string()));
        assert_eq!(state.barcode_model, Some(2));
        assert_eq!(state.barcode_magnification, Some(3));
        assert_eq!(state.barcode_error_correction, Some(0)); // H = 0
        assert_eq!(state.barcode_mask, Some(4));
    }

    #[test]
    fn test_qr_error_correction_levels() {
        let handler = QrCodeHandler;

        let mut state = PrinterState::default();
        handler.parse("^BQN,2,3,L", &mut state).unwrap();
        assert_eq!(state.barcode_error_correction, Some(3)); // L = 3

        let mut state = PrinterState::default();
        handler.parse("^BQN,2,3,M", &mut state).unwrap();
        assert_eq!(state.barcode_error_correction, Some(2)); // M = 2

        let mut state = PrinterState::default();
        handler.parse("^BQN,2,3,Q", &mut state).unwrap();
        assert_eq!(state.barcode_error_correction, Some(1)); // Q = 1
    }

    #[test]
    fn test_qr_invalid_model() {
        let handler = QrCodeHandler;
        let mut state = PrinterState::default();

        handler.parse("^BQN,3,1", &mut state).unwrap(); // Model 3 is invalid
        assert_eq!(state.barcode_model, None); // Should be filtered out
    }

    #[test]
    fn test_qr_invalid_magnification() {
        let handler = QrCodeHandler;
        let mut state = PrinterState::default();

        handler.parse("^BQN,2,invalid", &mut state).unwrap(); // Invalid magnification
        assert_eq!(state.barcode_magnification, None); // Should be parsed as None
    }

    #[test]
    fn test_qr_magnification_clamping() {
        let handler = QrCodeHandler;
        let mut state = PrinterState::default();

        // Test upper clamp
        handler.parse("^BQN,2,150", &mut state).unwrap();
        assert_eq!(state.barcode_magnification, Some(100)); // Should be clamped to 100

        // Test lower clamp
        handler.parse("^BQN,2,0", &mut state).unwrap();
        assert_eq!(state.barcode_magnification, Some(1)); // Should be clamped to 1
    }

    #[test]
    fn test_qr_invalid_error_correction() {
        let handler = QrCodeHandler;
        let mut state = PrinterState::default();

        handler.parse("^BQN,2,1,X", &mut state).unwrap(); // X is invalid error correction
        assert_eq!(state.barcode_error_correction, Some(1)); // Should default to Q=1
    }

    #[test]
    fn test_qr_invalid_mask() {
        let handler = QrCodeHandler;
        let mut state = PrinterState::default();

        handler.parse("^BQN,2,1,Q,10", &mut state).unwrap(); // 10 is invalid mask value
        assert_eq!(state.barcode_mask, None); // Should be filtered out
    }

    #[test]
    fn test_qr_with_all_parameters() {
        let handler = QrCodeHandler;
        let mut state = PrinterState::default();

        handler.parse("^BQB,1,5,H,3", &mut state).unwrap();

        assert_eq!(state.barcode_orientation, Some("B".to_string()));
        assert_eq!(state.barcode_model, Some(1));
        assert_eq!(state.barcode_magnification, Some(5));
        assert_eq!(state.barcode_error_correction, Some(0)); // H = 0
        assert_eq!(state.barcode_mask, Some(3));
    }

    #[test]
    fn test_qr_with_empty_params() {
        let handler = QrCodeHandler;
        let mut state = PrinterState::default();

        handler.parse("^BQ,,,,", &mut state).unwrap();

        assert_eq!(state.barcode_orientation, Some("N".to_string())); // Default
        assert_eq!(state.barcode_model, None); // Not specified
        assert_eq!(state.barcode_magnification, None); // Not specified
        assert_eq!(state.barcode_error_correction, None); // Not specified
        assert_eq!(state.barcode_mask, None); // Not specified
    }
}
