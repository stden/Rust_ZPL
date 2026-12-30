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

    // Locate a table in a copy of the embedded TrueType font by its directory entry.
    fn table_mut<'a>(font: &'a mut [u8], tag: &[u8; 4]) -> &'a mut [u8] {
        let count = u16::from_be_bytes(font[4..6].try_into().unwrap()) as usize;
        let (directory, _) = font[12..12 + 16 * count].as_chunks::<16>();
        let entry = directory.iter().find(|e| &e[..4] == tag).unwrap();
        let offset = u32::from_be_bytes(entry[8..12].try_into().unwrap()) as usize;
        let length = u32::from_be_bytes(entry[12..16].try_into().unwrap()) as usize;
        &mut font[offset..offset + length]
    }

    #[test]
    fn test_is_notdef_only_font_with_single_glyph() {
        let mut bytes = include_bytes!("../../resources/DejaVuSans.ttf").to_vec();
        // maxp.numGlyphs includes the .notdef glyph.
        table_mut(&mut bytes, b"maxp")[4..6].copy_from_slice(&1u16.to_be_bytes());
        let font = FontVec::try_from_vec(bytes).unwrap();
        assert_eq!(font.glyph_count(), 1);
        assert!(is_notdef_only_font(&font));
    }

    #[test]
    fn test_extended_glyph_distinguishes_sparse_font_from_notdef() {
        let mut bytes = include_bytes!("../../resources/DejaVuSans.ttf").to_vec();
        let cmap = table_mut(&mut bytes, b"cmap");
        cmap[..24].copy_from_slice(&[
            // Version 0, one Windows Unicode BMP record at offset 12.
            0, 0, 0, 1, 0, 3, 0, 1, 0, 0, 0, 12,
            // Format 6, 12 bytes, language 0, one mapping from 'é' to glyph 42.
            0, 6, 0, 12, 0, 0, 0, 0xe9, 0, 1, 0, 42,
        ]);
        let font = FontVec::try_from_vec(bytes.clone()).unwrap();
        assert_eq!(font.glyph_id('A'), GlyphId(0));
        assert_eq!(font.glyph_id('é'), GlyphId(42));
        assert!(!is_notdef_only_font(&font));

        table_mut(&mut bytes, b"cmap")[23] = 0;
        let font = FontVec::try_from_vec(bytes).unwrap();
        assert!(is_notdef_only_font(&font));
    }

    #[test]
    fn test_downloaded_font_without_mappings_renders_decoded_text() {
        use crate::drawers::{Drawer, images::COLOR_WHITE};
        use crate::elements::{FontRef, Point, TextElement};

        let mut bytes = include_bytes!("../../resources/DejaVuSans.ttf").to_vec();
        table_mut(&mut bytes, b"cmap")[2..4].fill(0); // No character mappings
        let fonts = [("R:2.FNT".to_string(), bytes)].into();
        let drawer = Drawer::new();
        let mut actual = RgbaImage::from_pixel(64, 32, COLOR_WHITE);
        let mut expected = actual.clone();
        let mut text = TextElement {
            text: "12".into(),
            origin: Some(Point::default()),
            font: Some(FontRef {
                family: Some("R:2.FNT".into()),
                ..Default::default()
            }),
            ..Default::default()
        };
        drawer.render_text_with_fonts(&mut actual, &text, Point::default(), &fonts);
        text.font = None;
        text.text = "KN".into();
        drawer.render_text_with_fonts(&mut expected, &text, Point::default(), &fonts);
        assert!(actual.pixels().any(|pixel| *pixel != COLOR_WHITE));
        assert_eq!(actual, expected);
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
