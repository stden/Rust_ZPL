//! ^FT (Field Typeset) command parser.
//!
//! Syntax: ^FTx,y[,j]
//! - x: horizontal position (dots)
//! - y: vertical position (dots) - measured from baseline instead of top
//! - j: justification (optional, 0-2)
//!
//! Unlike ^FO which positions from top-left, ^FT positions text from the baseline.

use crate::PrinterState;
use crate::elements::{LabelPosition, Point};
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
            // Reset to origin with baseline positioning
            let pos = LabelPosition {
                x: 0,
                y: 0,
                calculate_from_bottom: true,
                automatic_position: false,
            };
            state.next_element_position = Point::from(pos);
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

        // Justification parameter (optional, index 2)
        if let Some(j_str) = parts.get(2)
            && let Ok(j) = j_str.parse::<u8>()
        {
            state.field_justification = Some(j);
        }

        // Store position with baseline flag
        let pos = LabelPosition {
            x,
            y,
            calculate_from_bottom: true,
            automatic_position: false,
        };

        // Add label home offset
        let label_home_pos = LabelPosition {
            x: state.label_home.x,
            y: state.label_home.y,
            calculate_from_bottom: false,
            automatic_position: false,
        };

        let final_pos = pos.add(label_home_pos);
        state.next_element_position = Point::from(final_pos);
        state.current_origin = Some(Point { x, y });

        Ok(CommandOutput::default())
    }
}

// Implement conversion from LabelPosition to Point
impl From<LabelPosition> for Point {
    fn from(pos: LabelPosition) -> Self {
        Point { x: pos.x, y: pos.y }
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
        assert_eq!(state.next_element_position.x, 100);
        assert_eq!(state.next_element_position.y, 200);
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
    fn test_field_typeset_with_label_home() {
        let handler = FieldTypesetHandler;
        let mut state = PrinterState {
            label_home: Point { x: 10, y: 20 },
            ..Default::default()
        };

        handler.parse("^FT100,200", &mut state).unwrap();

        assert_eq!(state.current_origin.unwrap().x, 100);
        assert_eq!(state.current_origin.unwrap().y, 200);
        // next_element_position should include label home offset
        assert_eq!(state.next_element_position.x, 110);
        assert_eq!(state.next_element_position.y, 220);
    }
}
