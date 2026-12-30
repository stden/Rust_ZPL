//! Additional parser unit tests for edge cases and error handling.

use ab_glyph::FontVec;
use rust_zpl::{
    elements::{ElementKind, LineColor, Point},
    parser::Parser,
    printers::PrinterState,
};

#[test]
fn test_graphic_fields_match_lean_sample() {
    let labels = Parser::new()
        .parse(include_bytes!("../lean/graphics.zpl"))
        .unwrap();
    assert_eq!(labels.len(), 1);
    let elements = &labels[0].elements;
    assert_eq!(elements.len(), 3);
    let (
        ElementKind::GraphicBox(b),
        ElementKind::GraphicCircle(c),
        ElementKind::GraphicDiagonalLine(d),
    ) = (&elements[0].kind, &elements[1].kind, &elements[2].kind)
    else {
        panic!("expected a box, a circle and a diagonal in that order");
    };
    assert_eq!(
        (b.width, b.height, b.border_thickness, b.corner_rounding),
        (60, 40, 2, 4)
    );
    assert_eq!(b.line_color, Some(LineColor::White));
    assert_eq!((c.diameter, c.border_thickness), (25, 3));
    assert_eq!(c.line_color, Some(LineColor::Black));
    assert_eq!((d.width, d.height, d.border_thickness), (50, 20, 1));
    assert_eq!(d.line_color, Some(LineColor::White));
    assert!(d.top_to_bottom);
}

#[test]
fn test_parser_state_reset_between_labels() {
    let zpl = b"^XA^FO100,200^A0,30^FDLabel1^FS^XZ^XA^FDLabel2^FS^XZ";
    let mut parser = Parser::new();
    let labels = parser.parse(zpl).expect("Failed to parse");

    assert_eq!(labels.len(), 2);

    // First label should have font and origin set
    match &labels[0].elements[0].kind {
        ElementKind::Text(te) => {
            assert_eq!(te.text, "Label1");
            assert_eq!(te.origin.unwrap().x, 100);
            assert!(te.font.is_some());
        }
        _ => panic!("Expected text"),
    }

    // Second label should reset state (no origin means 0,0 or None)
    match &labels[1].elements[0].kind {
        ElementKind::Text(te) => {
            assert_eq!(te.text, "Label2");
            // Origin should be reset (None or default)
        }
        _ => panic!("Expected text"),
    }
}

#[test]
fn test_field_origin_zero_values() {
    let zpl = b"^XA^FO0,0^FDOrigin^FS^XZ";
    let mut parser = Parser::new();
    let labels = parser.parse(zpl).expect("Failed to parse");

    match &labels[0].elements[0].kind {
        ElementKind::Text(te) => {
            assert_eq!(te.origin.unwrap().x, 0);
            assert_eq!(te.origin.unwrap().y, 0);
        }
        _ => panic!("Expected text"),
    }
}

#[test]
fn test_field_origin_large_values() {
    let zpl = b"^XA^FO9999,8888^FDFar^FS^XZ";
    let mut parser = Parser::new();
    let labels = parser.parse(zpl).expect("Failed to parse");

    match &labels[0].elements[0].kind {
        ElementKind::Text(te) => {
            assert_eq!(te.origin.unwrap().x, 9999);
            assert_eq!(te.origin.unwrap().y, 8888);
        }
        _ => panic!("Expected text"),
    }
}

#[test]
fn test_font_without_parameters() {
    let zpl = b"^XA^A0^FO10,10^FDTest^FS^XZ";
    let mut parser = Parser::new();
    let labels = parser.parse(zpl).expect("Failed to parse");

    match &labels[0].elements[0].kind {
        ElementKind::Text(te) => {
            let font = te.font.as_ref().expect("Font should be set");
            assert_eq!(font.family.as_ref().unwrap(), "0");
            assert_eq!(font.height, None);
            assert_eq!(font.width, None);
        }
        _ => panic!("Expected text"),
    }
}

