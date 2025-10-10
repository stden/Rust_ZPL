//! Integration tests for Code128 special character handling

use rust_zpl::parser::Parser;
use rust_zpl::elements::{BarcodeSymbology, ElementKind};

#[test]
fn test_parse_code128_with_special_chars() {
    let zpl = b"^XA^FO50,50^BY3^BCN,100,Y,N,N^FD>;382436>6CODE128>752375152^FS^XZ";
    
    let mut parser = Parser::new();
    let labels = parser.parse(zpl).expect("Failed to parse ZPL");
    
    assert_eq!(labels.len(), 1);
    
    // Find the barcode element
    let barcode_element = labels[0]
        .elements
        .iter()
        .find(|e| matches!(e.kind, ElementKind::Barcode(_)))
        .expect("No barcode element found");
    
    if let ElementKind::Barcode(barcode) = &barcode_element.kind {
        assert_eq!(barcode.symbology, BarcodeSymbology::Code128);
        
        // Check that the data has been processed - it should contain FNC1 character
        let data_str = String::from_utf8_lossy(&barcode.data);
        
        // The first character should be FNC1 (U+00F1) from >;
        assert_eq!(data_str.chars().nth(0), Some('\u{00f1}'), 
                   "First character should be FNC1");
        
        // The data should still contain regular characters like '3', '8', '2', etc.
        assert!(data_str.contains('3'), "Should contain digit 3");
        assert!(data_str.contains('8'), "Should contain digit 8");
        
        // The data should not contain the raw special sequences like >; or >6
        assert!(!data_str.contains(">;"), "Should not contain raw >;");
        assert!(!data_str.contains(">6"), "Should not contain raw >6");
    }
}

#[test]
fn test_parse_code128_without_special_chars() {
    let zpl = b"^XA^FO50,50^BY3^BCN,100,Y,N,N^FD12345678^FS^XZ";
    
    let mut parser = Parser::new();
    let labels = parser.parse(zpl).expect("Failed to parse ZPL");
    
    assert_eq!(labels.len(), 1);
    
    // Find the barcode element
    let barcode_element = labels[0]
        .elements
        .iter()
        .find(|e| matches!(e.kind, ElementKind::Barcode(_)))
        .expect("No barcode element found");
    
    if let ElementKind::Barcode(barcode) = &barcode_element.kind {
        assert_eq!(barcode.symbology, BarcodeSymbology::Code128);
        
        let data_str = String::from_utf8_lossy(&barcode.data);
        assert_eq!(data_str, "12345678", "Regular data should be unchanged");
    }
}

#[test]
fn test_parse_code128_multiple_special_chars() {
    let zpl = b"^XA^BCN,100,Y,N,N^FD>6ABC>6123>;DATA^FS^XZ";
    
    let mut parser = Parser::new();
    let labels = parser.parse(zpl).expect("Failed to parse ZPL");
    
    assert_eq!(labels.len(), 1);
    
    // Find the barcode element
    let barcode_element = labels[0]
        .elements
        .iter()
        .find(|e| matches!(e.kind, ElementKind::Barcode(_)))
        .expect("No barcode element found");
    
    if let ElementKind::Barcode(barcode) = &barcode_element.kind {
        let data_str = String::from_utf8_lossy(&barcode.data);
        
        // Should contain regular text
        assert!(data_str.contains('A'), "Should contain A");
        assert!(data_str.contains('B'), "Should contain B");
        assert!(data_str.contains('C'), "Should contain C");
        
        // Should not contain raw special sequences
        assert!(!data_str.contains(">6"), "Should not contain raw >6");
        assert!(!data_str.contains(">;"), "Should not contain raw >;");
    }
}

#[test]
fn test_parse_code128_all_fnc_codes() {
    // Test all function codes: FNC1(>;), FNC2(>:), FNC3(>5), FNC4(>7)
    let zpl = b"^XA^BCN,100,Y,N,N^FD>;DATA>:MSG>5INIT>7EXT^FS^XZ";
    
    let mut parser = Parser::new();
    let labels = parser.parse(zpl).expect("Failed to parse ZPL");
    
    assert_eq!(labels.len(), 1);
    
    // Find the barcode element
    let barcode_element = labels[0]
        .elements
        .iter()
        .find(|e| matches!(e.kind, ElementKind::Barcode(_)))
        .expect("No barcode element found");
    
    if let ElementKind::Barcode(barcode) = &barcode_element.kind {
        let data_str = String::from_utf8_lossy(&barcode.data);
        
        // Should contain FNC characters (Unicode private use area)
        assert_eq!(data_str.chars().nth(0), Some('\u{00f1}'), "Should start with FNC1");
        
        // Should contain regular text between FNC codes
        assert!(data_str.contains("DATA"), "Should contain DATA");
        assert!(data_str.contains("MSG"), "Should contain MSG");
    }
}
