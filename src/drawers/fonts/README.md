# Zebra Bitmap Fonts

This module implements pixel-accurate Zebra bitmap fonts for ZPL rendering.

## Overview

Zebra printers use fixed-width bitmap fonts instead of scalable TrueType fonts. This module provides implementations of the most common Zebra fonts to ensure accurate label rendering that matches real Zebra printer output.

## Implemented Fonts

### Font 0 (Default)
- **Dimensions:** 5 pixels wide × 9 pixels tall
- **Scalable:** Yes
- **Character set:** Full ASCII printable (0x20-0x7E)
- **Description:** The default Zebra font, suitable for general text

### Font A
- **Dimensions:** 5 pixels wide × 9 pixels tall  
- **Scalable:** Yes (with constraints)
- **Character set:** Full ASCII printable (0x20-0x7E)
- **Description:** Standard uppercase font, similar to Font 0

### Font B
- **Dimensions:** 7 pixels wide × 11 pixels tall
- **Scalable:** Yes (with constraints)
- **Character set:** Full ASCII printable (0x20-0x7E)
- **Description:** Larger font with better readability

## Architecture

The bitmap font implementation consists of three main components:

1. **`zebra_fonts.rs`** - Font metadata and loading logic
2. **`font_data.rs`** - Raw bitmap data for each font
3. **Drawer integration** - Rendering logic in `src/drawers/mod.rs`

## Font Rendering

Bitmap fonts are rendered pixel-by-pixel with integer scaling:

```rust
// Example: Render "Hello" with Font 0 at 3x scale
let font = get_zebra_font("0").unwrap();
draw_bitmap_text(&mut img, "Hello", &font, x, y, 3, 3, black);
```

### Scaling

Fonts can be scaled by integer multiples:
- Scale 1× = original size (5×9 for Font 0)
- Scale 2× = double size (10×18 for Font 0)  
- Scale 3× = triple size (15×27 for Font 0)

Non-integer scaling rounds to the nearest integer multiplier.

## Character Matrix Format

Each character is stored as a vector of bytes, one byte per row:

```rust
// Example: Letter 'A' in Font 0 (5×9)
vec![
    0b01110000,  // .###....
    0b10001000,  // #...#...
    0b10001000,  // #...#...
    0b10001000,  // #...#...
    0b11111000,  // #####...
    0b10001000,  // #...#...
    0b10001000,  // #...#...
    0b10001000,  // #...#...
    0b00000000,  // ........
]
```

Pixels are packed in the high bits (MSB first), reading left to right.

## Adding New Fonts

To add a new Zebra font:

1. Add the font dimensions to `zebra_fonts.rs`:
   ```rust
   fn build_font_c() -> ZebraFont {
       let mut font = ZebraFont::new("C", 10, 18, 15);
       // ... add glyphs
       font
   }
   ```

2. Add bitmap data to `font_data.rs`:
   ```rust
   pub fn build_complete_font_c() -> HashMap<char, Vec<u8>> {
       // ... character bitmaps
   }
   ```

3. Register in `get_zebra_font()`:
   ```rust
   pub fn get_zebra_font(name: &str) -> Option<ZebraFont> {
       match name {
           "C" => Some(build_font_c()),
           // ...
       }
   }
   ```

## Testing

Run font-specific tests:
```bash
cargo test test_bitmap_font
cargo test test_text_rendering_with_bitmap_fonts
```

## Limitations

- Only basic ASCII characters (0x20-0x7E) are currently implemented
- Extended character sets (Unicode, special symbols) fall back to TrueType rendering
- Some advanced ZPL font features (smooth fonts, downloaded fonts) are not yet supported

## Future Improvements

- [ ] Port fonts C, D, E, F, G, H
- [ ] Add extended character sets (Latin-1, Unicode)
- [ ] Implement font rotation (90°, 180°, 270°)
- [ ] Support for downloaded custom fonts (^DY)
- [ ] Anti-aliasing option for smoother output

## References

- [ZPL Programming Guide](https://www.zebra.com/content/dam/zebra/manuals/printers/common/programming/zpl-zbi2-pm-en.pdf)
- Section: "Font Commands" (^A command)
- Section: "Bitmap Fonts" specifications
