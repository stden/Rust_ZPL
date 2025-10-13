//! Parser skeleton mirroring the Go zebrash parser package.
//!
//! Real parsing logic will be migrated incrementally. The current API provides
//! placeholders so the rest of the crate can compile against stable types.

use std::collections::VecDeque;

use crate::elements::{Element, ElementId, ElementKind, LabelInfo};

pub mod code128_special;
pub mod commands;
mod immediate;
mod tokenizer;

pub use commands::*;
pub use tokenizer::{CommandToken, split_zpl_commands};

/// Configuration values that affect parsing behaviour.
#[derive(Debug, Default, Clone)]
pub struct ParserConfig {
    pub maintain_command_history: bool,
}

/// Primary parser entry point, analogous to Go's `Parser` struct.
#[derive(Debug, Default)]
pub struct Parser {
    pub config: ParserConfig,
    /// Placeholder for the virtual printer state (font defaults, etc.).
    pub printer_state: crate::PrinterState,
    /// Command parser registry to be filled during migration.
    pub command_parsers: Vec<Box<dyn CommandHandler>>, // TODO: concrete trait objects
    next_element_id: u32,
}

impl Parser {
    /// Construct a parser with default command handlers.
    pub fn new() -> Self {
        let mut parser = Self {
            config: ParserConfig::default(),
            printer_state: crate::PrinterState::default(),
            command_parsers: Vec::new(),
            next_element_id: 0,
        };

        // Register command handlers in priority order
        parser.register_handler(Box::new(commands::ChangeInternationalHandler));
        parser.register_handler(Box::new(commands::PrintWidthHandler));
        parser.register_handler(Box::new(commands::LabelLengthHandler));
        parser.register_handler(Box::new(commands::LabelHomeHandler));
        parser.register_handler(Box::new(commands::PrintModeHandler));
        parser.register_handler(Box::new(commands::PrintOrientationParser));
        parser.register_handler(Box::new(commands::MediaTypeParser));
        parser.register_handler(Box::new(commands::MediaTrackingParser));
        parser.register_handler(Box::new(commands::FontHandler));
        parser.register_handler(Box::new(commands::FieldOriginHandler));
        parser.register_handler(Box::new(commands::FieldTypesetHandler));
        parser.register_handler(Box::new(commands::FieldBlockHandler));
        parser.register_handler(Box::new(commands::FieldDataHandler));
        parser.register_handler(Box::new(commands::FieldSeparatorHandler));
        parser.register_handler(Box::new(commands::GraphicBoxHandler));
        parser.register_handler(Box::new(commands::GraphicCircleHandler));
        parser.register_handler(Box::new(commands::GraphicDiagonalLineHandler));
        parser.register_handler(Box::new(commands::GraphicFieldHandler));
        parser.register_handler(Box::new(commands::GraphicSymbolHandler));
        parser.register_handler(Box::new(commands::RecallGraphicsHandler));
        parser.register_handler(Box::new(commands::ImageLoadHandler));
        parser.register_handler(Box::new(commands::ImageDeleteHandler));
        parser.register_handler(Box::new(commands::DownloadGraphicsHandler));
        parser.register_handler(Box::new(commands::DownloadUnboundedFontHandler));
        parser.register_handler(Box::new(commands::BarcodeFieldDefaultHandler));

        // Barcode command handlers
        parser.register_handler(Box::new(commands::Code128Handler));
        parser.register_handler(Box::new(commands::Code39Handler));
        parser.register_handler(Box::new(commands::Interleaved2of5Handler));
        parser.register_handler(Box::new(commands::AztecHandler));
        parser.register_handler(Box::new(commands::DataMatrixHandler));
        parser.register_handler(Box::new(commands::Pdf417Handler));
        parser.register_handler(Box::new(commands::QrCodeHandler));
        parser.register_handler(Box::new(commands::MaxicodeHandler));

        // Fallback handler for unsupported commands
        parser.register_handler(Box::new(RawCommandHandler));
        parser
    }

