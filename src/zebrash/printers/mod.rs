//! Printer state scaffolding mirroring Go's `internal/printers` package.
//!
//! The virtual printer captures persistent label defaults (print width, fonts,
//! downloaded graphics) and current field state during parsing.

use std::collections::HashMap;

use crate::zebrash::elements::{
    BarcodeDimensions, BarcodeSymbology, FieldAlignment, FieldOrientation, FontInfo, FontRef,
    MediaTracking, MediaType, Point, PrintOrientation, ReversePrint,
};

/// Aggregated printer state carried across command handlers.
#[derive(Debug, Clone)]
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
    pub stored_graphics: HashMap<String, Vec<u8>>,
    pub default_barcode_dimensions: BarcodeDimensions,
    pub character_encoding: Option<u32>,
    pub label_reverse: bool,

    // Media and orientation settings (^PO, ^MT, ^MN)
    pub print_orientation: Option<PrintOrientation>,
    pub media_type: Option<MediaType>,
    pub media_tracking: Option<MediaTracking>,

    // Field-level state (persists until ^FS) -------------------------------
    pub current_origin: Option<Point>,
    pub current_font: Option<FontRef>,
    pub field_orientation: Option<FieldOrientation>,
    pub field_reverse_print: bool,
    pub field_justification: Option<u8>,
    pub next_element_alignment: Option<FieldAlignment>,
    pub next_font: Option<FontInfo>,
    pub next_hex_escape_char: Option<u8>,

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
    pub barcode_orientation: Option<String>,
    pub barcode_print_interpretation: Option<bool>,
    pub barcode_print_above: Option<bool>,
    pub barcode_mode: Option<String>,

    /// Position for the next field element (maps to Go's `NextElementPosition`).
    pub next_element_position: Point,
}

impl Default for PrinterState {
    fn default() -> Self {
        Self {
            print_width: None,
            label_length: None,
            label_home: Point::default(),
            print_mode: None,
            next_download_format_name: None,
            default_font: FontInfo::default(),
            default_orientation: FieldOrientation::default(),
            default_alignment: FieldAlignment::default(),
            stored_graphics: HashMap::new(),
            default_barcode_dimensions: BarcodeDimensions::default(),
            character_encoding: None,
            label_reverse: false,
            print_orientation: None,
            media_type: None,
            media_tracking: None,
            current_origin: None,
            current_font: None,
            field_orientation: None,
            field_reverse_print: false,
            field_justification: None,
            next_element_alignment: None,
            next_font: None,
            next_hex_escape_char: None,
            pending_field_data: None,
            field_block_width: None,
            field_block_max_lines: None,
            field_block_line_spacing: None,
            field_block_alignment: None,
            field_block_hang_indent: None,
            pending_barcode_type: None,
            barcode_height: None,
            barcode_orientation: None,
            barcode_print_interpretation: None,
            barcode_print_above: None,
            barcode_mode: None,
            next_element_position: Point::default(),
        }
    }
}

impl PrinterState {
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
        self.pending_field_data = None;
        self.field_block_width = None;
        self.field_block_max_lines = None;
        self.field_block_line_spacing = None;
        self.field_block_alignment = None;
        self.field_block_hang_indent = None;
        self.pending_barcode_type = None;
        self.barcode_height = None;
        self.barcode_orientation = None;
        self.barcode_print_interpretation = None;
        self.barcode_print_above = None;
        self.barcode_mode = None;
        self.next_element_position = Point::default();
    }

    /// Prepare for the start of a new label.
    pub fn reset_for_new_label(&mut self) {
        self.next_download_format_name = None;
        self.reset_field_state();
    }

    pub fn reset_preserving_graphics(&mut self) {
        let stored = std::mem::take(&mut self.stored_graphics);
        self.reset();
        self.stored_graphics = stored;
    }
}
