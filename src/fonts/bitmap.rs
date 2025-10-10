//! Bitmap font definitions and rendering for Zebra fonts.
//!
//! This module implements pixel-perfect rendering using bitmap representations
//! of Zebra's built-in fonts. Each character is represented as a matrix of pixels.

use image::{Rgba, RgbaImage};

/// A single character glyph represented as a bitmap
#[derive(Debug, Clone)]
pub struct BitmapGlyph {
    /// Width of the character in pixels
    pub width: usize,
    /// Height of the character in pixels
    pub height: usize,
    /// Bitmap data (row-major, 1 = black pixel, 0 = white/transparent)
    pub data: Vec<u8>,
}

impl BitmapGlyph {
    /// Create a new bitmap glyph from a binary pattern
    /// Pattern is represented as a slice where each byte represents a row
    pub fn from_pattern(width: usize, height: usize, pattern: &[u8]) -> Self {
        assert_eq!(pattern.len(), height, "Pattern height mismatch");

        let mut data = Vec::with_capacity(width * height);
        for row_byte in pattern {
            for bit_idx in 0..width {
                let bit = (row_byte >> (width - 1 - bit_idx)) & 1;
                data.push(bit);
            }
        }

        Self {
            width,
            height,
            data,
        }
    }
}

/// Represents a complete bitmap font
#[derive(Debug, Clone)]
pub struct BitmapFont {
    /// Font identifier (A, B, D, E, F, G, H, or 0)
    pub name: String,
    /// Base character width in pixels
    pub char_width: usize,
    /// Base character height in pixels
    pub char_height: usize,
    /// Glyphs for ASCII characters 32-126
    pub glyphs: Vec<Option<BitmapGlyph>>,
}

impl BitmapFont {
    /// Create a new bitmap font
    pub fn new(name: String, char_width: usize, char_height: usize) -> Self {
        // Initialize with None for all ASCII printable characters (32-126 = 95 chars)
        let glyphs = vec![None; 95];

        Self {
            name,
            char_width,
            char_height,
            glyphs,
        }
    }

    /// Set a glyph for a specific character
    pub fn set_glyph(&mut self, ch: char, glyph: BitmapGlyph) {
        let code = ch as usize;
        if (32..=126).contains(&code) {
            self.glyphs[code - 32] = Some(glyph);
        }
    }

    /// Get a glyph for a character, or None if not defined
    pub fn get_glyph(&self, ch: char) -> Option<&BitmapGlyph> {
        let code = ch as usize;
        if (32..=126).contains(&code) {
            self.glyphs.get(code - 32)?.as_ref()
        } else {
            None
        }
    }
}

/// Get the bitmap font by name
pub fn get_bitmap_font(font_name: &str) -> Option<BitmapFont> {
    match font_name {
        "A" => Some(create_font_a()),
        // Other fonts can be added here
        _ => None,
    }
}

/// Create Font A (9×5 dots) with basic uppercase letters
/// This is a minimal implementation demonstrating the concept
fn create_font_a() -> BitmapFont {
    let mut font = BitmapFont::new("A".to_string(), 5, 9);

    // Space
    font.set_glyph(
        ' ',
        BitmapGlyph::from_pattern(
            5,
            9,
            &[
                0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00000,
            ],
        ),
    );

    // A
    font.set_glyph(
        'A',
        BitmapGlyph::from_pattern(
            5,
            9,
            &[
                0b01110, 0b10001, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001, 0b00000,
            ],
        ),
    );

    // B
    font.set_glyph(
        'B',
        BitmapGlyph::from_pattern(
            5,
            9,
            &[
                0b11110, 0b10001, 0b10001, 0b11110, 0b10001, 0b10001, 0b10001, 0b11110, 0b00000,
            ],
        ),
    );

    // C
    font.set_glyph(
        'C',
        BitmapGlyph::from_pattern(
            5,
            9,
            &[
                0b01110, 0b10001, 0b10000, 0b10000, 0b10000, 0b10000, 0b10001, 0b01110, 0b00000,
            ],
        ),
    );

    // D
    font.set_glyph(
        'D',
        BitmapGlyph::from_pattern(
            5,
            9,
            &[
                0b11110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b11110, 0b00000,
            ],
        ),
    );

    // E
    font.set_glyph(
        'E',
        BitmapGlyph::from_pattern(
            5,
            9,
            &[
                0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b10000, 0b11111, 0b00000,
            ],
        ),
    );

    // H
    font.set_glyph(
        'H',
        BitmapGlyph::from_pattern(
            5,
            9,
            &[
                0b10001, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001, 0b10001, 0b00000,
            ],
        ),
    );

    // L
    font.set_glyph(
        'L',
        BitmapGlyph::from_pattern(
            5,
            9,
            &[
                0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b11111, 0b00000,
            ],
        ),
    );

    // O
    font.set_glyph(
        'O',
        BitmapGlyph::from_pattern(
            5,
            9,
            &[
                0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110, 0b00000,
            ],
        ),
    );

    // W
    font.set_glyph(
        'W',
        BitmapGlyph::from_pattern(
            5,
            9,
            &[
                0b10001, 0b10001, 0b10001, 0b10001, 0b10101, 0b10101, 0b11011, 0b10001, 0b00000,
            ],
        ),
    );

    // R
    font.set_glyph(
        'R',
        BitmapGlyph::from_pattern(
            5,
            9,
            &[
                0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001, 0b10001, 0b00000,
            ],
        ),
    );

    // Add digits
    font.set_glyph(
        '0',
        BitmapGlyph::from_pattern(
            5,
            9,
            &[
                0b01110, 0b10001, 0b10011, 0b10101, 0b11001, 0b10001, 0b10001, 0b01110, 0b00000,
            ],
        ),
    );

    font.set_glyph(
        '1',
        BitmapGlyph::from_pattern(
            5,
            9,
            &[
                0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110, 0b00000,
            ],
        ),
    );

    font.set_glyph(
        '2',
        BitmapGlyph::from_pattern(
            5,
            9,
            &[
                0b01110, 0b10001, 0b00001, 0b00010, 0b00100, 0b01000, 0b10000, 0b11111, 0b00000,
            ],
        ),
    );

    // Additional common characters
    font.set_glyph(
        '!',
        BitmapGlyph::from_pattern(
            5,
            9,
            &[
                0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00000, 0b00100, 0b00100, 0b00000,
            ],
        ),
    );

    font.set_glyph(
        '.',
        BitmapGlyph::from_pattern(
            5,
            9,
            &[
                0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00100, 0b00100, 0b00000,
            ],
        ),
    );

    font.set_glyph(
        '-',
        BitmapGlyph::from_pattern(
            5,
            9,
            &[
                0b00000, 0b00000, 0b00000, 0b00000, 0b11111, 0b00000, 0b00000, 0b00000, 0b00000,
            ],
        ),
    );

    font
}

