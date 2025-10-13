//! Unit tests for the drawer/rendering module.

#![allow(clippy::field_reassign_with_default)]

use rust_zpl::{
    drawers::{Drawer, DrawerOptions},
    elements::{
        Element, ElementId, ElementKind, FontRef, GraphicBoxElement, GraphicCircleElement,
        GraphicDiagonalLineElement, ImageElement, LabelInfo, LineColor, Point, TextElement,
    },
};

fn create_test_options() -> DrawerOptions {
    DrawerOptions {
        label_width_mm: 50.0,
        label_height_mm: 50.0,
        dpmm: 8,
    }
}

#[test]
fn test_drawer_creation() {
    let drawer = Drawer::new();
    assert_eq!(drawer.options.label_width_mm, 0.0);
    assert_eq!(drawer.options.dpmm, 0);
}

#[test]
fn test_drawer_with_options() {
    let options = create_test_options();
    let drawer = Drawer::with_options(options);

    assert_eq!(drawer.options.label_width_mm, 50.0);
    assert_eq!(drawer.options.dpmm, 8);
}

#[test]
fn test_drawer_options_defaults() {
    let options = DrawerOptions::default().with_defaults();

    // Should apply Labelary defaults (812×1218 pixels at 8 dpmm)
    assert_eq!(options.label_width_mm, 101.5);
    assert_eq!(options.label_height_mm, 152.25);
    assert_eq!(options.dpmm, 8);
}

#[test]
fn test_drawer_options_pixel_dimensions() {
    let options = DrawerOptions {
        label_width_mm: 100.0,
        label_height_mm: 150.0,
        dpmm: 8,
    };

    assert_eq!(options.pixel_width(), 800);
    assert_eq!(options.pixel_height(), 1200);
}

#[test]
fn test_drawer_uses_label_dimensions() {
    let mut label = LabelInfo::default();
    label.print_width = Some(812);
    label.label_length = Some(1218);

    let drawer = Drawer::with_options(DrawerOptions::default());
    let img = drawer.draw_label(&label).expect("Failed to render");

    assert_eq!(img.width(), 812);
    assert_eq!(img.height(), 1218);
}

#[test]
fn test_render_empty_label() {
    let label = LabelInfo::default();
    let drawer = Drawer::with_options(create_test_options());

    let img = drawer.draw_label(&label).expect("Failed to render");

    assert_eq!(img.width(), 400); // 50mm * 8 dpmm
    assert_eq!(img.height(), 400);

    // Check that background is white
    let pixel = img.get_pixel(0, 0);
    assert_eq!(pixel[0], 255); // R
    assert_eq!(pixel[1], 255); // G
    assert_eq!(pixel[2], 255); // B
    assert_eq!(pixel[3], 255); // A
}

#[test]
fn test_render_single_text() {
    let mut label = LabelInfo::default();
    label.elements.push(Element::new(
        ElementId(0),
        ElementKind::Text(TextElement {
            text: "Test".to_string(),
            origin: Some(Point { x: 10, y: 10 }),
            font: None,
            orientation: None,
            reverse_print: false,
            field_block: None,
            from_bottom: false,
        }),
    ));

    let drawer = Drawer::with_options(create_test_options());
    let img = drawer.draw_label(&label).expect("Failed to render");

    // Text should be rendered - just check it doesn't panic
    assert_eq!(img.width(), 400);
}

#[test]
fn test_render_text_with_font() {
    let mut label = LabelInfo::default();
    label.elements.push(Element::new(
        ElementId(0),
        ElementKind::Text(TextElement {
            text: "Large".to_string(),
            origin: Some(Point { x: 50, y: 50 }),
            font: Some(FontRef {
                family: Some("0".to_string()),
                height: Some(48),
                width: Some(32),
            }),
            orientation: None,
            reverse_print: false,
            field_block: None,
            from_bottom: false,
        }),
    ));

    let drawer = Drawer::with_options(create_test_options());
    let img = drawer.draw_label(&label).expect("Failed to render");

    assert!(img.width() > 0);
}

#[test]
fn test_render_graphic_box_filled() {
    let mut label = LabelInfo::default();
    label.elements.push(Element::new(
        ElementId(0),
        ElementKind::GraphicBox(GraphicBoxElement {
            origin: Some(Point { x: 100, y: 100 }),
            width: 50,
            height: 50,
            border_thickness: 50, // Thick enough to fill
            line_color: None,
            reverse_print: false,
            ..Default::default()
        }),
    ));

    let drawer = Drawer::with_options(create_test_options());
    let img = drawer.draw_label(&label).expect("Failed to render");

    // Check that some pixels are black (drawn)
    let pixel_inside = img.get_pixel(110, 110);
    assert_eq!(pixel_inside[0], 0); // Should be black
}

