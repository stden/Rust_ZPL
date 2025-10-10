//! Integration tests for end-to-end ZPL processing.

use rust_zpl::{
    drawers::{Drawer, DrawerOptions},
    elements::ElementKind,
    parser::Parser,
};

#[test]
fn test_simple_hello_world() {
    let zpl = b"^XA^FO50,50^FDHello World^FS^XZ";
    let mut parser = Parser::new();
    let labels = parser.parse(zpl).expect("Failed to parse");

    assert_eq!(labels.len(), 1);
    assert_eq!(labels[0].elements.len(), 1);

    match &labels[0].elements[0].kind {
        ElementKind::Text(te) => {
            assert_eq!(te.text, "Hello World");
            assert_eq!(te.origin.unwrap().x, 50);
            assert_eq!(te.origin.unwrap().y, 50);
        }
        _ => panic!("Expected text element"),
    }
}

#[test]
fn test_multiple_text_fields() {
    let zpl = b"^XA\
        ^FO10,20^FDFirst Line^FS\
        ^FO10,50^FDSecond Line^FS\
        ^FO10,80^FDThird Line^FS\
        ^XZ";
    let mut parser = Parser::new();
    let labels = parser.parse(zpl).expect("Failed to parse");

    assert_eq!(labels.len(), 1);
    assert_eq!(labels[0].elements.len(), 3);

    let texts = ["First Line", "Second Line", "Third Line"];
    let y_positions = [20, 50, 80];

    for (i, element) in labels[0].elements.iter().enumerate() {
        match &element.kind {
            ElementKind::Text(te) => {
                assert_eq!(te.text, texts[i]);
                assert_eq!(te.origin.unwrap().y, y_positions[i]);
            }
            _ => panic!("Expected text element at index {i}"),
        }
    }
}

#[test]
fn test_text_with_font() {
    let zpl = b"^XA^FO100,100^A0,30,20^FDScaled Text^FS^XZ";
    let mut parser = Parser::new();
    let labels = parser.parse(zpl).expect("Failed to parse");

    assert_eq!(labels[0].elements.len(), 1);
    match &labels[0].elements[0].kind {
        ElementKind::Text(te) => {
            assert_eq!(te.text, "Scaled Text");
            let font = te.font.as_ref().expect("Font should be set");
            assert_eq!(font.height, Some(30));
            assert_eq!(font.width, Some(20));
        }
        _ => panic!("Expected text element"),
    }
}

#[test]
fn test_graphic_boxes() {
    let zpl = b"^XA\
        ^FO10,10^GB100,50,3^FS\
        ^FO150,10^GB200,100,5^FS\
        ^XZ";
    let mut parser = Parser::new();
    let labels = parser.parse(zpl).expect("Failed to parse");

    assert_eq!(labels[0].elements.len(), 2);

    match &labels[0].elements[0].kind {
        ElementKind::GraphicBox(gb) => {
            assert_eq!(gb.width, 100);
            assert_eq!(gb.height, 50);
            assert_eq!(gb.border_thickness, 3);
        }
        _ => panic!("Expected graphic box"),
    }

    match &labels[0].elements[1].kind {
        ElementKind::GraphicBox(gb) => {
            assert_eq!(gb.width, 200);
            assert_eq!(gb.height, 100);
            assert_eq!(gb.border_thickness, 5);
        }
        _ => panic!("Expected graphic box"),
    }
}

#[test]
fn test_mixed_elements() {
    let zpl = b"^XA\
        ^FO50,50^FDTitle Text^FS\
        ^FO50,100^GB300,2,2^FS\
        ^FO50,120^FDBody Text^FS\
        ^FO50,150^GB300,100,3^FS\
        ^XZ";
    let mut parser = Parser::new();
    let labels = parser.parse(zpl).expect("Failed to parse");

    assert_eq!(labels[0].elements.len(), 4);

    // Check element types in order
    assert!(matches!(labels[0].elements[0].kind, ElementKind::Text(_)));
    assert!(matches!(
        labels[0].elements[1].kind,
        ElementKind::GraphicBox(_)
    ));
    assert!(matches!(labels[0].elements[2].kind, ElementKind::Text(_)));
    assert!(matches!(
        labels[0].elements[3].kind,
        ElementKind::GraphicBox(_)
    ));
}

