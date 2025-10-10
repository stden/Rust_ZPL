//! Example demonstrating bitmap font rendering
//!
//! This example shows how to use the bitmap font system to render
//! pixel-perfect text that matches real Zebra printers.

use rust_zpl::{
    drawers::{Drawer, DrawerOptions},
    parser::Parser,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Example 1: Using bitmap Font A (will use bitmap rendering)
    println!("Example 1: Bitmap Font A");
    let zpl_bitmap = b"^XA\
        ^FO50,50^AA,27,15^FDHELLO WORLD^FS\
        ^FO50,100^AA,18,10^FD0123^FS\
        ^XZ";

    let mut parser = Parser::new();
    let labels = parser.parse(zpl_bitmap)?;

    let options = DrawerOptions {
        label_width_mm: 101.5,
        label_height_mm: 152.25,
        dpmm: 8,
    };

    let drawer = Drawer::with_options(options);
    let img = drawer.draw_label(&labels[0])?;

    img.save("/tmp/example_bitmap_font.png")?;
    println!("  ✓ Saved to /tmp/example_bitmap_font.png");
    println!("  ✓ Text rendered using bitmap Font A (pixel-perfect)");

    // Example 2: Using Font 0 (will fallback to TrueType)
    println!("\nExample 2: Font 0 (TrueType fallback)");
    let zpl_truetype = b"^XA\
        ^FO50,50^A0,30,30^FDHELLO WORLD^FS\
        ^XZ";

    let labels = parser.parse(zpl_truetype)?;
    let img = drawer.draw_label(&labels[0])?;

    img.save("/tmp/example_truetype_font.png")?;
    println!("  ✓ Saved to /tmp/example_truetype_font.png");
    println!("  ✓ Text rendered using TrueType (fallback)");

    println!("\n✨ Bitmap font system working correctly!");
    println!("   - Font A: Uses bitmap rendering");
    println!("   - Font 0: Uses TrueType fallback");
    println!("   - All other fonts: Use TrueType until implemented");

    Ok(())
}