#[test]
fn test_render_graphic_box_hollow() {
    let mut label = LabelInfo::default();
    label.elements.push(Element::new(
        ElementId(0),
        ElementKind::GraphicBox(GraphicBoxElement {
            origin: Some(Point { x: 100, y: 100 }),
            width: 100,
            height: 100,
            border_thickness: 3,
            line_color: None,
            reverse_print: false,
            ..Default::default()
        }),
    ));

    let drawer = Drawer::with_options(create_test_options());
    let img = drawer.draw_label(&label).expect("Failed to render");

    // Border should be black
    let pixel_border = img.get_pixel(100, 100);
    assert_eq!(pixel_border[0], 0);

    // Center should be white (hollow)
    let pixel_center = img.get_pixel(150, 150);
    assert_eq!(pixel_center[0], 255);
}

#[test]
fn test_render_graphic_box_with_color() {
    let mut label = LabelInfo::default();
    label.elements.push(Element::new(
        ElementId(0),
        ElementKind::GraphicBox(GraphicBoxElement {
            origin: Some(Point { x: 50, y: 50 }),
            width: 100,
            height: 100,
            border_thickness: 5,
            line_color: Some(LineColor::Black),
            reverse_print: false,
            ..Default::default()
        }),
    ));

    let drawer = Drawer::with_options(create_test_options());
    let _img = drawer.draw_label(&label).expect("Failed to render");

    // Just verify it renders without panic
}

#[test]
fn test_render_graphic_circle() {
    let mut label = LabelInfo::default();
    label.elements.push(Element::new(
        ElementId(0),
        ElementKind::GraphicCircle(GraphicCircleElement {
            origin: Some(Point { x: 120, y: 120 }),
            diameter: 40,
            border_thickness: 3,
            line_color: Some(LineColor::Black),
            reverse_print: false,
        }),
    ));

    let drawer = Drawer::with_options(create_test_options());
    let img = drawer.draw_label(&label).expect("Failed to render");

    let radius = 20; // diameter / 2
    let top_pixel = img.get_pixel((120 + radius) as u32, 120u32);
    assert_eq!(top_pixel[0], 0);
}

#[test]
fn test_render_graphic_diagonal_line() {
    let mut label = LabelInfo::default();
    label.elements.push(Element::new(
        ElementId(0),
        ElementKind::GraphicDiagonalLine(GraphicDiagonalLineElement {
            origin: Some(Point { x: 50, y: 150 }),
            width: 60,
            height: 30,
            border_thickness: 4,
            line_color: Some(LineColor::Black),
            top_to_bottom: true,
            reverse_print: false,
        }),
    ));

    let drawer = Drawer::with_options(create_test_options());
    let img = drawer.draw_label(&label).expect("Failed to render");

    // Check a pixel that should be inside the parallelogram
    // The diagonal line forms a parallelogram from (50,150) to (110,180) with thickness 4
    // At y=150 (the top edge), x ranges from 50 to 54
    let sample = img.get_pixel(52, 150);
    assert_eq!(sample[0], 0);
}

#[test]
fn test_render_graphic_circle_filled() {
    // Test that when thickness >= radius, the circle is filled
    let mut label = LabelInfo::default();
    label.elements.push(Element::new(
        ElementId(0),
        ElementKind::GraphicCircle(GraphicCircleElement {
            origin: Some(Point { x: 100, y: 100 }),
            diameter: 40,
            border_thickness: 20, // >= radius (20), should be filled
            line_color: Some(LineColor::Black),
            reverse_print: false,
        }),
    ));

    let drawer = Drawer::with_options(create_test_options());
    let img = drawer.draw_label(&label).expect("Failed to render");

    // Check center pixel should be black for filled circle
    let center = img.get_pixel(120, 120); // origin + radius
    assert_eq!(center[0], 0);
}

#[test]
fn test_render_graphic_circle_hollow() {
    // Test that hollow circles have correct thickness
    let mut label = LabelInfo::default();
    label.elements.push(Element::new(
        ElementId(0),
        ElementKind::GraphicCircle(GraphicCircleElement {
            origin: Some(Point { x: 100, y: 100 }),
            diameter: 100,
            border_thickness: 3,
            line_color: Some(LineColor::Black),
            reverse_print: false,
        }),
    ));

    let drawer = Drawer::with_options(create_test_options());
    let img = drawer.draw_label(&label).expect("Failed to render");

    // Check edge pixel should be black
    // Center is at (150, 150), radius is 50
    // Check right edge at (200, 150)
    let edge = img.get_pixel(200, 150);
    assert_eq!(edge[0], 0);
}

