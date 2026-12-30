//! ^FO (Field Origin) command parser.
//!
//! Syntax: ^FOx,y[,j]
//! - x: horizontal position (dots)
//! - y: vertical position (dots)
//! - j: justification (optional, 0-2)

use crate::PrinterState;
use crate::elements::Point;
use crate::parser::{CommandHandler, CommandOutput, ParserError};

#[derive(Debug, Default)]
pub struct FieldOriginHandler;

impl CommandHandler for FieldOriginHandler {
    fn can_parse(&self, command: &str) -> bool {
        command.len() >= 3 && command[..3].eq_ignore_ascii_case("^FO")
    }

    fn parse(&self, command: &str, state: &mut PrinterState) -> Result<CommandOutput, ParserError> {
        let params = &command[3..]; // Skip "^FO"

        if params.is_empty() {
            // Reset to origin
            state.current_origin = Some(Point { x: 0, y: 0 });
            return Ok(CommandOutput::default());
        }

        let parts: Vec<&str> = params.split(',').collect();

        let x = parts
            .first()
            .and_then(|s| s.parse::<i32>().ok())
            .unwrap_or(0);

        let y = parts
            .get(1)
            .and_then(|s| s.parse::<i32>().ok())
            .unwrap_or(0);

        // Justification parameter (optional, index 2) is stored but not yet used
        if let Some(j_str) = parts.get(2)
            && let Ok(j) = j_str.parse::<u8>()
        {
            state.field_justification = Some(j);
        }

        // ^FO uses Y coordinate from TOP of label (unlike ^FT which uses bottom)
        state.origin_from_bottom = false;
        state.current_origin = Some(Point { x, y });

        Ok(CommandOutput::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_field_origin_basic() {
        let handler = FieldOriginHandler;
        let mut state = PrinterState::default();

        handler.parse("^FO100,200", &mut state).unwrap();

        assert_eq!(state.current_origin.unwrap().x, 100);
        assert_eq!(state.current_origin.unwrap().y, 200);
    }

    #[test]
    fn test_field_origin_with_justification() {
        let handler = FieldOriginHandler;
        let mut state = PrinterState::default();

        handler.parse("^FO50,75,1", &mut state).unwrap();

        assert_eq!(state.current_origin.unwrap().x, 50);
        assert_eq!(state.current_origin.unwrap().y, 75);
        assert_eq!(state.field_justification, Some(1));
    }

    #[test]
    fn test_field_origin_reset() {
        let handler = FieldOriginHandler;
        let mut state = PrinterState {
            current_origin: Some(Point { x: 100, y: 100 }),
            ..Default::default()
        };

        handler.parse("^FO", &mut state).unwrap();

        assert_eq!(state.current_origin.unwrap().x, 0);
        assert_eq!(state.current_origin.unwrap().y, 0);
    }
}