#[test]
fn test_multiple_labels() {
    let zpl = b"^XA^FO10,10^FDLabel 1^FS^XZ^XA^FO20,20^FDLabel 2^FS^XZ";
    let mut parser = Parser::new();
    let labels = parser.parse(zpl).expect("Failed to parse");

    assert_eq!(labels.len(), 2);

    match &labels[0].elements[0].kind {
        ElementKind::Text(te) => assert_eq!(te.text, "Label 1"),
        _ => panic!("Expected text in label 1"),
    }

    match &labels[1].elements[0].kind {
        ElementKind::Text(te) => assert_eq!(te.text, "Label 2"),
        _ => panic!("Expected text in label 2"),
    }
}

#[test]
fn test_empty_label() {
    let zpl = b"^XA^XZ";
    let mut parser = Parser::new();
    let labels = parser.parse(zpl).expect("Failed to parse");

    assert_eq!(labels.len(), 1);
    assert_eq!(labels[0].elements.len(), 0);
}

#[test]
fn test_field_block() {
    let zpl = b"^XA^FO50,50^FB200,5,0,C^FDCentered Text^FS^XZ";
    let mut parser = Parser::new();
    let labels = parser.parse(zpl).expect("Failed to parse");

    assert_eq!(labels[0].elements.len(), 1);
    match &labels[0].elements[0].kind {
        ElementKind::Text(te) => {
            assert_eq!(te.text, "Centered Text");
            // Field block parameters are stored in state, not in element
        }
        _ => panic!("Expected text element"),
    }
}

#[test]
fn test_barcode_configuration() {
    let zpl = b"^XA^FO100,100^BCN,100,Y,N,N^FD123456^FS^XZ";
    let mut parser = Parser::new();
    let labels = parser.parse(zpl).expect("Failed to parse");

    // Currently, barcode rendering is not implemented, so text is rendered
    assert_eq!(labels[0].elements.len(), 1);
}

#[test]
fn test_drawer_renders_without_panic() {
    let zpl = b"^XA^FO50,50^FDTest^FS^FO100,100^GB200,100,3^FS^XZ";
    let mut parser = Parser::new();
    let labels = parser.parse(zpl).expect("Failed to parse");

    let options = DrawerOptions {
        label_width_mm: 101.6,
        label_height_mm: 152.4,
        dpmm: 8,
    };
    let drawer = Drawer::with_options(options);

    let img = drawer.draw_label(&labels[0]).expect("Failed to render");

    // Check image dimensions
    assert_eq!(img.width(), 812); // 101.6mm * 8 dpmm ≈ 812 pixels
    assert_eq!(img.height(), 1219); // 152.4mm * 8 dpmm ≈ 1219 pixels
}

#[test]
fn test_drawer_different_resolutions() {
    let zpl = b"^XA^FO10,10^FDTest^FS^XZ";
    let mut parser = Parser::new();
    let labels = parser.parse(zpl).expect("Failed to parse");

    for dpmm in [4, 6, 8, 12] {
        let options = DrawerOptions {
            label_width_mm: 50.0,
            label_height_mm: 50.0,
            dpmm,
        };
        let drawer = Drawer::with_options(options);
        let img = drawer.draw_label(&labels[0]).expect("Failed to render");

        assert_eq!(img.width(), (50.0 * dpmm as f64) as u32);
        assert_eq!(img.height(), (50.0 * dpmm as f64) as u32);
    }
}

#[test]
fn test_case_insensitive_commands() {
    let zpl_upper = b"^XA^FO50,50^FDTest^FS^XZ";
    let zpl_lower = b"^xa^fo50,50^fdTest^fs^xz";
    let zpl_mixed = b"^Xa^Fo50,50^FdTest^Fs^Xz";

    let mut parser = Parser::new();

    let labels_upper = parser.parse(zpl_upper).expect("Failed to parse uppercase");
    let labels_lower = parser.parse(zpl_lower).expect("Failed to parse lowercase");
    let labels_mixed = parser.parse(zpl_mixed).expect("Failed to parse mixed case");

    assert_eq!(labels_upper.len(), 1);
    assert_eq!(labels_lower.len(), 1);
    assert_eq!(labels_mixed.len(), 1);

    // All should produce the same text
    for labels in [labels_upper, labels_lower, labels_mixed] {
        match &labels[0].elements[0].kind {
            ElementKind::Text(te) => assert_eq!(te.text, "Test"),
            _ => panic!("Expected text element"),
        }
    }
}

#[test]
fn test_error_missing_start() {
    let zpl = b"^FO50,50^FDTest^FS^XZ";
    let mut parser = Parser::new();
    let result = parser.parse(zpl);

    assert!(result.is_err(), "Should fail without ^XA");
}

