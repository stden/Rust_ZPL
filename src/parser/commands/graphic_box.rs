//! ^GB (Graphic Box) command parser.
//!
//! Syntax: ^GBw,h,t[,c[,r]]
//! - w: box width in dots
//! - h: box height in dots
//! - t: border thickness in dots
//! - c: line color (B=black, W=white) [optional]
//! - r: corner rounding [optional]

use crate::PrinterState;
use crate::elements::{ElementKind, GraphicBoxElement, LineColor};
use crate::parser::{CommandHandler, CommandOutput, ParserError};

#[derive(Debug, Default)]
pub struct GraphicBoxHandler;

impl CommandHandler for GraphicBoxHandler {
    fn can_parse(&self, command: &str) -> bool {
        command.len() >= 3 && command[..3].eq_ignore_ascii_case("^GB")
    }

    fn parse(&self, command: &str, state: &mut PrinterState) -> Result<CommandOutput, ParserError> {
        let params = &command[3..]; // Skip "^GB"

        let parts: Vec<&str> = params.split(',').collect();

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

        // Parse optional line color
        let line_color = parts.get(3).and_then(|s| match s.to_uppercase().as_str() {
            "B" => Some(LineColor::Black),
            "W" => Some(LineColor::White),
            _ => None,
        });

        let corner_rounding = parts.get(4).and_then(|s| s.parse::<u8>().ok()).unwrap_or(0);

        let element = GraphicBoxElement {
            origin: state.current_origin,
            width,
            height,
            border_thickness,
            line_color,
            corner_rounding,
            reverse_print: state.field_reverse_print,
        };

        Ok(CommandOutput {
            elements: vec![ElementKind::GraphicBox(element)],
            pending_commands: Default::default(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::Point;

    #[test]
    fn test_graphic_box_basic() {
        let handler = GraphicBoxHandler;
        let mut state = PrinterState {
            current_origin: Some(Point { x: 10, y: 20 }),
            ..Default::default()
        };

        let output = handler.parse("^GB100,50,3", &mut state).unwrap();

        assert_eq!(output.elements.len(), 1);
        match &output.elements[0] {
            ElementKind::GraphicBox(gb) => {
                assert_eq!(gb.width, 100);
                assert_eq!(gb.height, 50);
                assert_eq!(gb.border_thickness, 3);
                assert_eq!(gb.origin.unwrap().x, 10);
                assert_eq!(gb.origin.unwrap().y, 20);
            }
            _ => panic!("Expected graphic box element"),
        }
    }

    #[test]
    fn test_graphic_box_with_color() {
        let handler = GraphicBoxHandler;
        let mut state = PrinterState::default();

        let output = handler.parse("^GB200,100,5,B", &mut state).unwrap();

        match &output.elements[0] {
            ElementKind::GraphicBox(gb) => {
                assert_eq!(gb.width, 200);
                assert_eq!(gb.height, 100);
                assert_eq!(gb.border_thickness, 5);
                assert!(gb.line_color.is_some());
                let color = gb.line_color.unwrap();
                assert_eq!(color, LineColor::Black);
            }
            _ => panic!("Expected graphic box element"),
        }
    }

    #[test]
    fn test_graphic_box_defaults() {
        let handler = GraphicBoxHandler;
        let mut state = PrinterState::default();

        let output = handler.parse("^GB", &mut state).unwrap();

        match &output.elements[0] {
            ElementKind::GraphicBox(gb) => {
                assert_eq!(gb.width, 1);
                assert_eq!(gb.height, 1);
                assert_eq!(gb.border_thickness, 1);
            }
            _ => panic!("Expected graphic box element"),
        }
    }

    #[test]
    fn test_graphic_box_with_rounding() {
        let handler = GraphicBoxHandler;
        let mut state = PrinterState::default();

        let output = handler.parse("^GB100,50,3,B,5", &mut state).unwrap();

        match &output.elements[0] {
            ElementKind::GraphicBox(gb) => {
                assert_eq!(gb.corner_rounding, 5);
                assert_eq!(gb.line_color, Some(LineColor::Black));
            }
            _ => panic!("Expected graphic box element"),
        }
    }

    #[test]
    fn test_graphic_box_white_color() {
        let handler = GraphicBoxHandler;
        let mut state = PrinterState::default();

        let output = handler.parse("^GB100,50,3,W", &mut state).unwrap();

        match &output.elements[0] {
            ElementKind::GraphicBox(gb) => {
                assert_eq!(gb.line_color, Some(LineColor::White));
            }
            _ => panic!("Expected graphic box element"),
        }
    }

    #[test]
    fn test_graphic_box_unknown_color() {
        let handler = GraphicBoxHandler;
        let mut state = PrinterState::default();

        let output = handler.parse("^GB100,50,3,X", &mut state).unwrap();

        match &output.elements[0] {
            ElementKind::GraphicBox(gb) => {
                assert!(gb.line_color.is_none());
            }
            _ => panic!("Expected graphic box element"),
        }
    }

    #[test]
    fn can_parse_checks_prefix() {
        let handler = GraphicBoxHandler;
        assert!(handler.can_parse("^GB100,50,3"));
        assert!(handler.can_parse("^gb100"));
        assert!(!handler.can_parse("^G"));
        assert!(!handler.can_parse("^GC"));
    }

    #[test]
    fn test_graphic_box_with_reverse_print() {
        let handler = GraphicBoxHandler;
        let mut state = PrinterState {
            field_reverse_print: true,
            ..Default::default()
        };

        let output = handler.parse("^GB100,50,3", &mut state).unwrap();

        match &output.elements[0] {
            ElementKind::GraphicBox(gb) => {
                assert!(gb.reverse_print);
            }
            _ => panic!("Expected graphic box element"),
        }
    }
}
