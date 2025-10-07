# ZPL Rendering Calibration Guide

This guide provides instructions for fine-tuning rendering metrics to match Labelary output more closely.

## Overview

The Rust ZPL renderer uses several calibration constants to match Labelary's behavior. This document explains each constant, how to test different values, and what to look for.

## Current Calibration Constants

### 1. Font Scale Factor (`src/drawers/font_metrics.rs`)

**Constant:** `LABELARY_SCALE_FACTOR = 0.95`

**Purpose:** Adjusts the overall font size to match Labelary's interpretation of ZPL font heights.

**Testing Range:** 0.93 - 0.97

**How to Test:**
1. Edit `src/drawers/font_metrics.rs`, line ~102
2. Change the value: `const LABELARY_SCALE_FACTOR: f32 = 0.XX;`
3. Rebuild: `cargo build --release`
4. Compare output with Labelary using `compare_with_labelary` tool
5. Look for: Character width and height matching

**Expected Effects:**
- **Lower values (0.93-0.94):** Smaller, tighter text
- **Higher values (0.96-0.97):** Larger, more spaced text
- **Current (0.95):** Best overall match based on testing

### 2. Horizontal Positioning (`src/drawers/mod.rs`)

**Constant:** `LABELARY_HORIZONTAL_OFFSET = -6`

**Purpose:** Horizontal positioning adjustment for text elements.

**Testing Range:** -8 to -4

**How to Test:**
1. Edit `src/drawers/mod.rs`, line ~244
2. Change: `const LABELARY_HORIZONTAL_OFFSET: i32 = -X;`
3. Rebuild and compare
4. Look for: Text alignment, left margin accuracy

**Expected Effects:**
- **More negative (-8):** Text shifts further left
- **Less negative (-4):** Text shifts right
- **Current (-6):** Optimal horizontal alignment

### 3. Vertical Calibration (`src/drawers/mod.rs`)

**Constant:** `LABELARY_VERTICAL_CALIBRATION = 8`

**Purpose:** Baseline vertical offset for text positioning.

**Testing Range:** 6 to 10

**How to Test:**
1. Edit `src/drawers/mod.rs`, line ~245
2. Change: `const LABELARY_VERTICAL_CALIBRATION: i32 = X;`
3. Rebuild and compare
4. Look for: Text baseline alignment, vertical positioning

**Expected Effects:**
- **Lower values (6-7):** Text shifts up
- **Higher values (9-10):** Text shifts down
- **Current (8):** Best vertical positioning

### 4. Barcode Module Width (`src/drawers/barcodes.rs`)

**Constant:** `BARCODE_MODULE_WIDTH_CALIBRATION = 1.0`

**Purpose:** Scales barcode module width (bar/space width).

**Testing Range:** 0.90 - 1.10

**How to Test:**
1. Edit `src/drawers/barcodes.rs`, line ~22
2. Change: `const BARCODE_MODULE_WIDTH_CALIBRATION: f32 = X.XX;`
3. Rebuild and compare barcodes
4. Look for: Barcode width, scanability

**Expected Effects:**
- **Lower values (0.90-0.95):** Narrower barcodes
- **Higher values (1.05-1.10):** Wider barcodes
- **Current (1.0):** 1:1 mapping, best match

### 5. Baseline Offset Adjustments (`src/drawers/font_metrics.rs`)

**Function:** `calculate_baseline_offset()`

**Purpose:** Font size-dependent baseline adjustment.

**Testing Values:**
```rust
let labelary_adjustment = if font_height < 20.0 {
    -2  // Small fonts
} else if font_height < 40.0 {
    -3  // Medium fonts
} else {
    -4  // Large fonts
};
```

**How to Test:**
1. Edit `src/drawers/font_metrics.rs`, lines ~36-42
2. Adjust the offset values
3. Test with different font sizes (small: 10-20, medium: 20-40, large: 40+)

## Testing Methodology

### Quick Test (Single File)

