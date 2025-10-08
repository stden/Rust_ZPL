//! Shared label and element structures used by the parser and drawer.
//!
//! Only high-level shapes are defined for now; concrete fields will be filled in
//! as individual ZPL commands are migrated.

use std::collections::HashMap;

/// Unique identifier for an element in a label.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ElementId(pub u32);

/// Structured information returned by the parser and consumed by drawers.
#[derive(Debug, Clone, Default)]
pub struct LabelInfo {
    pub download_format_name: Option<String>,
    pub print_width: Option<u32>,
    pub label_length: Option<u32>,
    pub print_mode: Option<String>,
    pub label_home: Option<Point>,
    pub elements: Vec<Element>,
    /// Command-level metadata (font defaults, field block options, etc.).
    pub metadata: HashMap<String, String>,
}

/// Lightweight wrapper for any parsed element.
#[derive(Debug, Clone)]
pub struct Element {
    pub id: ElementId,
    pub kind: ElementKind,
}

impl Element {
    pub fn new(id: ElementId, kind: ElementKind) -> Self {
        Self { id, kind }
    }
}

/// High-level classification for ZPL elements.
#[derive(Debug, Clone)]
pub enum ElementKind {
    Text(TextElement),
    GraphicBox(GraphicBoxElement),
    GraphicCircle(GraphicCircleElement),
    GraphicDiagonalLine(GraphicDiagonalLineElement),
    Barcode(BarcodeElement),
    Maxicode(MaxicodeElement),
    Image(ImageElement),
    RawCommand(String),
}

impl Default for ElementKind {
    fn default() -> Self {
        ElementKind::RawCommand(String::new())
    }
}

/// Placeholder for text element attributes (from ^FD, ^A, etc.).
#[derive(Debug, Clone, Default)]
pub struct TextElement {
    pub text: String,
    pub font: Option<FontRef>,
    pub origin: Option<Point>,
    pub orientation: Option<Orientation>,
    pub reverse_print: bool,
}

/// Placeholder for graphic box attributes.
#[derive(Debug, Clone, Default)]
pub struct GraphicBoxElement {
    pub origin: Option<Point>,
    pub width: u32,
    pub height: u32,
    pub border_thickness: u32,
    pub line_color: Option<LineColor>,
    pub corner_rounding: u8,
    pub reverse_print: bool,
}

#[derive(Debug, Clone, Default)]
pub struct GraphicCircleElement {
    pub origin: Option<Point>,
    pub diameter: u32,
    pub border_thickness: u32,
    pub line_color: Option<LineColor>,
    pub reverse_print: bool,
}

#[derive(Debug, Clone, Default)]
pub struct GraphicDiagonalLineElement {
    pub origin: Option<Point>,
    pub width: u32,
    pub height: u32,
    pub border_thickness: u32,
    pub line_color: Option<LineColor>,
    pub top_to_bottom: bool,
    pub reverse_print: bool,
}

#[derive(Debug, Clone, Default)]
pub struct BarcodeElement {
    pub symbology: BarcodeSymbology,
    pub data: Vec<u8>,
    pub origin: Option<Point>,
}

#[derive(Debug, Clone, Default)]
pub struct MaxicodeElement {
    pub data: Vec<u8>,
}

#[derive(Debug, Clone, Default)]
pub struct ImageElement {
    pub origin: Option<Point>,
    pub width: u32,
    pub height: u32,
    /// Raw image bytes or reference to stored graphics.
    pub payload: Vec<u8>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, Copy, Default)]
pub enum Orientation {
    #[default]
    Normal,
    Rotated90,
    Rotated180,
    Rotated270,
}

#[derive(Debug, Clone, Default)]
pub struct FontRef {
    pub family: Option<String>,
    pub height: Option<u32>,
    pub width: Option<u32>,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct LineColor(pub u8, pub u8, pub u8);

#[derive(Debug, Clone)]
pub enum BarcodeSymbology {
    Code128,
    Code39,
    Interleaved2of5,
    Pdf417,
    QR,
    Aztec,
    Datamatrix,
    Maxicode,
    Other(String),
}

impl Default for BarcodeSymbology {
    fn default() -> Self {
        BarcodeSymbology::Other(String::new())
    }
}