#[test]
fn test_font_with_only_height() {
    let zpl = b"^XA^AB,60^FO10,10^FDTest^FS^XZ";
    let mut parser = Parser::new();
    let labels = parser.parse(zpl).expect("Failed to parse");

    match &labels[0].elements[0].kind {
        ElementKind::Text(te) => {
            let font = te.font.as_ref().expect("Font should be set");
            assert_eq!(font.family.as_ref().unwrap(), "B");
            assert_eq!(font.height, Some(60));
            assert_eq!(font.width, None);
        }
        _ => panic!("Expected text"),
    }
}

#[test]
fn test_graphic_box_filled() {
    // When border thickness equals or exceeds dimensions, box should be filled
    let zpl = b"^XA^FO10,10^GB50,50,30^FS^XZ";
    let mut parser = Parser::new();
    let labels = parser.parse(zpl).expect("Failed to parse");

    match &labels[0].elements[0].kind {
        ElementKind::GraphicBox(gb) => {
            assert_eq!(gb.width, 50);
            assert_eq!(gb.height, 50);
            assert_eq!(gb.border_thickness, 30);
            // Thickness (30) is >= half the dimensions (25), so it will be filled
        }
        _ => panic!("Expected graphic box"),
    }
}

#[test]
fn test_graphic_box_minimal() {
    let zpl = b"^XA^FO5,5^GB1,1,1^FS^XZ";
    let mut parser = Parser::new();
    let labels = parser.parse(zpl).expect("Failed to parse");

    match &labels[0].elements[0].kind {
        ElementKind::GraphicBox(gb) => {
            assert_eq!(gb.width, 1);
            assert_eq!(gb.height, 1);
            assert_eq!(gb.border_thickness, 1);
        }
        _ => panic!("Expected graphic box"),
    }
}

#[test]
fn test_graphic_box_line_vertical() {
    // Height 0 creates horizontal line, width 0 creates vertical line
    let zpl = b"^XA^FO10,10^GB3,100,3^FS^XZ";
    let mut parser = Parser::new();
    let labels = parser.parse(zpl).expect("Failed to parse");

    match &labels[0].elements[0].kind {
        ElementKind::GraphicBox(gb) => {
            assert_eq!(gb.width, 3);
            assert_eq!(gb.height, 100);
        }
        _ => panic!("Expected graphic box"),
    }
}

#[test]
fn test_graphic_circle_command() {
    let zpl = b"^XA^FO20,30^GC80,4,B^FS^XZ";
    let mut parser = Parser::new();
    let labels = parser.parse(zpl).expect("Failed to parse");

    match &labels[0].elements[0].kind {
        ElementKind::GraphicCircle(circle) => {
            assert_eq!(circle.origin.unwrap().x, 20);
            assert_eq!(circle.origin.unwrap().y, 30);
            assert_eq!(circle.diameter, 80);
            assert_eq!(circle.border_thickness, 4);
        }
        other => panic!("Expected graphic circle, got {other:?}"),
    }
}

#[test]
fn test_graphic_diagonal_line_command() {
    let zpl = b"^XA^FO0,0^GD100,50,3,W,L^FS^XZ";
    let mut parser = Parser::new();
    let labels = parser.parse(zpl).expect("Failed to parse");

    match &labels[0].elements[0].kind {
        ElementKind::GraphicDiagonalLine(line) => {
            assert_eq!(line.width, 100);
            assert_eq!(line.height, 50);
            assert_eq!(line.border_thickness, 3);
            assert!(line.top_to_bottom);
        }
        other => panic!("Expected graphic diagonal line, got {other:?}"),
    }
}

#[test]
fn test_field_block_all_parameters() {
    let zpl = b"^XA^FB800,10,5,J,15^FO10,10^FDText^FS^XZ";
    let mut parser = Parser::new();
    let labels = parser.parse(zpl).expect("Failed to parse");

    // Field block is parsed and creates a text element
    assert_eq!(labels.len(), 1);
    assert_eq!(labels[0].elements.len(), 1);

    match &labels[0].elements[0].kind {
        ElementKind::Text(te) => {
            assert_eq!(te.text, "Text");
            assert_eq!(te.origin.unwrap().x, 10);
            assert_eq!(te.origin.unwrap().y, 10);
        }
        _ => panic!("Expected text element"),
    }
}