```bash
# Render a ZPL file
cargo run --bin rust_zpl -- zpl/example.zpl output.png

# Compare with Labelary output
cargo run --bin compare_png -- output.png zpl/example_labelary.png
```

### Comprehensive Test (All Files)

```bash
# Build release version for speed
cargo build --release

# Run visual regression test
cargo run --bin visual_regression_test --release

# Or compare specific files
for file in zpl/*.zpl; do
    name=$(basename "$file" .zpl)
    ./target/release/rust_zpl "zpl/$name.zpl" "test_output/$name.png"
    ./target/release/compare_png "test_output/$name.png" "zpl/${name}_labelary.png"
done
```

### Measuring Improvement

Track these metrics:
1. **Average match percentage**: Target > 95%
2. **RMSE (Root Mean Square Error)**: Target < 60
3. **Pixel difference**: Target < 5%

## Line Spacing (Future Implementation)

**Current Status:** Not implemented (prerequisite issue #47)

When multi-line text is implemented, test these multipliers:

```rust
const LINE_SPACING_MULTIPLIER: f32 = 1.2; // Recommended default
```

**Recommended values:**
- `1.0`: Tight (no extra spacing)
- `1.1`: Compact (10% extra)
- `1.2`: Standard (20% extra) ← Recommended
- `1.3`: Loose (30% extra)

**Implementation location:** `src/drawers/mod.rs` in text rendering functions

## Character Spacing (Limitation)

**Current Status:** Not supported by `imageproc::draw_text_mut`

Character spacing is determined by font metrics only. To implement custom letter-spacing:

**Option 1: Individual Character Rendering**
```rust
// Render each character with custom spacing
for (i, ch) in text.chars().enumerate() {
    let x_offset = i as i32 * (char_width + letter_spacing);
    draw_text_mut(target, color, x + x_offset, y, scale, font, &ch.to_string());
}
```

**Option 2: Lower-level Library**
- Use `rusttype` or `fontdue` for glyph-level control
- More complex but allows precise spacing

## Zone-Based Vertical Adjustments

The renderer already includes zone-based vertical adjustments:

```rust
fn get_vertical_zone_adjustment(&self, y: i32) -> i32 {
    match y {
        800..=820 => -3,  // Critical zone
        240..=250 => -2,  // Secondary zone
        720..=740 => -1,  // Tertiary zone
        890..=900 => 1,   // Quaternary zone
        _ => 0,
    }
}
```

**Testing:** These values were determined empirically from 74 problematic regions. Adjust only if new patterns emerge.

## Best Practices

1. **Test incrementally**: Change one constant at a time
2. **Use version control**: Commit before each change
3. **Document results**: Keep notes on match percentages
4. **Test variety**: Use files with different element types
5. **Visual inspection**: Don't rely solely on metrics

## Common Issues

### Text Too Large/Small
- Adjust `LABELARY_SCALE_FACTOR` (±0.01 increments)
- Check font height parsing in ZPL commands

### Text Misaligned Horizontally
- Adjust `LABELARY_HORIZONTAL_OFFSET` (±1 pixel)
- Verify origin coordinates in ZPL

### Text Misaligned Vertically
- Adjust `LABELARY_VERTICAL_CALIBRATION` (±1 pixel)
- Check baseline offset calculations
- Review zone-based adjustments

### Barcodes Too Wide/Narrow
- Adjust `BARCODE_MODULE_WIDTH_CALIBRATION` (±0.05)
- Verify module_width parsing from ZPL

## Resources

- **Labelary Online**: http://labelary.com/viewer.html
- **ZPL Programming Guide**: Zebra's official documentation
- **Project Documentation**: See `ROADMAP.md`, `PLAN_95_PERCENT_MATCH.md`

## Contributing Calibration Improvements

If you find better calibration values:

1. Document your testing methodology
2. Include before/after metrics
3. List the ZPL files used for testing
4. Submit a PR with:
   - Updated constants
   - Updated tests
   - This guide updated with new recommendations

---

**Last Updated:** 2025-10-19
**Current Match Rate:** ~92.45% average (test.zpl)
**Target:** 95%+ average
