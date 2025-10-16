//! Font metrics calibration for accurate text rendering.
//!
//! ZPL font height specifications don't directly map to pixel scales because TrueType fonts
//! have their own internal metrics (ascent, descent, units_per_em). This module provides
//! calibration functions to match Labelary's rendering behavior.

use ab_glyph::{Font, FontVec, PxScale, ScaleFont};

/// Calculate baseline offset for text positioning.
///
/// imageproc's draw_text_mut places text at the top-left of the bounding box,
/// but ZPL/Labelary uses baseline positioning. This function returns the Y offset
/// needed to convert from top-left to baseline positioning.
///
/// # Arguments
/// * `font` - The TrueType font being rendered
/// * `scale` - The pixel scale being used
///
/// # Returns
/// Y offset in pixels to add to the Y coordinate (negative = move up)
pub fn calculate_baseline_offset(font: &FontVec, scale: PxScale) -> i32 {
    let scaled_font = font.as_scaled(scale);
    let ascent = scaled_font.ascent();
    let descent = scaled_font.descent();
    let font_height = ascent - descent; // descent is negative

    // imageproc positions text at top of bounding box
    // We need to move up by the ascent to position at baseline
    // Labelary uses baseline positioning, so we subtract ascent
    //
    // Empirical testing shows Labelary's baseline adjustment varies with font size:
    // - Small fonts (height < 20): -2px
    // - Medium fonts (20-40): -3px
    // - Large fonts (> 40): -4px
    // This compensates for rounding and hinting differences
    let labelary_adjustment = if font_height < 20.0 {
        -2
    } else if font_height < 40.0 {
        -3
    } else {
        -4
    };

    -(ascent.round() as i32) + labelary_adjustment
}

/// Calculate proper pixel scale from ZPL height considering font metrics.
///
/// ZPL height is specified in dots (pixels at the label's DPI), but TrueType fonts
/// need to be scaled based on their internal metrics to achieve the correct visual size.
///
/// # Arguments
/// * `zpl_height` - Height from ZPL command (e.g., ^A@N,56,0)
/// * `font` - The TrueType font to render with
/// * `_dpmm` - Dots per millimeter (currently unused, for future calibration)
///
/// # Returns
/// Calibrated `PxScale` that produces text matching Labelary's output
pub fn calculate_font_scale(zpl_height: u32, font: &FontVec, _dpmm: u32) -> PxScale {
    let base_scale = zpl_height as f32;

    // Get font metrics at base scale
    let scaled_font = font.as_scaled(base_scale);
    let ascent = scaled_font.ascent();
    let descent = scaled_font.descent();
    let actual_height = ascent - descent; // descent is negative

    // Labelary compatibility factor
    // Empirically derived by matching rendered output to Labelary snapshots.
    // Latest regression run (`comparison_output/comparison_report.txt`, 2025-10-20)
    // reached diff 13.34% / RMSE 90.06 with factor 0.95, outperforming 0.94–1.05.
    const LABELARY_SCALE_FACTOR: f32 = 0.95;

    // Calculate adjusted scale
    // We want: scaled_height * scale_factor = zpl_height
    // So: scale_factor = zpl_height / scaled_height
    let scale_factor = if actual_height > 0.0 {
        base_scale / actual_height
    } else {
        1.0
    };

    let adjusted_scale = base_scale * scale_factor * LABELARY_SCALE_FACTOR;

    PxScale::from(adjusted_scale)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_font_scale_calculation() {
        // Load embedded DejaVu Sans for testing
        let font_data = include_bytes!("../../resources/DejaVuSans.ttf");
        let font = FontVec::try_from_vec(font_data.to_vec()).expect("Failed to load font");

        // Test various ZPL heights
        let scale_24 = calculate_font_scale(24, &font, 8);
        let scale_56 = calculate_font_scale(56, &font, 8);

        // Scales should be positive and reasonable
        assert!(scale_24.x > 0.0 && scale_24.x < 100.0);
        assert!(scale_56.x > 0.0 && scale_56.x < 200.0);

        // Larger ZPL height should result in larger scale
        assert!(scale_56.x > scale_24.x);
    }

    #[test]
    fn test_font_scale_with_zero_height() {
        let font_data = include_bytes!("../../resources/DejaVuSans.ttf");
        let font = FontVec::try_from_vec(font_data.to_vec()).expect("Failed to load font");

        // Edge case: zero or very small height
        let scale = calculate_font_scale(1, &font, 8);
        assert!(scale.x > 0.0);
    }

    #[test]
    fn test_font_scale_matches_labelary_factor() {
        let font_data = include_bytes!("../../resources/DejaVuSans.ttf");
        let font = FontVec::try_from_vec(font_data.to_vec()).expect("Failed to load font");

        let zpl_height = 56;
        let scale = calculate_font_scale(zpl_height, &font, 8);
        let scaled_font = font.as_scaled(scale);
        let actual_height = scaled_font.ascent() - scaled_font.descent();
        let ratio = actual_height / zpl_height as f32;

        // Calibrated against Labelary's rendering behaviour.
        assert!(
            (ratio - 0.95).abs() < 0.01,
            "Unexpected height ratio: got {ratio}, expected 0.95"
        );
    }
}
