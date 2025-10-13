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