#[test]
fn test_render_graphic_circle_white() {
    // Test white color rendering
    let mut label = LabelInfo::default();
    label.elements.push(Element::new(
        ElementId(0),
        ElementKind::GraphicCircle(GraphicCircleElement {
            origin: Some(Point { x: 100, y: 100 }),
            diameter: 50,
            border_thickness: 5,
            line_color: Some(LineColor::White),
            reverse_print: false,
        }),
    ));

    let drawer = Drawer::with_options(create_test_options());
    let img = drawer.draw_label(&label).expect("Failed to render");

    // Check that circle edge is white (255)
    let edge = img.get_pixel(125, 100); // right edge
    assert_eq!(edge[0], 255);
}

#[test]
fn test_render_graphic_diagonal_line_bottom_to_top() {
    // Test R orientation (bottom-left to top-right, like /)
    let mut label = LabelInfo::default();
    label.elements.push(Element::new(
        ElementId(0),
        ElementKind::GraphicDiagonalLine(GraphicDiagonalLineElement {
            origin: Some(Point { x: 50, y: 150 }),
            width: 60,
            height: 30,
            border_thickness: 4,
            line_color: Some(LineColor::Black),
            top_to_bottom: false, // R orientation
            reverse_print: false,
        }),
    ));

    let drawer = Drawer::with_options(create_test_options());
    let img = drawer.draw_label(&label).expect("Failed to render");

    // Check a pixel at the bottom edge
    // The line goes from (50,180) to (110,150) with thickness 4
    // At y=180 (bottom edge), x ranges from 50 to 54
    let sample = img.get_pixel(52, 180);
    assert_eq!(sample[0], 0);
}

#[test]
fn test_render_graphic_diagonal_line_white() {
    // Test white color rendering for diagonal lines
    let mut label = LabelInfo::default();
    label.elements.push(Element::new(
        ElementId(0),
        ElementKind::GraphicDiagonalLine(GraphicDiagonalLineElement {
            origin: Some(Point { x: 50, y: 150 }),
            width: 60,
            height: 30,
            border_thickness: 4,
            line_color: Some(LineColor::White),
            top_to_bottom: true,
            reverse_print: false,
        }),
    ));

    let drawer = Drawer::with_options(create_test_options());
    let img = drawer.draw_label(&label).expect("Failed to render");

    // Check that the line is white
    let sample = img.get_pixel(52, 150);
    assert_eq!(sample[0], 255);
}

#[test]
fn test_render_multiple_elements() {
    let mut label = LabelInfo::default();

    label.elements.push(Element::new(
        ElementId(0),
        ElementKind::Text(TextElement {
            text: "Title".to_string(),
            origin: Some(Point { x: 10, y: 10 }),
            font: None,
            orientation: None,
            reverse_print: false,
            field_block: None,
            from_bottom: false,
        }),
    ));

    label.elements.push(Element::new(
        ElementId(1),
        ElementKind::GraphicBox(GraphicBoxElement {
            origin: Some(Point { x: 10, y: 40 }),
            width: 200,
            height: 3,
            border_thickness: 3,
            line_color: None,
            reverse_print: false,
            ..Default::default()
        }),
    ));

    label.elements.push(Element::new(
        ElementId(2),
        ElementKind::Text(TextElement {
            text: "Body".to_string(),
            origin: Some(Point { x: 10, y: 50 }),
            font: None,
            orientation: None,
            reverse_print: false,
            field_block: None,
            from_bottom: false,
        }),
    ));

    let drawer = Drawer::with_options(create_test_options());
    let img = drawer.draw_label(&label).expect("Failed to render");

    assert!(img.width() > 0);
    assert!(img.height() > 0);
}

