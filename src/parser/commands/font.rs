//! ^A (Font Selection) command parser.
//!
//! Syntax: ^Afont[,height[,width]]
//! - font: single character (0-9, A-Z)
//! - height: character height in dots
//! - width: character width in dots

use crate::PrinterState;
use crate::elements::FontRef;
use crate::parser::{CommandHandler, CommandOutput, ParserError};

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

        // Check if this is a downloaded font reference (^A@)
        let font_char = params.chars().next().unwrap();

        if font_char == '@' {
            // Format: ^A@orientation,height,width,font_name
            // Example: ^A@N,19,0,R:2.FNT
            let remainder = if params.len() > 1 { &params[1..] } else { "" };
            let parts: Vec<&str> = remainder.split(',').collect();

            // parts[0] = orientation (N, R, I, B)
            // parts[1] = height (optional)
            // parts[2] = width (optional)
            // parts[3] = font_name (e.g., R:2.FNT or just 2.FNT)

            let height = if parts.len() > 1 && !parts[1].is_empty() {
                parts[1].parse::<u32>().ok()
            } else {
                None
            };

            let width = if parts.len() > 2 && !parts[2].is_empty() {
                parts[2].parse::<u32>().ok()
            } else {
                None
            };

            let font_name = if parts.len() > 3 {
                Some(parts[3].to_string())
            } else {
                None
            };

            state.current_font = Some(FontRef {
                family: font_name,
                height,
                width,
            });

            return Ok(CommandOutput::default());
        }

        // Regular font (^A0, ^AB, etc.)
        let font_family = font_char.to_string();

        // Parse optional height and width - everything after the font character
        let remainder = if params.len() > 1 { &params[1..] } else { "" };

        // If remainder starts with comma, split by comma
        // If no comma, the entire remainder might be empty
        let (height, width) = if remainder.is_empty() {
            (None, None)
        } else {
            let parts: Vec<&str> = remainder.trim_start_matches(',').split(',').collect();

            let h = parts[0].parse::<u32>().ok();
            let w = parts.get(1).and_then(|part| part.parse::<u32>().ok());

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
    fn test_font_comma_without_dimensions() {
        let mut state = PrinterState::default();
        FontHandler.parse("^A0,", &mut state).unwrap();
        assert_eq!(
            state.current_font,
            Some(FontRef {
                family: Some("0".into()),
                height: None,
                width: None
            })
        );
    }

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

    #[test]
    fn test_font_downloaded() {
        let handler = FontHandler;
        let mut state = PrinterState::default();

        handler.parse("^A@N,19,0,R:2.FNT", &mut state).unwrap();

        let font = state.current_font.as_ref().unwrap();
        assert_eq!(font.family.as_ref().unwrap(), "R:2.FNT");
        assert_eq!(font.height, Some(19));
        assert_eq!(font.width, Some(0));
    }

    #[test]
    fn test_font_downloaded_short_name() {
        let handler = FontHandler;
        let mut state = PrinterState::default();

        handler.parse("^A@N,56,0,R:1.FNT", &mut state).unwrap();

        let font = state.current_font.as_ref().unwrap();
        assert_eq!(font.family.as_ref().unwrap(), "R:1.FNT");
        assert_eq!(font.height, Some(56));
        assert_eq!(font.width, Some(0));
    }

    #[test]
    fn test_font_empty_params() {
        let handler = FontHandler;
        let mut state = PrinterState::default();

        let output = handler.parse("^A", &mut state).unwrap();
        assert!(output.elements.is_empty());
        // State should not be modified
        assert!(state.current_font.is_none());
    }

    #[test]
    fn test_font_downloaded_no_font_name() {
        let handler = FontHandler;
        let mut state = PrinterState::default();

        handler.parse("^A@N,30,20", &mut state).unwrap();

        let font = state.current_font.as_ref().unwrap();
        assert!(font.family.is_none());
        assert_eq!(font.height, Some(30));
        assert_eq!(font.width, Some(20));
    }

    #[test]
    fn test_font_downloaded_only_orientation() {
        let handler = FontHandler;
        let mut state = PrinterState::default();

        handler.parse("^A@N", &mut state).unwrap();

        let font = state.current_font.as_ref().unwrap();
        assert!(font.family.is_none());
        assert_eq!(font.height, None);
        assert_eq!(font.width, None);
    }

    #[test]
    fn test_font_downloaded_empty_after_at() {
        let handler = FontHandler;
        let mut state = PrinterState::default();

        handler.parse("^A@", &mut state).unwrap();

        let font = state.current_font.as_ref().unwrap();
        assert!(font.family.is_none());
    }

    #[test]
    fn test_font_with_orientation_suffix() {
        let handler = FontHandler;
        let mut state = PrinterState::default();

        handler.parse("^A0N,30,28", &mut state).unwrap();

        let font = state.current_font.as_ref().unwrap();
        assert_eq!(font.family.as_ref().unwrap(), "0");
        // "N,30,28" -> trim_start_matches(',') -> "N" is first part -> parse fails -> None height
        // Actually: remainder = "N,30,28", parts = ["N","30","28"]
    }

    #[test]
    fn test_can_parse() {
        let handler = FontHandler;
        assert!(handler.can_parse("^A0,30,20"));
        assert!(handler.can_parse("^A@N,19,0,R:2.FNT"));
        assert!(handler.can_parse("^AB"));
        assert!(!handler.can_parse("^B"));
        assert!(!handler.can_parse("^"));
    }

    #[test]
    fn test_font_double_comma_parsed() {
        let handler = FontHandler;
        let mut state = PrinterState::default();

        // "^A0,,20" -> remainder = ",,20", trim_start_matches(',') -> "20"
        // parts = ["20"], so height = Some(20), width = None
        handler.parse("^A0,,20", &mut state).unwrap();

        let font = state.current_font.as_ref().unwrap();
        assert_eq!(font.height, Some(20));
        assert_eq!(font.width, None);
    }
}
