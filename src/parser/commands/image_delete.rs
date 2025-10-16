//! ^ID (Image Delete) command parser.
//!
//! Deletes stored images from printer memory.
//! Supports formats: ^IDR:name (delete from RAM), ^IDB:name (delete from flash), ^IDA (delete all)

use crate::PrinterState;
use crate::parser::{CommandHandler, CommandOutput, ParserError};

#[derive(Debug, Default)]
pub struct ImageDeleteHandler;

impl CommandHandler for ImageDeleteHandler {
    fn can_parse(&self, command: &str) -> bool {
        command.len() >= 3 && command[..3].eq_ignore_ascii_case("^ID")
    }

    fn is_pre_label_allowed(&self) -> bool {
        true
    }

    fn parse(&self, command: &str, state: &mut PrinterState) -> Result<CommandOutput, ParserError> {
        let params = &command[3..];

        if params.is_empty() {
            // ^ID without parameters - ignore
            return Ok(CommandOutput::default());
        }

        // Parse storage location and optional name
        // Format: ^IDR:name or ^IDB:name or ^IDA (delete all)
        let storage = params.chars().next().unwrap().to_ascii_uppercase();

        match storage {
            'R' => {
                // Delete from RAM
                if params.len() > 1 && params.chars().nth(1) == Some(':') {
                    let name = &params[2..];
                    state.stored_graphics.remove(name);
                } else if params.len() > 1 {
                    // No colon separator - delete name starting from position 1
                    let name = &params[1..];
                    state.stored_graphics.remove(name);
                }
            }
            'B' => {
                // Delete from flash/EEPROM - we don't currently store these separately,
                // so just remove from stored_graphics
                if params.len() > 1 && params.chars().nth(1) == Some(':') {
                    let name = &params[2..];
                    state.stored_graphics.remove(name);
                } else if params.len() > 1 {
                    let name = &params[1..];
                    state.stored_graphics.remove(name);
                }
            }
            'A' => {
                // Delete all stored graphics
                state.stored_graphics.clear();
            }
            _ => {
                // Unknown storage location - ignore
            }
        }

        Ok(CommandOutput::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::printers::StoredGraphic;

    #[test]
    fn image_delete_removes_from_ram() {
        let handler = ImageDeleteHandler;
        let mut state = PrinterState::default();

        state.stored_graphics.insert(
            "TEST.GRF".to_string(),
            StoredGraphic {
                data: vec![0xFF],
                total_bytes: 1,
                row_bytes: 1,
            },
        );

        assert_eq!(state.stored_graphics.len(), 1);

        handler
            .parse("^IDR:TEST.GRF", &mut state)
            .expect("should delete image");

        assert_eq!(state.stored_graphics.len(), 0);
    }

    #[test]
    fn image_delete_handles_no_colon() {
        let handler = ImageDeleteHandler;
        let mut state = PrinterState::default();

        state.stored_graphics.insert(
            "IMAGE.GRF".to_string(),
            StoredGraphic {
                data: vec![0xAA],
                total_bytes: 1,
                row_bytes: 1,
            },
        );

        handler
            .parse("^IDRIMAGE.GRF", &mut state)
            .expect("should delete image");

        assert_eq!(state.stored_graphics.len(), 0);
    }

    #[test]
    fn image_delete_all_clears_graphics() {
        let handler = ImageDeleteHandler;
        let mut state = PrinterState::default();

        state.stored_graphics.insert(
            "IMG1.GRF".to_string(),
            StoredGraphic {
                data: vec![0xFF],
                total_bytes: 1,
                row_bytes: 1,
            },
        );

        state.stored_graphics.insert(
            "IMG2.GRF".to_string(),
            StoredGraphic {
                data: vec![0xAA],
                total_bytes: 1,
                row_bytes: 1,
            },
        );

        assert_eq!(state.stored_graphics.len(), 2);

        handler
            .parse("^IDA", &mut state)
            .expect("should delete all images");

        assert_eq!(state.stored_graphics.len(), 0);
    }

    #[test]
    fn image_delete_nonexistent_is_safe() {
        let handler = ImageDeleteHandler;
        let mut state = PrinterState::default();

        handler
            .parse("^IDR:MISSING.GRF", &mut state)
            .expect("should handle nonexistent image");

        assert_eq!(state.stored_graphics.len(), 0);
    }
}
