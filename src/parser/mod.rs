//! Parser skeleton mirroring the Go zebrash parser package.
//!
//! Real parsing logic will be migrated incrementally. The current API provides
//! placeholders so the rest of the crate can compile against stable types.

use std::collections::VecDeque;

use crate::elements::{Element, ElementId, ElementKind, ImageElement, LabelInfo};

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
    pub command_parsers: Vec<&'static dyn CommandHandler>,
    next_element_id: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LabelState {
    Outside,
    InProgress,
    Aborted,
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
        parser.register_handler(&commands::ChangeInternationalHandler);
        parser.register_handler(&commands::PrintWidthHandler);
        parser.register_handler(&commands::LabelLengthHandler);
        parser.register_handler(&commands::LabelHomeHandler);
        parser.register_handler(&commands::PrintModeHandler);
        parser.register_handler(&commands::PrintOrientationParser);
        parser.register_handler(&commands::MediaTypeParser);
        parser.register_handler(&commands::MediaTrackingParser);
        parser.register_handler(&commands::FontHandler);
        parser.register_handler(&commands::FieldOriginHandler);
        parser.register_handler(&commands::FieldTypesetHandler);
        parser.register_handler(&commands::FieldBlockHandler);
        parser.register_handler(&commands::FieldDataHandler);
        parser.register_handler(&commands::FieldSeparatorHandler);
        parser.register_handler(&commands::GraphicBoxHandler);
        parser.register_handler(&commands::GraphicCircleHandler);
        parser.register_handler(&commands::GraphicDiagonalLineHandler);
        parser.register_handler(&commands::GraphicFieldHandler);
        parser.register_handler(&commands::GraphicSymbolHandler);
        parser.register_handler(&commands::RecallGraphicsHandler);
        parser.register_handler(&commands::ImageLoadHandler);
        parser.register_handler(&commands::ImageDeleteHandler);
        parser.register_handler(&commands::DownloadGraphicsHandler);
        parser.register_handler(&commands::DownloadUnboundedFontHandler);
        parser.register_handler(&commands::BarcodeFieldDefaultHandler);

        // Barcode command handlers
        parser.register_handler(&commands::Code128Handler);
        parser.register_handler(&commands::Code39Handler);
        parser.register_handler(&commands::Interleaved2of5Handler);
        parser.register_handler(&commands::AztecHandler);
        parser.register_handler(&commands::DataMatrixHandler);
        parser.register_handler(&commands::Pdf417Handler);
        parser.register_handler(&commands::QrCodeHandler);
        parser.register_handler(&commands::MaxicodeHandler);

        // Fallback handler for unsupported commands
        parser.register_handler(&RawCommandHandler);
        parser
    }

    /// Register a command handler. Useful for incremental bring-up.
    pub fn register_handler(&mut self, handler: &'static dyn CommandHandler) {
        self.command_parsers.push(handler);
    }

    /// Parse raw ZPL bytes into label structures.
    pub fn parse(&mut self, input: &[u8]) -> Result<Vec<LabelInfo>, ParserError> {
        let tokens = tokenizer::split_zpl_commands(input)?;
        let mut labels = Vec::new();
        let mut elements: Vec<Element> = Vec::new();
        let mut label_state = LabelState::Outside;

        for token in tokens {
            let command = token
                .normalized
                .trim_matches(|c: char| c.is_control() || c.is_whitespace());

            // Skip empty or whitespace-only commands
            if command.is_empty() {
                continue;
            }

            if command.eq_ignore_ascii_case("^XA") {
                // Start of new label: reset state and buffer
                self.printer_state.reset_preserving_graphics();
                self.printer_state.reset_for_new_label();
                elements.clear();
                label_state = LabelState::InProgress;
                continue;
            }

            if command.eq_ignore_ascii_case("^XZ") {
                if self.printer_state.pending_field_data.is_some() {
                    return Err(ParserError::UnexpectedCommand("^FS".to_string()));
                }
                match label_state {
                    // Some files use ^XZ after setup commands like ^IDR.
                    LabelState::Outside => continue,
                    LabelState::Aborted => {
                        elements.clear();
                        self.printer_state.reset_field_state();
                        label_state = LabelState::Outside;
                        continue;
                    }
                    LabelState::InProgress => {}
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
                label_state = LabelState::Outside;
                continue;
            }

            if command.starts_with('~') {
                if immediate::handle_immediate_command(
                    command,
                    &mut self.printer_state,
                    &mut label_state,
                    &mut elements,
                )? {
                    if label_state == LabelState::Aborted {
                        self.printer_state.reset_field_state();
                        elements.clear();
                    }
                    continue;
                }
                return Err(ParserError::InvalidCommand(command.to_string()));
            }

            if label_state == LabelState::Aborted {
                continue;
            }

            let mut handled = false;
            for handler in &self.command_parsers {
                if handler.can_parse(command) {
                    if label_state == LabelState::Outside && !handler.is_pre_label_allowed() {
                        return Err(ParserError::UnexpectedCommand(command.to_string()));
                    }

                    handled = true;
                    let output = handler.parse(command, &mut self.printer_state)?;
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
                return Err(ParserError::InvalidCommand(command.to_string()));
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

    fn apply_pending(&mut self, command: String) -> Result<Vec<Element>, ParserError> {
        let mut queue = VecDeque::from([command]);
        let mut elements = Vec::new();

        while let Some(fragment) = queue.pop_front() {
            let trimmed_fragment = fragment
                .trim_matches(|c: char| c.is_control() || c.is_whitespace())
                .to_string();
            if trimmed_fragment.is_empty() {
                continue;
            }

            let tokens = split_zpl_commands(trimmed_fragment.as_bytes())?;
            if tokens.len() > 1 {
                for token in tokens.into_iter().rev() {
                    let cmd = token
                        .normalized
                        .trim_matches(|c: char| c.is_control() || c.is_whitespace());
                    if !cmd.is_empty() {
                        queue.push_front(cmd.to_string());
                    }
                }
                continue;
            }

            // A single token starts with the default command prefix. A fragment
            // without a prefix is a bare reference (e.g. a stored graphic).
            let command = tokens.into_iter().next().map_or(trimmed_fragment, |token| {
                token
                    .normalized
                    .trim_end_matches(|c: char| c.is_control() || c.is_whitespace())
                    .to_string()
            });

            self.process_pending_command(command, &mut elements, &mut queue)?;
        }

        Ok(elements)
    }

    fn process_pending_command(
        &mut self,
        command: String,
        elements: &mut Vec<Element>,
        queue: &mut VecDeque<String>,
    ) -> Result<(), ParserError> {
        if command.eq_ignore_ascii_case("^XA") || command.eq_ignore_ascii_case("^XZ") {
            return Ok(());
        }

        if !command.starts_with('^')
            && !command.starts_with('~')
            && let Some(kind) = self.make_stored_graphic_element(&command)
        {
            elements.push(Element::new(self.next_element_id(), kind));
            return Ok(());
        }

        for handler in &self.command_parsers {
            if handler.can_parse(&command) {
                let output = handler.parse(&command, &mut self.printer_state)?;
                for kind in output.elements {
                    elements.push(Element::new(self.next_element_id(), kind));
                }
                for pending in output.pending_commands {
                    queue.push_back(pending);
                }
                return Ok(());
            }
        }

        if let Some(kind) = self.make_stored_graphic_element(&command) {
            elements.push(Element::new(self.next_element_id(), kind));
            return Ok(());
        }

        Err(ParserError::InvalidCommand(command))
    }

    fn make_stored_graphic_element(&self, reference: &str) -> Option<ElementKind> {
        let image = self.resolve_stored_graphic(reference)?;
        Some(ElementKind::Image(image))
    }

    fn resolve_stored_graphic(&self, reference: &str) -> Option<ImageElement> {
        let trimmed = reference.trim();
        if trimmed.is_empty() {
            return None;
        }

        let mut candidates = Vec::with_capacity(6);
        candidates.push(trimmed.to_string());

        let no_colon = trimmed.trim_start_matches(':');
        if no_colon != trimmed {
            candidates.push(no_colon.to_string());
        }

        if !no_colon.contains('.') {
            candidates.push(format!("{no_colon}.GRF"));
        }

        let upper = no_colon.to_ascii_uppercase();
        if upper != no_colon {
            candidates.push(upper.clone());
        }
        if !upper.contains('.') {
            candidates.push(format!("{upper}.GRF"));
        }

        let stored = candidates
            .into_iter()
            .find_map(|candidate| self.printer_state.stored_graphics.get(&candidate));

        let stored = stored?;
        let width = (stored.row_bytes * 8) as u32;
        let height = if stored.row_bytes > 0 {
            stored.total_bytes.div_ceil(stored.row_bytes)
        } else {
            0
        } as u32;

        let origin = self
            .printer_state
            .current_origin
            .or(Some(self.printer_state.next_element_position));

        Some(ImageElement {
            origin,
            width,
            height,
            payload: stored.data.clone(),
            magnification_x: 1,
            magnification_y: 1,
        })
    }
}

/// Trait describing a single command handler (port of Go `CommandParser`).
pub trait CommandHandler: std::fmt::Debug {
    /// Return true if the handler can process the provided command string.
    fn can_parse(&self, _command: &str) -> bool {
        false
    }

    /// Return true if the command is allowed to appear before the ^XA command.
    fn is_pre_label_allowed(&self) -> bool {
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
    use crate::elements::Point;
    use crate::printers::StoredGraphic;

    #[test]
    fn test_rejects_unterminated_field_and_unknown_immediate_command() {
        assert!(matches!(
            Parser::new().parse(b"^XA^FDmissing separator^XZ"),
            Err(ParserError::UnexpectedCommand(cmd)) if cmd == "^FS"
        ));
        assert!(matches!(
            Parser::new().parse(b"~ZZ"),
            Err(ParserError::InvalidCommand(cmd)) if cmd == "~ZZ"
        ));
        let err = Parser::new().parse(b"~DGbad,1,1,ZZ").unwrap_err();
        assert!(matches!(err, ParserError::InvalidCommand(msg) if msg.starts_with("~DG: ")));
    }

    #[test]
    fn test_cancel_skips_remaining_commands_until_a_new_label() {
        let labels = Parser::new()
            .parse(b"^XA^FDold~JO^FDdiscarded^FS^XZ^XA^FDnew^FS^XZ")
            .unwrap();
        assert_eq!(labels.len(), 1);
        assert_eq!(labels[0].elements.len(), 1);
        assert!(matches!(&labels[0].elements[0].kind, ElementKind::Text(t) if t.text == "new"));
    }

    #[test]
    fn test_ignores_blank_commands_after_caret_reassignment() {
        let mut parser = Parser::new();
        let labels = parser.parse(b"~CC ^XA ^XZ").unwrap();
        assert_eq!(labels.len(), 1);
        assert!(labels[0].elements.is_empty());
        assert!(parser.apply_pending(" \r\n ".into()).unwrap().is_empty());
    }

    #[test]
    fn test_default_handler_does_not_claim_commands() {
        #[derive(Debug)]
        struct Unconfigured;
        impl CommandHandler for Unconfigured {}

        let mut parser = Parser::default();
        parser.register_handler(&Unconfigured);
        assert!(!Unconfigured.is_pre_label_allowed());
        assert!(matches!(
            Unconfigured.parse("^EX", &mut parser.printer_state),
            Err(ParserError::Unimplemented)
        ));
        assert!(matches!(
            parser.parse(b"^XA^EX^XZ"),
            Err(ParserError::InvalidCommand(cmd)) if cmd == "^EX"
        ));
        assert!(matches!(
            parser.apply_pending("^EX".into()),
            Err(ParserError::InvalidCommand(cmd)) if cmd == "^EX"
        ));
    }

    #[test]
    fn test_nested_handler_expands_fields_in_order() {
        #[derive(Debug)]
        struct Expand;
        impl CommandHandler for Expand {
            fn can_parse(&self, command: &str) -> bool {
                matches!(command, "^JOB" | "^ITEM")
            }

            fn parse(
                &self,
                command: &str,
                _: &mut crate::PrinterState,
            ) -> Result<CommandOutput, ParserError> {
                let expansion = match command {
                    "^JOB" => "^FO12,34^ITEM",
                    _ => "^FDqueued^FS",
                };
                Ok(CommandOutput {
                    pending_commands: VecDeque::from([expansion.into()]),
                    ..Default::default()
                })
            }
        }

        let mut parser = Parser::new();
        parser.command_parsers.insert(0, &Expand);
        let labels = parser.parse(b"^XA^JOB^FDnext^FS^XZ").unwrap();
        let [first, second] = labels[0].elements.as_slice() else {
            panic!("expected exactly two fields");
        };
        assert!(matches!(&first.kind, ElementKind::Text(t)
            if t.text == "queued" && t.origin == Some(Point { x: 12, y: 34 })));
        assert!(matches!(&second.kind, ElementKind::Text(t)
            if t.text == "next" && t.origin.is_none()));
    }

    #[test]
    fn test_pending_command_can_resolve_a_graphic_without_a_matching_handler() {
        let mut parser = Parser::default();
        parser.printer_state.stored_graphics.insert(
            "^LOGO.GRF".into(),
            StoredGraphic {
                data: vec![0x80],
                total_bytes: 1,
                row_bytes: 1,
            },
        );
        let elements = parser.apply_pending("^LOGO".into()).unwrap();
        assert!(matches!(&elements[0].kind, ElementKind::Image(img)
            if (img.width, img.height) == (8, 1) && img.payload == [0x80]));
    }

    #[test]
    fn test_graphic_symbol_codes_and_field_reset() {
        for (code, expected) in [('A', "®"), ('B', "©"), ('C', "™"), ('?', "")] {
            let input = format!("^XA^GSN,20,10^FD{code}^FS^FDB^FS^XZ");
            let labels = Parser::new().parse(input.as_bytes()).unwrap();
            let elements = &labels[0].elements;
            assert!(matches!(&elements[0].kind, ElementKind::Text(t) if t.text == expected));
            assert!(matches!(&elements[1].kind, ElementKind::Text(t) if t.text == "B"));
        }
    }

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

    #[test]
    fn apply_pending_processes_nested_commands() {
        let mut parser = Parser::new();

        let elements = parser
            .apply_pending("^FO10,20^GB30,40,2".to_string())
            .expect("pending commands should be parsed");

        assert_eq!(elements.len(), 1);
        match &elements[0].kind {
            ElementKind::GraphicBox(box_el) => {
                assert_eq!(box_el.origin, Some(Point { x: 10, y: 20 }));
                assert_eq!(box_el.width, 30);
                assert_eq!(box_el.height, 40);
            }
            other => panic!("unexpected element {other:?}"),
        }
    }

    #[test]
    fn parse_xz_outside_label_ignored() {
        let mut parser = Parser::new();
        // ^XZ without ^XA should be silently ignored
        let labels = parser
            .parse(b"^XZ^XA^FDTest^FS^XZ")
            .expect("should ignore bare ^XZ");
        assert_eq!(labels.len(), 1);
    }

    #[test]
    fn parse_label_aborted_by_jo() {
        let mut parser = Parser::new();
        // ~JO inside label aborts it
        let labels = parser
            .parse(b"^XA^FDHELLO^FS~JO^XZ")
            .expect("~JO should abort label");
        assert!(labels.is_empty());
    }

    #[test]
    fn parse_label_with_label_home() {
        let mut parser = Parser::new();
        let labels = parser
            .parse(b"^XA^LH10,20^FDHELLO^FS^XZ")
            .expect("should parse label home");
        assert_eq!(labels.len(), 1);
        assert_eq!(
            labels[0].label_home,
            Some(crate::elements::Point { x: 10, y: 20 })
        );
    }

    #[test]
    fn parse_label_with_print_width() {
        let mut parser = Parser::new();
        let labels = parser
            .parse(b"^XA^PW812^FDHELLO^FS^XZ")
            .expect("should parse print width");
        assert_eq!(labels.len(), 1);
        assert_eq!(labels[0].print_width, Some(812));
    }

    #[test]
    fn parse_label_with_label_length() {
        let mut parser = Parser::new();
        let labels = parser
            .parse(b"^XA^LL1218^FDHELLO^FS^XZ")
            .expect("should parse label length");
        assert_eq!(labels.len(), 1);
        assert_eq!(labels[0].label_length, Some(1218));
    }

    #[test]
    fn parse_multiple_labels() {
        let mut parser = Parser::new();
        let labels = parser
            .parse(b"^XA^FDFirst^FS^XZ^XA^FDSecond^FS^XZ")
            .expect("should parse two labels");
        assert_eq!(labels.len(), 2);
    }

    #[test]
    fn parser_error_display() {
        let err = ParserError::Unimplemented;
        assert!(err.to_string().contains("not yet implemented"));

        let err = ParserError::InvalidCommand("^ZZ".to_string());
        assert!(err.to_string().contains("^ZZ"));

        let err = ParserError::UnexpectedCommand("^FD".to_string());
        assert!(err.to_string().contains("^FD"));
    }

    #[test]
    fn raw_command_handler_empty() {
        let handler = RawCommandHandler;
        let mut state = crate::PrinterState::default();
        let output = handler.parse("", &mut state).unwrap();
        assert!(output.elements.is_empty());
    }

    #[test]
    fn raw_command_handler_non_empty() {
        let handler = RawCommandHandler;
        let mut state = crate::PrinterState::default();
        let output = handler.parse("^MMT", &mut state).unwrap();
        assert_eq!(output.elements.len(), 1);
        match &output.elements[0] {
            ElementKind::RawCommand(cmd) => assert_eq!(cmd, "^MMT"),
            _ => panic!("expected RawCommand"),
        }
    }

    #[test]
    fn apply_pending_skips_xa_xz() {
        let mut parser = Parser::new();
        let elements = parser
            .apply_pending("^XA".to_string())
            .expect("^XA in pending should be skipped");
        assert!(elements.is_empty());

        let elements = parser
            .apply_pending("^XZ".to_string())
            .expect("^XZ in pending should be skipped");
        assert!(elements.is_empty());
    }

    #[test]
    fn resolve_stored_graphic_various_formats() {
        let mut parser = Parser::new();
        parser.printer_state.stored_graphics.insert(
            "LOGO.GRF".to_string(),
            StoredGraphic {
                data: vec![0xAA],
                total_bytes: 1,
                row_bytes: 1,
            },
        );

        // Direct match
        assert!(parser.resolve_stored_graphic("LOGO.GRF").is_some());
        // Case-insensitive via uppercase
        assert!(parser.resolve_stored_graphic("logo.grf").is_some());
        // With .GRF extension added
        assert!(parser.resolve_stored_graphic("LOGO").is_some());
        // Empty string
        assert!(parser.resolve_stored_graphic("").is_none());
        // Whitespace only
        assert!(parser.resolve_stored_graphic("   ").is_none());
    }

    #[test]
    fn resolve_stored_graphic_with_colon_prefix() {
        let mut parser = Parser::new();
        parser.printer_state.stored_graphics.insert(
            "TEST.GRF".to_string(),
            StoredGraphic {
                data: vec![0xBB],
                total_bytes: 1,
                row_bytes: 1,
            },
        );

        // With colon prefix stripped
        assert!(parser.resolve_stored_graphic(":TEST.GRF").is_some());
    }

    #[test]
    fn resolve_stored_graphic_zero_row_bytes() {
        let mut parser = Parser::new();
        parser.printer_state.stored_graphics.insert(
            "ZERO.GRF".to_string(),
            StoredGraphic {
                data: vec![0xCC],
                total_bytes: 1,
                row_bytes: 0,
            },
        );

        let image = parser.resolve_stored_graphic("ZERO.GRF").unwrap();
        assert_eq!(image.width, 0);
        assert_eq!(image.height, 0);
    }

    #[test]
    fn apply_pending_handles_stored_graphic_reference() {
        let mut parser = Parser::new();
        parser.printer_state.current_origin = Some(Point { x: 5, y: 6 });
        parser.printer_state.stored_graphics.insert(
            "LOGO.GRF".to_string(),
            StoredGraphic {
                data: vec![0xAA, 0xBB],
                total_bytes: 2,
                row_bytes: 1,
            },
        );

        let elements = parser
            .apply_pending("LOGO.GRF".to_string())
            .expect("stored reference should produce image");

        assert_eq!(elements.len(), 1);
        match &elements[0].kind {
            ElementKind::Image(image) => {
                assert_eq!(image.origin, Some(Point { x: 5, y: 6 }));
                assert_eq!(image.width, 8);
                assert_eq!(image.height, 2);
                assert_eq!(image.payload, vec![0xAA, 0xBB]);
            }
            other => panic!("unexpected element {other:?}"),
        }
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
