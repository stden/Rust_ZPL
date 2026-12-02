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

    #[test]
    fn image_delete_can_parse_valid_commands() {
        let handler = ImageDeleteHandler;
        assert!(handler.can_parse("^IDR:TEST"));
        assert!(handler.can_parse("^IDA"));
        assert!(handler.can_parse("^IDB:TEST"));
        assert!(handler.can_parse("^id")); // case insensitive
    }

    #[test]
    fn image_delete_cannot_parse_invalid() {
        let handler = ImageDeleteHandler;
        assert!(!handler.can_parse("^I")); // Too short
        assert!(!handler.can_parse("^XA"));
        assert!(!handler.can_parse("ID"));
        assert!(!handler.can_parse(""));
    }

    #[test]
    fn image_delete_is_pre_label_allowed() {
        let handler = ImageDeleteHandler;
        assert!(handler.is_pre_label_allowed());
    }

    #[test]
    fn image_delete_empty_params_is_ok() {
        let handler = ImageDeleteHandler;
        let mut state = PrinterState::default();

        let result = handler.parse("^ID", &mut state);
        assert!(result.is_ok());
    }

    #[test]
    fn image_delete_removes_from_flash() {
        let handler = ImageDeleteHandler;
        let mut state = PrinterState::default();

        state.stored_graphics.insert(
            "FLASH.GRF".to_string(),
            StoredGraphic {
                data: vec![0xCC],
                total_bytes: 1,
                row_bytes: 1,
            },
        );

        handler
            .parse("^IDB:FLASH.GRF", &mut state)
            .expect("should delete from flash");

        assert_eq!(state.stored_graphics.len(), 0);
    }

    #[test]
    fn image_delete_flash_no_colon() {
        let handler = ImageDeleteHandler;
        let mut state = PrinterState::default();

        state.stored_graphics.insert(
            "FLASH2.GRF".to_string(),
            StoredGraphic {
                data: vec![0xDD],
                total_bytes: 1,
                row_bytes: 1,
            },
        );

        handler
            .parse("^IDBFLASH2.GRF", &mut state)
            .expect("should delete from flash without colon");

        assert_eq!(state.stored_graphics.len(), 0);
    }

    #[test]
    fn image_delete_unknown_storage_ignored() {
        let handler = ImageDeleteHandler;
        let mut state = PrinterState::default();

        state.stored_graphics.insert(
            "TEST.GRF".to_string(),
            StoredGraphic {
                data: vec![0xEE],
                total_bytes: 1,
                row_bytes: 1,
            },
        );

        // Unknown storage type 'X' should be ignored
        handler
            .parse("^IDX:TEST.GRF", &mut state)
            .expect("should ignore unknown storage");

        // Image should still exist
        assert_eq!(state.stored_graphics.len(), 1);
    }

    #[test]
    fn image_delete_all_with_multiple_images() {
        let handler = ImageDeleteHandler;
        let mut state = PrinterState::default();

        for i in 0..5 {
            state.stored_graphics.insert(
                format!("IMG{}.GRF", i),
                StoredGraphic {
                    data: vec![i as u8],
                    total_bytes: 1,
                    row_bytes: 1,
                },
            );
        }

        assert_eq!(state.stored_graphics.len(), 5);

        handler
            .parse("^IDA", &mut state)
            .expect("should delete all");

        assert_eq!(state.stored_graphics.len(), 0);
    }

    #[test]
    fn image_delete_preserves_other_images() {
        let handler = ImageDeleteHandler;
        let mut state = PrinterState::default();

        state.stored_graphics.insert(
            "KEEP.GRF".to_string(),
            StoredGraphic {
                data: vec![0x11],
                total_bytes: 1,
                row_bytes: 1,
            },
        );

        state.stored_graphics.insert(
            "DELETE.GRF".to_string(),
            StoredGraphic {
                data: vec![0x22],
                total_bytes: 1,
                row_bytes: 1,
            },
        );

        handler
            .parse("^IDR:DELETE.GRF", &mut state)
            .expect("should delete specific image");

        assert_eq!(state.stored_graphics.len(), 1);
        assert!(state.stored_graphics.contains_key("KEEP.GRF"));
        assert!(!state.stored_graphics.contains_key("DELETE.GRF"));
    }

    #[test]
    fn image_delete_case_sensitive_name() {
        let handler = ImageDeleteHandler;
        let mut state = PrinterState::default();

        state.stored_graphics.insert(
            "TEST.GRF".to_string(),
            StoredGraphic {
                data: vec![0x33],
                total_bytes: 1,
                row_bytes: 1,
            },
        );

        // Try to delete with different case
        handler
            .parse("^IDR:test.grf", &mut state)
            .expect("should parse command");

        // Name is case-sensitive, so original should still exist
        assert_eq!(state.stored_graphics.len(), 1);
    }
}
