//! Coordinate transformation utilities
//!
//! This module provides coordinate calculation and transformation utilities
//! for accurate text and element positioning, following Labelary calibration.
//!
//! # Key Concepts
//!
//! ## Coordinate Systems
//!
//! ZPL supports two coordinate reference systems:
//! - **^FO (Field Origin)**: Y measured from TOP of label
//! - **^FT (Field Typeset)**: Y measured from BOTTOM of label
//!
//! ## Calibration
//!
//! Labelary applies specific offsets to match physical printer behavior.
//! See `calibration.rs` for detailed constants.

use super::calibration;
use crate::elements::Point;

/// Calculator for text positioning with Labelary calibration
///
/// Centralizes coordinate transformation logic to eliminate duplication
/// and ensure consistent positioning across all rendering paths.
///
/// # DRY Principle
///
/// Before refactoring, coordinate logic was duplicated in:
/// - `render_text()` (lines 225-245)
/// - `render_text_with_fonts()` (lines 267-298)
///
/// Now, all coordinate calculations go through this single source of truth.
///
/// # Example
///
/// ```rust
/// use rust_zpl::drawers::coordinates::CoordinateCalculator;
/// use rust_zpl::elements::Point;
///
/// let calc = CoordinateCalculator::labelary();
/// let pos = calc.calculate_text_position(
///     Point { x: 100, y: 200 },  // origin from ZPL
///     Point { x: 10, y: 20 },    // home position (^LH)
///     false,                      // from_top (^FO)
///     1218,                       // canvas height
/// );
/// ```
#[derive(Debug, Clone)]
pub struct CoordinateCalculator {
    /// Horizontal offset applied to all X coordinates
    pub horizontal_offset: i32,
    /// Vertical calibration applied after baseline calculation
    pub vertical_calibration: i32,
}

impl CoordinateCalculator {
    /// Create calculator with Labelary calibration constants
    ///
    /// This is the standard configuration matching Labelary's behavior.
    pub fn labelary() -> Self {
        Self {
            horizontal_offset: calibration::LABELARY_HORIZONTAL_OFFSET,
            vertical_calibration: calibration::LABELARY_VERTICAL_CALIBRATION,
        }
    }

    /// Create custom calculator with specific offsets
    ///
    /// Useful for testing or alternative calibration strategies.
    pub fn custom(horizontal_offset: i32, vertical_calibration: i32) -> Self {
        Self {
            horizontal_offset,
            vertical_calibration,
        }
    }

    /// Calculate final text position with all transformations applied
    ///
    /// # Arguments
    ///
    /// * `origin` - Origin point from ZPL command (^FO or ^FT)
    /// * `home` - Home position from ^LH command
    /// * `from_bottom` - If true, Y is measured from bottom (^FT), else from top (^FO)
    /// * `canvas_height` - Height of the canvas in pixels
    ///
    /// # Returns
    ///
    /// Final position with calibration applied, clamped to non-negative values
    ///
    /// # Example
    ///
    /// ```rust
    /// # use rust_zpl::drawers::coordinates::CoordinateCalculator;
    /// # use rust_zpl::elements::Point;
    /// let calc = CoordinateCalculator::labelary();
    ///
    /// // ^FO command (from top)
    /// let pos1 = calc.calculate_text_position(
    ///     Point { x: 100, y: 200 },
    ///     Point { x: 0, y: 0 },
    ///     false,
    ///     1218,
    /// );
    ///
    /// // ^FT command (from bottom)
    /// let pos2 = calc.calculate_text_position(
    ///     Point { x: 100, y: 200 },
    ///     Point { x: 0, y: 0 },
    ///     true,
    ///     1218,
    /// );
    /// ```
    pub fn calculate_text_position(
        &self,
        origin: Point,
        home: Point,
        from_bottom: bool,
        canvas_height: u32,
    ) -> Point {
        // Apply horizontal offset and clamp to non-negative
        let x = (origin.x + home.x + self.horizontal_offset).max(0);

        // Convert Y coordinate based on reference point
        let origin_y = if from_bottom {
            // ^FT: Y measured from bottom of label
            // Convert to top-referenced: Y_top = canvas_height - Y_bottom
            canvas_height as i32 - origin.y
        } else {
            // ^FO: Y measured from top of label (no conversion needed)
            origin.y
        };

        // Apply home offset and clamp
        let y = (origin_y + home.y).max(0);

        Point { x, y }
    }

    /// Calculate baseline-adjusted Y coordinate
    ///
    /// Applies font baseline offset, field block adjustment, and vertical calibration.
    ///
    /// # Arguments
    ///
    /// * `base_y` - Base Y coordinate (after position calculation)
    /// * `baseline_offset` - Font-specific baseline offset from `font_metrics`
    /// * `is_field_block` - Whether element uses ^FB (field block) command
    ///
    /// # Returns
    ///
    /// Final Y coordinate with all vertical adjustments, clamped to non-negative
    ///
    /// # Example
    ///
    /// ```rust
    /// # use rust_zpl::drawers::coordinates::CoordinateCalculator;
    /// let calc = CoordinateCalculator::labelary();
    /// let y = calc.apply_baseline(
    ///     100,   // base Y
    ///     -20,   // baseline offset (typically negative)
    ///     true,  // uses ^FB field block
    /// );
    /// ```
    pub fn apply_baseline(&self, base_y: i32, baseline_offset: i32, is_field_block: bool) -> i32 {
        let mut y = base_y + baseline_offset;

        // Field blocks require additional vertical adjustment
        if is_field_block {
            y += calibration::FIELD_BLOCK_VERTICAL_OFFSET;
        }

        // Apply final vertical calibration and clamp
        (y + self.vertical_calibration).max(0)
    }