#[test]
fn test_field_block_minimal() {
    let zpl = b"^XA^FB500^FO10,10^FDText^FS^XZ";
    let mut parser = Parser::new();
    let labels = parser.parse(zpl).expect("Failed to parse");

    // Field block is parsed successfully
    assert_eq!(labels.len(), 1);
    assert_eq!(labels[0].elements.len(), 1);

    match &labels[0].elements[0].kind {
        ElementKind::Text(te) => {
            assert_eq!(te.text, "Text");
        }
        _ => panic!("Expected text element"),
    }
}

#[test]
fn test_empty_field_data() {
    let zpl = b"^XA^FO10,10^FD^FS^XZ";
    let mut parser = Parser::new();
    let labels = parser.parse(zpl).expect("Failed to parse");

    match &labels[0].elements[0].kind {
        ElementKind::Text(te) => {
            assert_eq!(te.text, "");
        }
        _ => panic!("Expected text"),
    }
}

#[test]
fn test_multiple_field_separators() {
    // Multiple ^FS without ^FD should not create empty elements
    let zpl = b"^XA^FO10,10^FDTest^FS^FS^FS^XZ";
    let mut parser = Parser::new();
    let labels = parser.parse(zpl).expect("Failed to parse");

    // Should only have one element (the text)
    assert_eq!(labels[0].elements.len(), 1);
}

#[test]
fn test_media_commands_affect_label() {
    let zpl = b"^XA^PW812^LL1218^MMT^FO10,10^FDMedia Test^FS^XZ";
    let mut parser = Parser::new();
    let labels = parser.parse(zpl).expect("Failed to parse");

    assert_eq!(labels.len(), 1);
    let label = &labels[0];
    assert_eq!(label.print_width, Some(812));
    assert_eq!(label.label_length, Some(1218));
    assert_eq!(label.print_mode.as_deref(), Some("T"));
}

#[test]
fn test_label_home_metadata() {
    let zpl = b"^XA^LH30,40^FO10,10^FDHome^FS^XZ";
    let mut parser = Parser::new();
    let labels = parser.parse(zpl).expect("Failed to parse");

    assert_eq!(labels.len(), 1);
    let home = labels[0].label_home.expect("label home missing");
    assert_eq!(home.x, 30);
    assert_eq!(home.y, 40);
}

#[test]
fn test_consecutive_field_data() {
    // After ^FS, origin is reset. Second ^FD needs new ^FO
    let zpl = b"^XA^FO50,50^FDFirst^FS^FO50,80^FDSecond^FS^XZ";
    let mut parser = Parser::new();
    let labels = parser.parse(zpl).expect("Failed to parse");

    assert_eq!(labels[0].elements.len(), 2);

    // First element at (50, 50)
    match &labels[0].elements[0].kind {
        ElementKind::Text(te) => {
            assert_eq!(te.text, "First");
            assert_eq!(te.origin.unwrap().x, 50);
            assert_eq!(te.origin.unwrap().y, 50);
        }
        _ => panic!("Expected text"),
    }

    // Second element at (50, 80)
    match &labels[0].elements[1].kind {
        ElementKind::Text(te) => {
            assert_eq!(te.text, "Second");
            assert_eq!(te.origin.unwrap().x, 50);
            assert_eq!(te.origin.unwrap().y, 80);
        }
        _ => panic!("Expected text"),
    }
}

