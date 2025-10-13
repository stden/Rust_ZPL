//! ^GS (Graphic Symbol) command parser.
//!
//! Sets up graphic symbol properties. In the Go implementation, this is a field
//! setup command that configures orientation and dimensions for the next field.
//! For now, we implement a simplified version that works like ^XG.

use crate::PrinterState;
use crate::parser::{CommandHandler, CommandOutput, ParserError};

#[derive(Debug, Default)]
pub struct GraphicSymbolHandler;

impl CommandHandler for GraphicSymbolHandler {
    fn can_parse(&self, command: &str) -> bool {
        command.len() >= 3 && command[..3].eq_ignore_ascii_case("^GS")
    }

    fn parse(
        &self,
        command: &str,
        _state: &mut PrinterState,
    ) -> Result<CommandOutput, ParserError> {
        // Parse parameters: orientation, height, width
        let params = &command[3..];
        let _parts: Vec<&str> = params.split(',').collect();

        // TODO: In the Go implementation, ^GS sets up a GraphicSymbol element
        // that configures properties for the next field data. This would require
        // implementing the GraphicSymbol element type and NextElementFieldElement
        // state management. For now, we return empty output to avoid errors.

        Ok(CommandOutput::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
