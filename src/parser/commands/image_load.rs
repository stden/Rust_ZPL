//! ^IL (Image Load) command parser.
//!
//! Loads an image from printer memory and renders it at the current position.
//! Similar to ^XG but without magnification parameters.

use crate::PrinterState;
use crate::elements::{ElementKind, ImageElement};
use crate::parser::{CommandHandler, CommandOutput, ParserError};

#[derive(Debug, Default)]
pub struct ImageLoadHandler;

impl CommandHandler for ImageLoadHandler {
    fn can_parse(&self, command: &str) -> bool {
        command.len() >= 3 && command[..3].eq_ignore_ascii_case("^IL")
    }

    fn parse(&self, command: &str, state: &mut PrinterState) -> Result<CommandOutput, ParserError> {
        let params = &command[3..];
        let trimmed = params.trim();

        // Parse path (with optional colon prefix)
        let mut path = crate::printers::STORED_GRAPHICS_DEFAULT_PATH.to_string();
        if !trimmed.is_empty() {
            path = if let Some(stripped) = trimmed.strip_prefix(':') {
                stripped.to_string()
            } else {
                trimmed.to_string()
            };
        }

        // Look up stored graphic
        let stored = match state.stored_graphics.get(&path) {
            Some(s) => s,
            None => {
                // Graphic not found - return empty output
                return Ok(CommandOutput::default());
            }
        };

        let width = (stored.row_bytes * 8) as u32;
        let height = if stored.row_bytes > 0 {
            stored.total_bytes.div_ceil(stored.row_bytes)
        } else {
            0
        } as u32;

        let element = ImageElement {
            origin: state.current_origin,
            width,
            height,
            payload: stored.data.clone(),
            magnification_x: 1,
            magnification_y: 1,
        };

        Ok(CommandOutput {
            elements: vec![ElementKind::Image(element)],
            pending_commands: Default::default(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::Point;
    use crate::printers::StoredGraphic;

    #[test]
    fn image_load_loads_stored_graphic() {
        let handler = ImageLoadHandler;
        let mut state = PrinterState::default();

        state.stored_graphics.insert(
            "E:IMAGE.GRF".to_string(),
            StoredGraphic {
                data: vec![0xAA, 0x55],
                total_bytes: 2,
                row_bytes: 1,
            },
        );

        state.current_origin = Some(Point { x: 5, y: 10 });

        let output = handler
            .parse("^IL:E:IMAGE.GRF", &mut state)
            .expect("should load image");

        assert_eq!(output.elements.len(), 1);
        match &output.elements[0] {
            ElementKind::Image(img) => {
                assert_eq!(img.payload, vec![0xAA, 0x55]);
                assert_eq!(img.width, 8);
                assert_eq!(img.height, 2);
                assert_eq!(img.magnification_x, 1);
                assert_eq!(img.magnification_y, 1);
                assert_eq!(img.origin.unwrap().x, 5);
            }
            other => panic!("unexpected element: {other:?}"),
        }
    }

    #[test]
    fn image_load_handles_missing_colon() {
        let handler = ImageLoadHandler;
        let mut state = PrinterState::default();

        state.stored_graphics.insert(
            "TEST.GRF".to_string(),
            StoredGraphic {
                data: vec![0xFF],
                total_bytes: 1,
                row_bytes: 1,
            },
        );

        let output = handler
            .parse("^ILTEST.GRF", &mut state)
            .expect("should load image");

        assert_eq!(output.elements.len(), 1);
    }

    #[test]
    fn image_load_returns_empty_if_not_found() {
        let handler = ImageLoadHandler;
        let mut state = PrinterState::default();

        let output = handler
            .parse("^IL:MISSING.GRF", &mut state)
            .expect("should return empty output");

        assert_eq!(output.elements.len(), 0);
    }

    #[test]
    fn image_load_zero_row_bytes() {
        let handler = ImageLoadHandler;
        let mut state = PrinterState::default();

        state.stored_graphics.insert(
            "ZERO.GRF".to_string(),
            StoredGraphic {
                data: vec![0xFF],
                total_bytes: 1,
                row_bytes: 0,
            },
        );

        let output = handler
            .parse("^ILZERO.GRF", &mut state)
            .expect("should handle zero row_bytes");

        match &output.elements[0] {
            ElementKind::Image(img) => {
                assert_eq!(img.width, 0);
                assert_eq!(img.height, 0);
            }
            other => panic!("unexpected element: {other:?}"),
        }
    }

    #[test]
    fn can_parse_checks_prefix() {
        let handler = ImageLoadHandler;
        assert!(handler.can_parse("^ILR:IMAGE.GRF"));
        assert!(handler.can_parse("^il"));
        assert!(!handler.can_parse("^I"));
        assert!(!handler.can_parse("^GB"));
    }

    #[test]
    fn image_load_empty_path_uses_default() {
        let handler = ImageLoadHandler;
        let mut state = PrinterState::default();

        state.stored_graphics.insert(
            crate::printers::STORED_GRAPHICS_DEFAULT_PATH.to_string(),
            StoredGraphic {
                data: vec![0xAA],
                total_bytes: 1,
                row_bytes: 1,
            },
        );

        let output = handler
            .parse("^IL", &mut state)
            .expect("should use default path");

        assert_eq!(output.elements.len(), 1);
    }
}
