//! ^LR (Label Reverse) command parser.
//!
//! Syntax: ^LR[Y|N]
//! Reverses the entire label (black background with white elements).
//! - ^LRY or ^LR: Enable label reverse
//! - ^LRN: Disable label reverse

use crate::PrinterState;
use crate::parser::{CommandHandler, CommandOutput, ParserError};

#[derive(Debug, Default)]
pub struct LabelReverseHandler;

impl CommandHandler for LabelReverseHandler {
    fn can_parse(&self, command: &str) -> bool {
        command.len() >= 3 && command[..3].eq_ignore_ascii_case("^LR")
    }

    fn parse(&self, command: &str, state: &mut PrinterState) -> Result<CommandOutput, ParserError> {
        let params = &command[3..]; // Skip "^LR"

        // ^LR or ^LRY enables reverse, ^LRN disables it
        state.label_reverse = params.is_empty() || params.eq_ignore_ascii_case("Y");

        Ok(CommandOutput::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_label_reverse_enable_explicit() {
        let handler = LabelReverseHandler;
        let mut state = PrinterState::default();

        handler.parse("^LRY", &mut state).unwrap();

        assert!(state.label_reverse);
    }

    #[test]
    fn test_label_reverse_enable_implicit() {
        let handler = LabelReverseHandler;
        let mut state = PrinterState::default();

        handler.parse("^LR", &mut state).unwrap();

        assert!(state.label_reverse);
    }

    #[test]
    fn test_label_reverse_disable() {
        let handler = LabelReverseHandler;
        let mut state = PrinterState {
            label_reverse: true,
            ..Default::default()
        };

        handler.parse("^LRN", &mut state).unwrap();

        assert!(!state.label_reverse);
    }

    #[test]
    fn test_label_reverse_case_insensitive() {
        let handler = LabelReverseHandler;
        let mut state = PrinterState::default();

        handler.parse("^lry", &mut state).unwrap();
        assert!(state.label_reverse);

        handler.parse("^lrn", &mut state).unwrap();
        assert!(!state.label_reverse);
    }
}
