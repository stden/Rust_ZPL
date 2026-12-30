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
        // Skip storage location prefix if present (~DGR:, ~DGE:, ~DGB:, ~DGA:)
        // Storage locations: R (DRAM), E (EPROM), B (Reserved), A (All)
        // Note: d: (e.g., d:o.bin) is NOT a storage prefix, it's part of filename
        let params_start = if command.len() > 4 {
            let storage_char = command.chars().nth(3).unwrap_or(' ');
            let colon_char = command.chars().nth(4);
            // Check if it's a valid ZPL storage prefix (single uppercase letter + colon)
            if colon_char == Some(':')
                && matches!(storage_char, 'R' | 'E' | 'B' | 'A' | 'r' | 'e' | 'b' | 'a')
            {
                // Skip storage location letter and colon
                5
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
            // Strip drive-letter prefix (e.g., "d:", "R:") from filename
            let cleaned = if path_part.len() >= 2 && path_part.as_bytes()[1] == b':' {
                &path_part[2..]
            } else {
                path_part
            };
            if cleaned.is_empty() {
                STORED_GRAPHICS_DEFAULT_PATH.to_string()
            } else {
                cleaned.to_string()
            }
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
    fn test_download_short_name_and_drive_only() {
        let mut state = PrinterState::default();
        DownloadGraphicsHandler.parse("~DGA", &mut state).unwrap();
        assert!(state.stored_graphics["A.GRF"].data.is_empty());
        DownloadGraphicsHandler
            .parse("~DGd:,1,1,80", &mut state)
            .unwrap();
        assert_eq!(
            state.stored_graphics[STORED_GRAPHICS_DEFAULT_PATH].data,
            [0x80]
        );
    }

    #[test]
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
    fn download_graphics_normalizes_extension() {
        let handler = DownloadGraphicsHandler;
        let mut state = PrinterState::default();

        handler
            .parse("~DGd:o.bin,0,1,", &mut state)
            .expect("expected stored graphic");

        assert!(state.stored_graphics.contains_key("o.GRF"));
    }

    #[test]
    fn download_graphics_errors_on_bad_hex() {
        let handler = DownloadGraphicsHandler;
        let mut state = PrinterState::default();

        let err = handler
            .parse("~DG,1,1,ZZ", &mut state)
            .expect_err("expected decode failure");

        if let ParserError::InvalidCommand(message) = err {
            assert!(message.contains("~DG"));
            assert!(message.contains("Invalid hex"));
        } else {
            panic!("unexpected error variant: {err:?}");
        }
    }

    #[test]
    fn download_graphics_clamps_row_bytes() {
        let handler = DownloadGraphicsHandler;
        let mut state = PrinterState::default();

        handler
            .parse("~DGicon,10,100000,FF", &mut state)
            .expect("expected stored graphic");

        let stored = state
            .stored_graphics
            .get("icon.GRF")
            .expect("graphic should be stored");

        assert_eq!(stored.row_bytes, 99999);
    }

    #[test]
    fn download_graphics_uses_total_bytes_for_missing_row_bytes() {
        let handler = DownloadGraphicsHandler;
        let mut state = PrinterState::default();

        handler
            .parse("~DGfoo,4,0,FFFF", &mut state)
            .expect("expected stored graphic");

        let stored = state
            .stored_graphics
            .get("foo.GRF")
            .expect("graphic should be stored");

        assert_eq!(stored.row_bytes, 4);
    }

    #[test]
    fn download_graphics_with_storage_location_r() {
        let handler = DownloadGraphicsHandler;
        let mut state = PrinterState::default();

        handler
            .parse("~DGR:LOGO,1,1,FF", &mut state)
            .expect("expected stored graphic");

        assert!(state.stored_graphics.contains_key("LOGO.GRF"));
    }

    #[test]
    fn download_graphics_with_storage_location_e() {
        let handler = DownloadGraphicsHandler;
        let mut state = PrinterState::default();

        handler
            .parse("~DGE:TEST,2,2,FFFF", &mut state)
            .expect("expected stored graphic");

        let stored = state.stored_graphics.get("TEST.GRF").unwrap();
        assert_eq!(stored.data, vec![0xFF, 0xFF]);
    }

    #[test]
    fn download_graphics_with_large_payload() {
        let handler = DownloadGraphicsHandler;
        let mut state = PrinterState::default();

        // Create a larger hex payload (100 bytes)
        let large_data = "FF".repeat(100);
        let command = format!("~DGBIG.GRF,100,10,{}", large_data);

        handler
            .parse(&command, &mut state)
            .expect("expected success");

        let stored = state.stored_graphics.get("BIG.GRF").unwrap();
        assert_eq!(stored.data.len(), 100);
        assert_eq!(stored.total_bytes, 100);
        assert_eq!(stored.row_bytes, 10);
    }

    #[test]
    fn download_graphics_empty_data_field() {
        let handler = DownloadGraphicsHandler;
        let mut state = PrinterState::default();

        handler
            .parse("~DGEMPTY.GRF,0,1,", &mut state)
            .expect("expected stored graphic");

        let stored = state.stored_graphics.get("EMPTY.GRF").unwrap();
        assert_eq!(stored.data.len(), 0);
    }

    #[test]
    fn download_graphics_row_bytes_zero_defaults_to_total() {
        let handler = DownloadGraphicsHandler;
        let mut state = PrinterState::default();

        handler
            .parse("~DGTEST.GRF,4,0,FFFFFFFF", &mut state)
            .expect("expected stored graphic");

        let stored = state.stored_graphics.get("TEST.GRF").unwrap();
        assert_eq!(stored.row_bytes, 4); // Should default to total_bytes
    }

    #[test]
    fn download_graphics_missing_parameters_uses_defaults() {
        let handler = DownloadGraphicsHandler;
        let mut state = PrinterState::default();

        // Missing all parameters after name
        handler
            .parse("~DGDEFAULT.GRF", &mut state)
            .expect("expected stored graphic");

        assert!(state.stored_graphics.contains_key("DEFAULT.GRF"));
    }

    #[test]
    fn download_graphics_default_path_when_empty() {
        let handler = DownloadGraphicsHandler;
        let mut state = PrinterState::default();

        // Empty path - should use default
        handler
            .parse("~DG,1,1,FF", &mut state)
            .expect("expected stored graphic");

        // Should use STORED_GRAPHICS_DEFAULT_PATH
        let has_default = state
            .stored_graphics
            .keys()
            .any(|k| k.contains("UNKNOWN") || k.contains(".GRF"));
        assert!(has_default);
    }

    #[test]
    fn download_graphics_preserves_base_name_with_extension() {
        let handler = DownloadGraphicsHandler;
        let mut state = PrinterState::default();

        handler
            .parse("~DGLOGO.PNG,1,1,FF", &mut state)
            .expect("expected stored graphic");

        // Should normalize to .GRF extension
        assert!(state.stored_graphics.contains_key("LOGO.GRF"));
    }

    #[test]
    fn download_graphics_row_bytes_max_clamp() {
        let handler = DownloadGraphicsHandler;
        let mut state = PrinterState::default();

        // Row bytes > 99999 should be clamped
        handler
            .parse("~DGTEST.GRF,10,100000,FFFFFFFFFFFF", &mut state)
            .expect("expected stored graphic");

        let stored = state.stored_graphics.get("TEST.GRF").unwrap();
        assert_eq!(stored.row_bytes, 99999); // Should be clamped
    }

    #[test]
    fn can_parse_identifies_dg_commands() {
        let handler = DownloadGraphicsHandler;

        assert!(handler.can_parse("~DGTEST"));
        assert!(handler.can_parse("~dgtest")); // Case insensitive
        assert!(handler.can_parse("~DGR:TEST"));
        assert!(handler.can_parse("~DGE:TEST"));
        assert!(!handler.can_parse("~DF")); // Different command
        assert!(!handler.can_parse("^DG")); // Wrong prefix
        assert!(!handler.can_parse("~D")); // Too short
    }

    #[test]
    fn download_graphics_with_storage_prefix_r() {
        let handler = DownloadGraphicsHandler;
        let mut state = PrinterState::default();

        handler
            .parse("~DGR:test.bin,1,1,FF", &mut state)
            .expect("should parse with R: prefix");

        assert!(state.stored_graphics.contains_key("test.GRF"));
    }

    #[test]
    fn download_graphics_with_storage_prefix_e() {
        let handler = DownloadGraphicsHandler;
        let mut state = PrinterState::default();

        handler
            .parse("~DGE:test.bin,1,1,FF", &mut state)
            .expect("should parse with E: prefix");

        assert!(state.stored_graphics.contains_key("test.GRF"));
    }

    #[test]
    fn download_graphics_with_storage_prefix_b() {
        let handler = DownloadGraphicsHandler;
        let mut state = PrinterState::default();

        handler
            .parse("~DGB:test.bin,1,1,FF", &mut state)
            .expect("should parse with B: prefix");

        assert!(state.stored_graphics.contains_key("test.GRF"));
    }

    #[test]
    fn download_graphics_with_storage_prefix_a() {
        let handler = DownloadGraphicsHandler;
        let mut state = PrinterState::default();

        handler
            .parse("~DGA:test.bin,1,1,FF", &mut state)
            .expect("should parse with A: prefix");

        assert!(state.stored_graphics.contains_key("test.GRF"));
    }

    #[test]
    fn download_graphics_empty_filename_uses_default() {
        let handler = DownloadGraphicsHandler;
        let mut state = PrinterState::default();

        handler
            .parse("~DG,1,1,FF", &mut state)
            .expect("should use default path");

        assert!(state.stored_graphics.contains_key("R:UNKNOWN.GRF"));
    }

    #[test]
    fn download_graphics_no_extension_adds_grf() {
        let handler = DownloadGraphicsHandler;
        let mut state = PrinterState::default();

        handler
            .parse("~DGLOGO,1,1,FF", &mut state)
            .expect("should add .GRF extension");

        assert!(state.stored_graphics.contains_key("LOGO.GRF"));
    }

    #[test]
    fn download_graphics_row_bytes_zero_uses_total() {
        let handler = DownloadGraphicsHandler;
        let mut state = PrinterState::default();

        handler
            .parse("~DGTEST.GRF,4,0,FFFF", &mut state)
            .expect("should handle row_bytes=0");

        let stored = state.stored_graphics.get("TEST.GRF").unwrap();
        assert_eq!(stored.row_bytes, 4);
    }

    #[test]
    fn download_graphics_can_parse_lowercase() {
        let handler = DownloadGraphicsHandler;
        assert!(handler.can_parse("~dg"));
        assert!(handler.can_parse("~Dg"));
        assert!(handler.can_parse("~dG"));
    }

    #[test]
    fn download_graphics_can_parse_short_command() {
        let handler = DownloadGraphicsHandler;
        assert!(!handler.can_parse("~D"));
        assert!(!handler.can_parse("~"));
    }
}
