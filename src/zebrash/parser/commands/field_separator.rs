//! ^FS (Field Separator) command parser.
//!
//! Syntax: ^FS
//! Marks the end of a field and creates the appropriate element from accumulated state.

use crate::zebrash::PrinterState;
use crate::zebrash::elements::{BarcodeElement, ElementKind, Orientation, TextElement};
use crate::zebrash::parser::{CommandHandler, CommandOutput, ParserError};

#[derive(Debug, Default)]
pub struct FieldSeparatorHandler;

impl CommandHandler for FieldSeparatorHandler {
    fn can_parse(&self, command: &str) -> bool {
        command.len() >= 3 && command[..3].eq_ignore_ascii_case("^FS")
    }

    fn parse(
        &self,
        _command: &str,
        state: &mut PrinterState,
    ) -> Result<CommandOutput, ParserError> {
        let mut elements = Vec::new();

        if let Some(text) = state.pending_field_data.take() {
            // Check if this is barcode data
            if let Some(barcode_type) = state.pending_barcode_type.take() {
                let element = BarcodeElement {
                    symbology: barcode_type,
                    data: text.into_bytes(),
                    origin: state.current_origin,
                    height: state.barcode_height.take(),
                    module_width: state.barcode_module_width.take(),
                    mode: state.barcode_mode.take(),
                    orientation: state.barcode_orientation.take(),
                    print_interpretation: state.barcode_print_interpretation.take(),
                    print_above: state.barcode_print_above.take(),
                };

                elements.push(ElementKind::Barcode(element));
            } else {
                // Regular text element
                let element = TextElement {
                    text,
                    font: state.current_font.clone(),
                    origin: state.current_origin,
                    orientation: state.field_orientation.map(Orientation::from),
                    reverse_print: state.field_reverse_print,
                };

                elements.push(ElementKind::Text(element));
            }
        }

        state.reset_field_state();

        Ok(CommandOutput {
            elements,
            pending_commands: Default::default(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::zebrash::elements::Point;

    #[test]
    fn test_field_separator_creates_text_element() {
        let handler = FieldSeparatorHandler;
        let mut state = PrinterState {
            pending_field_data: Some("TEST".to_string()),
            current_origin: Some(Point { x: 10, y: 20 }),
            ..Default::default()
        };

        let output = handler.parse("^FS", &mut state).unwrap();

        assert_eq!(output.elements.len(), 1);
        match &output.elements[0] {
            ElementKind::Text(te) => {
                assert_eq!(te.text, "TEST");
                assert_eq!(te.origin.unwrap().x, 10);
                assert_eq!(te.origin.unwrap().y, 20);
            }
            _ => panic!("Expected text element"),
        }
        assert!(state.pending_field_data.is_none());
    }

    #[test]
    fn test_field_separator_no_data() {
        let handler = FieldSeparatorHandler;
        let mut state = PrinterState::default();

        let output = handler.parse("^FS", &mut state).unwrap();

        assert_eq!(output.elements.len(), 0);
    }

    #[test]
    fn test_field_separator_resets_reverse_print() {
        let handler = FieldSeparatorHandler;
        let mut state = PrinterState {
            pending_field_data: Some("TEXT".to_string()),
            field_reverse_print: true,
            ..Default::default()
        };

        handler.parse("^FS", &mut state).unwrap();

        assert!(!state.field_reverse_print);
    }
}