#[test]
fn test_barcode_code128_minimal() {
    let zpl = b"^XA^FO100,100^BC^FD123456^FS^XZ";
    let mut parser = Parser::new();
    let labels = parser.parse(zpl).expect("Failed to parse");

    // Barcode should be created as an element
    assert_eq!(labels.len(), 1);

    // Debug: print all elements
    for (i, elem) in labels[0].elements.iter().enumerate() {
        eprintln!("Element {}: {:?}", i, elem.kind);
    }

    assert!(!labels[0].elements.is_empty(), "No elements created");

    // Check that we have a barcode element
    let has_barcode = labels[0]
        .elements
        .iter()
        .any(|e| matches!(&e.kind, ElementKind::Barcode(_)));
    assert!(has_barcode, "Expected barcode element");
}

#[test]
fn test_barcode_code128_with_params() {
    let zpl = b"^XA^FO100,100^BCR,200,N,Y,Y,A^FD123456^FS^XZ";
    let mut parser = Parser::new();
    let labels = parser.parse(zpl).expect("Failed to parse");

    // Barcode should be created with parameters
    assert_eq!(labels.len(), 1);
    assert!(!labels[0].elements.is_empty());

    // Check that we have a barcode element
    let has_barcode = labels[0]
        .elements
        .iter()
        .any(|e| matches!(&e.kind, ElementKind::Barcode(_)));
    assert!(has_barcode, "Expected barcode element");
}

#[test]
fn test_complex_label_sequence() {
    let zpl = b"^XA\
        ^FO100,50^A0,40,30^FDTitle^FS\
        ^FO100,100^GB400,3,3^FS\
        ^FO100,120^A0,20^FDSubtitle^FS\
        ^FO100,150^FB400,5,0,L^FDBody text goes here^FS\
        ^FO100,250^GB200,150,5^FS\
        ^FO320,250^GB200,150,5^FS\
        ^XZ";
    let mut parser = Parser::new();
    let labels = parser.parse(zpl).expect("Failed to parse");

    assert_eq!(labels.len(), 1);
    assert_eq!(labels[0].elements.len(), 6);

    // Verify element types
    let expected_types = [
        "Text",       // Title
        "GraphicBox", // Line
        "Text",       // Subtitle
        "Text",       // Body
        "GraphicBox", // Left box
        "GraphicBox", // Right box
    ];

    for (i, element) in labels[0].elements.iter().enumerate() {
        let actual_type = match element.kind {
            ElementKind::Text(_) => "Text",
            ElementKind::GraphicBox(_) => "GraphicBox",
            _ => "Other",
        };
        assert_eq!(actual_type, expected_types[i], "Element {i} type mismatch");
    }
}

#[test]
fn test_printer_state_reset() {
    let mut state = PrinterState {
        current_origin: Some(Point { x: 100, y: 200 }),
        current_font: Some(rust_zpl::elements::FontRef {
            family: Some("A".to_string()),
            height: Some(30),
            width: Some(20),
        }),
        field_reverse_print: true,
        pending_field_data: Some("test".to_string()),
        ..Default::default()
    };

    // Reset should clear everything
    state.reset_field_state();

    assert!(state.current_origin.is_none());
    assert!(state.current_font.is_none());
    assert!(!state.field_reverse_print);
    assert!(state.pending_field_data.is_none());
    assert!(state.field_block_width.is_none());
    assert!(state.barcode_height.is_none());
}

#[test]
fn test_text_with_numbers() {
    let zpl = b"^XA^FO10,10^FD123456789^FS^XZ";
    let mut parser = Parser::new();
    let labels = parser.parse(zpl).expect("Failed to parse");

    match &labels[0].elements[0].kind {
        ElementKind::Text(te) => assert_eq!(te.text, "123456789"),
        _ => panic!("Expected text"),
    }
}

#[test]
fn test_text_with_spaces() {
    let zpl = b"^XA^FO10,10^FDHello World Test^FS^XZ";
    let mut parser = Parser::new();
    let labels = parser.parse(zpl).expect("Failed to parse");

    match &labels[0].elements[0].kind {
        ElementKind::Text(te) => assert_eq!(te.text, "Hello World Test"),
        _ => panic!("Expected text"),
    }
}

