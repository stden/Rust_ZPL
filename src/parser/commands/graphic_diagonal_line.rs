//! ^GD (Graphic Diagonal Line) command parser.
//!
//! Syntax: ^GDw,h,t[,c[,o]]
//! - w: width of the diagonal line in dots (default: 1)
//! - h: height of the diagonal line in dots (default: 1)
//! - t: border thickness in dots (default: 1)
//! - c: line colour (B=black, W=white) [optional]
//! - o: orientation (L = top-left to bottom-right, R = bottom-left to top-right)

use crate::PrinterState;
use crate::elements::{ElementKind, GraphicDiagonalLineElement, LineColor};
use crate::parser::{CommandHandler, CommandOutput, ParserError};

#[derive(Debug, Default)]
pub struct GraphicDiagonalLineHandler;

impl CommandHandler for GraphicDiagonalLineHandler {
    fn can_parse(&self, command: &str) -> bool {
        command.len() >= 3 && command[..3].eq_ignore_ascii_case("^GD")
    }

    fn parse(&self, command: &str, state: &mut PrinterState) -> Result<CommandOutput, ParserError> {
        let params = &command[3..];
        let parts: Vec<&str> = if params.is_empty() {
            Vec::new()
        } else {
            params.split(',').collect()
        };

        let width = parts
            .first()
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or(1);

        let height = parts
            .get(1)
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or(1);

        let border_thickness = parts
            .get(2)
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or(1);

        let line_color = parts
            .get(3)
            .and_then(|s| LineColor::from_zpl(&s.to_uppercase()));

        let top_to_bottom = parts
            .get(4)
            .map(|s| s.eq_ignore_ascii_case("L"))
            .unwrap_or(false);

        let element = GraphicDiagonalLineElement {
            origin: state.current_origin,
            width,
            height,
            border_thickness,
            line_color,
            top_to_bottom,
            reverse_print: state.field_reverse_print,
        };

        Ok(CommandOutput {
            elements: vec![ElementKind::GraphicDiagonalLine(element)],
            pending_commands: Default::default(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::Point;

    #[test]
    fn test_graphic_diagonal_line_defaults() {
        let handler = GraphicDiagonalLineHandler;
        let mut state = PrinterState::default();
        let output = handler.parse("^GD", &mut state).unwrap();

        match &output.elements[0] {
            ElementKind::GraphicDiagonalLine(line) => {
                assert_eq!(line.width, 1);
                assert_eq!(line.height, 1);
                assert_eq!(line.border_thickness, 1);
                assert!(!line.top_to_bottom);
            }
            _ => panic!("Expected diagonal line"),
        }
    }

    #[test]
    fn can_parse_checks_prefix() {
        let handler = GraphicDiagonalLineHandler;
        assert!(handler.can_parse("^GD200,100,4,W,L"));
        assert!(handler.can_parse("^gd"));
        assert!(!handler.can_parse("^G"));
        assert!(!handler.can_parse("^GB"));
    }

    #[test]
    fn test_graphic_diagonal_line_r_orientation() {
        let handler = GraphicDiagonalLineHandler;
        let mut state = PrinterState::default();

        let output = handler.parse("^GD100,100,2,B,R", &mut state).unwrap();

        match &output.elements[0] {
            ElementKind::GraphicDiagonalLine(line) => {
                assert!(!line.top_to_bottom);
                assert_eq!(line.line_color, Some(LineColor::Black));
            }
            _ => panic!("Expected diagonal line"),
        }
    }

    #[test]
    fn test_graphic_diagonal_line_invalid_color() {
        let handler = GraphicDiagonalLineHandler;
        let mut state = PrinterState::default();

        let output = handler.parse("^GD100,100,2,Z", &mut state).unwrap();

        match &output.elements[0] {
            ElementKind::GraphicDiagonalLine(line) => {
                assert!(line.line_color.is_none());
            }
            _ => panic!("Expected diagonal line"),
        }
    }

    #[test]
    fn test_graphic_diagonal_line_with_parameters() {
        let handler = GraphicDiagonalLineHandler;
        let mut state = PrinterState {
            current_origin: Some(Point { x: 40, y: 50 }),
            ..Default::default()
        };

        let output = handler.parse("^GD200,100,4,W,L", &mut state).unwrap();

        match &output.elements[0] {
            ElementKind::GraphicDiagonalLine(line) => {
                assert_eq!(line.origin.unwrap().x, 40);
                assert_eq!(line.origin.unwrap().y, 50);
                assert_eq!(line.width, 200);
                assert_eq!(line.height, 100);
                assert_eq!(line.border_thickness, 4);
                assert!(line.top_to_bottom);
                let color = line.line_color.unwrap();
                assert_eq!(color, LineColor::White);
            }
            _ => panic!("Expected diagonal line"),
        }
    }
}