#[test]
fn test_error_missing_end() {
    let zpl = b"^XA^FO50,50^FDTest^FS";
    let mut parser = Parser::new();
    let result = parser.parse(zpl);

    // This should succeed but produce no labels (missing ^XZ)
    assert!(result.is_ok());
    assert_eq!(result.unwrap().len(), 0);
}

#[test]
fn test_special_characters_in_text() {
    let zpl = b"^XA^FO10,10^FDPrice: $19.99!^FS^XZ";
    let mut parser = Parser::new();
    let labels = parser.parse(zpl).expect("Failed to parse");

    match &labels[0].elements[0].kind {
        ElementKind::Text(te) => assert_eq!(te.text, "Price: $19.99!"),
        _ => panic!("Expected text element"),
    }
}

#[test]
fn test_origin_persistence() {
    // Origin is reset after ^FS, so second field needs new ^FO
    let zpl = b"^XA^FO100,200^FDFirst^FS^FO100,250^FDSecond^FS^XZ";
    let mut parser = Parser::new();
    let labels = parser.parse(zpl).expect("Failed to parse");

    assert_eq!(labels[0].elements.len(), 2);

    // First text element at (100, 200)
    match &labels[0].elements[0].kind {
        ElementKind::Text(te) => {
            assert_eq!(te.origin.unwrap().x, 100);
            assert_eq!(te.origin.unwrap().y, 200);
            assert_eq!(te.text, "First");
        }
        _ => panic!("Expected text element"),
    }

    // Second text element at (100, 250)
    match &labels[0].elements[1].kind {
        ElementKind::Text(te) => {
            assert_eq!(te.origin.unwrap().x, 100);
            assert_eq!(te.origin.unwrap().y, 250);
            assert_eq!(te.text, "Second");
        }
        _ => panic!("Expected text element"),
    }
}

#[test]
fn test_font_persistence() {
    // Test that ^A sets font for the current field
    // Note: ^CF (Change Default Font) is not yet implemented, so we test field-level fonts
    let zpl = b"^XA^FO10,10^A0,30,20^FDFirst^FS^FO10,50^A0,40,25^FDSecond^FS^XZ";
    let mut parser = Parser::new();
    let labels = parser.parse(zpl).expect("Failed to parse");

    let text_elements: Vec<_> = labels[0]
        .elements
        .iter()
        .filter_map(|e| match &e.kind {
            ElementKind::Text(te) => Some(te),
            _ => None,
        })
        .collect();

    assert_eq!(text_elements.len(), 2);

    // First field with font 30x20
    let font1 = text_elements[0].font.as_ref().expect("Font should be set");
    assert_eq!(font1.height, Some(30));
    assert_eq!(font1.width, Some(20));
    assert_eq!(text_elements[0].text, "First");

    // Second field with font 40x25
    let font2 = text_elements[1].font.as_ref().expect("Font should be set");
    assert_eq!(font2.height, Some(40));
    assert_eq!(font2.width, Some(25));
    assert_eq!(text_elements[1].text, "Second");
}

#[test]
fn test_whitespace_handling() {
    // ZPL with newlines between commands (but no leading spaces)
    let zpl = b"^XA\n^FO50,50\n^FDTest\n^FS\n^XZ";
    let mut parser = Parser::new();
    let labels = parser.parse(zpl).expect("Should handle whitespace");

    assert_eq!(labels.len(), 1);
    match &labels[0].elements[0].kind {
        ElementKind::Text(te) => assert_eq!(te.text, "Test"),
        _ => panic!("Expected text element"),
    }
}

#[test]
fn test_code128_mode_rendering() {
    use rust_zpl::elements::{BarcodeElement, BarcodeSymbology, Element, ElementId, Point};

    // Test that different modes can be rendered without errors
    let modes = vec!["A", "D", "N", "U"];

    for mode in modes {
        let barcode = BarcodeElement {
            symbology: BarcodeSymbology::Code128,
            data: b"123456789".to_vec(),
            origin: Some(Point { x: 0, y: 0 }),
            height: Some(100),
            module_width: Some(2),
            mode: Some(mode.to_string()),
            orientation: None,
            print_interpretation: None,
            print_above: None,
        };

        let mut label = rust_zpl::elements::LabelInfo::default();
        label
            .elements
            .push(Element::new(ElementId(0), ElementKind::Barcode(barcode)));

        let drawer = Drawer::new();

        // Should render without panicking
        let result = drawer.draw_label(&label);
        assert!(
            result.is_ok(),
            "Failed to render mode {}: {:?}",
            mode,
            result.err()
        );
    }
}

