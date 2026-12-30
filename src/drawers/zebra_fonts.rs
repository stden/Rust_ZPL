//! Zebra built-in font emulation.
//!
//! Zebra printers have built-in bitmap fonts (Font 0, A-E, etc.) that are emulated
//! using TrueType fonts with specific metrics. This module provides font selection
//! and size adjustment logic to match Zebra printer output.

use ab_glyph::FontVec;

/// Standard Zebra bitmap font sizes (height, width) in dots.
/// These are the base dimensions that bitmap fonts use.
const BITMAP_FONT_SIZES: &[(&str, (u32, u32))] = &[
    ("A", (9, 5)),
    ("B", (11, 7)),
    ("C", (18, 10)),
    ("D", (18, 10)),
    ("E", (28, 15)),
    ("F", (26, 13)),
    ("G", (60, 40)),
    ("H", (21, 13)),
    ("GS", (24, 24)),
];

/// Check if a font name is a standard Zebra bitmap font.
pub fn is_standard_font(font_name: &str) -> bool {
    if font_name == "0" {
        return true;
    }
    BITMAP_FONT_SIZES.iter().any(|(name, _)| *name == font_name)
}

/// Get the base size for a bitmap font.
/// Returns (height, width) or None if not a bitmap font.
pub fn get_bitmap_font_base_size(font_name: &str) -> Option<(u32, u32)> {
    BITMAP_FONT_SIZES
        .iter()
        .find(|(name, _)| *name == font_name)
        .map(|(_, size)| *size)
}

/// Adjust font dimensions for bitmap fonts.
///
/// Bitmap fonts (except Font 0) cannot be freely scaled - their size should
/// always divide by their base size without remainder. This function rounds
/// to the nearest valid multiple.
pub fn adjust_bitmap_font_sizes(
    font_name: &str,
    height: Option<u32>,
    width: Option<u32>,
) -> (u32, u32) {
    if let Some((base_height, base_width)) = get_bitmap_font_base_size(font_name) {
        let h = height.unwrap_or(0);
        let w = width.unwrap_or(0);

        // If both are zero, use base size
        if h == 0 && w == 0 {
            return (base_height, base_width);
        }

        let (adjusted_h, adjusted_w) = if w == 0 {
            // Only height specified
            let scale = (h as f32 / base_height as f32).round().max(1.0) as u32;
            (base_height * scale, base_width * scale)
        } else if h == 0 {
            // Only width specified
            let scale = (w as f32 / base_width as f32).round().max(1.0) as u32;
            (base_height * scale, base_width * scale)
        } else {
            // Both specified - round each independently
            let h_scale = (h as f32 / base_height as f32).round().max(1.0) as u32;
            let w_scale = (w as f32 / base_width as f32).round().max(1.0) as u32;
            (base_height * h_scale, base_width * w_scale)
        };

        (adjusted_h, adjusted_w)
    } else {
        // For scalable fonts (Font 0), just ensure non-zero dimensions
        let h = height.unwrap_or(30);
        let w = width.unwrap_or(h);
        (if h == 0 { w } else { h }, if w == 0 { h } else { w })
    }
}

