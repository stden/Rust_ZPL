//! ^GC (Graphic Circle) command parser.
//!
//! Syntax: ^GCd[,t[,c]]
//! - d: circle diameter in dots (default: 3)
//! - t: border thickness in dots (default: 1)
//! - c: line colour (B=black, W=white) [optional]

use crate::PrinterState;
use crate::elements::{ElementKind, GraphicCircleElement, LineColor};
use crate::parser::{CommandHandler, CommandOutput, ParserError};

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

        let line_color = parts
            .get(2)
            .and_then(|s| LineColor::from_zpl(&s.to_uppercase()));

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
    use crate::elements::Point;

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
    fn can_parse_checks_prefix() {
        let handler = GraphicCircleHandler;
        assert!(handler.can_parse("^GC200,5,B"));
        assert!(handler.can_parse("^gc"));
        assert!(!handler.can_parse("^G"));
        assert!(!handler.can_parse("^GB100"));
    }

    #[test]
    fn test_graphic_circle_black_color() {
        let handler = GraphicCircleHandler;
        let mut state = PrinterState::default();

        let output = handler.parse("^GC100,3,B", &mut state).unwrap();

        match &output.elements[0] {
            ElementKind::GraphicCircle(circle) => {
                assert_eq!(circle.line_color, Some(LineColor::Black));
            }
            _ => panic!("Expected graphic circle"),
        }
    }

    #[test]
    fn test_graphic_circle_invalid_color() {
        let handler = GraphicCircleHandler;
        let mut state = PrinterState::default();

        let output = handler.parse("^GC100,3,X", &mut state).unwrap();

        match &output.elements[0] {
            ElementKind::GraphicCircle(circle) => {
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
                assert_eq!(color, LineColor::White);
            }
            _ => panic!("Expected graphic circle"),
        }
    }
}