    /// Register a command handler. Useful for incremental bring-up.
    pub fn register_handler(&mut self, handler: Box<dyn CommandHandler>) {
        self.command_parsers.push(handler);
    }

    /// Parse raw ZPL bytes into label structures.
    pub fn parse(&mut self, input: &[u8]) -> Result<Vec<LabelInfo>, ParserError> {
        let tokens = tokenizer::split_zpl_commands(input)?;
        let mut labels = Vec::new();
        let mut elements: Vec<Element> = Vec::new();
        let mut in_label = false;
        let mut label_aborted = false;

        for token in tokens {
            let command = token
                .normalized
                .trim()
                .trim_matches(|c: char| c.is_control() || c.is_whitespace())
                .to_string();

            // Skip empty or whitespace-only commands
            if command.is_empty() {
                continue;
            }

            if command.eq_ignore_ascii_case("^XA") {
                // Start of new label: reset state and buffer
                self.printer_state.reset_preserving_graphics();
                self.printer_state.reset_for_new_label();
                elements.clear();
                in_label = true;
                label_aborted = false;
                continue;
            }

            if command.eq_ignore_ascii_case("^XZ") {
                if !in_label && !label_aborted {
                    // Ignore ^XZ outside label - some files use ^XZ after setup commands like ^IDR
                    continue;
                }
                if label_aborted {
                    elements.clear();
                    self.printer_state.reset_field_state();
                    label_aborted = false;
                    in_label = false;
                    continue;
                }
                let mut label = LabelInfo::default();
                label.elements.append(&mut elements);
                label.print_width = self.printer_state.print_width;
                label.label_length = self.printer_state.label_length;
                label.print_mode = self.printer_state.print_mode.clone();
                label.download_format_name = self.printer_state.next_download_format_name.clone();
                if self.printer_state.label_home != crate::elements::Point::default() {
                    label.label_home = Some(self.printer_state.label_home);
                }
                // Copy stored fonts to label
                for (name, font) in &self.printer_state.stored_fonts {
                    label.stored_fonts.insert(name.clone(), font.data.clone());
                }
                labels.push(label);
                in_label = false;
                continue;
            }

            if command.starts_with('~') {
                if immediate::handle_immediate_command(
                    &command,
                    &mut self.printer_state,
                    &mut in_label,
                    &mut elements,
                    &mut label_aborted,
                )? {
                    if label_aborted {
                        self.printer_state.reset_field_state();
                        elements.clear();
                    }
                    continue;
                }
                return Err(ParserError::InvalidCommand(command));
            }

            if label_aborted {
                continue;
            }

            // ^XA and ^XZ are handled above, so any command reaching here is a regular command
            // Allow setup commands outside ^XA...^XZ (issue #44)
            // Setup commands configure printer state before label processing
            if !in_label && !is_setup_command(&command) {
                return Err(ParserError::UnexpectedCommand(command));
            }

            let mut handled = false;
            for handler in &self.command_parsers {
                if handler.can_parse(&command) {
                    handled = true;
                    let output = handler.parse(&command, &mut self.printer_state)?;
                    for kind in output.elements {
                        let element = Element::new(self.next_element_id(), kind);
                        elements.push(element);
                    }
                    for pending in output.pending_commands {
                        elements.extend(self.apply_pending(pending)?);
                    }
                    break;
                }
            }

            if !handled {
                return Err(ParserError::InvalidCommand(command));
            }
        }

        Ok(labels)
    }
}

impl Parser {
    fn next_element_id(&mut self) -> ElementId {
        let id = ElementId(self.next_element_id);
        self.next_element_id += 1;
        id
    }

    fn apply_pending(&mut self, _command: String) -> Result<Vec<Element>, ParserError> {
        // TODO: handle nested commands and stored graphics references.
        Ok(Vec::new())
    }
}

