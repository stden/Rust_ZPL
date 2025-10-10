//! Printer state scaffolding mirroring Go's `internal/printers` package.
//!
//! The virtual printer captures persistent label defaults (print width, fonts,
//! downloaded graphics) and current field state during parsing.

use std::collections::HashMap;

use crate::zebrash::elements::{BarcodeSymbology, FontRef, Orientation, Point};

#[derive(Debug, Clone, Default)]
pub struct StoredGraphic {
    pub data: Vec<u8>,
    pub total_bytes: usize,
    pub row_bytes: usize,
}

pub const STORED_GRAPHICS_DEFAULT_PATH: &str = "R:UNKNOWN.GRF";

#[derive(Debug, Default, Clone)]
pub struct PrinterState {
    // Label-level state
    pub print_width: Option<u32>,
    pub label_length: Option<u32>,
    pub label_home: Point,
    pub print_mode: Option<String>,
    pub next_download_format_name: Option<String>,
    pub default_font: Option<FontRef>,
    pub stored_graphics: HashMap<String, StoredGraphic>,
    pub character_encoding: Option<u32>,

    // Field-level state (persists across commands until reset)
    pub current_origin: Option<Point>,
    pub current_font: Option<FontRef>,
    pub field_orientation: Option<Orientation>,
    pub field_reverse_print: bool,
    pub field_justification: Option<u8>,

    // Pending field data (consumed by ^FS)
    pub pending_field_data: Option<String>,

    // Field block parameters (^FB)
    pub field_block_width: Option<u32>,
    pub field_block_max_lines: Option<u32>,
    pub field_block_line_spacing: Option<i32>,
    pub field_block_alignment: Option<String>,
    pub field_block_hang_indent: Option<u32>,

    // Barcode state (configured by ^BC, ^BQ, etc., consumed by ^FD)
    pub pending_barcode_type: Option<BarcodeSymbology>,
    pub barcode_height: Option<u32>,
    pub barcode_orientation: Option<String>,
    pub barcode_print_interpretation: Option<bool>,
    pub barcode_print_above: Option<bool>,
    pub barcode_mode: Option<String>,
}

impl PrinterState {
    pub fn reset(&mut self) {
        // Reset label-level state
        self.print_width = None;
        self.label_length = None;
        self.print_mode = None;
        self.next_download_format_name = None;
        self.default_font = None;
        // Stored graphics persist across labels (similar to printer memory).
        self.character_encoding = None;

        // Reset field-level state
        self.current_origin = None;
        self.current_font = None;
        self.field_orientation = None;
        self.field_reverse_print = false;
        self.field_justification = None;

        // Clear pending data
        self.pending_field_data = None;

        // Reset field block
        self.field_block_width = None;
        self.field_block_max_lines = None;
        self.field_block_line_spacing = None;
        self.field_block_alignment = None;
        self.field_block_hang_indent = None;

        // Reset barcode state
        self.pending_barcode_type = None;
        self.barcode_height = None;
        self.barcode_orientation = None;
        self.barcode_print_interpretation = None;
        self.barcode_print_above = None;
        self.barcode_mode = None;

        // Label home defaults to 0,0 per Zebra spec
        self.label_home = Point { x: 0, y: 0 };
    }
}
