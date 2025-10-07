//! ^A (Font Selection) command parser.
//!
//! Syntax: ^Afont[,height[,width]]
//! - font: single character (0-9, A-Z)
//! - height: character height in dots
//! - width: character width in dots

use crate::zebrash::PrinterState;
use crate::zebrash::elements::FontRef;
use crate::zebrash::parser::{CommandHandler, CommandOutput, ParserError};

#[derive(Debug, Default)]
pub struct FontHandler;

impl CommandHandler for FontHandler {
    fn can_parse(&self, command: &str) -> bool {
        command.len() >= 2 && command[..2].eq_ignore_ascii_case("^A")
    }

    fn parse(&self, command: &str, state: &mut PrinterState) -> Result<CommandOutput, ParserError> {
        let params = &command[2..]; // Skip "^A"

        if params.is_empty() {
            return Ok(CommandOutput::default());
        }

        // First character is the font name
        let font_char = params.chars().next().unwrap();
        let font_family = font_char.to_string();

        // Parse optional height and width - everything after the font character
        let remainder = if params.len() > 1 { &params[1..] } else { "" };

        // If remainder starts with comma, split by comma
        // If no comma, the entire remainder might be empty
        let (height, width) = if remainder.is_empty() {
            (None, None)
        } else {
            let parts: Vec<&str> = remainder.trim_start_matches(',').split(',').collect();

            let h = if !parts.is_empty() && !parts[0].is_empty() {
                parts[0].parse::<u32>().ok()
            } else {
                None
            };

            let w = if parts.len() > 1 && !parts[1].is_empty() {
                parts[1].parse::<u32>().ok()
            } else {
                None
            };

            (h, w)
        };

        state.current_font = Some(FontRef {
            family: Some(font_family),
            height,
            width,
        });

        Ok(CommandOutput::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_font_basic() {
        let handler = FontHandler;
        let mut state = PrinterState::default();

        handler.parse("^A0", &mut state).unwrap();

        let font = state.current_font.as_ref().unwrap();
        assert_eq!(font.family.as_ref().unwrap(), "0");
        assert_eq!(font.height, None);
        assert_eq!(font.width, None);
    }

    #[test]
    fn test_font_with_height() {
        let handler = FontHandler;
        let mut state = PrinterState::default();

        handler.parse("^A0,30", &mut state).unwrap();

        let font = state.current_font.as_ref().unwrap();
        assert_eq!(font.family.as_ref().unwrap(), "0");
        assert_eq!(font.height, Some(30));
        assert_eq!(font.width, None);
    }

    #[test]
    fn test_font_with_height_and_width() {
        let handler = FontHandler;
        let mut state = PrinterState::default();

        handler.parse("^A0,50,40", &mut state).unwrap();

        let font = state.current_font.as_ref().unwrap();
        assert_eq!(font.family.as_ref().unwrap(), "0");
        assert_eq!(font.height, Some(50));
        assert_eq!(font.width, Some(40));
    }

    #[test]
    fn test_font_named() {
        let handler = FontHandler;
        let mut state = PrinterState::default();

        handler.parse("^AB,20,10", &mut state).unwrap();

        let font = state.current_font.as_ref().unwrap();
        assert_eq!(font.family.as_ref().unwrap(), "B");
        assert_eq!(font.height, Some(20));
        assert_eq!(font.width, Some(10));
    }
}
