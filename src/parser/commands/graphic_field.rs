//! ^GF / ^GFA (Graphic Field) command parser.
//!
//! Supports hexadecimal (A) and raw (B) payloads. AR-compressed graphics (C)
//! are parsed but left as empty payloads until decompression is ported.

use crate::PrinterState;
use crate::elements::{ElementKind, ImageElement};
use crate::hex::{HexDecodeError, decode_graphic_field_data};
use crate::parser::{CommandHandler, CommandOutput, ParserError};

#[derive(Debug, Default)]
pub struct GraphicFieldHandler;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum GraphicFormat {
    #[default]
    Hex,
    Raw,
    Ar,
}

impl CommandHandler for GraphicFieldHandler {
    fn can_parse(&self, command: &str) -> bool {
        command.len() >= 3 && command[..3].eq_ignore_ascii_case("^GF")
    }

    fn parse(&self, command: &str, state: &mut PrinterState) -> Result<CommandOutput, ParserError> {
        let params = &command[3..];
        let parts: Vec<&str> = params.split(',').collect();

        let mut format = GraphicFormat::default();
        if let Some(part) = parts.first()
            && let Some(ch) = part.trim().chars().next()
        {
            format = match ch.to_ascii_uppercase() {
                'A' => GraphicFormat::Hex,
                'B' => GraphicFormat::Raw,
                'C' => GraphicFormat::Ar,
                _ => GraphicFormat::Hex,
            };
        }

        let data_bytes = parts
            .get(1)
            .and_then(|s| s.trim().parse::<usize>().ok())
            .unwrap_or(0);

        let mut total_bytes = parts
            .get(2)
            .and_then(|s| s.trim().parse::<usize>().ok())
            .unwrap_or(data_bytes);

        let mut row_bytes = parts
            .get(3)
            .and_then(|s| s.trim().parse::<usize>().ok())
            .unwrap_or(0)
            .min(99999);

        let data = if parts.len() > 4 {
            parts[4..].join(",").trim().to_string()
        } else {
            String::new()
        };

        if row_bytes == 0 && total_bytes > 0 {
            // Avoid division by zero when width is omitted.
            row_bytes = total_bytes;
        }

        let payload = match format {
            GraphicFormat::Hex => decode_graphic_field_data(&data, row_bytes)
                .map_err(|err| map_decode_error(command, err))?,
            GraphicFormat::Raw => data.into_bytes(),
            GraphicFormat::Ar => Vec::new(),
        };

        if total_bytes == 0 {
            total_bytes = payload.len();
        }

        let width = (row_bytes * 8) as u32;
        let height = if row_bytes > 0 {
            total_bytes.div_ceil(row_bytes)
        } else {
            0
        } as u32;

        let element = ImageElement {
            origin: state.current_origin,
            width,
            height,
            payload,
            magnification_x: 1,
            magnification_y: 1,
        };

        Ok(CommandOutput {
            elements: vec![ElementKind::Image(element)],
            pending_commands: Default::default(),
        })
    }
}

