//! ^GC (Graphic Circle) command parser.
//!
//! Syntax: ^GCd[,t[,c]]
//! - d: circle diameter in dots (default: 3)
//! - t: border thickness in dots (default: 1)
//! - c: line colour (B=black, W=white) [optional]

use crate::zebrash::PrinterState;
use crate::zebrash::elements::{ElementKind, GraphicCircleElement, LineColor};
use crate::zebrash::parser::{CommandHandler, CommandOutput, ParserError};

#[derive(Debug, Default)]
pub struct GraphicCircleHandler;

impl CommandHandler for GraphicCircleHandler {
    fn can_parse(&self, command: &str) -> bool {
        command.len() >= 3 && command[..3].eq_ignore_ascii_case("^GC")
    }

    fn parse(&self, command: &str, state: &mut PrinterState) -> Result<CommandOutput, ParserError> {
        let params = &command[3..];
        let parts: Vec<&str> = if params.is_empty() {
            Vec::new()
        } else {
            params.split(',').collect()
        };

        let diameter = parts
            .first()
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or(3);

        let border_thickness = parts
            .get(1)
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or(1);

        let line_color = parts.get(2).and_then(|s| match s.to_uppercase().as_str() {
            "B" => Some(LineColor(0, 0, 0)),
            "W" => Some(LineColor(255, 255, 255)),
            _ => None,
        });

        let element = GraphicCircleElement {
            origin: state.current_origin,
            diameter,
            border_thickness,
            line_color,
            reverse_print: state.field_reverse_print,
        };

        Ok(CommandOutput {
            elements: vec![ElementKind::GraphicCircle(element)],
            pending_commands: Default::default(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::zebrash::elements::Point;

    #[test]
    fn test_graphic_circle_defaults() {
        let handler = GraphicCircleHandler;
        let mut state = PrinterState::default();
        let output = handler.parse("^GC", &mut state).unwrap();

        match &output.elements[0] {
            ElementKind::GraphicCircle(circle) => {
                assert_eq!(circle.diameter, 3);
                assert_eq!(circle.border_thickness, 1);
                assert!(circle.line_color.is_none());
            }
            _ => panic!("Expected graphic circle"),
        }
    }

    #[test]
    fn test_graphic_circle_with_parameters() {
        let handler = GraphicCircleHandler;
        let mut state = PrinterState {
            current_origin: Some(Point { x: 20, y: 30 }),
            ..Default::default()
        };

        let output = handler.parse("^GC200,5,W", &mut state).unwrap();

        match &output.elements[0] {
            ElementKind::GraphicCircle(circle) => {
                assert_eq!(circle.origin.unwrap().x, 20);
                assert_eq!(circle.origin.unwrap().y, 30);
                assert_eq!(circle.diameter, 200);
                assert_eq!(circle.border_thickness, 5);
                let color = circle.line_color.unwrap();
                assert_eq!(color.0, 255);
                assert_eq!(color.1, 255);
                assert_eq!(color.2, 255);
            }
            _ => panic!("Expected graphic circle"),
        }
    }
}
