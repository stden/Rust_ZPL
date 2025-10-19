//! Tests for multi-line text support with & as line separator

use rust_zpl::drawers::{Drawer, DrawerOptions};
use rust_zpl::elements::ElementKind;
use rust_zpl::parser::Parser;

#[test]
fn test_multiline_text_parsing() {
    let zpl = "^XA
^FO50,50
^A0,30,30
^FDLine 1&Line 2&Line 3^FS
^XZ";

    let mut parser = Parser::new();
    let labels = parser.parse(zpl.as_bytes()).expect("Parse failed");

    assert_eq!(labels.len(), 1);

    // Find the text element
    let text_elem = labels[0]
        .elements
        .iter()
        .find_map(|e| {
            if let ElementKind::Text(t) = &e.kind {
                Some(t)
            } else {
                None
            }
        })
        .expect("No text element found");

    // Verify the text contains the & character (not split in the element itself)
    assert_eq!(text_elem.text, "Line 1&Line 2&Line 3");
}

#[test]
fn test_multiline_text_rendering() {
    let zpl = "^XA
^FO50,50
^A0,30,30
^FDLine 1&Line 2&Line 3^FS
^XZ";

    let mut parser = Parser::new();
    let labels = parser.parse(zpl.as_bytes()).expect("Parse failed");

    let drawer = Drawer::with_options(DrawerOptions {
        label_width_mm: 101.5,
        label_height_mm: 152.25,
        dpmm: 8,
    });

    // Should render without errors
    let result = drawer.draw_label(&labels[0]);
    assert!(result.is_ok());
}

#[test]
fn test_multiline_address_from_amazon_zpl() {
    let zpl = "^XA
^A0,25,25^FO25,53^FWN^FB400,4,0,L,0^FDTest Merchant &Sweetwater, TN &United States, 37800^FS
^XZ";

    let mut parser = Parser::new();
    let labels = parser.parse(zpl.as_bytes()).expect("Parse failed");

    assert_eq!(labels.len(), 1);

    let text_elem = labels[0]
        .elements
        .iter()
        .find_map(|e| {
            if let ElementKind::Text(t) = &e.kind {
                Some(t)
            } else {
                None
            }
        })
        .expect("No text element found");

    // The text should contain & characters for line breaks
    assert!(text_elem.text.contains('&'));
    assert_eq!(
        text_elem.text,
        "Test Merchant &Sweetwater, TN &United States, 37800"
    );
}

#[test]
fn test_single_line_text_without_ampersand() {
    let zpl = "^XA
^FO50,50
^FDSingle Line^FS
^XZ";

    let mut parser = Parser::new();
    let labels = parser.parse(zpl.as_bytes()).expect("Parse failed");

    assert_eq!(labels.len(), 1);

    let text_elem = labels[0]
        .elements
        .iter()
        .find_map(|e| {
            if let ElementKind::Text(t) = &e.kind {
                Some(t)
            } else {
                None
            }
        })
        .expect("No text element found");

    assert_eq!(text_elem.text, "Single Line");
    assert!(!text_elem.text.contains('&'));
}

#[test]
fn test_empty_lines_from_consecutive_ampersands() {
    let zpl = "^XA
^FO50,50
^FDLine 1&&Line 3^FS
^XZ";

    let mut parser = Parser::new();
    let labels = parser.parse(zpl.as_bytes()).expect("Parse failed");

    let text_elem = labels[0]
        .elements
        .iter()
        .find_map(|e| {
            if let ElementKind::Text(t) = &e.kind {
                Some(t)
            } else {
                None
            }
        })
        .expect("No text element found");

    // The text should contain consecutive && for empty line
    assert_eq!(text_elem.text, "Line 1&&Line 3");
}

#[test]
fn test_trailing_ampersand() {
    let zpl = "^XA
^FO50,50
^FDHello World&^FS
^XZ";

    let mut parser = Parser::new();
    let labels = parser.parse(zpl.as_bytes()).expect("Parse failed");

    let text_elem = labels[0]
        .elements
        .iter()
        .find_map(|e| {
            if let ElementKind::Text(t) = &e.kind {
                Some(t)
            } else {
                None
            }
        })
        .expect("No text element found");

    // Trailing ampersand should be preserved
    assert_eq!(text_elem.text, "Hello World&");
}
