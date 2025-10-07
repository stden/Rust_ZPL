//! Labelary calibration constants
//!
//! These values were determined through pixel-perfect analysis comparing
//! our rendering output with Labelary's reference implementation.
//!
//! # Methodology
//!
//! Calibration values are derived from:
//! - Pixel-perfect comparison using ImageMagick RMSE
//! - Analysis of `comparison/test_analysis/diff_analysis.json`
//! - Iterative testing with test.zpl (109 KB, 20 text elements)
//!
//! # References
//!
//! - Calibration commit: 493326c
//! - Analysis data: `comparison/test_analysis/`
//! - Documentation: `docs/TEST_ZPL_IMPROVEMENT_PLAN.md`

/// Horizontal offset for Labelary compatibility
///
/// Empirical testing shows Labelary shifts text slightly to the right.
/// This negative offset compensates for that difference.
///
/// # History
/// - Initial value: -6 pixels
/// - Updated to -8 pixels based on pixel-perfect analysis of test.zpl
/// - Most text regions showed 4-10px leftward shift needed for better alignment
///
/// # Impact
/// Applied to all text rendering (`^FO` and `^FT` commands)
pub const LABELARY_HORIZONTAL_OFFSET: i32 = -8;

/// Vertical calibration for baseline alignment
///
/// Adjusts vertical positioning to match Labelary's baseline behavior.
///
/// # History
/// - Initial value: 8 pixels
/// - Updated to 6 pixels for better baseline alignment
/// - Tested with DejaVu Sans TrueType font
///
/// # Impact
/// Applied to all text rendering after baseline calculation
pub const LABELARY_VERTICAL_CALIBRATION: i32 = 6;

/// Field block vertical offset
///
/// The `^FB` (Field Block) command requires additional vertical adjustment
/// to match Labelary's text wrapping behavior.
///
/// # Analysis
/// Empirical analysis of test.zpl regions shows consistent -10px offset
/// for block-formatted text compared to simple text fields.
///
/// # Impact
/// Applied only when `TextElement.field_block` is `Some(_)`
pub const FIELD_BLOCK_VERTICAL_OFFSET: i32 = -10;

/// Code128 barcode baseline offset
///
/// Vertical adjustment for Code128 barcode positioning to match Labelary.
///
/// # Analysis
/// Based on test.zpl analysis:
/// - Region #9 (bottom barcode at y=922): 48.97% difference
/// - 2px downward shift improves match by 0.6%
/// - Recommendation from `comparison/test_analysis/diff_analysis.json`
///
/// # Impact
/// Applied to `BarcodeSymbology::Code128` rendering
pub const CODE128_BASELINE_OFFSET: i32 = 2;

/// Code39 barcode baseline offset
///
/// Vertical adjustment for Code39 barcode positioning to match Labelary.
///
/// # Impact
/// Applied to `BarcodeSymbology::Code39` rendering
pub const CODE39_BASELINE_OFFSET: i32 = 6;

/// Font scale factor for Labelary compatibility
///
/// This empirical constant adjusts TrueType font metrics to match
/// how Labelary interprets ZPL font heights.
///
/// # Methodology
/// - Tested range: 0.94 - 1.05
/// - Optimal value: 0.95
/// - Improvement: +0.46% better match with Labelary
///
/// # Technical Details
/// ZPL specifies font height in dots (pixels), but TrueType fonts
/// have their own internal metrics (ascent, descent, units_per_em).
/// This factor bridges the gap between the two systems.
///
/// # Impact
/// Used in `font_metrics::calculate_font_scale()`
pub const LABELARY_SCALE_FACTOR: f32 = 0.95;

/// Text offset for barcode human-readable interpretation
///
/// Vertical offset between barcode bars and the human-readable text below.
///
/// # Impact
/// Used in barcode rendering when `print_interpretation` is enabled
pub const LABELARY_TEXT_OFFSET: i32 = -10;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calibration_constants_are_reasonable() {
        // Horizontal offset should be small negative adjustment
        assert!(LABELARY_HORIZONTAL_OFFSET >= -20 && LABELARY_HORIZONTAL_OFFSET <= 0);

        // Vertical calibration should be small positive adjustment
        assert!(LABELARY_VERTICAL_CALIBRATION >= 0 && LABELARY_VERTICAL_CALIBRATION <= 20);

        // Field block offset should be small negative
        assert!(FIELD_BLOCK_VERTICAL_OFFSET >= -20 && FIELD_BLOCK_VERTICAL_OFFSET <= 0);

        // Barcode offsets should be small
        assert!(CODE128_BASELINE_OFFSET >= 0 && CODE128_BASELINE_OFFSET <= 10);
        assert!(CODE39_BASELINE_OFFSET >= 0 && CODE39_BASELINE_OFFSET <= 10);

        // Scale factor should be close to 1.0
        assert!(LABELARY_SCALE_FACTOR >= 0.9 && LABELARY_SCALE_FACTOR <= 1.1);

        // Text offset should be small negative
        assert!(LABELARY_TEXT_OFFSET >= -20 && LABELARY_TEXT_OFFSET <= 0);
    }

    #[test]
    fn test_horizontal_offset_updated_from_initial() {
        // Verify we're using the updated value, not the initial -6
        assert_eq!(LABELARY_HORIZONTAL_OFFSET, -8);
    }

    #[test]
    fn test_vertical_calibration_updated_from_initial() {
        // Verify we're using the updated value, not the initial 8
        assert_eq!(LABELARY_VERTICAL_CALIBRATION, 6);
    }

    #[test]
    fn test_scale_factor_matches_empirical_optimum() {
        // Verify optimal value from testing
        assert_eq!(LABELARY_SCALE_FACTOR, 0.95);
    }
}
