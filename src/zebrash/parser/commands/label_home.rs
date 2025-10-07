//! ^LH (Label Home) command parser.
//!
//! Syntax: ^LHx,y
//! Sets the label home position in dots.

use crate::zebrash::PrinterState;
use crate::zebrash::elements::Point;
use crate::zebrash::parser::{CommandHandler, CommandOutput, ParserError};

#[derive(Debug, Default)]
pub struct LabelHomeHandler;

impl CommandHandler for LabelHomeHandler {
    fn can_parse(&self, command: &str) -> bool {
        command.starts_with("^LH") || command.starts_with("^Lh")
    }

    fn parse(&self, command: &str, state: &mut PrinterState) -> Result<CommandOutput, ParserError> {
        let params = command[3..].trim();

        if params.is_empty() {
            state.label_home = Point::default();
            return Ok(CommandOutput::default());
        }

        let mut parts = params.split(',');
        let x = parts
            .next()
            .and_then(|s| s.parse::<i32>().ok())
            .unwrap_or(0);
        let y = parts
            .next()
            .and_then(|s| s.parse::<i32>().ok())
            .unwrap_or(0);

        state.label_home = Point { x, y };

        Ok(CommandOutput::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_label_home() {
        let handler = LabelHomeHandler;
        let mut state = PrinterState::default();
        handler.parse("^LH30,40", &mut state).unwrap();
        assert_eq!(state.label_home.x, 30);
        assert_eq!(state.label_home.y, 40);
    }

    #[test]
    fn defaults_when_missing_params() {
        let handler = LabelHomeHandler;
        let mut state = PrinterState::default();
        handler.parse("^LH", &mut state).unwrap();
        assert_eq!(state.label_home.x, 0);
        assert_eq!(state.label_home.y, 0);
    }

    #[test]
    fn handles_single_value() {
        let handler = LabelHomeHandler;
        let mut state = PrinterState::default();
        handler.parse("^LH25", &mut state).unwrap();
        assert_eq!(state.label_home.x, 25);
        assert_eq!(state.label_home.y, 0);
    }
}
