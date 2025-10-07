//! ^FS (Field Separator) command parser.
//!
//! Syntax: ^FS
//! Marks the end of a field and creates the appropriate element from accumulated state.

use crate::zebrash::PrinterState;
use crate::zebrash::elements::{ElementKind, TextElement};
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
        // Take the pending field data and create a text element
        if let Some(text) = state.pending_field_data.take() {
            let element = TextElement {
                text,
                font: state.current_font.clone(),
                origin: state.current_origin,
                orientation: state.field_orientation,
                reverse_print: state.field_reverse_print,
            };

            // Reset field-level state
            state.field_reverse_print = false;
            // Keep origin, font for next field (as per ZPL spec)

            return Ok(CommandOutput {
                elements: vec![ElementKind::Text(element)],
                pending_commands: Default::default(),
            });
        }

        // If there's a pending barcode or other element type, handle it here
        // For now, just return empty if no field data
        Ok(CommandOutput::default())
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