/// Parameters for rendering bitmap text
#[derive(Debug, Clone, Copy)]
pub struct RenderParams {
    pub x: i32,
    pub y: i32,
    pub color: Rgba<u8>,
    pub scale_x: usize,
    pub scale_y: usize,
}

impl Default for RenderParams {
    fn default() -> Self {
        Self {
            x: 0,
            y: 0,
            color: Rgba([0u8, 0u8, 0u8, 255u8]),
            scale_x: 1,
            scale_y: 1,
        }
    }
}

/// Render text using a bitmap font to an image buffer
/// Returns the width of the rendered text in pixels
pub fn render_text_bitmap(
    img: &mut RgbaImage,
    text: &str,
    font: &BitmapFont,
    params: RenderParams,
) -> i32 {
    let mut cursor_x = params.x;

    for ch in text.chars() {
        if let Some(glyph) = font.get_glyph(ch) {
            // Render this glyph
            for row in 0..glyph.height {
                for col in 0..glyph.width {
                    let pixel_value = glyph.data[row * glyph.width + col];
                    if pixel_value != 0 {
                        // Draw scaled pixel
                        for sy in 0..params.scale_y {
                            for sx in 0..params.scale_x {
                                let px = cursor_x + (col * params.scale_x + sx) as i32;
                                let py = params.y + (row * params.scale_y + sy) as i32;

                                if px >= 0
                                    && py >= 0
                                    && px < img.width() as i32
                                    && py < img.height() as i32
                                {
                                    img.put_pixel(px as u32, py as u32, params.color);
                                }
                            }
                        }
                    }
                }
            }
            cursor_x += (glyph.width * params.scale_x) as i32;
        } else {
            // Character not found, use space width
            cursor_x += (font.char_width * params.scale_x) as i32;
        }
    }

    cursor_x - params.x
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bitmap_glyph_creation() {
        let glyph = BitmapGlyph::from_pattern(
            5,
            9,
            &[
                0b01110, 0b10001, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001, 0b00000,
            ],
        );

        assert_eq!(glyph.width, 5);
        assert_eq!(glyph.height, 9);
        assert_eq!(glyph.data.len(), 45);
    }

    #[test]
    fn test_font_a_creation() {
        let font = create_font_a();
        assert_eq!(font.name, "A");
        assert_eq!(font.char_width, 5);
        assert_eq!(font.char_height, 9);

        // Check that we have the letter 'A'
        assert!(font.get_glyph('A').is_some());

        // Check that undefined characters return None
        assert!(font.get_glyph('Z').is_none());
    }

    #[test]
    fn test_get_bitmap_font() {
        let font_a = get_bitmap_font("A");
        assert!(font_a.is_some());

        let font_unknown = get_bitmap_font("UNKNOWN");
        assert!(font_unknown.is_none());
    }

    #[test]
    fn test_render_text_bitmap() {
        use image::ImageBuffer;

        let mut img: RgbaImage = ImageBuffer::new(100, 100);
        let font = create_font_a();
        let params = RenderParams {
            x: 10,
            y: 10,
            color: Rgba([0u8, 0u8, 0u8, 255u8]),
            scale_x: 1,
            scale_y: 1,
        };

        let width = render_text_bitmap(&mut img, "HELLO", &font, params);

        // "HELLO" = 5 characters * 5 pixels wide = 25 pixels
        assert_eq!(width, 25);
    }
}
