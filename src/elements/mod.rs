//! Shared label and element structures used by the parser and drawer.
//!
//! Only high-level shapes are defined for now; concrete fields will be filled in
//! as individual ZPL commands are migrated.

use std::collections::HashMap;

// Re-export submodules
mod field_alignment;
mod field_block;
mod field_orientation;
mod font;
mod graphic_box;
mod graphic_symbol;
mod label_position;
mod line_color;
mod media_tracking;
mod media_type;
mod print_orientation;
mod reverse_print;
mod text_alignment;
mod text_field;

pub use field_alignment::FieldAlignment;
pub use field_block::FieldBlock;
pub use field_orientation::FieldOrientation;
pub use font::FontInfo;
pub use graphic_box::GraphicBox;
pub use graphic_symbol::GraphicSymbol;
pub use label_position::LabelPosition;
pub use line_color::LineColor;
pub use media_tracking::MediaTracking;
pub use media_type::MediaType;
pub use print_orientation::PrintOrientation;
pub use reverse_print::ReversePrint;
pub use text_alignment::TextAlignment;
pub use text_field::TextField;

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
    /// Stored fonts from ~DUR commands (font_name -> font_data)
    pub stored_fonts: HashMap<String, Vec<u8>>,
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

/// Text element that can contain multiple lines.
/// In ZPL, the ampersand (&) character is used as a line break.
/// Example: "Line 1&Line 2" renders as two lines.
#[derive(Debug, Clone, Default)]
pub struct TextElement {
    pub text: String,
    pub font: Option<FontRef>,
    pub origin: Option<Point>,
    pub orientation: Option<Orientation>,
    pub reverse_print: bool,
    pub field_block: Option<FieldBlock>,
    /// Whether Y coordinate is measured from bottom of label (true for ^FT, false for ^FO)
    pub from_bottom: bool,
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
    /// Barcode height in dots (from ^BC second parameter)
    pub height: Option<u32>,
    /// Module width (from ^BY or barcode command)
    pub module_width: Option<u32>,
    /// Ratio between wide and narrow bars/spaces (from ^BY second parameter)
    pub wide_to_narrow_ratio: Option<f64>,
    /// Barcode mode (N, U, A, D for Code128)
    pub mode: Option<String>,
    /// Orientation (N, R, I, B)
    pub orientation: Option<String>,
    /// Print interpretation line
    pub print_interpretation: Option<bool>,
    /// Print interpretation line above barcode
    pub print_above: Option<bool>,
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
    /// Horizontal magnification (1-10, default 1)
    pub magnification_x: u32,
    /// Vertical magnification (1-10, default 1)
    pub magnification_y: u32,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Orientation {
    #[default]
    Normal,
    Rotated90,
    Rotated180,
    Rotated270,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FontRef {
    pub family: Option<String>,
    pub height: Option<u32>,
    pub width: Option<u32>,
}

/// Default barcode geometry values carried across parser state.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BarcodeDimensions {
    pub module_width: u32,
    pub height: u32,
    pub width_ratio: f64,
}

impl Default for BarcodeDimensions {
    fn default() -> Self {
        Self {
            module_width: 2,
            height: 10,
            width_ratio: 3.0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BarcodeSymbology {
    Code128,
    Code39,
    Codabar,
    Ean13,
    Ean8,
    UpcA,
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_element_new() {
        let element = Element::new(ElementId(42), ElementKind::RawCommand("TEST".to_string()));
        assert_eq!(element.id, ElementId(42));
        assert!(matches!(element.kind, ElementKind::RawCommand(_)));
    }

    #[test]
    fn test_element_id_equality() {
        let id1 = ElementId(1);
        let id2 = ElementId(1);
        let id3 = ElementId(2);

        assert_eq!(id1, id2);
        assert_ne!(id1, id3);
    }

    #[test]
    fn test_element_id_hash() {
        use std::collections::HashSet;
        let mut set = HashSet::new();
        set.insert(ElementId(1));
        set.insert(ElementId(2));
        set.insert(ElementId(1)); // Duplicate

        assert_eq!(set.len(), 2);
    }

    #[test]
    fn test_point_default() {
        let point = Point::default();
        assert_eq!(point.x, 0);
        assert_eq!(point.y, 0);
    }

    #[test]
    fn test_point_equality() {
        let p1 = Point { x: 10, y: 20 };
        let p2 = Point { x: 10, y: 20 };
        let p3 = Point { x: 10, y: 21 };

        assert_eq!(p1, p2);
        assert_ne!(p1, p3);
    }

    #[test]
    fn test_orientation_default() {
        let orientation = Orientation::default();
        assert_eq!(orientation, Orientation::Normal);
    }

    #[test]
    fn test_font_ref_default() {
        let font_ref = FontRef::default();
        assert_eq!(font_ref.family, None);
        assert_eq!(font_ref.height, None);
        assert_eq!(font_ref.width, None);
    }

    #[test]
    fn test_barcode_dimensions_default() {
        let dims = BarcodeDimensions::default();
        assert_eq!(dims.module_width, 2);
        assert_eq!(dims.height, 10);
        assert_eq!(dims.width_ratio, 3.0);
    }

    #[test]
    fn test_barcode_symbology_default() {
        let symbology = BarcodeSymbology::default();
        assert!(matches!(symbology, BarcodeSymbology::Other(_)));
    }

    #[test]
    fn test_element_kind_default() {
        let kind = ElementKind::default();
        assert!(matches!(kind, ElementKind::RawCommand(_)));
    }

    #[test]
    fn test_label_info_default() {
        let label = LabelInfo::default();
        assert_eq!(label.download_format_name, None);
        assert_eq!(label.print_width, None);
        assert_eq!(label.label_length, None);
        assert_eq!(label.print_mode, None);
        assert_eq!(label.label_home, None);
        assert!(label.elements.is_empty());
        assert!(label.metadata.is_empty());
        assert!(label.stored_fonts.is_empty());
    }

    #[test]
    fn test_text_element_default() {
        let text_elem = TextElement::default();
        assert_eq!(text_elem.text, "");
        assert_eq!(text_elem.font, None);
        assert_eq!(text_elem.origin, None);
        assert_eq!(text_elem.orientation, None);
        assert_eq!(text_elem.reverse_print, false);
        assert_eq!(text_elem.field_block, None);
        assert_eq!(text_elem.from_bottom, false);
    }

    #[test]
    fn test_graphic_box_element_default() {
        let box_elem = GraphicBoxElement::default();
        assert_eq!(box_elem.origin, None);
        assert_eq!(box_elem.width, 0);
        assert_eq!(box_elem.height, 0);
        assert_eq!(box_elem.border_thickness, 0);
        assert_eq!(box_elem.line_color, None);
        assert_eq!(box_elem.corner_rounding, 0);
        assert_eq!(box_elem.reverse_print, false);
    }

    #[test]
    fn test_barcode_element_default() {
        let barcode = BarcodeElement::default();
        assert!(matches!(barcode.symbology, BarcodeSymbology::Other(_)));
        assert!(barcode.data.is_empty());
        assert_eq!(barcode.origin, None);
        assert_eq!(barcode.height, None);
        assert_eq!(barcode.module_width, None);
    }

    #[test]
    fn test_image_element_default() {
        let image_elem = ImageElement::default();
        assert_eq!(image_elem.origin, None);
        assert_eq!(image_elem.width, 0);
        assert_eq!(image_elem.height, 0);
        assert!(image_elem.payload.is_empty());
        assert_eq!(image_elem.magnification_x, 0);
        assert_eq!(image_elem.magnification_y, 0);
    }

    #[test]
    fn test_element_kind_variants() {
        let text = ElementKind::Text(TextElement::default());
        assert!(matches!(text, ElementKind::Text(_)));

        let barcode = ElementKind::Barcode(BarcodeElement::default());
        assert!(matches!(barcode, ElementKind::Barcode(_)));

        let image = ElementKind::Image(ImageElement::default());
        assert!(matches!(image, ElementKind::Image(_)));

        let raw = ElementKind::RawCommand("test".to_string());
        assert!(matches!(raw, ElementKind::RawCommand(_)));
    }
}
