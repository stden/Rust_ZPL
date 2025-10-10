//! ^FB (Field Block) command parser.
//!
//! Syntax: ^FBwidth[,lines[,spacing[,alignment[,hang]]]]
//! - width: maximum width of field block in dots
//! - lines: maximum number of lines (0 = no limit)
//! - spacing: line spacing adjustment in dots
//! - alignment: L=left, C=center, R=right, J=justified
//! - hang: hanging indent in dots

use crate::zebrash::PrinterState;
use crate::zebrash::parser::{CommandHandler, CommandOutput, ParserError};

#[derive(Debug, Default)]
pub struct FieldBlockHandler;

impl CommandHandler for FieldBlockHandler {
    fn can_parse(&self, command: &str) -> bool {
        command.len() >= 3 && command[..3].eq_ignore_ascii_case("^FB")
    }

    fn parse(&self, command: &str, state: &mut PrinterState) -> Result<CommandOutput, ParserError> {
        let params = &command[3..]; // Skip "^FB"

        let parts: Vec<&str> = params.split(',').collect();

        let width = parts
            .first()
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or(0);

        let max_lines = parts
            .get(1)
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or(1);

        let line_spacing = parts
            .get(2)
            .and_then(|s| s.parse::<i32>().ok())
            .unwrap_or(0);

        let alignment = parts
            .get(3)
            .map(|s| s.to_uppercase())
            .unwrap_or_else(|| "L".to_string());

        let hang_indent = parts
            .get(4)
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or(0);

        // Store field block parameters in state for use by ^FD/^FS
        state.field_block_width = Some(width);
        state.field_block_max_lines = Some(max_lines);
        state.field_block_line_spacing = Some(line_spacing);
        state.field_block_alignment = Some(alignment);
        state.field_block_hang_indent = Some(hang_indent);

        Ok(CommandOutput::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_field_block_width_only() {
        let handler = FieldBlockHandler;
        let mut state = PrinterState::default();

        handler.parse("^FB400", &mut state).unwrap();

        assert_eq!(state.field_block_width, Some(400));
        assert_eq!(state.field_block_max_lines, Some(1));
        assert_eq!(state.field_block_line_spacing, Some(0));
        assert_eq!(state.field_block_alignment, Some("L".to_string()));
    }

    #[test]
    fn test_field_block_full_params() {
        let handler = FieldBlockHandler;
        let mut state = PrinterState::default();

        handler.parse("^FB600,5,10,C,20", &mut state).unwrap();

        assert_eq!(state.field_block_width, Some(600));
        assert_eq!(state.field_block_max_lines, Some(5));
        assert_eq!(state.field_block_line_spacing, Some(10));
        assert_eq!(state.field_block_alignment, Some("C".to_string()));
        assert_eq!(state.field_block_hang_indent, Some(20));
    }

    #[test]
    fn test_field_block_alignment() {
        let handler = FieldBlockHandler;
        let mut state = PrinterState::default();

        handler.parse("^FB400,3,0,R", &mut state).unwrap();

        assert_eq!(state.field_block_alignment, Some("R".to_string()));
    }
}