#[test]
fn test_code128_mode_a_with_fnc1() {
    let zpl = b"^XA^FO50,50^BCN,100,Y,N,N,A^FD>;123456^FS^XZ";
    let mut parser = Parser::new();
    let labels = parser.parse(zpl).expect("Failed to parse");

    assert_eq!(labels[0].elements.len(), 1);
    match &labels[0].elements[0].kind {
        ElementKind::Barcode(barcode) => {
            assert_eq!(barcode.height, Some(100));
            assert_eq!(barcode.mode, Some("A".to_string()));
            assert_eq!(String::from_utf8_lossy(&barcode.data), ">;123456");
        }
        _ => panic!("Expected barcode element"),
    }

    // Render it to ensure no panic
    let drawer = Drawer::new();
    let result = drawer.draw_label(&labels[0]);
    assert!(result.is_ok());
}

#[test]
fn test_code128_mode_u_adds_fnc1() {
    let zpl = b"^XA^FO50,50^BCN,100,N,N,N,U^FD123456^FS^XZ";
    let mut parser = Parser::new();
    let labels = parser.parse(zpl).expect("Failed to parse");

    assert_eq!(labels[0].elements.len(), 1);
    match &labels[0].elements[0].kind {
        ElementKind::Barcode(barcode) => {
            assert_eq!(barcode.mode, Some("U".to_string()));
            // Data should be plain digits, FNC1 is added during rendering
            assert_eq!(String::from_utf8_lossy(&barcode.data), "123456");
        }
        _ => panic!("Expected barcode element"),
    }

    // Render it to ensure no panic
    let drawer = Drawer::new();
    let result = drawer.draw_label(&labels[0]);
    assert!(result.is_ok());
}

#[test]
fn test_field_value_command() {
    let zpl = b"^XA^FO50,50^A0,30^FVTest Value^FS^XZ";
    let mut parser = Parser::new();
    let labels = parser.parse(zpl).expect("should parse ^FV");
    
    assert_eq!(labels.len(), 1);
    assert_eq!(labels[0].elements.len(), 1);
    
    match &labels[0].elements[0].kind {
        ElementKind::Text(t) => assert_eq!(t.text, "Test Value"),
        _ => panic!("Expected text element"),
    }
}

#[test]
fn test_field_hex_command() {
    let zpl = b"^XA^FO50,50^A0,30^FH^FD_41_42_43^FS^XZ";
    let mut parser = Parser::new();
    let labels = parser.parse(zpl).expect("should parse ^FH");
    
    assert_eq!(labels.len(), 1);
    assert_eq!(labels[0].elements.len(), 1);
    
    match &labels[0].elements[0].kind {
        ElementKind::Text(t) => assert_eq!(t.text, "ABC"),
        _ => panic!("Expected text element"),
    }
}

#[test]
fn test_field_reverse_command() {
    let zpl = b"^XA^FO50,50^FR^A0,30^FDReversed^FS^XZ";
    let mut parser = Parser::new();
    let labels = parser.parse(zpl).expect("should parse ^FR");
    
    assert_eq!(labels.len(), 1);
    assert_eq!(labels[0].elements.len(), 1);
    
    match &labels[0].elements[0].kind {
        ElementKind::Text(t) => {
            assert_eq!(t.text, "Reversed");
            assert!(t.reverse_print);
        }
        _ => panic!("Expected text element"),
    }
}

#[test]
fn test_label_reverse_command() {
    let zpl = b"^XA^LRY^FO50,50^A0,30^FDWhite on Black^FS^XZ";
    let mut parser = Parser::new();
    let labels = parser.parse(zpl).expect("should parse ^LR");
    
    assert_eq!(labels.len(), 1);
    assert!(labels[0].label_reverse);
}

#[test]
fn test_field_typeset_command() {
    let zpl = b"^XA^FT100,200^A0,30^FDTypeset Text^FS^XZ";
    let mut parser = Parser::new();
    let labels = parser.parse(zpl).expect("should parse ^FT");
    
    assert_eq!(labels.len(), 1);
    assert_eq!(labels[0].elements.len(), 1);
    
    match &labels[0].elements[0].kind {
        ElementKind::Text(t) => {
            assert_eq!(t.text, "Typeset Text");
            assert_eq!(t.origin.unwrap().x, 100);
            assert_eq!(t.origin.unwrap().y, 200);
        }
        _ => panic!("Expected text element"),
    }
}