#[test]
fn test_graphic_box_color_black() {
    let zpl = b"^XA^FO10,10^GB100,100,5,B^FS^XZ";
    let mut parser = Parser::new();
    let labels = parser.parse(zpl).expect("Failed to parse");

    match &labels[0].elements[0].kind {
        ElementKind::GraphicBox(gb) => {
            assert_eq!(gb.line_color, Some(LineColor::Black));
        }
        _ => panic!("Expected graphic box"),
    }
}

#[test]
fn test_graphic_box_color_white() {
    let zpl = b"^XA^FO10,10^GB100,100,5,W^FS^XZ";
    let mut parser = Parser::new();
    let labels = parser.parse(zpl).expect("Failed to parse");

    match &labels[0].elements[0].kind {
        ElementKind::GraphicBox(gb) => {
            assert_eq!(gb.line_color, Some(LineColor::White));
        }
        _ => panic!("Expected graphic box"),
    }
}

#[test]
fn test_by_command_sets_defaults() {
    let zpl = b"^XA^BY3,2.5,150^BC,100^FD123456^FS^XZ";
    let mut parser = Parser::new();
    let labels = parser.parse(zpl).expect("Failed to parse");

    assert_eq!(labels.len(), 1);
    match &labels[0].elements[0].kind {
        ElementKind::Barcode(be) => {
            // Should use module_width from ^BY since ^BC doesn't specify it
            assert_eq!(be.module_width, Some(3));
            // Height from ^BC (100) should override ^BY (150)
            assert_eq!(be.height, Some(100));
        }
        _ => panic!("Expected barcode"),
    }
}

#[test]
fn test_by_command_default_module_width() {
    let zpl = b"^XA^BY4^BC^FD123^FS^XZ";
    let mut parser = Parser::new();
    let labels = parser.parse(zpl).expect("Failed to parse");

    match &labels[0].elements[0].kind {
        ElementKind::Barcode(be) => {
            assert_eq!(be.module_width, Some(4));
        }
        _ => panic!("Expected barcode"),
    }
}

#[test]
fn test_by_command_default_height() {
    let zpl = b"^XA^BY2,3.0,200^BC^FD123^FS^XZ";
    let mut parser = Parser::new();
    let labels = parser.parse(zpl).expect("Failed to parse");

    match &labels[0].elements[0].kind {
        ElementKind::Barcode(be) => {
            // ^BC has no height parameter, should use ^BY default
            assert_eq!(be.height, Some(200));
            assert_eq!(be.module_width, Some(2));
        }
        _ => panic!("Expected barcode"),
    }
}

#[test]
fn test_by_command_persists_across_fields() {
    let zpl = b"^XA^BY5^BC^FD123^FS^BC^FD456^FS^XZ";
    let mut parser = Parser::new();
    let labels = parser.parse(zpl).expect("Failed to parse");

    assert_eq!(labels[0].elements.len(), 2);

    // First barcode
    match &labels[0].elements[0].kind {
        ElementKind::Barcode(be) => {
            assert_eq!(be.module_width, Some(5));
        }
        _ => panic!("Expected barcode"),
    }

    // Second barcode should also use ^BY default
    match &labels[0].elements[1].kind {
        ElementKind::Barcode(be) => {
            assert_eq!(be.module_width, Some(5));
        }
        _ => panic!("Expected barcode"),
    }
}

#[test]
fn test_by_command_reset_between_labels() {
    let zpl = b"^XA^BY5^BC^FD123^FS^XZ^XA^BC^FD456^FS^XZ";
    let mut parser = Parser::new();
    let labels = parser.parse(zpl).expect("Failed to parse");

    assert_eq!(labels.len(), 2);

    // First label: should use ^BY5
    match &labels[0].elements[0].kind {
        ElementKind::Barcode(be) => {
            assert_eq!(be.module_width, Some(5));
        }
        _ => panic!("Expected barcode"),
    }

    // Second label: should reset to default (2)
    match &labels[1].elements[0].kind {
        ElementKind::Barcode(be) => {
            assert_eq!(be.module_width, Some(2));
        }
        _ => panic!("Expected barcode"),
    }
}

