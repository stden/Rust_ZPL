//! ^XG (Recall Graphics) command parser.
//!
//! Loads a previously stored graphic from printer memory and renders it at the
//! current field origin with optional magnification.

use crate::PrinterState;
use crate::elements::{ElementKind, ImageElement};
use crate::parser::{CommandHandler, CommandOutput, ParserError};

#[derive(Debug, Default)]
pub struct RecallGraphicsHandler;

impl CommandHandler for RecallGraphicsHandler {
    fn can_parse(&self, command: &str) -> bool {
        command.len() >= 3 && command[..3].eq_ignore_ascii_case("^XG")
    }

    fn parse(&self, command: &str, state: &mut PrinterState) -> Result<CommandOutput, ParserError> {
        let params = &command[3..];
        let parts: Vec<&str> = params.split(',').collect();

        // Default path for stored graphics
        let mut path = crate::printers::STORED_GRAPHICS_DEFAULT_PATH.to_string();
        if let Some(p) = parts.first() {
            let trimmed = p.trim();
            if !trimmed.is_empty() {
                path = trimmed.to_string();
            }
        }

        // Parse magnification (1-10, default 1)
        let mag_x = parts
            .get(1)
            .and_then(|s| s.trim().parse::<u32>().ok())
            .unwrap_or(1)
            .clamp(1, 10);

        let mag_y = parts
            .get(2)
            .and_then(|s| s.trim().parse::<u32>().ok())
            .unwrap_or(1)
            .clamp(1, 10);

        // Look up stored graphic
        let stored = match state.stored_graphics.get(&path) {
            Some(s) => s,
            None => {
                // Graphic not found - return empty output (Go returns nil)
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
            origin: Some(state.next_element_position),
            width,
            height,
            payload: stored.data.clone(),
            magnification_x: mag_x,
            magnification_y: mag_y,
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
    fn recall_graphics_loads_stored_image() {
        let handler = RecallGraphicsHandler;
        let mut state = PrinterState::default();

        // Store a graphic
        state.stored_graphics.insert(
            "R:LOGO.GRF".to_string(),
            StoredGraphic {
                data: vec![0xFF, 0x00],
                total_bytes: 2,
                row_bytes: 1,
            },
        );

        state.next_element_position = Point { x: 10, y: 20 };

        let output = handler
            .parse("^XGR:LOGO.GRF,1,1", &mut state)
            .expect("should recall graphic");

        assert_eq!(output.elements.len(), 1);
        match &output.elements[0] {
            ElementKind::Image(img) => {
                assert_eq!(img.payload, vec![0xFF, 0x00]);
                assert_eq!(img.width, 8); // 1 byte * 8 bits
                assert_eq!(img.height, 2); // 2 bytes / 1 byte per row
                assert_eq!(img.magnification_x, 1);
                assert_eq!(img.magnification_y, 1);
                assert_eq!(img.origin.unwrap().x, 10);
                assert_eq!(img.origin.unwrap().y, 20);
            }
            other => panic!("unexpected element: {other:?}"),
        }
    }

    #[test]
    fn recall_graphics_applies_magnification() {
        let handler = RecallGraphicsHandler;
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
            .parse("^XGTEST.GRF,3,2", &mut state)
            .expect("should recall graphic");

        match &output.elements[0] {
            ElementKind::Image(img) => {
                assert_eq!(img.magnification_x, 3);
                assert_eq!(img.magnification_y, 2);
            }
            other => panic!("unexpected element: {other:?}"),
        }
    }

    #[test]
    fn recall_graphics_returns_empty_if_not_found() {
        let handler = RecallGraphicsHandler;
        let mut state = PrinterState::default();

        let output = handler
            .parse("^XGMISSING.GRF", &mut state)
            .expect("should return empty output");

        assert_eq!(output.elements.len(), 0);
    }

    #[test]
    fn recall_graphics_zero_row_bytes() {
        let handler = RecallGraphicsHandler;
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
            .parse("^XGZERO.GRF,1,1", &mut state)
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
        let handler = RecallGraphicsHandler;
        assert!(handler.can_parse("^XGR:LOGO.GRF"));
        assert!(handler.can_parse("^xg"));
        assert!(!handler.can_parse("^X"));
        assert!(!handler.can_parse("^XA"));
    }

    #[test]
    fn recall_graphics_clamps_magnification() {
        let handler = RecallGraphicsHandler;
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
            .parse("^XGTEST.GRF,15,0", &mut state)
            .expect("should recall graphic");

        match &output.elements[0] {
            ElementKind::Image(img) => {
                assert_eq!(img.magnification_x, 10); // clamped to max
                assert_eq!(img.magnification_y, 1); // clamped to min
            }
            other => panic!("unexpected element: {other:?}"),
        }
    }
}