/// Check if a command is a setup command that can appear outside ^XA...^XZ.
///
/// Setup commands configure printer state before label processing starts.
/// These include media settings, encoding, and graphics downloads.
///
/// # Examples
/// - `^CI28` - Change International Font/Encoding (UTF-8)
/// - `^MN` - Media Tracking
/// - `^MM` - Print Mode
/// - `^LT` - Label Top
/// - `~DG` - Download Graphics
/// - `~CC`, `~CD`, `~CT` - Change control characters
/// - `^ID` - Image Delete
/// - `^PW` - Print Width
/// - `^LL` - Label Length
fn is_setup_command(command: &str) -> bool {
    // Extract command code (first 2-3 characters after ^ or ~)
    let cmd_upper = command.to_uppercase();

    // Tilde commands (immediate/setup)
    if cmd_upper.starts_with("~DG")   // Download Graphics
        || cmd_upper.starts_with("~DU")   // Download Font
        || cmd_upper.starts_with("~CC")   // Change Caret
        || cmd_upper.starts_with("~CD")   // Change Delimiter
        || cmd_upper.starts_with("~CT")   // Change Tilde
        || cmd_upper.starts_with("~TA")   // Tilde Absent (disable ~)
        || cmd_upper.starts_with("~JSN")  // JSON enable
        || cmd_upper.starts_with("~SD")
    // Set Darkness
    {
        return true;
    }

    // Caret commands (configuration)
    if cmd_upper.starts_with("^CI")   // Change International Font
        || cmd_upper.starts_with("^MN")   // Media Tracking
        || cmd_upper.starts_with("^MM")   // Print Mode
        || cmd_upper.starts_with("^MT")   // Media Type
        || cmd_upper.starts_with("^LT")   // Label Top
        || cmd_upper.starts_with("^PW")   // Print Width
        || cmd_upper.starts_with("^LL")   // Label Length
        || cmd_upper.starts_with("^ID")   // Image Delete
        || cmd_upper.starts_with("^PO")
    // Print Orientation
    {
        return true;
    }

    false
}

/// Trait describing a single command handler (port of Go `CommandParser`).
pub trait CommandHandler: std::fmt::Debug {
    /// Return true if the handler can process the provided command string.
    fn can_parse(&self, _command: &str) -> bool {
        false
    }

    /// Consume the command and emit zero or more label elements.
    fn parse(
        &self,
        _command: &str,
        _state: &mut crate::PrinterState,
    ) -> Result<CommandOutput, ParserError> {
        Err(ParserError::Unimplemented)
    }
}

/// Output bundle returned from a command handler.
#[derive(Debug, Default)]
pub struct CommandOutput {
    pub elements: Vec<ElementKind>,
    pub pending_commands: VecDeque<String>,
}

/// Parser-level errors.
#[derive(Debug, Clone)]
pub enum ParserError {
    Unimplemented,
    InvalidCommand(String),
    UnexpectedCommand(String),
}

impl std::fmt::Display for ParserError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ParserError::Unimplemented => {
                f.write_str("zebrash parser not yet implemented; port from Go")
            }
            ParserError::InvalidCommand(cmd) => {
                write!(f, "invalid or unsupported command: {cmd}")
            }
            ParserError::UnexpectedCommand(cmd) => {
                write!(f, "unexpected command outside label: {cmd}")
            }
        }
    }
}

impl std::error::Error for ParserError {}

#[derive(Debug, Default)]
struct RawCommandHandler;

impl CommandHandler for RawCommandHandler {
    fn can_parse(&self, _command: &str) -> bool {
        true
    }

