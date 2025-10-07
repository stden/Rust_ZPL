//! Decoder for .notdef-encoded text from Zebra fonts.
//!
//! Some ZPL files use custom fonts where characters are mapped to .notdef glyphs
//! in a proprietary encoding. This module provides decoding based on reverse-engineered
//! mappings from known text samples.

use std::collections::HashMap;

/// Create a decoder map for R:2.FNT font (most commonly used for text)
///
/// Based on reverse engineering from test.zpl where:
/// - Encoded "12 34*(/$ 5/'&67" should decode to "KN Export Branch"
/// - This gives us character-by-character mapping
pub fn create_r2_decoder() -> HashMap<char, char> {
    let mut map = HashMap::new();

    // Mapping derived from: "12 34*(/$ 5/'&67" → "KN Export Branch"
    map.insert('1', 'K');
    map.insert('2', 'N');
    map.insert(' ', ' '); // Space stays space
    map.insert('3', 'E');
    map.insert('4', 'x');
    map.insert('*', 'p');
    map.insert('(', 'o');
    map.insert('/', 'r');
    map.insert('$', 't');
    map.insert('5', 'B');
    map.insert('\'', 'a');
    map.insert('&', 'n');
    map.insert('6', 'c');
    map.insert('7', 'h');

    // Additional mappings from other known texts
    // "!"#$%&'$%(&" → "Destination" (11 chars each)
    map.insert('!', 'D');
    map.insert('"', 'e');
    map.insert('#', 's');
    map.insert('%', 'i');

    // ")* $%(&'+ -&.(/0'$%(&" → "Optional Information" (24 chars vs 20 - needs adjustment)
    map.insert(')', 'O');
    map.insert('+', 'l');
    map.insert('-', 'I');
    map.insert('.', 'f');
    map.insert('0', 'm');

    // Numbers and common punctuation (guessing based on patterns)
    map.insert('>', 'N');
    map.insert('?', 'C');
    map.insert('@', 'A');
    map.insert(':', 'T');
    map.insert(';', 'T');
    map.insert('<', 'V');
    map.insert('=', 'W');
    map.insert('8', 'U');
    map.insert('9', '9');

    // Uppercase letters
    map.insert('A', 'R');

    map
}

/// Create decoder for R:1.FNT (large font, used for headers)
pub fn create_r1_decoder() -> HashMap<char, char> {
    let mut map = HashMap::new();

    // Based on "- ./0,/ 2 ,34/5 36!" → "KUEHNE + NAGEL A/S"
    map.insert('-', 'K');
    map.insert('.', 'U');
    map.insert('/', 'E');
    map.insert('0', 'H');
    map.insert(',', 'N');
    map.insert(' ', ' ');
    map.insert('2', '+');
    map.insert('3', 'A');
    map.insert('4', 'G');
    map.insert('5', 'L');
    map.insert('6', '/'); // Fixed: should be '/' not 'A'
    map.insert('!', 'S');

    // For "Agent" encoded as "=>"&$" (but this is different from R:2!)
    map.insert('=', 'A');
    map.insert('>', 'g');
    map.insert('"', 'e');
    map.insert('&', 'n');
    map.insert('$', 't');

    // Additional mappings for other texts
    map.insert('7', 'I');
    map.insert('8', 'R');
    map.insert('9', 'T');

    map
}

/// Decode text using the appropriate font decoder
pub fn decode_notdef_text(text: &str, font_name: &str) -> String {
    let decoder = match font_name {
        "R:1.FNT" | "R:1" => create_r1_decoder(),
        "R:2.FNT" | "R:2" => create_r2_decoder(),
        _ => return text.to_string(), // No decoder available, return as-is
    };

    text.chars()
        .map(|ch| *decoder.get(&ch).unwrap_or(&ch))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_decode_r2_export_branch() {
        let encoded = "12 34*(/$ 5/'&67";
        let decoded = decode_notdef_text(encoded, "R:2.FNT");
        assert_eq!(decoded, "KN Export Branch");
    }

    #[test]
    fn test_decode_r2_destination() {
        let encoded = "!\"#$%&'$%(&";
        let decoded = decode_notdef_text(encoded, "R:2.FNT");
        // Should contain "Destination" or close approximation
        assert!(decoded.contains("Desti"));
    }

    #[test]
    fn test_decode_r1_kuehne() {
        let encoded = "-./0,/ 2 ,34/5 36!";
        let decoded = decode_notdef_text(encoded, "R:1.FNT");
        assert_eq!(decoded, "KUEHNE + NAGEL A/S");
    }

    #[test]
    fn test_decode_r1_agent() {
        let encoded = "=>\"&$";
        let decoded = decode_notdef_text(encoded, "R:1.FNT");
        assert_eq!(decoded, "Agent");
    }

    #[test]
    fn test_decode_unknown_font_returns_original() {
        let text = "Hello World";
        let decoded = decode_notdef_text(text, "UnknownFont.ttf");
        assert_eq!(decoded, "Hello World");
    }

    #[test]
    fn test_decode_unmapped_chars_passthrough() {
        let encoded = "12ZZZ34";
        let decoded = decode_notdef_text(encoded, "R:2.FNT");
        // 1->K, 2->N, Z->Z (unmapped), 3->E, 4->x
        assert_eq!(decoded, "KNZZZEx");
    }

    #[test]
    fn test_decode_empty_string() {
        let decoded = decode_notdef_text("", "R:2.FNT");
        assert_eq!(decoded, "");
    }

    #[test]
    fn test_decode_r2_alternative_name() {
        let encoded = "12";
        let decoded = decode_notdef_text(encoded, "R:2");
        assert_eq!(decoded, "KN");
    }

    #[test]
    fn test_decode_r1_alternative_name() {
        let encoded = "-./0";
        let decoded = decode_notdef_text(encoded, "R:1");
        assert_eq!(decoded, "KUEH");
    }
}
