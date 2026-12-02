//! Test utilities and DSL for ZPL testing
//!
//! This module provides a Domain-Specific Language (DSL) for writing
//! clean, readable tests following DRY, KISS, and SOLID principles.
//!
//! # Examples
//!
//! ```rust
//! use rust_zpl::test_utils::zpl_test;
//!
//! #[test]
//! fn test_simple_text() {
//!     zpl_test()
//!         .at(50, 50)
//!         .text("Hello World")
//!         .assert_parses_ok()
//!         .assert_element_count(1)
//!         .assert_has_text("Hello World");
//! }
//! ```

use crate::{
    elements::{ElementKind, Point},
    parser::{LabelInfo, Parser},
    PrinterState,
};

/// Builder for constructing ZPL test cases
pub struct ZplTestBuilder {
    commands: Vec<String>,
    position: Option<Point>,
    use_ft: bool, // Use ^FT instead of ^FO
}

impl ZplTestBuilder {
    /// Create a new ZPL test builder
    pub fn new() -> Self {
        Self {
            commands: Vec::new(),
            position: None,
            use_ft: false,
        }
    }

    /// Set position using ^FO (Field Origin - from top)
    pub fn at(mut self, x: i32, y: i32) -> Self {
        self.position = Some(Point { x, y });
        self.use_ft = false;
        self
    }

    /// Set position using ^FT (Field Typeset - from bottom)
    pub fn at_from_bottom(mut self, x: i32, y: i32) -> Self {
        self.position = Some(Point { x, y });
        self.use_ft = true;
        self
    }

    /// Add text element
    pub fn text(mut self, content: &str) -> Self {
        if let Some(pos) = self.position {
            let cmd = if self.use_ft { "^FT" } else { "^FO" };
            self.commands
                .push(format!("{}{},{}", cmd, pos.x, pos.y));
        }
        self.commands.push(format!("^FD{}^FS", content));
        self
    }

    /// Add Code128 barcode
    pub fn barcode_code128(mut self, data: &str) -> Code128Builder {
        if let Some(pos) = self.position {
            self.commands.push(format!("^FO{},{}", pos.x, pos.y));
        }
        Code128Builder {
            parent: self,
            data: data.to_string(),
            height: 100,
            mode: "N".to_string(),
            print_interpretation: true,
        }
    }

    /// Add QR code
    pub fn qr_code(mut self, data: &str) -> QRBuilder {
        if let Some(pos) = self.position {
            self.commands.push(format!("^FO{},{}", pos.x, pos.y));
        }
        QRBuilder {
            parent: self,
            data: data.to_string(),
            model: 2,
            magnification: 3,
        }
    }

    /// Add graphic box
    pub fn graphic_box(mut self, width: u32, height: u32, thickness: u32) -> Self {
        if let Some(pos) = self.position {
            self.commands.push(format!("^FO{},{}", pos.x, pos.y));
        }
        self.commands
            .push(format!("^GB{},{},{}^FS", width, height, thickness));
        self
    }

    /// Add raw ZPL command
    pub fn raw_command(mut self, command: &str) -> Self {
        self.commands.push(command.to_string());
        self
    }

    /// Set font
    pub fn font(mut self, font_id: &str, height: u32) -> Self {
        self.commands.push(format!("^A{},{}", font_id, height));
        self
    }

    /// Set custom font
    pub fn custom_font(mut self, name: &str, height: u32) -> Self {
        self.commands.push(format!("^A@N,{},0,{}", height, name));
        self
    }

    /// Download graphics
    pub fn download_graphics(mut self, name: &str, width: u32, bytes_per_row: u32, data: &str) -> Self {
        self.commands.push(format!(
            "~DG{}:{}:{},{}",
            "R", // Storage location
            name,
            width * bytes_per_row,
            data
        ));
        self
    }

    /// Recall graphics
    pub fn recall_graphics(mut self, name: &str) -> Self {
        self.commands.push(format!("^XG{}:{},,", "R", name));
        self
    }

    /// Build ZPL string and parse it
    pub fn build_zpl(self) -> String {
        format!("^XA{}^XZ", self.commands.join(""))
    }

    /// Parse and return assertion builder
    pub fn assert_parses_ok(self) -> ParsedZplAssertion {
        let zpl = self.build_zpl();
        let mut parser = Parser::new();
        let labels = parser
            .parse(zpl.as_bytes())
            .expect("ZPL parsing should succeed");

        ParsedZplAssertion { labels, zpl }
    }

    /// Parse and expect error
    pub fn assert_parse_error(self) -> String {
        let zpl = self.build_zpl();
        let mut parser = Parser::new();
        let result = parser.parse(zpl.as_bytes());

        assert!(result.is_err(), "Expected parse error, but parsing succeeded");
        result.unwrap_err().to_string()
    }
}

/// Builder for Code128 barcodes
pub struct Code128Builder {
    parent: ZplTestBuilder,
    data: String,
    height: u32,
    mode: String,
    print_interpretation: bool,
}

impl Code128Builder {
    pub fn height(mut self, height: u32) -> Self {
        self.height = height;
        self
    }

    pub fn mode(mut self, mode: &str) -> Self {
        self.mode = mode.to_string();
        self
    }

    pub fn print_interpretation(mut self, enabled: bool) -> Self {
        self.print_interpretation = enabled;
        self
    }

    pub fn build(mut self) -> ZplTestBuilder {
        let interpretation = if self.print_interpretation { "Y" } else { "N" };
        self.parent.commands.push(format!(
            "^BCN,{},{},N,N,{}",
            self.height, interpretation, self.mode
        ));
        self.parent
            .commands
            .push(format!("^FD{}^FS", self.data));
        self.parent
    }