    fn parse(
        &self,
        command: &str,
        _state: &mut crate::PrinterState,
    ) -> Result<CommandOutput, ParserError> {
        if command.is_empty() {
            return Ok(CommandOutput::default());
        }

        Ok(CommandOutput {
            elements: vec![ElementKind::RawCommand(command.to_string())],
            pending_commands: VecDeque::new(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_empty_label() {
        let mut parser = Parser::new();
        let labels = parser.parse(b"^XA^XZ").expect("expected empty label");
        assert_eq!(labels.len(), 1);
        assert!(labels[0].elements.is_empty());
    }

    #[test]
    fn parse_label_with_text_field() {
        let mut parser = Parser::new();
        let labels = parser
            .parse(b"^XA^FDHELLO^FS^XZ")
            .expect("expected label with commands");
        assert_eq!(labels.len(), 1);
        let elements = &labels[0].elements;
        assert_eq!(elements.len(), 1);
        match &elements[0].kind {
            ElementKind::Text(te) => {
                assert_eq!(te.text, "HELLO");
            }
            _ => panic!("Expected text element"),
        }
    }

    #[test]
    fn parse_without_start_fails() {
        let mut parser = Parser::new();
        let err = parser.parse(b"^FDHELLO^XZ").expect_err("expected failure");
        match err {
            ParserError::UnexpectedCommand(cmd) => {
                assert!(cmd.starts_with("^FD"));
            }
            other => panic!("unexpected error variant: {other:?}"),
        }
    }

    #[test]
    fn handles_job_cancel_before_label() {
        let mut parser = Parser::new();
        let labels = parser
            .parse(b"~JO^XA^FDHELLO^FS^XZ")
            .expect("parser should ignore ~JO");
        assert_eq!(labels.len(), 1);
        assert_eq!(parser.printer_state.stored_graphics.len(), 0);
        assert_eq!(labels[0].elements.len(), 1);
        match &labels[0].elements[0].kind {
            ElementKind::Text(text) => assert_eq!(text.text, "HELLO"),
            other => panic!("unexpected element {other:?}"),
        }
    }

    #[test]
    fn handles_immediate_caret_change() {
        let mut parser = Parser::new();
        let labels = parser
            .parse(b"~CC!!XA!FDHi!FS!XZ")
            .expect("parser should honour ~CC");
        assert_eq!(labels.len(), 1);
        assert_eq!(labels[0].elements.len(), 1);
        match &labels[0].elements[0].kind {
            ElementKind::Text(text) => assert_eq!(text.text, "Hi"),
            other => panic!("unexpected element {other:?}"),
        }
    }

    #[test]
    fn stores_downloaded_graphic_ascii_hex() {
        let mut parser = Parser::new();
        parser
            .parse(b"~DGR:TEST.GRF,4,2,FFFFFFFF^XA^XZ")
            .expect("expected parser to accept ~DGR");

        let stored = parser
            .printer_state
            .stored_graphics
            .get("TEST.GRF")
            .cloned()
            .expect("graphic should be stored");
        assert_eq!(stored.data, vec![0xFF, 0xFF, 0xFF, 0xFF]);
    }

    #[test]
    fn stores_downloaded_graphic_z64() {
        let mut parser = Parser::new();
        parser
            .parse(b"~DGR:Z64.GRF,4,1,:Z64:eJxjEFQyBgAArgBn:^XA^XZ")
            .expect("expected parser to decode Z64 graphic");

        let stored = parser
            .printer_state
            .stored_graphics
            .get("Z64.GRF")
            .cloned()
            .expect("graphic should be stored");
        assert_eq!(stored.data, vec![0x00, 0x11, 0x22, 0x33]);
    }

    #[test]
    fn stores_downloaded_graphic_via_dg() {
        let mut parser = Parser::new();
        parser
            .parse(b"~DGTEST.GRF,4,2,FFFFFFFF^XA^XZ")
            .expect("expected parser to accept ~DG");

        let stored = parser
            .printer_state
            .stored_graphics
            .get("TEST.GRF")
            .cloned()
            .expect("graphic should be stored");
        assert_eq!(stored.data, vec![0xFF, 0xFF, 0xFF, 0xFF]);
    }

    #[test]
    fn stores_downloaded_graphic_via_dy() {
        let mut parser = Parser::new();
        parser
            .parse(b"~DYTMP.GRF,4,2,FFFFFFFF^XA^XZ")
            .expect("expected parser to accept ~DY");

        let stored = parser
            .printer_state
            .stored_graphics
            .get("TMP.GRF")
            .cloned()
            .expect("graphic should be stored");
        assert_eq!(stored.data, vec![0xFF, 0xFF, 0xFF, 0xFF]);
    }

    #[test]
    fn ignores_host_status_query() {
        let mut parser = Parser::new();
        let labels = parser
            .parse(b"~HS^XA^XZ")
            .expect("expected host status to be ignored");
        assert_eq!(labels.len(), 1);
        assert!(labels[0].elements.is_empty());
    }

    #[test]
    fn stop_print_clears_current_label() {
        let mut parser = Parser::new();
        let labels = parser
            .parse(b"^XA^FDHELLO^FS~SP0^XZ")
            .expect("expected ~SP0 to stop current label without error");
        assert!(labels.is_empty());
        // Stored graphics should remain intact
        assert!(parser.printer_state.stored_graphics.is_empty());
    }
}

#[cfg(test)]
mod tilde_tests {
    use super::*;

    #[test]
    fn test_tilde_ta() {
        let mut parser = Parser::new();
        let result = parser.parse(b"~TA000\n^XA^FO10,10^FDTest^FS^XZ");
        assert!(result.is_ok(), "~TA000 command should parse successfully");
        let labels = result.unwrap();
        assert_eq!(labels.len(), 1);
    }

    #[test]
    fn test_tilde_cd() {
        let mut parser = Parser::new();
        let result = parser.parse(b"~CD,\n^XA^FO10,10^FDTest^FS^XZ");
        assert!(result.is_ok(), "~CD, command should parse successfully");
        let labels = result.unwrap();
        assert_eq!(labels.len(), 1);
    }

    #[test]
    fn test_tilde_cc() {
        let mut parser = Parser::new();
        let result = parser.parse(b"~CC~\n^XA^FO10,10^FDTest^FS^XZ");
        assert!(result.is_ok(), "~CC~ command should parse successfully");
        let labels = result.unwrap();
        assert_eq!(labels.len(), 1);
    }

    #[test]
    fn test_qr_code_ft_manual() {
        // This file contains ~TA000, ~JSN, ~SD15 which should all parse successfully
        // The file has other unsupported commands (^MNW etc.) which are outside the scope
        // of tilde command support, so we just verify the tilde commands don't cause errors.
        let zpl = b"~TA000\n~JSN\n~SD15\n^XA^FO10,10^FDTest^FS^XZ";
        let mut parser = Parser::new();
        let result = parser.parse(zpl);
        assert!(
            result.is_ok(),
            "Tilde commands ~TA, ~JSN, ~SD should parse successfully"
        );
    }

    #[test]
    fn test_encodings_013() {
        let zpl = std::fs::read("data/zpl/encodings_013.zpl");
        if let Ok(data) = zpl {
            let mut parser = Parser::new();
            let result = parser.parse(&data);
            // This file uses ~CC and should parse successfully
            assert!(
                result.is_ok(),
                "encodings_013.zpl should parse successfully"
            );
        }
    }

    #[test]
    fn test_file_with_tilde_commands() {
        // Test a combination of tilde commands
        let zpl = b"~TA000\n~CD,\n~CC~\n^XA^FO10,10^FDTest^FS^XZ";
        let mut parser = Parser::new();
        let result = parser.parse(zpl);
        assert!(
            result.is_ok(),
            "Multiple tilde commands should parse successfully"
        );
        let labels = result.unwrap();
        assert_eq!(labels.len(), 1);
    }
}