    /// Calculate barcode position with symbology-specific offset
    ///
    /// Different barcode types require different vertical offsets
    /// to match Labelary's rendering.
    ///
    /// # Arguments
    ///
    /// * `origin` - Origin point from ZPL barcode command
    /// * `home` - Home position from ^LH command
    /// * `symbology` - Barcode symbology (affects vertical offset)
    ///
    /// # Returns
    ///
    /// Final barcode position (X, Y)
    pub fn calculate_barcode_position(
        &self,
        origin: Point,
        home: Point,
        symbology: &crate::elements::BarcodeSymbology,
    ) -> (i32, i32) {
        // Horizontal uses same offset as text
        let x = origin.x + home.x + self.horizontal_offset;

        // Vertical offset depends on barcode type
        let mut y = origin.y + home.y;

        use crate::elements::BarcodeSymbology;
        match symbology {
            BarcodeSymbology::Code39 => {
                y += calibration::CODE39_BASELINE_OFFSET;
            }
            BarcodeSymbology::Code128 => {
                y += calibration::CODE128_BASELINE_OFFSET;
            }
            _ => {
                // Other symbologies use no offset (for now)
            }
        }

        (x, y)
    }
}

impl Default for CoordinateCalculator {
    fn default() -> Self {
        Self::labelary()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calculate_position_from_top() {
        let calc = CoordinateCalculator::labelary();
        let pos = calc.calculate_text_position(
            Point { x: 100, y: 200 },
            Point { x: 10, y: 20 },
            false, // from_top (^FO)
            1218,
        );

        // x = 100 + 10 + (-8) = 102
        assert_eq!(pos.x, 102);
        // y = 200 + 20 = 220
        assert_eq!(pos.y, 220);
    }

    #[test]
    fn test_calculate_position_from_bottom() {
        let calc = CoordinateCalculator::labelary();
        let pos = calc.calculate_text_position(
            Point { x: 100, y: 200 },
            Point { x: 10, y: 20 },
            true, // from_bottom (^FT)
            1218,
        );

        // x = 100 + 10 + (-8) = 102
        assert_eq!(pos.x, 102);
        // y = (1218 - 200) + 20 = 1038
        assert_eq!(pos.y, 1038);
    }

    #[test]
    fn test_apply_baseline_without_field_block() {
        let calc = CoordinateCalculator::labelary();
        let y = calc.apply_baseline(100, -20, false);

        // y = 100 + (-20) + 6 = 86
        assert_eq!(y, 86);
    }

    #[test]
    fn test_apply_baseline_with_field_block() {
        let calc = CoordinateCalculator::labelary();
        let y = calc.apply_baseline(100, -20, true);

        // y = 100 + (-20) + (-10) + 6 = 76
        assert_eq!(y, 76);
    }

    #[test]
    fn test_negative_coordinates_clamped() {
        let calc = CoordinateCalculator::labelary();
        let pos =
            calc.calculate_text_position(Point { x: 0, y: 0 }, Point { x: 0, y: 0 }, false, 1218);

        // x = 0 + 0 + (-8) = -8 → clamped to 0
        assert_eq!(pos.x, 0);
        assert_eq!(pos.y, 0);
    }

    #[test]
    fn test_baseline_negative_result_clamped() {
        let calc = CoordinateCalculator::labelary();
        let y = calc.apply_baseline(0, -20, false);

        // y = 0 + (-20) + 6 = -14 → clamped to 0
        assert_eq!(y, 0);
    }

    #[test]
    fn test_custom_calculator() {
        let calc = CoordinateCalculator::custom(-10, 5);
        assert_eq!(calc.horizontal_offset, -10);
        assert_eq!(calc.vertical_calibration, 5);
    }

    #[test]
    fn test_default_uses_labelary() {
        let calc = CoordinateCalculator::default();
        assert_eq!(
            calc.horizontal_offset,
            calibration::LABELARY_HORIZONTAL_OFFSET
        );
        assert_eq!(
            calc.vertical_calibration,
            calibration::LABELARY_VERTICAL_CALIBRATION
        );
    }

    #[test]
    fn test_calculate_barcode_position_code128() {
        let calc = CoordinateCalculator::labelary();
        let (x, y) = calc.calculate_barcode_position(
            Point { x: 100, y: 200 },
            Point { x: 10, y: 20 },
            &crate::elements::BarcodeSymbology::Code128,
        );

        // x = 100 + 10 + (-8) = 102
        assert_eq!(x, 102);
        // y = 200 + 20 + 2 = 222
        assert_eq!(y, 222);
    }

    #[test]
    fn test_calculate_barcode_position_code39() {
        let calc = CoordinateCalculator::labelary();
        let (x, y) = calc.calculate_barcode_position(
            Point { x: 100, y: 200 },
            Point { x: 10, y: 20 },
            &crate::elements::BarcodeSymbology::Code39,
        );

        // x = 100 + 10 + (-8) = 102
        assert_eq!(x, 102);
        // y = 200 + 20 + 6 = 226
        assert_eq!(y, 226);
    }

    #[test]
    fn test_large_canvas_from_bottom() {
        let calc = CoordinateCalculator::labelary();
        let pos = calc.calculate_text_position(
            Point { x: 50, y: 100 },
            Point { x: 0, y: 0 },
            true,
            10000, // Very large canvas
        );

        assert_eq!(pos.x, 42); // 50 + 0 + (-8)
        assert_eq!(pos.y, 9900); // 10000 - 100
    }
}
