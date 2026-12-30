//! ^FS (Field Separator) command parser.
//!
//! Syntax: ^FS
//! Marks the end of a field and creates the appropriate element from accumulated state.

use crate::PrinterState;
use crate::elements::{
    BarcodeElement, BarcodeSymbology, ElementKind, FieldBlock, FontRef, Orientation, TextAlignment,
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
            if let Some(symbol) = state.pending_graphic_symbol.take() {
                if !text.is_empty() {
                    let glyph = map_graphic_symbol_code(text.as_bytes()[0]).to_string();
                    let font = FontRef {
                        family: Some("GS".to_string()),
                        height: Some(symbol.height),
                        width: Some(symbol.width),
                    };

                    let element = TextElement {
                        text: glyph,
                        font: Some(font),
                        origin: state.current_origin,
                        orientation: Some(Orientation::from(symbol.orientation)),
                        reverse_print: state.field_reverse_print,
                        field_block: None,
                        from_bottom: state.origin_from_bottom,
                    };

                    elements.push(ElementKind::Text(element));
                }
            } else if let Some(barcode_type) = state.pending_barcode_type.take() {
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
                    wide_to_narrow_ratio: Some(state.default_barcode_dimensions.width_ratio),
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

fn map_graphic_symbol_code(code: u8) -> &'static str {
    match code {
        b'A' => "®",
        b'B' => "©",
        b'C' => "™",
        _ => "",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::{FieldOrientation, GraphicSymbol, Point};

    #[test]
    fn test_barcode_without_height_uses_fallback_baseline_offset() {
        let mut state = PrinterState {
            current_origin: Some(Point { x: 7, y: 120 }),
            origin_from_bottom: true,
            pending_barcode_type: Some(BarcodeSymbology::Code128),
            pending_field_data: Some("42".into()),
            ..Default::default()
        };
        state.default_barcode_dimensions.height = 0;
        let output = FieldSeparatorHandler.parse("^FS", &mut state).unwrap();
        let ElementKind::Barcode(barcode) = &output.elements[0] else {
            panic!("expected a barcode");
        };
        assert_eq!(barcode.height, None);
        assert_eq!(barcode.origin, Some(Point { x: 7, y: 20 }));
    }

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
    fn test_field_separator_handles_graphic_symbol() {
        let handler = FieldSeparatorHandler;
        let mut state = PrinterState {
            pending_field_data: Some("A".to_string()),
            current_origin: Some(Point { x: 5, y: 15 }),
            field_reverse_print: true,
            origin_from_bottom: true,
            pending_graphic_symbol: Some(GraphicSymbol {
                width: 30,
                height: 40,
                orientation: FieldOrientation::Rotate90,
            }),
            ..Default::default()
        };

        let output = handler.parse("^FS", &mut state).unwrap();

        assert_eq!(output.elements.len(), 1);
        match &output.elements[0] {
            ElementKind::Text(te) => {
                assert_eq!(te.text, "®");
                let font = te.font.as_ref().expect("font should be set");
                assert_eq!(font.family.as_deref(), Some("GS"));
                assert_eq!(font.height, Some(40));
                assert_eq!(font.width, Some(30));
                assert_eq!(te.origin, Some(Point { x: 5, y: 15 }));
                assert_eq!(te.orientation, Some(Orientation::Rotated90));
                assert!(te.reverse_print);
                assert!(te.from_bottom);
            }
            _ => panic!("Expected text element"),
        }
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

    #[test]
    fn test_barcode_with_module_width() {
        use crate::elements::BarcodeSymbology;

        let handler = FieldSeparatorHandler;
        let mut state = PrinterState {
            pending_field_data: Some("123".to_string()),
            pending_barcode_type: Some(BarcodeSymbology::Code128),
            barcode_module_width: Some(3),
            ..Default::default()
        };

        let output = handler.parse("^FS", &mut state).unwrap();

        match &output.elements[0] {
            ElementKind::Barcode(be) => {
                assert_eq!(be.module_width, Some(3));
            }
            _ => panic!("Expected barcode element"),
        }
    }

    #[test]
    fn test_barcode_with_height() {
        use crate::elements::BarcodeSymbology;

        let handler = FieldSeparatorHandler;
        let mut state = PrinterState {
            pending_field_data: Some("123".to_string()),
            pending_barcode_type: Some(BarcodeSymbology::Code128),
            barcode_height: Some(150),
            ..Default::default()
        };

        let output = handler.parse("^FS", &mut state).unwrap();

        match &output.elements[0] {
            ElementKind::Barcode(be) => {
                assert_eq!(be.height, Some(150));
            }
            _ => panic!("Expected barcode element"),
        }
    }

    #[test]
    fn test_barcode_with_orientation() {
        use crate::elements::BarcodeSymbology;

        let handler = FieldSeparatorHandler;
        let mut state = PrinterState {
            pending_field_data: Some("123".to_string()),
            pending_barcode_type: Some(BarcodeSymbology::Code128),
            barcode_orientation: Some("R".to_string()),
            ..Default::default()
        };

        let output = handler.parse("^FS", &mut state).unwrap();

        match &output.elements[0] {
            ElementKind::Barcode(be) => {
                assert_eq!(be.orientation, Some("R".to_string()));
            }
            _ => panic!("Expected barcode element"),
        }
    }

    #[test]
    fn test_barcode_with_print_interpretation() {
        use crate::elements::BarcodeSymbology;

        let handler = FieldSeparatorHandler;
        let mut state = PrinterState {
            pending_field_data: Some("123".to_string()),
            pending_barcode_type: Some(BarcodeSymbology::Code128),
            barcode_print_interpretation: Some(true),
            ..Default::default()
        };

        let output = handler.parse("^FS", &mut state).unwrap();

        match &output.elements[0] {
            ElementKind::Barcode(be) => {
                assert_eq!(be.print_interpretation, Some(true));
            }
            _ => panic!("Expected barcode element"),
        }
    }

    #[test]
    fn test_barcode_with_print_above() {
        use crate::elements::BarcodeSymbology;

        let handler = FieldSeparatorHandler;
        let mut state = PrinterState {
            pending_field_data: Some("123".to_string()),
            pending_barcode_type: Some(BarcodeSymbology::Code128),
            barcode_print_above: Some(true),
            ..Default::default()
        };

        let output = handler.parse("^FS", &mut state).unwrap();

        match &output.elements[0] {
            ElementKind::Barcode(be) => {
                assert_eq!(be.print_above, Some(true));
            }
            _ => panic!("Expected barcode element"),
        }
    }

    #[test]
    fn test_barcode_origin_from_bottom() {
        use crate::elements::BarcodeSymbology;

        let handler = FieldSeparatorHandler;
        let mut state = PrinterState {
            pending_field_data: Some("123".to_string()),
            pending_barcode_type: Some(BarcodeSymbology::Code128),
            current_origin: Some(Point { x: 100, y: 200 }),
            origin_from_bottom: true,
            barcode_height: Some(100),
            ..Default::default()
        };

        let output = handler.parse("^FS", &mut state).unwrap();

        match &output.elements[0] {
            ElementKind::Barcode(be) => {
                // Y should be adjusted: 200 - 100 = 100
                assert_eq!(be.origin.unwrap().y, 100);
            }
            _ => panic!("Expected barcode element"),
        }
    }

    #[test]
    fn test_text_with_field_block() {
        let handler = FieldSeparatorHandler;
        let mut state = PrinterState {
            pending_field_data: Some("Multi-line text".to_string()),
            field_block_width: Some(200),
            field_block_max_lines: Some(3),
            field_block_line_spacing: Some(5),
            field_block_alignment: Some("C".to_string()),
            field_block_hang_indent: Some(10),
            ..Default::default()
        };

        let output = handler.parse("^FS", &mut state).unwrap();

        match &output.elements[0] {
            ElementKind::Text(te) => {
                let fb = te.field_block.as_ref().unwrap();
                assert_eq!(fb.max_width, 200);
                assert_eq!(fb.max_lines, 3);
                assert_eq!(fb.line_spacing, 5);
                assert_eq!(fb.alignment, TextAlignment::Center);
                assert_eq!(fb.hanging_indent, 10);
            }
            _ => panic!("Expected text element"),
        }
    }

    #[test]
    fn test_text_with_orientation() {
        use crate::elements::FieldOrientation;

        let handler = FieldSeparatorHandler;
        let mut state = PrinterState {
            pending_field_data: Some("Rotated".to_string()),
            field_orientation: Some(FieldOrientation::Rotate90),
            ..Default::default()
        };

        let output = handler.parse("^FS", &mut state).unwrap();

        match &output.elements[0] {
            ElementKind::Text(te) => {
                assert!(te.orientation.is_some());
            }
            _ => panic!("Expected text element"),
        }
    }

    #[test]
    fn test_text_from_bottom() {
        let handler = FieldSeparatorHandler;
        let mut state = PrinterState {
            pending_field_data: Some("Bottom".to_string()),
            origin_from_bottom: true,
            ..Default::default()
        };

        let output = handler.parse("^FS", &mut state).unwrap();

        match &output.elements[0] {
            ElementKind::Text(te) => {
                assert!(te.from_bottom);
            }
            _ => panic!("Expected text element"),
        }
    }

    #[test]
    fn test_code128_mode_a_no_special_processing() {
        use crate::elements::BarcodeSymbology;

        let handler = FieldSeparatorHandler;
        let mut state = PrinterState {
            pending_field_data: Some(">;123".to_string()),
            pending_barcode_type: Some(BarcodeSymbology::Code128),
            barcode_mode: Some("A".to_string()),
            ..Default::default()
        };

        let output = handler.parse("^FS", &mut state).unwrap();

        match &output.elements[0] {
            ElementKind::Barcode(be) => {
                let data_str = String::from_utf8_lossy(&be.data);
                // In Mode A, >;123 should be literal
                assert_eq!(data_str, ">;123");
            }
            _ => panic!("Expected barcode element"),
        }
    }

    #[test]
    fn test_non_code128_barcode() {
        use crate::elements::BarcodeSymbology;

        let handler = FieldSeparatorHandler;
        let mut state = PrinterState {
            pending_field_data: Some("123456789012".to_string()),
            pending_barcode_type: Some(BarcodeSymbology::Ean13),
            ..Default::default()
        };

        let output = handler.parse("^FS", &mut state).unwrap();

        match &output.elements[0] {
            ElementKind::Barcode(be) => {
                assert_eq!(be.symbology, BarcodeSymbology::Ean13);
                let data_str = String::from_utf8_lossy(&be.data);
                assert_eq!(data_str, "123456789012");
            }
            _ => panic!("Expected barcode element"),
        }
    }

    #[test]
    fn test_can_parse_case_insensitive() {
        let handler = FieldSeparatorHandler;
        assert!(handler.can_parse("^FS"));
        assert!(handler.can_parse("^fs"));
        assert!(handler.can_parse("^Fs"));
        assert!(handler.can_parse("^fS"));
    }

    #[test]
    fn test_can_parse_rejects_short() {
        let handler = FieldSeparatorHandler;
        assert!(!handler.can_parse("^F"));
        assert!(!handler.can_parse("^"));
    }
}
