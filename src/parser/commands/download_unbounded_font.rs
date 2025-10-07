use crate::parser::{CommandHandler, CommandOutput, ParserError};

#[derive(Debug, Default)]
pub struct DownloadUnboundedFontHandler;

impl CommandHandler for DownloadUnboundedFontHandler {
    fn can_parse(&self, command: &str) -> bool {
        command.starts_with("~DU")
    }

    fn parse(
        &self,
        command: &str,
        state: &mut crate::PrinterState,
    ) -> Result<CommandOutput, ParserError> {
        let mut parts = command[3..].split(',');
        if let (Some(destination_and_name), Some(_size), Some(data)) =
            (parts.next(), parts.next(), parts.next())
        {
            let mut dest_name_parts = destination_and_name.split(':');
            if let (Some(_destination), Some(font_name)) =
                (dest_name_parts.next(), dest_name_parts.next())
            {
                match hex::decode(data) {
                    Ok(decoded_data) => {
                        state.add_font(font_name, &decoded_data);
                        return Ok(CommandOutput::default());
                    }
                    Err(_) => {
                        return Err(ParserError::InvalidCommand(command.to_string()));
                    }
                }
            }
        }
        Err(ParserError::InvalidCommand(command.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::PrinterState;

    #[test]
    fn stores_font_on_successful_parse() {
        let mut state = PrinterState::default();
        let handler = DownloadUnboundedFontHandler::default();

        handler
            .parse("~DU:MYFONT,4,4142", &mut state)
            .expect("font should be stored");

        let stored = state
            .stored_fonts
            .get("MYFONT")
            .expect("expected downloaded font");
        assert_eq!(stored.data, hex::decode("4142").unwrap());
    }

    #[test]
    fn rejects_invalid_payload() {
        let mut state = PrinterState::default();
        let handler = DownloadUnboundedFontHandler::default();

        let err = handler
            .parse("~DU:FONT,4,ZZZZ", &mut state)
            .expect_err("invalid hex should be rejected");
        assert!(matches!(err, ParserError::InvalidCommand(_)));
        assert!(state.stored_fonts.is_empty());
    }

    #[test]
    fn test_can_parse() {
        let handler = DownloadUnboundedFontHandler::default();
        assert!(handler.can_parse("~DU"));
        assert!(handler.can_parse("~DU:FONT,4,41"));
        assert!(!handler.can_parse("^DU"));
    }

    #[test]
    fn test_missing_data() {
        let mut state = PrinterState::default();
        let handler = DownloadUnboundedFontHandler::default();

        let err = handler
            .parse("~DU:FONT,4", &mut state)
            .expect_err("missing data should be rejected");
        assert!(matches!(err, ParserError::InvalidCommand(_)));
    }

    #[test]
    fn test_missing_font_name() {
        let mut state = PrinterState::default();
        let handler = DownloadUnboundedFontHandler::default();

        let err = handler
            .parse("~DU,4,4142", &mut state)
            .expect_err("missing font name should be rejected");
        assert!(matches!(err, ParserError::InvalidCommand(_)));
    }
}