#[test]
fn test_render_graphic_field_image() {
    let mut label = LabelInfo::default();
    label.elements.push(Element::new(
        ElementId(0),
        ElementKind::Image(ImageElement {
            origin: Some(Point { x: 20, y: 30 }),
            width: 8,
            height: 1,
            payload: vec![0b1111_0000],
            magnification_x: 2,
            magnification_y: 1,
            ..Default::default()
        }),
    ));

    let drawer = Drawer::with_options(create_test_options());
    let img = drawer.draw_label(&label).expect("Failed to render");

    // Magnification 2 doubles width, so expect black pixels across 4*2 columns starting at origin
    for x in 20..28 {
        let pixel = img.get_pixel(x, 30);
        assert_eq!(pixel[0], 0, "expected black pixel at x={x}");
    }

    // Following pixels should remain white (transparent area)
    let pixel = img.get_pixel(28, 30);
    assert_eq!(pixel[0], 255);
}

#[test]
fn test_render_at_different_resolutions() {
    let mut label = LabelInfo::default();
    label.elements.push(Element::new(
        ElementId(0),
        ElementKind::Text(TextElement {
            text: "Test".to_string(),
            origin: Some(Point { x: 25, y: 25 }),
            font: None,
            orientation: None,
            reverse_print: false,
            field_block: None,
            from_bottom: false,
        }),
    ));

    for dpmm in [4, 6, 8, 12, 16] {
        let options = DrawerOptions {
            label_width_mm: 50.0,
            label_height_mm: 50.0,
            dpmm,
        };
        let drawer = Drawer::with_options(options);
        let img = drawer.draw_label(&label).expect("Failed to render");

        let expected_size = (50.0 * dpmm as f64) as u32;
        assert_eq!(img.width(), expected_size);
        assert_eq!(img.height(), expected_size);
    }
}

#[test]
fn test_render_text_at_origin_zero() {
    let mut label = LabelInfo::default();
    label.elements.push(Element::new(
        ElementId(0),
        ElementKind::Text(TextElement {
            text: "Corner".to_string(),
            origin: Some(Point { x: 0, y: 0 }),
            font: None,
            orientation: None,
            reverse_print: false,
            field_block: None,
            from_bottom: false,
        }),
    ));

    let drawer = Drawer::with_options(create_test_options());
    let _img = drawer.draw_label(&label).expect("Failed to render");
}

#[test]
fn test_render_text_near_edge() {
    let mut label = LabelInfo::default();
    label.elements.push(Element::new(
        ElementId(0),
        ElementKind::Text(TextElement {
            text: "Edge".to_string(),
            origin: Some(Point { x: 380, y: 380 }),
            font: None,
            orientation: None,
            reverse_print: false,
            field_block: None,
            from_bottom: false,
        }),
    ));

    let drawer = Drawer::with_options(create_test_options());
    let _img = drawer.draw_label(&label).expect("Failed to render");
}

#[test]
fn test_render_graphic_box_zero_dimensions() {
    let mut label = LabelInfo::default();
    label.elements.push(Element::new(
        ElementId(0),
        ElementKind::GraphicBox(GraphicBoxElement {
            origin: Some(Point { x: 50, y: 50 }),
            width: 0,
            height: 100,
            border_thickness: 3,
            line_color: None,
            reverse_print: false,
            ..Default::default()
        }),
    ));

    let drawer = Drawer::with_options(create_test_options());
    let _img = drawer.draw_label(&label).expect("Should handle zero width");
}

#[test]
fn test_render_multiple_boxes() {
    let mut label = LabelInfo::default();

    for i in 0..5 {
        label.elements.push(Element::new(
            ElementId(i),
            ElementKind::GraphicBox(GraphicBoxElement {
                origin: Some(Point {
                    x: 10 + i as i32 * 50,
                    y: 10 + i as i32 * 50,
                }),
                width: 40,
                height: 40,
                border_thickness: 2,
                line_color: None,
                reverse_print: false,
                ..Default::default()
            }),
        ));
    }

    let drawer = Drawer::with_options(create_test_options());
    let img = drawer.draw_label(&label).expect("Failed to render");

    assert!(img.width() > 0);
}

#[test]
fn test_drawer_default_trait() {
    let drawer = Drawer::default();
    assert_eq!(drawer.options.label_width_mm, 0.0);
}

#[test]
fn test_drawer_options_partial_defaults() {
    let options = DrawerOptions {
        label_width_mm: 100.0, // Set
        label_height_mm: 0.0,  // Will use default
        dpmm: 0,               // Will use default
    }
    .with_defaults();

    assert_eq!(options.label_width_mm, 100.0); // Preserved
    assert_eq!(options.label_height_mm, 152.25); // Default
    assert_eq!(options.dpmm, 8); // Default
}