/// Get the appropriate TrueType font for a Zebra font name.
///
/// Zebra bitmap fonts are emulated using TrueType fonts:
/// - Font 0: HelveticaBoldCondensedCustom (scalable, condensed)
/// - Font B: DejaVuSansMonoBold (monospace, bold)
/// - Others: DejaVuSansMono (monospace)
/// - Unknown: DejaVuSans (default fallback)
pub fn get_font_for_zebra_name(font_name: &str) -> FontVec {
    match font_name {
        "0" => {
            let font_data = include_bytes!("../../resources/HelveticaBoldCondensedCustom.ttf");
            FontVec::try_from_vec(font_data.to_vec())
                .expect("Failed to load HelveticaBoldCondensedCustom font")
        }
        "B" => {
            let font_data = include_bytes!("../../resources/DejaVuSansMonoBold.ttf");
            FontVec::try_from_vec(font_data.to_vec())
                .expect("Failed to load DejaVuSansMonoBold font")
        }
        "A" | "C" | "D" | "E" | "F" | "G" | "H" | "GS" => {
            let font_data = include_bytes!("../../resources/DejaVuSansMono.ttf");
            FontVec::try_from_vec(font_data.to_vec()).expect("Failed to load DejaVuSansMono font")
        }
        _ => {
            // Fallback to default DejaVuSans for unknown fonts
            let font_data = include_bytes!("../../resources/DejaVuSans.ttf");
            FontVec::try_from_vec(font_data.to_vec()).expect("Failed to load DejaVuSans font")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ab_glyph::Font;

    #[test]
    fn test_is_standard_font() {
        assert!(is_standard_font("0"));
        assert!(is_standard_font("A"));
        assert!(is_standard_font("B"));
        assert!(is_standard_font("E"));
        assert!(!is_standard_font("@"));
        assert!(!is_standard_font("CUSTOM"));
    }

    #[test]
    fn test_get_bitmap_font_base_size() {
        assert_eq!(get_bitmap_font_base_size("A"), Some((9, 5)));
        assert_eq!(get_bitmap_font_base_size("B"), Some((11, 7)));
        assert_eq!(get_bitmap_font_base_size("E"), Some((28, 15)));
        assert_eq!(get_bitmap_font_base_size("0"), None);
    }

    #[test]
    fn test_adjust_bitmap_font_sizes_with_defaults() {
        // Font A with no dimensions should use base size
        assert_eq!(adjust_bitmap_font_sizes("A", None, None), (9, 5));

        // Font B with no dimensions
        assert_eq!(adjust_bitmap_font_sizes("B", None, None), (11, 7));
    }

    #[test]
    fn test_adjust_bitmap_font_sizes_with_height() {
        // Font A with height 18 (2x base height 9)
        assert_eq!(adjust_bitmap_font_sizes("A", Some(18), None), (18, 10));

        // Font A with height 27 (3x base height 9)
        assert_eq!(adjust_bitmap_font_sizes("A", Some(27), None), (27, 15));
    }

    #[test]
    fn test_adjust_bitmap_font_sizes_with_width() {
        // Font A with width 10 (2x base width 5)
        assert_eq!(adjust_bitmap_font_sizes("A", None, Some(10)), (18, 10));
    }

    #[test]
    fn test_bitmap_dimensions_round_independently() {
        assert_eq!(adjust_bitmap_font_sizes("A", Some(17), Some(14)), (18, 15));
        assert_eq!(adjust_bitmap_font_sizes("B", Some(1), Some(1)), (11, 7));
    }

    #[test]
    fn test_adjust_scalable_font_sizes() {
        // Font 0 is scalable, not bitmap
        assert_eq!(adjust_bitmap_font_sizes("0", Some(50), Some(40)), (50, 40));
        assert_eq!(adjust_bitmap_font_sizes("0", Some(30), None), (30, 30));
    }

    #[test]
    fn test_get_font_for_zebra_name() {
        // Test that each font loads successfully
        let font0 = get_font_for_zebra_name("0");
        let fonta = get_font_for_zebra_name("A");
        let fontb = get_font_for_zebra_name("B");
        let fontdefault = get_font_for_zebra_name("UNKNOWN");

        // Fonts should load without panic
        assert!(font0.glyph_count() > 0);
        assert!(fonta.glyph_count() > 0);
        assert!(fontb.glyph_count() > 0);
        assert!(fontdefault.glyph_count() > 0);
    }

    #[test]
    fn test_font_b_uppercase_handling() {
        // Font B should be rendered in uppercase (handled by caller)
        // Just verify the font loads
        let fontb = get_font_for_zebra_name("B");
        assert!(fontb.glyph_count() > 0);
    }
}