    pub fn assert_parses_ok(self) -> ParsedZplAssertion {
        self.build().assert_parses_ok()
    }
}

/// Builder for QR codes
pub struct QRBuilder {
    parent: ZplTestBuilder,
    data: String,
    model: u8,
    magnification: u8,
}

impl QRBuilder {
    pub fn model(mut self, model: u8) -> Self {
        self.model = model;
        self
    }

    pub fn magnification(mut self, mag: u8) -> Self {
        self.magnification = mag;
        self
    }

    pub fn build(mut self) -> ZplTestBuilder {
        self.parent.commands.push(format!(
            "^BQN,{},{}",
            self.model, self.magnification
        ));
        self.parent
            .commands
            .push(format!("^FD{}^FS", self.data));
        self.parent
    }

    pub fn assert_parses_ok(self) -> ParsedZplAssertion {
        self.build().assert_parses_ok()
    }
}

/// Assertion builder for parsed ZPL
pub struct ParsedZplAssertion {
    labels: Vec<LabelInfo>,
    zpl: String,
}

impl ParsedZplAssertion {
    /// Assert number of labels
    pub fn assert_label_count(self, count: usize) -> Self {
        assert_eq!(
            self.labels.len(),
            count,
            "Expected {} labels, got {}",
            count,
            self.labels.len()
        );
        self
    }

    /// Assert number of elements in first label
    pub fn assert_element_count(self, count: usize) -> Self {
        let actual = self.labels[0].elements.len();
        assert_eq!(
            actual, count,
            "Expected {} elements, got {}",
            count, actual
        );
        self
    }

    /// Assert element at index has specific type
    pub fn assert_element_type_at(self, index: usize, check: fn(&ElementKind) -> bool) -> Self {
        let element = &self.labels[0].elements[index];
        assert!(
            check(&element.kind),
            "Element at index {} has unexpected type: {:?}",
            index, element.kind
        );
        self
    }

    /// Assert label contains text
    pub fn assert_has_text(self, text: &str) -> Self {
        let found = self.labels[0].elements.iter().any(|elem| {
            if let ElementKind::Text(t) = &elem.kind {
                t.text == text
            } else {
                false
            }
        });

        assert!(found, "Text '{}' not found in label", text);
        self
    }

    /// Assert label contains barcode
    pub fn assert_has_barcode(self) -> Self {
        let found = self.labels[0]
            .elements
            .iter()
            .any(|elem| matches!(elem.kind, ElementKind::Barcode(_)));

        assert!(found, "No barcode found in label");
        self
    }

    /// Assert graphics stored
    pub fn assert_graphics_stored(self, name: &str) -> Self {
        assert!(
            self.labels[0].stored_graphics.contains_key(name),
            "Graphics '{}' not stored",
            name
        );
        self
    }

    /// Assert font stored
    pub fn assert_font_stored(self, name: &str) -> Self {
        assert!(
            self.labels[0].stored_fonts.contains_key(name),
            "Font '{}' not stored",
            name
        );
        self
    }

    /// Get first label for further inspection
    pub fn get_label(&self) -> &LabelInfo {
        &self.labels[0]
    }

    /// Get all labels
    pub fn get_labels(&self) -> &[LabelInfo] {
        &self.labels
    }
}

impl Default for ZplTestBuilder {
    fn default() -> Self {
        Self::new()
    }
}

/// Entry point for ZPL test DSL
pub fn zpl_test() -> ZplTestBuilder {
    ZplTestBuilder::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dsl_simple_text() {
        zpl_test()
            .at(50, 50)
            .text("Hello World")
            .assert_parses_ok()
            .assert_element_count(1)
            .assert_has_text("Hello World");
    }

    #[test]
    fn test_dsl_code128_barcode() {
        zpl_test()
            .at(100, 200)
            .barcode_code128("123456")
            .height(150)
            .mode("A")
            .assert_parses_ok()
            .assert_element_count(1)
            .assert_has_barcode();
    }

    #[test]
    fn test_dsl_qr_code() {
        zpl_test()
            .at(50, 50)
            .qr_code("https://example.com")
            .model(2)
            .magnification(5)
            .assert_parses_ok()
            .assert_element_count(1);
    }

    #[test]
    fn test_dsl_graphic_box() {
        zpl_test()
            .at(10, 10)
            .graphic_box(100, 50, 3)
            .assert_parses_ok()
            .assert_element_count(1);
    }

    #[test]
    fn test_dsl_field_typeset() {
        zpl_test()
            .at_from_bottom(50, 100)
            .text("Bottom Text")
            .assert_parses_ok()
            .assert_has_text("Bottom Text");
    }

    #[test]
    fn test_dsl_multiple_elements() {
        zpl_test()
            .at(50, 50)
            .text("Line 1")
            .at(50, 100)
            .text("Line 2")
            .at(50, 150)
            .graphic_box(200, 3, 1)
            .assert_parses_ok()
            .assert_element_count(3);
    }

    #[test]
    fn test_dsl_custom_font() {
        zpl_test()
            .custom_font("MYFONT.TTF", 24)
            .at(50, 50)
            .text("Custom Font Text")
            .assert_parses_ok()
            .assert_has_text("Custom Font Text");
    }

    #[test]
    fn test_dsl_parse_error() {
        let error = zpl_test()
            .raw_command("^INVALID_COMMAND_XYZ")
            .assert_parse_error();

        assert!(!error.is_empty());
    }
}
