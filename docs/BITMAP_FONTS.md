# Bitmap Font Implementation

## Overview

This document describes the initial implementation of Zebra bitmap font rendering for pixel-perfect text output.

## Current State

### Implemented
- **Font A (9×5 dots)** - Basic ASCII characters (A-Z, 0-9, and common punctuation)
- Bitmap font rendering engine with scaling support
- Automatic fallback to TrueType for unsupported fonts
- Integration with existing drawer infrastructure

### Architecture

The bitmap font system consists of:

1. **`src/fonts/bitmap.rs`** - Core bitmap font data structures and rendering
   - `BitmapGlyph` - Individual character bitmap representation
   - `BitmapFont` - Complete font with character set
   - `render_text_bitmap()` - Rendering function with scaling support

2. **`src/fonts/mod.rs`** - Public API
   - `get_bitmap_font(name)` - Retrieve bitmap font by name
   - `RenderParams` - Configuration for rendering

3. **`src/drawers/mod.rs`** - Integration with label rendering
   - Checks if bitmap font available for requested font family
   - Uses bitmap rendering when available, falls back to TrueType otherwise

## Usage

Bitmap fonts are automatically used when available. For example:

```zpl
^XA
^FO50,50
^AA,27,15          <-- Font A with height 27, width 15
^FDHELLO WORLD^FS  <-- Will use bitmap Font A
^XZ
```

If a bitmap font is not available (e.g., Font B, C, D, E, F, G, H, 0), the system automatically falls back to TrueType rendering.

## Font Specifications

### Font A (Implemented)
- **Base size:** 9 pixels high × 5 pixels wide
- **Characters:** Uppercase letters, digits, basic punctuation
- **Scaling:** Supports integer scaling (1x, 2x, 3x, etc.)
- **Usage:** Small uppercase labels

## Benefits

1. **Pixel-perfect rendering** - Exact match with real Zebra printers for supported fonts
2. **Performance** - Bitmap rendering is faster than TrueType
3. **Authentic appearance** - Matches the dot-matrix look of real Zebra fonts
4. **Scalability** - Clean scaling for larger text sizes

## Limitations

1. **Limited character set** - Currently only Font A with basic ASCII
2. **No rotation support yet** - Text rotation not implemented
3. **Integer scaling only** - Non-integer scales not supported
4. **Missing fonts** - Fonts B, C, D, E, F, G, H, 0 still use TrueType

## Future Work

### Phase 2: Additional Fonts (Priority: Medium)

Implement remaining Zebra bitmap fonts:

- **Font 0** (15×12 dots) - Legacy font
- **Font B** (11×7 dots) - Medium
- **Font D** (18×10 dots) - Large
- **Font E** (28×15 dots) - OCR-B
- **Font F** (26×13 dots) - Extra large
- **Font G** (60×40 dots) - Huge
- **Font H** (21×13 dots) - OCR-A

### Phase 3: Enhanced Features (Priority: Low)

- Rotation support (90°, 180°, 270°)
- Extended character sets (international characters)
- Anti-aliasing option for smoother appearance at high DPI
- Configurable nearest-neighbor vs. bilinear scaling

### Phase 4: Performance Optimization

- Pre-scaled glyph caching
- SIMD optimization for rendering
- Parallel rendering of multiple glyphs

## Testing

Run bitmap font tests:
```bash
cargo test bitmap_font_tests
```

Run all tests:
```bash
cargo test
```

## Technical Notes

### Glyph Data Format

Characters are stored as binary patterns where each bit represents a pixel:
```rust
BitmapGlyph::from_pattern(5, 9, &[
    0b01110,  // Row 1: ░███░
    0b10001,  // Row 2: █░░░█
    0b10001,  // Row 3: █░░░█
    // ... more rows
])
```

### Rendering Pipeline

1. Parser extracts font family from `^A` command
2. Drawer checks if bitmap font available via `get_bitmap_font()`
3. If available, uses `render_text_bitmap()` with appropriate scaling
4. If not available, falls back to TrueType rendering

## References

- Zebra Programming Guide (ZPL II)
- Font specifications in `src/elements/font.rs`
- Original issue: #[number] - Port Zebra bitmap fonts
