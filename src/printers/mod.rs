//! Printer state scaffolding mirroring Go's `internal/printers` package.
//!
//! The virtual printer captures persistent label defaults (print width, fonts,
//! downloaded graphics) and current field state during parsing.

use std::collections::HashMap;

use crate::elements::{
    BarcodeDimensions, BarcodeSymbology, FieldAlignment, FieldOrientation, FontInfo, FontRef,
    GraphicSymbol, MediaTracking, MediaType, Point, PrintOrientation, ReversePrint,
};

/// Stored graphic data from ~DG commands
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StoredGraphic {
    pub data: Vec<u8>,
    pub total_bytes: usize,
    pub row_bytes: usize,
}

/// Stored font data from ~DUR commands
#[derive(Debug, Clone, PartialEq)]
pub struct StoredFont {
    pub data: Vec<u8>,
    pub font_name: String,
}

/// Default path for stored graphics
pub const STORED_GRAPHICS_DEFAULT_PATH: &str = "R:UNKNOWN.GRF";

/// Aggregated printer state carried across command handlers.
#[derive(Debug, Clone, Default)]
pub struct PrinterState {
    // Label-level state ----------------------------------------------------
    pub print_width: Option<u32>,
    pub label_length: Option<u32>,
    pub label_home: Point,
    pub print_mode: Option<String>,
    pub next_download_format_name: Option<String>,
    pub default_font: FontInfo,
    pub default_orientation: FieldOrientation,
    pub default_alignment: FieldAlignment,
    pub stored_graphics: HashMap<String, StoredGraphic>,
    pub stored_fonts: HashMap<String, StoredFont>,
    pub default_barcode_dimensions: BarcodeDimensions,
    pub character_encoding: Option<u32>,
    pub label_reverse: bool,

    // Media and orientation settings (^PO, ^MT, ^MN)
    pub print_orientation: Option<PrintOrientation>,
    pub media_type: Option<MediaType>,
    pub media_tracking: Option<MediaTracking>,
    pub mark_sensing_distance: Option<u32>,

    // Field-level state (persists until ^FS) -------------------------------
    pub current_origin: Option<Point>,
    pub current_font: Option<FontRef>,
    pub field_orientation: Option<FieldOrientation>,
    pub field_reverse_print: bool,
    pub field_justification: Option<u8>,
    pub next_element_alignment: Option<FieldAlignment>,
    pub next_font: Option<FontInfo>,
    pub next_hex_escape_char: Option<u8>,
    /// Whether Y coordinate is measured from bottom of label (set by ^FT, cleared by ^FO)
    pub origin_from_bottom: bool,
    /// Pending ^GS metadata consumed on ^FS.
    pub pending_graphic_symbol: Option<GraphicSymbol>,

    // Pending field data (consumed by ^FS)
    pub pending_field_data: Option<String>,

    // Field block parameters (^FB)
    pub field_block_width: Option<u32>,
    pub field_block_max_lines: Option<u32>,
    pub field_block_line_spacing: Option<i32>,
    pub field_block_alignment: Option<String>,
    pub field_block_hang_indent: Option<u32>,

    // Barcode state (configured by ^BC, ^BQ, etc.)
    pub pending_barcode_type: Option<BarcodeSymbology>,
    pub barcode_height: Option<u32>,
    pub barcode_module_width: Option<u32>,
    pub barcode_orientation: Option<String>,
    pub barcode_print_interpretation: Option<bool>,
    pub barcode_print_above: Option<bool>,
    pub barcode_mode: Option<String>,

    // Extended barcode parameters (for QR, PDF417, DataMatrix, etc.)
    pub barcode_magnification: Option<u32>,
    pub barcode_error_correction: Option<u32>,
    pub barcode_quality: Option<u32>,
    pub barcode_columns: Option<u32>,
    pub barcode_rows: Option<u32>,
    pub barcode_security_level: Option<u32>,
    pub barcode_truncate: Option<bool>,
    pub barcode_model: Option<u32>,
    pub barcode_mask: Option<u32>,

    /// Position for the next field element (maps to Go's `NextElementPosition`).
    pub next_element_position: Point,
}

impl PrinterState {
    pub fn add_font(&mut self, font_name: &str, data: &[u8]) {
        let font = StoredFont {
            data: data.to_vec(),
            font_name: font_name.to_string(),
        };
        self.stored_fonts.insert(font_name.to_string(), font);
    }

