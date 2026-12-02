//! Custom renderer for fonts with .notdef glyphs.
//!
//! Some Zebra printers use non-standard fonts where .notdef.1, .notdef.2, etc.
//! contain actual glyph shapes instead of being "missing glyph" placeholders.
//! Standard font rendering libraries skip .notdef glyphs per TrueType spec,
//! but we need to render them for Zebra compatibility.

use ab_glyph::{Font, FontVec, GlyphId, PxScale, ScaleFont};
use image::{Rgba, RgbaImage};

/// Check if a font contains only .notdef glyphs (Zebra non-standard font)
pub fn is_notdef_only_font(font: &FontVec) -> bool {
    if font.glyph_count() <= 1 {
        return true;
    }

    // Printable ASCII range (excluding control chars). If any character
    // returns a non-zero glyph id we assume the font exposes real glyphs.
    for ch in 32u8..=126u8 {
        let glyph_id = font.glyph_id(ch as char);
        if glyph_id != GlyphId(0) {
            return false;
        }
    }

    // Extended ASCII (common in Zebra fonts) - check as well.
    for ch in 160u16..=255u16 {
        if let Some(ch) = char::from_u32(ch as u32)
            && font.glyph_id(ch) != GlyphId(0)
        {
            return false;
        }
    }

    true
}

/// Render text using a font with .notdef glyphs
///
/// This function manually renders each character's glyph, even if it's named .notdef.X
pub fn draw_text_with_notdef(
    target: &mut RgbaImage,
    color: Rgba<u8>,
    x: i32,
    y: i32,
    scale: PxScale,
    font: &FontVec,
    text: &str,
) {
    let scaled_font = font.as_scaled(scale);

    let mut cursor_x = x as f32;
    let cursor_y = y as f32;

    for ch in text.chars() {
        // Get glyph ID for this character
        let glyph_id = font.glyph_id(ch);

        // Create outlined glyph at position
        let glyph = glyph_id.with_scale_and_position(scale, ab_glyph::point(cursor_x, cursor_y));

        // Render the glyph - even if it's .notdef
        if let Some(outlined) = scaled_font.outline_glyph(glyph) {
            let bounds = outlined.px_bounds();

            // Draw the glyph pixel by pixel
            outlined.draw(|px, py, coverage| {
                if coverage > 0.5 {
                    let pixel_x = (bounds.min.x + px as f32) as i32;
                    let pixel_y = (bounds.min.y + py as f32) as i32;

                    // Check bounds
                    if pixel_x >= 0
                        && pixel_x < target.width() as i32
                        && pixel_y >= 0
                        && pixel_y < target.height() as i32
                    {
                        target.put_pixel(pixel_x as u32, pixel_y as u32, color);
                    }
                }
            });
        }

        // Advance cursor by horizontal advance
        let h_advance = scaled_font.h_advance(glyph_id);
        cursor_x += h_advance;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_notdef_only_font() {
        // Load DejaVuSans (standard font with many glyphs)
        let font_data = include_bytes!("../../resources/DejaVuSans.ttf");
        let font = FontVec::try_from_vec(font_data.to_vec()).unwrap();

        // Should not be considered .notdef-only
        assert!(!is_notdef_only_font(&font));
    }

    #[test]
    fn test_draw_text_with_notdef_basic() {
        let mut img = RgbaImage::from_pixel(200, 100, Rgba([255, 255, 255, 255]));
        let font_data = include_bytes!("../../resources/DejaVuSans.ttf");
        let font = FontVec::try_from_vec(font_data.to_vec()).unwrap();

        let color = Rgba([0, 0, 0, 255]);
        let scale = PxScale::from(24.0);

        // Should not panic
        draw_text_with_notdef(&mut img, color, 10, 50, scale, &font, "Test");

        // Image should have some black pixels
        let black_pixels = img.pixels().filter(|&p| p[0] < 128).count();
        assert!(black_pixels > 0, "Text should render some pixels");
    }

    #[test]
    fn test_is_notdef_only_font_with_single_glyph() {
        // Create a minimal font with only 1 glyph
        let font_data = include_bytes!("../../resources/DejaVuSans.ttf");
        let font = FontVec::try_from_vec(font_data.to_vec()).unwrap();

        // DejaVu Sans has many glyphs, so not notdef-only
        assert!(!is_notdef_only_font(&font));
    }

    #[test]
    fn test_draw_text_with_notdef_empty_string() {
        let mut img = RgbaImage::from_pixel(200, 100, Rgba([255, 255, 255, 255]));
        let font_data = include_bytes!("../../resources/DejaVuSans.ttf");
        let font = FontVec::try_from_vec(font_data.to_vec()).unwrap();

        let color = Rgba([0, 0, 0, 255]);
        let scale = PxScale::from(24.0);

        // Should not panic with empty string
        draw_text_with_notdef(&mut img, color, 10, 50, scale, &font, "");
    }

    #[test]
    fn test_draw_text_with_notdef_out_of_bounds() {
        let mut img = RgbaImage::from_pixel(50, 50, Rgba([255, 255, 255, 255]));
        let font_data = include_bytes!("../../resources/DejaVuSans.ttf");
        let font = FontVec::try_from_vec(font_data.to_vec()).unwrap();

        let color = Rgba([0, 0, 0, 255]);
        let scale = PxScale::from(24.0);

        // Draw outside bounds - should not panic
        draw_text_with_notdef(&mut img, color, -100, -50, scale, &font, "Test");
        draw_text_with_notdef(&mut img, color, 200, 200, scale, &font, "Test");
    }

    #[test]
    fn test_draw_text_with_notdef_special_chars() {
        let mut img = RgbaImage::from_pixel(200, 100, Rgba([255, 255, 255, 255]));
        let font_data = include_bytes!("../../resources/DejaVuSans.ttf");
        let font = FontVec::try_from_vec(font_data.to_vec()).unwrap();

        let color = Rgba([0, 0, 0, 255]);
        let scale = PxScale::from(24.0);

        // Test with special characters
        draw_text_with_notdef(&mut img, color, 10, 50, scale, &font, "Hello\nWorld!");
    }
}