#[test]
fn test_label_home_offsets_text() {
    let mut label_with_home = LabelInfo::default();
    label_with_home.print_width = Some(200);
    label_with_home.label_length = Some(200);
    label_with_home.label_home = Some(Point { x: 30, y: 40 });
    label_with_home.elements.push(Element::new(
        ElementId(0),
        ElementKind::Text(TextElement {
            text: "Test".to_string(),
            origin: Some(Point { x: 0, y: 0 }),
            font: None,
            orientation: None,
            reverse_print: false,
            field_block: None,
            from_bottom: false,
        }),
    ));

    let mut label_direct = LabelInfo::default();
    label_direct.print_width = Some(200);
    label_direct.label_length = Some(200);
    label_direct.elements.push(Element::new(
        ElementId(0),
        ElementKind::Text(TextElement {
            text: "Test".to_string(),
            origin: Some(Point { x: 30, y: 40 }),
            font: None,
            orientation: None,
            reverse_print: false,
            field_block: None,
            from_bottom: false,
        }),
    ));

    let drawer = Drawer::with_options(DrawerOptions::default());
    let img_with_home = drawer
        .draw_label(&label_with_home)
        .expect("render with home");
    let img_direct = drawer.draw_label(&label_direct).expect("render direct");

    assert_eq!(img_with_home.dimensions(), img_direct.dimensions());
    let data_with_home = img_with_home.into_raw();
    let data_direct = img_direct.into_raw();
    assert_eq!(data_with_home, data_direct);
}

#[test]
fn test_label_home_offsets_box() {
    let mut label_with_home = LabelInfo::default();
    label_with_home.print_width = Some(200);
    label_with_home.label_length = Some(200);
    label_with_home.label_home = Some(Point { x: 40, y: 50 });
    label_with_home.elements.push(Element::new(
        ElementId(0),
        ElementKind::GraphicBox(GraphicBoxElement {
            origin: Some(Point { x: 0, y: 0 }),
            width: 60,
            height: 40,
            border_thickness: 2,
            line_color: None,
            reverse_print: false,
            ..Default::default()
        }),
    ));

    let mut label_direct = LabelInfo::default();
    label_direct.print_width = Some(200);
    label_direct.label_length = Some(200);
    label_direct.elements.push(Element::new(
        ElementId(0),
        ElementKind::GraphicBox(GraphicBoxElement {
            origin: Some(Point { x: 40, y: 50 }),
            width: 60,
            height: 40,
            border_thickness: 2,
            line_color: None,
            reverse_print: false,
            ..Default::default()
        }),
    ));

    let drawer = Drawer::with_options(DrawerOptions::default());
    let img_with_home = drawer
        .draw_label(&label_with_home)
        .expect("render with home");
    let img_direct = drawer.draw_label(&label_direct).expect("render direct");

    assert_eq!(img_with_home.dimensions(), img_direct.dimensions());
    assert_eq!(img_with_home.into_raw(), img_direct.into_raw());
}

#[test]
fn test_render_write_to_buffer() {
    let mut label = LabelInfo::default();
    label.elements.push(Element::new(
        ElementId(0),
        ElementKind::Text(TextElement {
            text: "Test".to_string(),
            origin: Some(Point { x: 10, y: 10 }),
            font: None,
            orientation: None,
            reverse_print: false,
            field_block: None,
            from_bottom: false,
        }),
    ));

    let drawer = Drawer::with_options(create_test_options());
    let mut buffer = std::io::Cursor::new(Vec::new());

    drawer
        .draw_label_as_png(&label, &mut buffer)
        .expect("Failed to write PNG");

    let png_data = buffer.into_inner();
    assert!(!png_data.is_empty());

    // Check PNG signature
    assert_eq!(&png_data[0..8], &[137, 80, 78, 71, 13, 10, 26, 10]);
}

#[test]
fn test_render_large_label() {
    let mut label = LabelInfo::default();

    // Add many elements
    for i in 0..100 {
        label.elements.push(Element::new(
            ElementId(i as u32),
            ElementKind::Text(TextElement {
                text: format!("Line {i}"),
                origin: Some(Point {
                    x: 10,
                    y: 10 + i * 5,
                }),
                font: None,
                orientation: None,
                reverse_print: false,
                field_block: None,
                from_bottom: false,
            }),
        ));
    }

    let drawer = Drawer::with_options(DrawerOptions {
        label_width_mm: 100.0,
        label_height_mm: 150.0,
        dpmm: 8,
    });

    let img = drawer
        .draw_label(&label)
        .expect("Failed to render large label");
    assert_eq!(img.width(), 800);
    assert_eq!(img.height(), 1200);
}
