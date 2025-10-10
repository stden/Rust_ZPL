//! ^GF / ^GFA (Graphic Field) command parser.
//!
//! Supports hexadecimal (A) and raw (B) payloads. AR-compressed graphics (C)
//! are parsed but left as empty payloads until decompression is ported.

use crate::zebrash::PrinterState;
use crate::zebrash::elements::{ElementKind, ImageElement};
use crate::zebrash::hex::{HexDecodeError, decode_graphic_field_data};
use crate::zebrash::parser::{CommandHandler, CommandOutput, ParserError};

#[derive(Debug, Default)]
pub struct GraphicFieldHandler;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum GraphicFormat {
    Hex,
    Raw,
    Ar,
}

impl Default for GraphicFormat {
    fn default() -> Self {
        GraphicFormat::Hex
    }
}

impl CommandHandler for GraphicFieldHandler {
    fn can_parse(&self, command: &str) -> bool {
        command.len() >= 3 && command[..3].eq_ignore_ascii_case("^GF")
    }

    fn parse(&self, command: &str, state: &mut PrinterState) -> Result<CommandOutput, ParserError> {
        let params = &command[3..];
        let parts: Vec<&str> = params.split(',').collect();

        let mut format = GraphicFormat::default();
        if let Some(part) = parts.get(0) {
            if let Some(ch) = part.trim().chars().next() {
                format = match ch.to_ascii_uppercase() {
                    'A' => GraphicFormat::Hex,
                    'B' => GraphicFormat::Raw,
                    'C' => GraphicFormat::Ar,
                    _ => GraphicFormat::Hex,
                };
            }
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
            .min(9_999_999);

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
            (total_bytes + row_bytes - 1) / row_bytes
        } else {
            0
        } as u32;

        let element = ImageElement {
            origin: state.current_origin,
            width,
            height,
            payload,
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
    use crate::zebrash::elements::Point;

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
}