fn map_decode_error(command: &str, err: HexDecodeError) -> ParserError {
    ParserError::InvalidCommand(format!("{command}: {err}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::Point;

    #[test]
    fn parse_hex_graphic_field() {
        let handler = GraphicFieldHandler;
        let mut state = PrinterState {
            current_origin: Some(Point { x: 10, y: 20 }),
            ..Default::default()
        };

        let output = handler
            .parse("^GFA,1,1,1,FF", &mut state)
            .expect("expected hex graphic field");

        assert_eq!(output.elements.len(), 1);
        match &output.elements[0] {
            ElementKind::Image(image) => {
                assert_eq!(image.width, 8);
                assert_eq!(image.height, 1);
                assert_eq!(image.origin.unwrap().x, 10);
                assert_eq!(image.payload, vec![0xFF]);
            }
            other => panic!("unexpected element: {other:?}"),
        }
    }

    #[test]
    fn parse_raw_graphic_field() {
        let handler = GraphicFieldHandler;
        let mut state = PrinterState::default();

        let output = handler
            .parse("^GFB,5,5,5,HELLO", &mut state)
            .expect("expected raw graphic field");

        match &output.elements[0] {
            ElementKind::Image(image) => {
                assert_eq!(image.payload, b"HELLO");
            }
            other => panic!("unexpected element: {other:?}"),
        }
    }

    #[test]
    fn parse_invalid_hex_returns_error() {
        let handler = GraphicFieldHandler;
        let mut state = PrinterState::default();

        let err = handler
            .parse("^GFA,1,1,1,ZZ", &mut state)
            .expect_err("expected error for invalid hex");

        assert!(matches!(err, ParserError::InvalidCommand(_)));
    }

    #[test]
    fn parse_ar_format_returns_empty_payload() {
        let handler = GraphicFieldHandler;
        let mut state = PrinterState::default();

        let output = handler
            .parse("^GFC,10,10,2,SomeData", &mut state)
            .expect("AR format should parse");

        match &output.elements[0] {
            ElementKind::Image(image) => {
                assert!(image.payload.is_empty());
            }
            other => panic!("unexpected element: {other:?}"),
        }
    }

    #[test]
    fn parse_unknown_format_defaults_to_hex() {
        let handler = GraphicFieldHandler;
        let mut state = PrinterState::default();

        // 'Z' is unknown format, should default to Hex
        let output = handler
            .parse("^GFZ,1,1,1,FF", &mut state)
            .expect("unknown format should default to hex");

        match &output.elements[0] {
            ElementKind::Image(image) => {
                assert_eq!(image.payload, vec![0xFF]);
            }
            other => panic!("unexpected element: {other:?}"),
        }
    }

    #[test]
    fn parse_zero_row_bytes_uses_total_bytes() {
        let handler = GraphicFieldHandler;
        let mut state = PrinterState::default();

        // row_bytes = 0, total_bytes = 2 -> row_bytes should become 2
        let output = handler
            .parse("^GFA,2,2,0,FFFF", &mut state)
            .expect("should handle zero row bytes");

        match &output.elements[0] {
            ElementKind::Image(image) => {
                assert_eq!(image.width, 16); // 2 row_bytes * 8
                assert_eq!(image.height, 1); // 2 total / 2 row = 1
            }
            other => panic!("unexpected element: {other:?}"),
        }
    }

    #[test]
    fn parse_empty_data_segment() {
        let handler = GraphicFieldHandler;
        let mut state = PrinterState::default();

        // Only 4 parts (no data segment)
        let output = handler
            .parse("^GFA,0,0,0", &mut state)
            .expect("should handle missing data");

        match &output.elements[0] {
            ElementKind::Image(image) => {
                assert!(image.payload.is_empty());
                assert_eq!(image.width, 0);
                assert_eq!(image.height, 0);
            }
            other => panic!("unexpected element: {other:?}"),
        }
    }

    #[test]
    fn parse_total_bytes_zero_uses_payload_len() {
        let handler = GraphicFieldHandler;
        let mut state = PrinterState::default();

        // total_bytes = 0, so should be set to payload.len()
        let output = handler
            .parse("^GFA,2,0,1,FF00", &mut state)
            .expect("should handle zero total_bytes");

        match &output.elements[0] {
            ElementKind::Image(image) => {
                assert!(!image.payload.is_empty());
            }
            other => panic!("unexpected element: {other:?}"),
        }
    }

    #[test]
    fn can_parse_checks_length_and_prefix() {
        let handler = GraphicFieldHandler;
        assert!(handler.can_parse("^GFA,1,1,1,FF"));
        assert!(handler.can_parse("^gf"));
        assert!(!handler.can_parse("^G"));
        assert!(!handler.can_parse("^GB100"));
    }
}