    /// Update default orientation and keep related font metadata in sync.
    pub fn set_default_orientation(&mut self, orientation: FieldOrientation) {
        self.default_orientation = orientation;
        self.default_font.orientation = orientation;
        if let Some(font) = self.next_font.as_mut() {
            font.orientation = orientation;
        }
    }

    /// Return the pending font overrides, falling back to the printer default.
    pub fn get_next_font_or_default(&self) -> FontInfo {
        self.next_font
            .clone()
            .unwrap_or_else(|| self.default_font.clone())
    }

    /// Resolve the next element alignment from overrides or the printer default.
    pub fn get_next_element_alignment_or_default(&self) -> FieldAlignment {
        self.next_element_alignment
            .unwrap_or(self.default_alignment)
    }

    /// Combine field-level and label-level reverse-print flags.
    pub fn get_reverse_print(&self) -> ReversePrint {
        ReversePrint {
            value: self.field_reverse_print || self.label_reverse,
        }
    }

    /// Reset field-level state after emitting an element, mirroring Go's `ResetState`.
    pub fn reset_field_state(&mut self) {
        self.current_origin = None;
        self.current_font = None;
        self.field_orientation = None;
        self.field_reverse_print = false;
        self.field_justification = None;
        self.next_element_alignment = None;
        self.next_font = None;
        self.next_hex_escape_char = None;
        self.origin_from_bottom = false;
        self.pending_field_data = None;
        self.pending_graphic_symbol = None;
        self.field_block_width = None;
        self.field_block_max_lines = None;
        self.field_block_line_spacing = None;
        self.field_block_alignment = None;
        self.field_block_hang_indent = None;
        self.pending_barcode_type = None;
        self.barcode_height = None;
        self.barcode_module_width = None;
        self.barcode_orientation = None;
        self.barcode_print_interpretation = None;
        self.barcode_print_above = None;
        self.barcode_mode = None;
        self.barcode_magnification = None;
        self.barcode_error_correction = None;
        self.barcode_quality = None;
        self.barcode_columns = None;
        self.barcode_rows = None;
        self.barcode_security_level = None;
        self.barcode_truncate = None;
        self.barcode_model = None;
        self.barcode_mask = None;
        self.next_element_position = Point::default();
    }

    /// Prepare for the start of a new label.
    pub fn reset_for_new_label(&mut self) {
        self.next_download_format_name = None;
        self.reset_field_state();
    }

