//! ^FT (Field Typeset) command parser.
//!
//! Similar to ^FO but calculates position from BOTTOM of label (not top).
//! Commonly used for precise typography control.
//!
//! Syntax: ^FTx,y[,j]
//! - x: horizontal position (dots)
//! - y: vertical position (dots, from BOTTOM)
//! - j: justification (optional, 0-2)
//!
//! Key differences from ^FO:
//! - Y coordinate is measured from bottom of label
//! - Supports automatic positioning when x or y is omitted
//! - Used for fine-grained text placement

use crate::PrinterState;
use crate::elements::Point;
use crate::parser::{CommandHandler, CommandOutput, ParserError};

#[derive(Debug, Default)]
pub struct FieldTypesetHandler;

impl CommandHandler for FieldTypesetHandler {
    fn can_parse(&self, command: &str) -> bool {
        command.len() >= 3 && command[..3].eq_ignore_ascii_case("^FT")
    }

    fn parse(&self, command: &str, state: &mut PrinterState) -> Result<CommandOutput, ParserError> {
        let params = &command[3..]; // Skip "^FT"

        if params.is_empty() {
            // Reset to origin with automatic positioning
            state.current_origin = Some(Point { x: 0, y: 0 });
            return Ok(CommandOutput::default());
        }

        let parts: Vec<&str> = params.split(',').collect();

        let x = parts
            .first()
            .and_then(|s| s.trim().parse::<i32>().ok())
            .unwrap_or(0);

        let y = parts
            .get(1)
            .and_then(|s| s.trim().parse::<i32>().ok())
            .unwrap_or(0);

        // ^FT uses Y coordinate from BOTTOM of label (unlike ^FO which uses top)
        // We store the raw Y and set a flag for the drawer to convert it
        state.origin_from_bottom = true;

        // Justification parameter (optional, index 2) is stored but not yet used
        if let Some(j_str) = parts.get(2)
            && let Ok(j) = j_str.trim().parse::<u8>()
        {
            state.field_justification = Some(j);
        }

        state.current_origin = Some(Point { x, y });

        Ok(CommandOutput::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_field_typeset_basic() {
        let handler = FieldTypesetHandler;
        let mut state = PrinterState::default();

        handler.parse("^FT100,200", &mut state).unwrap();

        assert_eq!(state.current_origin.unwrap().x, 100);
        assert_eq!(state.current_origin.unwrap().y, 200);
    }

    #[test]
    fn test_field_typeset_with_justification() {
        let handler = FieldTypesetHandler;
        let mut state = PrinterState::default();

        handler.parse("^FT50,75,1", &mut state).unwrap();

        assert_eq!(state.current_origin.unwrap().x, 50);
        assert_eq!(state.current_origin.unwrap().y, 75);
        assert_eq!(state.field_justification, Some(1));
    }

    #[test]
    fn test_field_typeset_reset() {
        let handler = FieldTypesetHandler;
        let mut state = PrinterState {
            current_origin: Some(Point { x: 100, y: 100 }),
            ..Default::default()
        };

        handler.parse("^FT", &mut state).unwrap();

        assert_eq!(state.current_origin.unwrap().x, 0);
        assert_eq!(state.current_origin.unwrap().y, 0);
    }

    #[test]
    fn test_field_typeset_whitespace() {
        let handler = FieldTypesetHandler;
        let mut state = PrinterState::default();

        handler.parse("^FT 61 , 997 ", &mut state).unwrap();

        assert_eq!(state.current_origin.unwrap().x, 61);
        assert_eq!(state.current_origin.unwrap().y, 997);
    }
}
