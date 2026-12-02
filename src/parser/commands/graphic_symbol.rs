//! ^GS (Graphic Symbol) command parser.
//!
//! Sets up graphic symbol properties. In the Go implementation, this is a field
//! setup command that configures orientation and dimensions for the next field.

use crate::PrinterState;
use crate::elements::{FieldOrientation, GraphicSymbol};
use crate::parser::{CommandHandler, CommandOutput, ParserError};

#[derive(Debug, Default)]
pub struct GraphicSymbolHandler;

impl CommandHandler for GraphicSymbolHandler {
    fn can_parse(&self, command: &str) -> bool {
        command.len() >= 3 && command[..3].eq_ignore_ascii_case("^GS")
    }

    fn parse(&self, command: &str, state: &mut PrinterState) -> Result<CommandOutput, ParserError> {
        let params = command.get(3..).unwrap_or("");
        let mut segments = params.splitn(3, ',');
        let orientation_param = segments.next().unwrap_or("");
        let height_param = segments.next().unwrap_or("");
        let width_param = segments.next().unwrap_or("");

        let mut symbol = GraphicSymbol {
            width: state.default_font.width.max(0.0).round() as u32,
            height: state.default_font.height.max(0.0).round() as u32,
            orientation: state.default_orientation,
        };

        if let Some(ch) = orientation_param.chars().next() {
            symbol.orientation = FieldOrientation::from_char(ch.to_ascii_uppercase());
        }

        if let Ok(value) = height_param.trim().parse::<u32>() {
            symbol.height = value;
        }

        if let Ok(value) = width_param.trim().parse::<u32>() {
            symbol.width = value;
        }

        state.pending_graphic_symbol = Some(symbol);

        Ok(CommandOutput::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::FieldOrientation;

    #[test]
    fn graphic_symbol_can_parse() {
        let handler = GraphicSymbolHandler;
        assert!(handler.can_parse("^GS"));
        assert!(handler.can_parse("^GSN,100,50"));
        assert!(handler.can_parse("^gs"));
        assert!(!handler.can_parse("^G"));
        assert!(!handler.can_parse("^GT"));
    }

    #[test]
    fn graphic_symbol_returns_empty_output() {
        let handler = GraphicSymbolHandler;
        let mut state = PrinterState::default();

        let output = handler
            .parse("^GSN,100,50", &mut state)
            .expect("should parse");

        assert_eq!(output.elements.len(), 0);
    }

    #[test]
    fn graphic_symbol_sets_defaults() {
        let handler = GraphicSymbolHandler;
        let mut state = PrinterState::default();

        handler.parse("^GS", &mut state).unwrap();

        let symbol = state
            .pending_graphic_symbol
            .expect("symbol should be stored");
        assert_eq!(symbol.orientation, FieldOrientation::Normal);
        assert_eq!(
            symbol.height,
            state.default_font.height.max(0.0).round() as u32
        );
    }

    #[test]
    fn graphic_symbol_parses_parameters() {
        let handler = GraphicSymbolHandler;
        let mut state = PrinterState::default();

        handler.parse("^GSR,120,80", &mut state).unwrap();

        let symbol = state
            .pending_graphic_symbol
            .expect("symbol should be stored");
        assert_eq!(symbol.orientation, FieldOrientation::Rotate90);
        assert_eq!(symbol.height, 120);
        assert_eq!(symbol.width, 80);
    }
}
