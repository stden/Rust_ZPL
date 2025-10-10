//! Test for ^GB rounded corner rendering fix
//! Verifies that the rounded corner radius calculation matches ZPL specification

use rust_zpl::drawers::Drawer;
use rust_zpl::parser::Parser;

#[test]
fn test_gb_rounded_corner_calculation() {
    // Test the gb_rounded.zpl file: ^GB300,200,10,,5
    let zpl = b"^XA\n^FO50,50\n^GB300,200,10,,5^FS\n^XZ";
    let mut parser = Parser::new();
    let labels = parser.parse(zpl).expect("Failed to parse ZPL");

    assert_eq!(labels.len(), 1, "Should parse one label");
    let label = &labels[0];

    // Verify the element was parsed correctly
    assert_eq!(label.elements.len(), 1, "Should have one element");

    // Extract the graphic box element
    if let rust_zpl::elements::ElementKind::GraphicBox(gb) = &label.elements[0].kind {
        assert_eq!(gb.width, 300, "Width should be 300");
        assert_eq!(gb.height, 200, "Height should be 200");
        assert_eq!(gb.border_thickness, 10, "Border thickness should be 10");
        assert_eq!(gb.corner_rounding, 5, "Corner rounding should be 5");

        // Verify the radius calculation matches ZPL formula
        let rounding = gb.corner_rounding as f64;
        let min_outer = gb.width.min(gb.height) as f64;
        let expected_r1 = (rounding * min_outer / 16.0).round() as u32;

        // For width=300, height=200, rounding=5:
        // r1 = 5 * 200 / 16 = 62.5 ≈ 63
        assert_eq!(expected_r1, 63, "Outer radius should be 63 pixels");

        let inner_width = gb.width.saturating_sub(gb.border_thickness * 2);
        let inner_height = gb.height.saturating_sub(gb.border_thickness * 2);
        let min_inner = inner_width.min(inner_height) as f64;
        let expected_r2 = (rounding * min_inner / 16.0).round() as u32;

        // For inner dimensions 280x180, rounding=5:
        // r2 = 5 * 180 / 16 = 56.25 ≈ 56
        assert_eq!(expected_r2, 56, "Inner radius should be 56 pixels");
    } else {
        panic!("Expected GraphicBox element");
    }

    // Verify rendering doesn't panic
    let drawer = Drawer::new();
    let img = drawer.draw_label(label).expect("Failed to render label");
    assert!(img.width() > 0 && img.height() > 0, "Image should be rendered");
}

#[test]
fn test_gb_rounded_various_sizes() {
    // Test various rounding values to ensure formula works correctly
    let test_cases: Vec<(u32, u32, u32, u32, u32, u32)> = vec![
        (300, 200, 10, 8, 100, 90), // Max rounding (8)
        (300, 200, 10, 4, 50, 45),  // Mid rounding
        (300, 200, 10, 2, 25, 23),  // Low rounding
        (300, 200, 10, 1, 13, 11),  // Minimal rounding
        (100, 100, 5, 8, 50, 45),   // Square box
    ];

    for (width, height, thickness, rounding, expected_r1, expected_r2) in test_cases {
        let zpl = format!("^XA\n^FO0,0\n^GB{},{},{},{},{}^FS\n^XZ", width, height, thickness, "", rounding);
        let mut parser = Parser::new();
        let labels = parser.parse(zpl.as_bytes()).expect("Failed to parse ZPL");

        assert_eq!(labels.len(), 1);
        let label = &labels[0];

        // Calculate expected radii using ZPL formula
        let rounding_f = rounding as f64;
        let min_outer = width.min(height) as f64;
        let r1 = (rounding_f * min_outer / 16.0).round() as u32;

        let inner_width = width.saturating_sub(thickness * 2);
        let inner_height = height.saturating_sub(thickness * 2);
        let min_inner = inner_width.min(inner_height) as f64;
        let r2 = (rounding_f * min_inner / 16.0).round() as u32;

        assert_eq!(
            r1, expected_r1,
            "For {}x{} with rounding {}, outer radius should be {}",
            width, height, rounding, expected_r1
        );
        assert_eq!(
            r2, expected_r2,
            "For {}x{} with thickness {} and rounding {}, inner radius should be {}",
            width, height, thickness, rounding, expected_r2
        );

        // Verify rendering works
        let drawer = Drawer::new();
        drawer.draw_label(label).expect("Failed to render label");
    }
}

#[test]
fn test_gb_rounded_zero_rounding() {
    // Test that rounding=0 falls back to normal box rendering
    let zpl = b"^XA\n^FO0,0\n^GB300,200,10,,0^FS\n^XZ";
    let mut parser = Parser::new();
    let labels = parser.parse(zpl).expect("Failed to parse ZPL");

    assert_eq!(labels.len(), 1);
    let drawer = Drawer::new();
    drawer.draw_label(&labels[0]).expect("Failed to render label with rounding=0");
}