#[test]
fn test_download_unbounded_font_is_attached_to_label() {
    let zpl = b"~DUR:1,4,41424344^XA^FO0,0^A@N,30,30,1^FDUsing downloaded font^FS^XZ";
    let mut parser = Parser::new();
    let labels = parser.parse(zpl).expect("Failed to parse");

    assert_eq!(labels.len(), 1);
    let label = &labels[0];

    let aliases = ["1", "1.FNT", "1.TTF", "R:1", "R:1.FNT", "R:1.TTF"];
    for alias in aliases {
        let data = label
            .stored_fonts
            .get(alias)
            .unwrap_or_else(|| panic!("Missing downloaded font alias {alias}"));
        assert_eq!(data.len(), 4);
        assert_eq!(data.as_slice(), b"ABCD");
    }

    let text_element = label
        .elements
        .iter()
        .find_map(|element| match &element.kind {
            ElementKind::Text(te) => Some(te),
            _ => None,
        })
        .expect("Expected text element");

    assert_eq!(text_element.text, "Using downloaded font");
    let font_family = text_element
        .font
        .as_ref()
        .and_then(|font| font.family.as_ref())
        .expect("Font reference should be preserved");
    assert_eq!(font_family, "1");
}

#[test]
fn test_stop_print_aborts_current_label() {
    let zpl = b"^XA^FO10,10^FDDiscard me^FS~SP0^XZ^XA^FO20,20^FDKeep me^FS^XZ";
    let mut parser = Parser::new();
    let labels = parser.parse(zpl).expect("Failed to parse");

    assert_eq!(labels.len(), 1);
    let text_element = labels[0]
        .elements
        .iter()
        .find_map(|element| match &element.kind {
            ElementKind::Text(te) => Some(te),
            _ => None,
        })
        .expect("Expected text element");

    assert_eq!(text_element.text, "Keep me");
    let origin = text_element.origin.expect("Origin should be set");
    assert_eq!(origin.x, 20);
    assert_eq!(origin.y, 20);
}

#[test]

fn test_parse_test_zpl_fixture() {
    let zpl = include_bytes!("../zpl/test.zpl");

    let mut parser = Parser::new();

    let labels = parser.parse(zpl).expect("Failed to parse test.zpl");

    assert_eq!(labels.len(), 7, "test.zpl should yield seven labels");

    let label_with_font = labels
        .iter()
        .find(|label| label.stored_fonts.contains_key("1"))
        .expect("Expected downloaded font in test.zpl");

    let font_bytes = label_with_font
        .stored_fonts
        .get("1")
        .expect("Missing primary font alias");

    assert_eq!(font_bytes.len(), 17_364);

    for alias in ["1.FNT", "1.TTF", "R:1", "R:1.FNT", "R:1.TTF"] {
        assert!(
            label_with_font.stored_fonts.contains_key(alias),
            "Missing font alias {alias}"
        );
    }

    assert!(
        labels.iter().any(|label| label
            .elements
            .iter()
            .any(|element| matches!(element.kind, ElementKind::Text(_)))),
        "Expected at least one text element across test.zpl labels"
    );

    let printable_label = labels
        .iter()
        .find(|label| !label.elements.is_empty())
        .expect("Expected at least one printable label in test.zpl");

    let font_data = printable_label
        .stored_fonts
        .get("R:1.FNT")
        .cloned()
        .expect("Printable label should reference R:1.FNT");

    FontVec::try_from_vec(font_data).expect("Downloaded font should be a valid TrueType font");
}

#[test]

fn test_pre_label_ci_command_sets_encoding() {
    let zpl = b"^CI28^XA^FDTest^FS^XZ";

    let mut parser = Parser::new();

    let labels = parser.parse(zpl).expect("Failed to parse");

    assert_eq!(labels.len(), 1);

    assert_eq!(parser.printer_state.character_encoding, Some(28));
}
