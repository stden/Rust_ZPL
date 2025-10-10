# Bitmap Fonts Module

Pixel-perfect Zebra bitmap font rendering for authentic label output.

## Quick Start

Bitmap fonts are used automatically when available:

```rust
use rust_zpl::parser::Parser;
use rust_zpl::drawers::Drawer;

let zpl = b"^XA^FO50,50^AA,27,15^FDHELLO^FS^XZ";
let mut parser = Parser::new();
let labels = parser.parse(zpl)?;

let drawer = Drawer::new();
let image = drawer.draw_label(&labels[0])?;
// "HELLO" rendered using bitmap Font A
```

## Supported Fonts

| Font | Size (H×W) | Status | Characters |
|------|------------|--------|------------|
| A | 9×5 | ✅ Implemented | A-Z (partial), 0-9 (partial), !.- |
| B | 11×7 | ❌ Not yet | - |
| D | 18×10 | ❌ Not yet | - |
| E | 28×15 | ❌ Not yet | - |
| F | 26×13 | ❌ Not yet | - |
| G | 60×40 | ❌ Not yet | - |
| H | 21×13 | ❌ Not yet | - |
| 0 | 15×12 | ❌ Not yet | - |

## Features

- ✅ Pixel-perfect rendering matching real Zebra printers
- ✅ Integer scaling support (1x, 2x, 3x, etc.)
- ✅ Automatic TrueType fallback for unsupported fonts
- ✅ Zero breaking changes - fully backward compatible

## API

### Get a bitmap font
```rust
use rust_zpl::fonts::get_bitmap_font;

if let Some(font) = get_bitmap_font("A") {
    // Font A is available
}
```

### Render text with bitmap font
```rust
use rust_zpl::fonts::{render_text_bitmap, RenderParams};
use image::{RgbaImage, Rgba};

let mut img = RgbaImage::new(800, 600);
let font = get_bitmap_font("A").unwrap();

let params = RenderParams {
    x: 50,
    y: 50,
    color: Rgba([0, 0, 0, 255]),
    scale_x: 2,  // 2x horizontal scaling
    scale_y: 2,  // 2x vertical scaling
};

render_text_bitmap(&mut img, "HELLO", &font, params);
```

## Testing

```bash
# Run bitmap font tests
cargo test fonts::bitmap

# Run integration tests
cargo test --test bitmap_font_tests

# Visual test with CLI
echo "^XA^FO50,50^AA,27,15^FDHELLO^FS^XZ" > test.zpl
cargo run --release -- test.zpl output.png
```

## Documentation

See [docs/BITMAP_FONTS.md](../../docs/BITMAP_FONTS.md) for detailed implementation notes.

## Future Work

- Add remaining fonts (B, D, E, F, G, H, 0)
- Rotation support (90°, 180°, 270°)
- Extended character sets
- Performance optimizations
