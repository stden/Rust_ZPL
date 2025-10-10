use crate::zebrash::elements::PrintOrientation;
use crate::zebrash::parser::{CommandHandler, CommandOutput, ParserError};
use crate::zebrash::printers::PrinterState;

/// Парсер команды ^PO (Print Orientation)
///
/// Формат: ^POa
/// где a - ориентация: N (normal), R (rotated 180°), I (inverted), B (bottom)
///
/// Примеры:
/// - ^PON - обычная ориентация (по умолчанию)
/// - ^POR - поворот на 180°
/// - ^POI - зеркальное отображение
/// - ^POB - считывание снизу
#[derive(Debug, Default)]
pub struct PrintOrientationParser;

impl CommandHandler for PrintOrientationParser {
    fn can_parse(&self, command: &str) -> bool {
        command.starts_with("^PO") || command.starts_with("^Po")
    }

    fn parse(&self, command: &str, state: &mut PrinterState) -> Result<CommandOutput, ParserError> {
        let params = command[3..].trim();

        let orientation = if params.is_empty() {
            // По умолчанию - обычная ориентация
            PrintOrientation::Normal
        } else {
            PrintOrientation::from_zpl(params)
                .ok_or_else(|| ParserError::InvalidCommand(command.to_string()))?
        };

        state.print_orientation = Some(orientation);
        Ok(CommandOutput::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_print_orientation_normal() {
        let parser = PrintOrientationParser;
        let mut state = PrinterState::default();

        assert!(parser.parse("^PON", &mut state).is_ok());
        assert_eq!(state.print_orientation, Some(PrintOrientation::Normal));
    }

    #[test]
    fn test_print_orientation_rotated() {
        let parser = PrintOrientationParser;
        let mut state = PrinterState::default();

        assert!(parser.parse("^POR", &mut state).is_ok());
        assert_eq!(state.print_orientation, Some(PrintOrientation::Rotated));
    }

    #[test]
    fn test_print_orientation_inverted() {
        let parser = PrintOrientationParser;
        let mut state = PrinterState::default();

        assert!(parser.parse("^POI", &mut state).is_ok());
        assert_eq!(state.print_orientation, Some(PrintOrientation::Inverted));
    }

    #[test]
    fn test_print_orientation_bottom() {
        let parser = PrintOrientationParser;
        let mut state = PrinterState::default();

        assert!(parser.parse("^POB", &mut state).is_ok());
        assert_eq!(state.print_orientation, Some(PrintOrientation::Bottom));
    }

    #[test]
    fn test_print_orientation_default() {
        let parser = PrintOrientationParser;
        let mut state = PrinterState::default();

        assert!(parser.parse("^PO", &mut state).is_ok());
        assert_eq!(state.print_orientation, Some(PrintOrientation::Normal));
    }

    #[test]
    fn test_print_orientation_invalid() {
        let parser = PrintOrientationParser;
        let mut state = PrinterState::default();

        let result = parser.parse("^POX", &mut state);
        assert!(result.is_err());
        assert!(matches!(
            result.unwrap_err(),
            ParserError::InvalidCommand(_)
        ));
    }

    #[test]
    fn test_print_orientation_lowercase() {
        let parser = PrintOrientationParser;
        let mut state = PrinterState::default();

        assert!(parser.parse("^POn", &mut state).is_ok());
        assert_eq!(state.print_orientation, Some(PrintOrientation::Normal));
    }

    #[test]
    fn test_can_parse() {
        let parser = PrintOrientationParser;
        assert!(parser.can_parse("^PON"));
        assert!(parser.can_parse("^PO"));
        assert!(parser.can_parse("^PoR"));
        assert!(!parser.can_parse("^MT"));
    }
}
