//! ^BY (Bar Code Field Default) command parser.
//!
//! Syntax: ^BYw,r,h
//! - w: module width (narrow bar width) in dots, range 1-10, default 2
//! - r: wide/narrow ratio, range 2.0-3.0, default 3.0
//! - h: barcode height in dots, default depends on barcode type

use crate::PrinterState;
use crate::parser::{CommandHandler, CommandOutput, ParserError};

#[derive(Debug, Default)]
pub struct BarcodeFieldDefaultHandler;

impl CommandHandler for BarcodeFieldDefaultHandler {
    fn can_parse(&self, command: &str) -> bool {
        command.len() >= 3 && command[..3].eq_ignore_ascii_case("^BY")
    }

    fn parse(&self, command: &str, state: &mut PrinterState) -> Result<CommandOutput, ParserError> {
        let params = &command[3..]; // Skip "^BY"
        let parts: Vec<&str> = params.split(',').collect();

        // w - module width (1-10 dots, default 2)
        if !parts.is_empty()
            && !parts[0].is_empty()
            && let Ok(width) = parts[0].parse::<u32>()
        {
            state.default_barcode_dimensions.module_width = width.clamp(1, 10);
        }

        // r - wide/narrow ratio (2.0-3.0, default 3.0)
        if parts.len() > 1
            && !parts[1].is_empty()
            && let Ok(ratio) = parts[1].parse::<f64>()
        {
            state.default_barcode_dimensions.width_ratio = ratio.clamp(2.0, 3.0);
        }

        // h - default height
        if parts.len() > 2
            && !parts[2].is_empty()
            && let Ok(height) = parts[2].parse::<u32>()
        {
            state.default_barcode_dimensions.height = height;
        }

        Ok(CommandOutput::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_by_command_basic() {
        let handler = BarcodeFieldDefaultHandler;
        let mut state = PrinterState::default();

        handler.parse("^BY", &mut state).unwrap();

        // Should keep defaults when no params provided
        assert_eq!(state.default_barcode_dimensions.module_width, 2);
        assert_eq!(state.default_barcode_dimensions.width_ratio, 3.0);
    }

    #[test]
    fn test_by_command_module_width() {
        let handler = BarcodeFieldDefaultHandler;
        let mut state = PrinterState::default();

        handler.parse("^BY3", &mut state).unwrap();

        assert_eq!(state.default_barcode_dimensions.module_width, 3);
        assert_eq!(state.default_barcode_dimensions.width_ratio, 3.0);
    }

    #[test]
    fn test_by_command_all_params() {
        let handler = BarcodeFieldDefaultHandler;
        let mut state = PrinterState::default();

        handler.parse("^BY3,2.5,150", &mut state).unwrap();

        assert_eq!(state.default_barcode_dimensions.module_width, 3);
        assert_eq!(state.default_barcode_dimensions.width_ratio, 2.5);
        assert_eq!(state.default_barcode_dimensions.height, 150);
    }

    #[test]
    fn test_by_command_clamping() {
        let handler = BarcodeFieldDefaultHandler;
        let mut state = PrinterState::default();

        // Test width clamping to 1-10
        handler.parse("^BY15", &mut state).unwrap();
        assert_eq!(state.default_barcode_dimensions.module_width, 10);

        handler.parse("^BY0", &mut state).unwrap();
        assert_eq!(state.default_barcode_dimensions.module_width, 1);

        // Test ratio clamping to 2.0-3.0
        handler.parse("^BY2,1.5", &mut state).unwrap();
        assert_eq!(state.default_barcode_dimensions.width_ratio, 2.0);

        handler.parse("^BY2,3.5", &mut state).unwrap();
        assert_eq!(state.default_barcode_dimensions.width_ratio, 3.0);
    }

    #[test]
    fn test_by_command_partial_params() {
        let handler = BarcodeFieldDefaultHandler;
        let mut state = PrinterState::default();

        // Only ratio specified
        handler.parse("^BY,2.5", &mut state).unwrap();
        assert_eq!(state.default_barcode_dimensions.module_width, 2);
        assert_eq!(state.default_barcode_dimensions.width_ratio, 2.5);

        // Width and height, skip ratio
        handler.parse("^BY4,,200", &mut state).unwrap();
        assert_eq!(state.default_barcode_dimensions.module_width, 4);
        assert_eq!(state.default_barcode_dimensions.width_ratio, 2.5); // unchanged
        assert_eq!(state.default_barcode_dimensions.height, 200);
    }

    #[test]
    fn test_by_can_parse() {
        let handler = BarcodeFieldDefaultHandler;
        assert!(handler.can_parse("^BY"));
        assert!(handler.can_parse("^by"));
        assert!(!handler.can_parse("^BX"));
    }
}
