//! Zebra bitmap font implementation
//!
//! Implements pixel-accurate bitmap fonts matching Zebra printer specifications.
//! Each font consists of fixed-width character matrices.

use super::font_data;
use std::collections::HashMap;

/// Represents a single Zebra bitmap font
#[derive(Debug, Clone)]
pub struct ZebraFont {
    pub name: &'static str,
    pub char_width: u32,
    pub char_height: u32,
    pub baseline_offset: u32,
    glyphs: HashMap<char, Vec<u8>>,
}

impl ZebraFont {
    /// Create a new bitmap font
    pub fn new(
        name: &'static str,
        char_width: u32,
        char_height: u32,
        baseline_offset: u32,
    ) -> Self {
        Self {
            name,
            char_width,
            char_height,
            baseline_offset,
            glyphs: HashMap::new(),
        }
    }

    /// Add a glyph to the font
    pub fn add_glyph(&mut self, ch: char, bitmap: Vec<u8>) {
        self.glyphs.insert(ch, bitmap);
    }

    /// Get glyph bitmap data for a character
    pub fn get_glyph(&self, ch: char) -> Option<&Vec<u8>> {
        self.glyphs.get(&ch)
    }

    /// Check if font has a glyph for this character
    pub fn has_glyph(&self, ch: char) -> bool {
        self.glyphs.contains_key(&ch)
    }
}

/// Get a Zebra font by name
pub fn get_zebra_font(name: &str) -> Option<ZebraFont> {
    match name {
        "0" => Some(build_font_0()),
        "A" => Some(build_font_a()),
        "B" => Some(build_font_b()),
        _ => None,
    }
}

/// Build Font 0 (9×5 dots, scalable)
/// This is the default font and most commonly used
fn build_font_0() -> ZebraFont {
    let mut font = ZebraFont::new("0", 5, 9, 7);

    // Load all ASCII printable characters from font_data module
    let glyphs = font_data::build_complete_font_0();
    for (ch, bitmap) in glyphs {
        font.add_glyph(ch, bitmap);
    }

    font
}

/// Build Font A (9×5 dots)
/// Standard uppercase font
fn build_font_a() -> ZebraFont {
    // Font A has the same dimensions as Font 0 but is identified separately
    let mut font = ZebraFont::new("A", 5, 9, 7);

    // Copy Font 0's glyphs for now - they have similar characteristics
    let font_0 = build_font_0();
    for (ch, glyph) in font_0.glyphs.iter() {
        font.add_glyph(*ch, glyph.clone());
    }

    font
}

/// Build Font B (11×7 dots)
/// Larger font with better readability
fn build_font_b() -> ZebraFont {
    let mut font = ZebraFont::new("B", 7, 11, 9);

    // Font B is larger (7 width × 11 height)
    // Space
    font.add_glyph(' ', vec![0; 11]);

    // A (0x41)
    font.add_glyph(
        'A',
        vec![
            0b0011100_0,
            0b0100010_0,
            0b0100010_0,
            0b1000001_0,
            0b1000001_0,
            0b1111111_0,
            0b1000001_0,
            0b1000001_0,
            0b1000001_0,
            0b0000000_0,
            0b0000000_0,
        ],
    );

    // Add basic characters - simplified for now
    font.add_glyph(
        '0',
        vec![
            0b0111110_0,
            0b1000001_0,
            0b1000011_0,
            0b1000101_0,
            0b1001001_0,
            0b1010001_0,
            0b1100001_0,
            0b1000001_0,
            0b0111110_0,
            0b0000000_0,
            0b0000000_0,
        ],
    );

    font
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_font_0() {
        let font = get_zebra_font("0");
        assert!(font.is_some());
        let font = font.unwrap();
        assert_eq!(font.name, "0");
        assert_eq!(font.char_width, 5);
        assert_eq!(font.char_height, 9);
    }

    #[test]
    fn test_get_font_a() {
        let font = get_zebra_font("A");
        assert!(font.is_some());
        let font = font.unwrap();
        assert_eq!(font.name, "A");
        assert_eq!(font.char_width, 5);
        assert_eq!(font.char_height, 9);
    }

    #[test]
    fn test_get_font_b() {
        let font = get_zebra_font("B");
        assert!(font.is_some());
        let font = font.unwrap();
        assert_eq!(font.name, "B");
        assert_eq!(font.char_width, 7);
        assert_eq!(font.char_height, 11);
    }

    #[test]
    fn test_font_has_glyphs() {
        let font = get_zebra_font("0").unwrap();
        assert!(font.has_glyph('A'));
        assert!(font.has_glyph('0'));
        assert!(font.has_glyph(' '));
    }

    #[test]
    fn test_unknown_font() {
        let font = get_zebra_font("Z");
        assert!(font.is_none());
    }
}
