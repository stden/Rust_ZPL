//! Integration test for bitmap font rendering

use image::Rgba;
use rust_zpl::drawers::{Drawer, DrawerOptions};
use rust_zpl::parser::Parser;

#[test]
fn test_bitmap_font_a_rendering() {
    // ZPL with Font A
    let zpl = b"^XA^FO50,50^AA,27,15^FDHELLO^FS^XZ";

    let mut parser = Parser::new();
    let labels = parser.parse(zpl).expect("Should parse successfully");

    assert_eq!(labels.len(), 1, "Should parse one label");

    let label = &labels[0];
    assert_eq!(label.elements.len(), 1, "Should have one text element");

    // Render the label
    let options = DrawerOptions {
        label_width_mm: 101.5,
        label_height_mm: 152.25,
        dpmm: 8,
    };

    let drawer = Drawer::with_options(options);
    let result = drawer.draw_label(&label);

    assert!(result.is_ok(), "Should render successfully");

    let img = result.unwrap();

    // Verify image was created with correct dimensions
    assert_eq!(img.width(), 812);
    assert_eq!(img.height(), 1218);

    // Check that some black pixels were rendered (text should be visible)
    let black = Rgba([0u8, 0u8, 0u8, 255u8]);
    let mut has_text = false;

    // Check a region where text should be (around x=50-100, y=50-80)
    for y in 50..80 {
        for x in 50..100 {
            if x < img.width() && y < img.height() {
                if img.get_pixel(x, y) == &black {
                    has_text = true;
                    break;
                }
            }
        }
        if has_text {
            break;
        }
    }

    assert!(has_text, "Should have rendered some text pixels");
}

#[test]
fn test_bitmap_font_fallback_to_truetype() {
    // ZPL with Font 0 (not implemented as bitmap, should use TrueType)
    let zpl = b"^XA^FO50,50^A0,30,30^FDTEST^FS^XZ";

    let mut parser = Parser::new();
    let labels = parser.parse(zpl).expect("Should parse successfully");

    assert_eq!(labels.len(), 1);

    let label = &labels[0];
    let drawer = Drawer::new();
    let result = drawer.draw_label(&label);

    assert!(result.is_ok(), "Should render with TrueType fallback");
}