    /// Full reset to default state
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn reset_preserving_graphics(&mut self) {
        let stored = std::mem::take(&mut self.stored_graphics);
        let fonts = std::mem::take(&mut self.stored_fonts);
        let character_encoding = self.character_encoding;
        self.reset();
        self.stored_graphics = stored;
        self.stored_fonts = fonts;
        self.character_encoding = character_encoding;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_font() {
        let mut state = PrinterState::default();
        let font_data = vec![0x00, 0x01, 0x02, 0x03];
        state.add_font("TestFont.ttf", &font_data);

        assert!(state.stored_fonts.contains_key("TestFont.ttf"));
        let stored = state.stored_fonts.get("TestFont.ttf").unwrap();
        assert_eq!(stored.data, font_data);
        assert_eq!(stored.font_name, "TestFont.ttf");
    }

    #[test]
    fn test_set_default_orientation() {
        let mut state = PrinterState::default();

        // Set orientation to Rotate90
        state.set_default_orientation(FieldOrientation::Rotate90);
        assert_eq!(state.default_orientation, FieldOrientation::Rotate90);
        assert_eq!(state.default_font.orientation, FieldOrientation::Rotate90);

        // Set next_font and verify it gets updated too
        state.next_font = Some(FontInfo::default());
        state.set_default_orientation(FieldOrientation::Rotate180);
        assert_eq!(state.default_orientation, FieldOrientation::Rotate180);
        assert_eq!(state.default_font.orientation, FieldOrientation::Rotate180);
        assert_eq!(
            state.next_font.as_ref().unwrap().orientation,
            FieldOrientation::Rotate180
        );
    }

    #[test]
    fn test_get_next_font_or_default_with_override() {
        let mut state = PrinterState::default();
        let custom_font = FontInfo {
            name: "B".to_string(),
            width: 10.0,
            height: 20.0,
            ..Default::default()
        };
        state.next_font = Some(custom_font.clone());

        let result = state.get_next_font_or_default();
        assert_eq!(result.height, 20.0);
        assert_eq!(result.name, "B");
    }

    #[test]
    fn test_get_next_font_or_default_without_override() {
        let mut state = PrinterState::default();
        state.default_font.height = 15.0;
        state.default_font.name = "C".to_string();
        state.next_font = None;

        let result = state.get_next_font_or_default();
        assert_eq!(result.height, 15.0);
        assert_eq!(result.name, "C");
    }

    #[test]
    fn test_get_next_element_alignment_or_default_with_override() {
        let state = PrinterState {
            next_element_alignment: Some(FieldAlignment::Right),
            ..Default::default()
        };

        let result = state.get_next_element_alignment_or_default();
        assert_eq!(result, FieldAlignment::Right);
    }

    #[test]
    fn test_get_next_element_alignment_or_default_without_override() {
        let state = PrinterState {
            default_alignment: FieldAlignment::Auto,
            next_element_alignment: None,
            ..Default::default()
        };

        let result = state.get_next_element_alignment_or_default();
        assert_eq!(result, FieldAlignment::Auto);
    }

    #[test]
    fn test_get_reverse_print_field_only() {
        let state = PrinterState {
            field_reverse_print: true,
            label_reverse: false,
            ..Default::default()
        };

        let result = state.get_reverse_print();
        assert!(result.value);
    }

    #[test]
    fn test_get_reverse_print_label_only() {
        let state = PrinterState {
            field_reverse_print: false,
            label_reverse: true,
            ..Default::default()
        };

        let result = state.get_reverse_print();
        assert!(result.value);
    }

    #[test]
    fn test_get_reverse_print_both() {
        let state = PrinterState {
            field_reverse_print: true,
            label_reverse: true,
            ..Default::default()
        };

        let result = state.get_reverse_print();
        assert!(result.value);
    }

    #[test]
    fn test_get_reverse_print_neither() {
        let state = PrinterState {
            field_reverse_print: false,
            label_reverse: false,
            ..Default::default()
        };

        let result = state.get_reverse_print();
        assert!(!result.value);
    }

    #[test]
    fn test_reset_field_state() {
        let mut state = PrinterState {
            current_origin: Some(Point { x: 100, y: 200 }),
            current_font: Some(FontRef {
                family: Some(String::from("TestFont")),
                height: Some(12),
                width: Some(10),
            }),
            field_orientation: Some(FieldOrientation::Rotate90),
            field_reverse_print: true,
            field_justification: Some(2),
            next_element_alignment: Some(FieldAlignment::Right),
            next_font: Some(FontInfo::default()),
            next_hex_escape_char: Some(b'!'),
            origin_from_bottom: true,
            pending_field_data: Some(String::from("test")),
            field_block_width: Some(300),
            field_block_max_lines: Some(5),
            field_block_line_spacing: Some(10),
            field_block_alignment: Some(String::from("C")),
            field_block_hang_indent: Some(20),
            pending_barcode_type: Some(BarcodeSymbology::Code128),
            barcode_height: Some(50),
            barcode_module_width: Some(2),
            barcode_orientation: Some(String::from("N")),
            barcode_print_interpretation: Some(true),
            barcode_print_above: Some(false),
            barcode_mode: Some(String::from("N")),
            barcode_magnification: Some(3),
            barcode_error_correction: Some(1),
            barcode_quality: Some(200),
            barcode_columns: Some(10),
            barcode_rows: Some(10),
            barcode_security_level: Some(5),
            barcode_truncate: Some(true),
            barcode_model: Some(2),
            barcode_mask: Some(7),
            next_element_position: Point { x: 50, y: 75 },
            ..Default::default()
        };

        // Reset field state
        state.reset_field_state();

        // Verify all field-level states are cleared
        assert!(state.current_origin.is_none());
        assert!(state.current_font.is_none());
        assert!(state.field_orientation.is_none());
        assert!(!state.field_reverse_print);
        assert!(state.field_justification.is_none());
        assert!(state.next_element_alignment.is_none());
        assert!(state.next_font.is_none());
        assert!(state.next_hex_escape_char.is_none());
        assert!(!state.origin_from_bottom);
        assert!(state.pending_field_data.is_none());
        assert!(state.field_block_width.is_none());
        assert!(state.field_block_max_lines.is_none());
        assert!(state.field_block_line_spacing.is_none());
        assert!(state.field_block_alignment.is_none());
        assert!(state.field_block_hang_indent.is_none());
        assert!(state.pending_barcode_type.is_none());
        assert!(state.barcode_height.is_none());
        assert!(state.barcode_module_width.is_none());
        assert!(state.barcode_orientation.is_none());
        assert!(state.barcode_print_interpretation.is_none());
        assert!(state.barcode_print_above.is_none());
        assert!(state.barcode_mode.is_none());
        assert!(state.barcode_magnification.is_none());
        assert!(state.barcode_error_correction.is_none());
        assert!(state.barcode_quality.is_none());
        assert!(state.barcode_columns.is_none());
        assert!(state.barcode_rows.is_none());
        assert!(state.barcode_security_level.is_none());
        assert!(state.barcode_truncate.is_none());
        assert!(state.barcode_model.is_none());
        assert!(state.barcode_mask.is_none());
        assert_eq!(state.next_element_position, Point::default());
    }

    #[test]
    fn test_reset_for_new_label() {
        let mut state = PrinterState {
            next_download_format_name: Some(String::from("FORMAT1")),
            current_origin: Some(Point { x: 100, y: 200 }),
            ..Default::default()
        };

        state.reset_for_new_label();

        assert!(state.next_download_format_name.is_none());
        assert!(state.current_origin.is_none());
    }

    #[test]
    fn test_reset() {
        let mut state = PrinterState {
            print_width: Some(400),
            label_length: Some(600),
            ..Default::default()
        };
        state
            .stored_graphics
            .insert(String::from("test"), StoredGraphic::default());

        state.reset();

        assert!(state.print_width.is_none());
        assert!(state.label_length.is_none());
        assert!(state.stored_graphics.is_empty());
    }

    #[test]
    fn test_reset_preserving_graphics() {
        let mut state = PrinterState {
            print_width: Some(400),
            label_length: Some(600),
            ..Default::default()
        };

        let graphic = StoredGraphic {
            data: vec![0x01, 0x02],
            total_bytes: 2,
            row_bytes: 1,
        };
        state
            .stored_graphics
            .insert(String::from("test_graphic"), graphic.clone());

        let font = StoredFont {
            data: vec![0x03, 0x04],
            font_name: String::from("test_font"),
        };
        state
            .stored_fonts
            .insert(String::from("test_font"), font.clone());

        state.character_encoding = Some(28);

        state.reset_preserving_graphics();

        // Label-level state should be reset
        assert!(state.print_width.is_none());
        assert!(state.label_length.is_none());

        // But graphics and fonts should be preserved
        assert_eq!(state.stored_graphics.len(), 1);
        assert_eq!(state.stored_fonts.len(), 1);
        assert_eq!(state.character_encoding, Some(28));

        let preserved_graphic = state.stored_graphics.get("test_graphic").unwrap();
        assert_eq!(preserved_graphic.data, vec![0x01, 0x02]);

        let preserved_font = state.stored_fonts.get("test_font").unwrap();
        assert_eq!(preserved_font.data, vec![0x03, 0x04]);
    }

    #[test]
    fn test_stored_graphic_default() {
        let graphic = StoredGraphic::default();
        assert!(graphic.data.is_empty());
        assert_eq!(graphic.total_bytes, 0);
        assert_eq!(graphic.row_bytes, 0);
    }

    #[test]
    fn test_stored_graphic_clone() {
        let graphic = StoredGraphic {
            data: vec![0xFF, 0xAA],
            total_bytes: 2,
            row_bytes: 1,
        };
        let cloned = graphic.clone();
        assert_eq!(graphic.data, cloned.data);
        assert_eq!(graphic.total_bytes, cloned.total_bytes);
        assert_eq!(graphic.row_bytes, cloned.row_bytes);
    }

    #[test]
    fn test_stored_font_clone() {
        let font = StoredFont {
            data: vec![0x01, 0x02, 0x03],
            font_name: String::from("MyFont"),
        };
        let cloned = font.clone();
        assert_eq!(font.data, cloned.data);
        assert_eq!(font.font_name, cloned.font_name);
    }

    #[test]
    fn test_printer_state_default() {
        let state = PrinterState::default();
        assert!(state.print_width.is_none());
        assert!(state.label_length.is_none());
        assert_eq!(state.label_home, Point::default());
        assert!(state.stored_graphics.is_empty());
        assert!(state.stored_fonts.is_empty());
    }
}
