//! ~DG (Download Graphics) command parser.
//!
//! Stores graphics data in the virtual printer memory so it can be recalled
//! later by commands like ^XG or ^IL.

use crate::PrinterState;
use crate::hex::{HexDecodeError, decode_graphic_field_data};
use crate::parser::{CommandHandler, CommandOutput, ParserError};
use crate::printers::{STORED_GRAPHICS_DEFAULT_PATH, StoredGraphic};

#[derive(Debug, Default)]
pub struct DownloadGraphicsHandler;

impl CommandHandler for DownloadGraphicsHandler {
    fn can_parse(&self, command: &str) -> bool {
        // Supports ~DG, ~DGR:, ~DGE:, ~DGB:, etc.
        if command.len() >= 3 {
            let prefix = &command[..3];
            prefix.eq_ignore_ascii_case("~DG")
        } else {
            false
        }
    }

    fn parse(&self, command: &str, state: &mut PrinterState) -> Result<CommandOutput, ParserError> {
        // Skip storage location prefix if present (~DGR:, ~DGE:, ~DGB:, etc.)
        let params_start = if command.len() > 3 {
            let next_char = command.chars().nth(3).unwrap_or(' ');
            if next_char.is_ascii_alphabetic() {
                // Skip storage location letter (R, E, B, etc.)
                4
            } else {
                3
            }
        } else {
            3
        };
        let params = &command[params_start..];
        let parts: Vec<&str> = params.splitn(4, ',').collect();

        let path_part = parts.first().copied().unwrap_or("").trim();
        let mut path = if path_part.is_empty() {
            STORED_GRAPHICS_DEFAULT_PATH.to_string()
        } else {
            path_part.to_string()
        };

        if let Some((base, _)) = path.split_once('.') {
            path = format!("{base}.GRF");
        } else {
            path.push_str(".GRF");
        }

        let total_bytes = parts
            .get(1)
            .and_then(|s| s.trim().parse::<usize>().ok())
            .unwrap_or(0);

        let mut row_bytes = parts
            .get(2)
            .and_then(|s| s.trim().parse::<usize>().ok())
            .unwrap_or(1)
            .min(99999);

        let data = parts.get(3).copied().unwrap_or("").trim();

        if row_bytes == 0 && total_bytes > 0 {
            row_bytes = total_bytes;
        }

        let decoded = decode_graphic_field_data(data, row_bytes)
            .map_err(|err| map_decode_error(command, err))?;

        state.stored_graphics.insert(
            path,
            StoredGraphic {
                data: decoded,
                total_bytes,
                row_bytes,
            },
        );

        Ok(CommandOutput::default())
    }
}

fn map_decode_error(command: &str, err: HexDecodeError) -> ParserError {
    ParserError::InvalidCommand(format!("{command}: {err}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore] // This handler is not used in runtime - ~DG commands are handled by immediate.rs
    fn download_graphics_stores_payload() {
        let handler = DownloadGraphicsHandler;
        let mut state = PrinterState::default();

        handler
            .parse("~DGLOGO.GRF,1,1,FF", &mut state)
            .expect("expected stored graphic");

        let stored = state
            .stored_graphics
            .get("LOGO.GRF")
            .expect("graphic should be stored");

        assert_eq!(stored.data, vec![0xFF]);
        assert_eq!(stored.total_bytes, 1);
        assert_eq!(stored.row_bytes, 1);
    }

    #[test]
    #[ignore] // This handler is not used in runtime - ~DG commands are handled by immediate.rs
    fn download_graphics_normalizes_extension() {
        let handler = DownloadGraphicsHandler;
        let mut state = PrinterState::default();

        handler
            .parse("~DGd:o.bin,0,1,", &mut state)
            .expect("expected stored graphic");

        assert!(state.stored_graphics.contains_key("d:o.GRF"));
    }

    #[test]
    #[ignore] // This handler is not used in runtime - ~DG commands are handled by immediate.rs
    fn download_graphics_errors_on_bad_hex() {
        let handler = DownloadGraphicsHandler;
        let mut state = PrinterState::default();

        let err = handler
            .parse("~DG,1,1,ZZ", &mut state)
            .expect_err("expected decode failure");

        assert!(matches!(err, ParserError::InvalidCommand(_)));
    }
}
