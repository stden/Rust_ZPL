//! ^FS (Field Separator) command parser.
//!
//! Syntax: ^FS
//! Marks the end of a field and creates the appropriate element from accumulated state.

use crate::PrinterState;
use crate::elements::{
    BarcodeElement, BarcodeSymbology, ElementKind, FieldBlock, Orientation, TextAlignment,
    TextElement,
};
use crate::parser::code128_special;
use crate::parser::{CommandHandler, CommandOutput, ParserError};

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
                // Process Code128 special characters only for non-Mode-A barcodes
                // In Mode A, special chars like >;  are literal data, not escape sequences
                let barcode_mode = state.barcode_mode.as_deref();
                let processed_text = if matches!(barcode_type, BarcodeSymbology::Code128)
                    && !matches!(barcode_mode, Some("A"))
                {
                    let elements = code128_special::parse_special_chars(&text);
                    code128_special::elements_to_string(&elements)
                } else {
                    text.clone()
                };

                // Use module_width from barcode command if set, otherwise use ^BY default
                let module_width = state
                    .barcode_module_width
                    .take()
                    .or(Some(state.default_barcode_dimensions.module_width));

                // Use height from barcode command if set, otherwise use ^BY default if available
                let height = state.barcode_height.take().or(
                    if state.default_barcode_dimensions.height > 0 {
                        Some(state.default_barcode_dimensions.height)
                    } else {
                        None
                    },
                );

                // Adjust barcode origin for ^FT positioning
                // When ^FT is used (origin_from_bottom = true), the Y coordinate represents
                // the baseline (bottom) of the barcode, not the top.
                // To convert to top-left origin: Y_top = Y_baseline - barcode_height
                let adjusted_origin = if state.origin_from_bottom {
                    state.current_origin.map(|pt| {
                        let barcode_height = height.unwrap_or(100) as i32;
                        crate::elements::Point {
                            x: pt.x,
                            y: pt.y - barcode_height,
                        }
                    })
                } else {
                    state.current_origin
                };

                let element = BarcodeElement {
                    symbology: barcode_type,
                    data: processed_text.into_bytes(),
                    origin: adjusted_origin,
                    height,
                    module_width,
                    mode: state.barcode_mode.take(),
                    orientation: state.barcode_orientation.take(),
                    print_interpretation: state.barcode_print_interpretation.take(),
                    print_above: state.barcode_print_above.take(),
                };

                elements.push(ElementKind::Barcode(element));
            } else {
                // Regular text element
                // Create field_block from state if parameters are present
                let field_block = if state.field_block_width.is_some() {
                    let alignment = state
                        .field_block_alignment
                        .as_ref()
                        .and_then(|s| s.chars().next())
                        .map(TextAlignment::from_char)
                        .unwrap_or(TextAlignment::Left);

                    Some(FieldBlock {
                        max_width: state.field_block_width.unwrap_or(0) as i32,
                        max_lines: state.field_block_max_lines.unwrap_or(1) as i32,
                        line_spacing: state.field_block_line_spacing.unwrap_or(0),
                        alignment,
                        hanging_indent: state.field_block_hang_indent.unwrap_or(0) as i32,
                    })
                } else {
                    None
                };

                // In ZPL, the '&' character is used as a line break in text fields
                // We keep the text as-is with '&' characters - the drawer will handle multi-line rendering
                let element = TextElement {
                    text,
                    font: state.current_font.clone(),
                    origin: state.current_origin,
                    orientation: state.field_orientation.map(Orientation::from),
                    reverse_print: state.field_reverse_print,
                    field_block,
                    from_bottom: state.origin_from_bottom,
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
    use crate::elements::Point;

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

    #[test]
    fn test_code128_with_special_chars() {
        use crate::elements::BarcodeSymbology;

        let handler = FieldSeparatorHandler;
        let mut state = PrinterState {
            pending_field_data: Some(">;382436>6CODE128".to_string()),
            pending_barcode_type: Some(BarcodeSymbology::Code128),
            current_origin: Some(Point { x: 50, y: 50 }),
            ..Default::default()
        };

        let output = handler.parse("^FS", &mut state).unwrap();

        assert_eq!(output.elements.len(), 1);
        match &output.elements[0] {
            ElementKind::Barcode(be) => {
                assert_eq!(be.symbology, BarcodeSymbology::Code128);
                // The data should now contain FNC1 character (Unicode \u{00f1})
                let data_str = String::from_utf8_lossy(&be.data);
                // Check that it starts with FNC1
                assert_eq!(data_str.chars().next(), Some('\u{00f1}'));
            }
            _ => panic!("Expected barcode element"),
        }
    }

    #[test]
    fn test_code128_preserves_regular_text() {
        use crate::elements::BarcodeSymbology;

        let handler = FieldSeparatorHandler;
        let mut state = PrinterState {
            pending_field_data: Some("12345678".to_string()),
            pending_barcode_type: Some(BarcodeSymbology::Code128),
            ..Default::default()
        };

        let output = handler.parse("^FS", &mut state).unwrap();

        assert_eq!(output.elements.len(), 1);
        match &output.elements[0] {
            ElementKind::Barcode(be) => {
                let data_str = String::from_utf8_lossy(&be.data);
                assert_eq!(data_str, "12345678");
            }
            _ => panic!("Expected barcode element"),
        }
    }
}
