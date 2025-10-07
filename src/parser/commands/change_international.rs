//! Parser for ^CI (Change International Font/Encoding) command.
//!
//! Sets the character encoding for text fields. Common values:
//! - 0: USA1 (default)
//! - 13: Code Page 1252 (Western European)
//! - 28: UTF-8
//!
//! Format: ^CIa
//! Where a = character encoding number (0-255)

use super::super::{CommandHandler, CommandOutput, ParserError};

#[derive(Debug, Default)]
pub struct ChangeInternationalHandler;

impl CommandHandler for ChangeInternationalHandler {
    fn can_parse(&self, command: &str) -> bool {
        command.starts_with("^CI")
    }

    fn is_pre_label_allowed(&self) -> bool {
        true
    }

    fn parse(
        &self,
        command: &str,
        state: &mut crate::PrinterState,
    ) -> Result<CommandOutput, ParserError> {
        // ^CI28 -> encoding = 28 (UTF-8)
        // ^CI13 -> encoding = 13 (Code Page 1252)
        // ^CI0  -> encoding = 0 (USA1, default)

        let params = &command[3..]; // Skip "^CI"

        if params.is_empty() {
            // Reset to default encoding (USA1)
            state.character_encoding = Some(0);
        } else {
            // Parse encoding number
            if let Ok(encoding) = params.trim().parse::<u32>() {
                state.character_encoding = Some(encoding);
            }
            // If parsing fails, silently ignore (ZPL behaviour)
        }

        Ok(CommandOutput::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_change_international_utf8() {
        let handler = ChangeInternationalHandler;
        let mut state = crate::PrinterState::default();

        let result = handler.parse("^CI28", &mut state);
        assert!(result.is_ok());
        assert_eq!(state.character_encoding, Some(28));
    }

    #[test]
    fn test_change_international_cp1252() {
        let handler = ChangeInternationalHandler;
        let mut state = crate::PrinterState::default();

        let result = handler.parse("^CI13", &mut state);
        assert!(result.is_ok());
        assert_eq!(state.character_encoding, Some(13));
    }

    #[test]
    fn test_change_international_default() {
        let handler = ChangeInternationalHandler;
        let mut state = crate::PrinterState::default();

        let result = handler.parse("^CI", &mut state);
        assert!(result.is_ok());
        assert_eq!(state.character_encoding, Some(0));
    }

    #[test]
    fn test_change_international_zero() {
        let handler = ChangeInternationalHandler;
        let mut state = crate::PrinterState::default();

        let result = handler.parse("^CI0", &mut state);
        assert!(result.is_ok());
        assert_eq!(state.character_encoding, Some(0));
    }

    #[test]
    fn test_can_parse() {
        let handler = ChangeInternationalHandler;
        assert!(handler.can_parse("^CI"));
        assert!(handler.can_parse("^CI28"));
        assert!(!handler.can_parse("^CF"));
    }

    #[test]
    fn test_is_pre_label_allowed() {
        let handler = ChangeInternationalHandler;
        assert!(handler.is_pre_label_allowed());
    }
}
