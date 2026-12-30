//! Code128 special character processing for ZPL
//!
//! Handles ZPL special sequences like >6, >;, >:, >5, >7, >8, >9
//! and converts them to Code128 control characters.

/// Code128 control characters (using Unicode private use area like Go implementation)
pub const FNC1: char = '\u{00f1}'; // Function 1 - GS1 Application Identifier
pub const FNC2: char = '\u{00f2}'; // Function 2 - Message append
pub const FNC3: char = '\u{00f3}'; // Function 3 - Initialize scanner
pub const FNC4: char = '\u{00f4}'; // Function 4 - Extended ASCII

/// Represents a Code128 element - either a character or a control code
#[derive(Debug, PartialEq, Clone)]
pub enum CodeElement {
    /// Regular character
    Char(char),
    /// SHIFT - temporary switch to another code set (Code128: 98)
    Shift,
    /// FNC1 - GS1 Application Identifier separator (Code128: 102)
    FNC1,
    /// FNC2 - Message append (Code128: 97)
    FNC2,
    /// FNC3 - Initialize scanner (Code128: 96)
    FNC3,
    /// FNC4 - Extended ASCII (Code128: 100/100)
    FNC4,
    /// CodeA - Switch to Code Set A (Code128: 101)
    CodeA,
    /// CodeB - Switch to Code Set B (Code128: 100)
    CodeB,
}

/// Parse ZPL data string containing Code128 special characters
///
/// Converts ZPL special sequences to Code128 control elements:
/// - `>6` → SHIFT
/// - `>;` → FNC1
/// - `>:` → FNC2
/// - `>5` → FNC3
/// - `>7` → FNC4
/// - `>8` → CodeA
/// - `>9` → CodeB
///
/// # Examples
///
/// ```
/// use rust_zpl::parser::code128_special::parse_special_chars;
///
/// let elements = parse_special_chars(">6ABC");
/// assert_eq!(elements.len(), 4);
/// ```
pub fn parse_special_chars(data: &str) -> Vec<CodeElement> {
    let mut result = Vec::new();
    let mut chars = data.chars().peekable();

    while let Some(ch) = chars.next() {
        if ch == '>' {
            match chars.peek() {
                Some('6') => {
                    chars.next();
                    result.push(CodeElement::Shift);
                }
                Some(';') => {
                    chars.next();
                    result.push(CodeElement::FNC1);
                }
                Some(':') => {
                    chars.next();
                    result.push(CodeElement::FNC2);
                }
                Some('5') => {
                    chars.next();
                    result.push(CodeElement::FNC3);
                }
                Some('7') => {
                    chars.next();
                    result.push(CodeElement::FNC4);
                }
                Some('8') => {
                    chars.next();
                    result.push(CodeElement::CodeA);
                }
                Some('9') => {
                    chars.next();
                    result.push(CodeElement::CodeB);
                }
                _ => {
                    // Not a special sequence, treat '>' as regular character
                    result.push(CodeElement::Char(ch));
                }
            }
        } else {
            result.push(CodeElement::Char(ch));
        }
    }

    result
}

/// Convert parsed Code128 elements back to a string suitable for encoding
///
/// Converts control elements to their Unicode equivalents that can be
/// passed to the barcode encoder.
pub fn elements_to_string(elements: &[CodeElement]) -> String {
    let mut result = String::new();

    for element in elements {
        match element {
            CodeElement::Char(ch) => result.push(*ch),
            CodeElement::Shift => {
                // SHIFT is handled differently - for now, skip it
                // The encoder library may not support it directly
            }
            CodeElement::FNC1 => result.push(FNC1),
            CodeElement::FNC2 => result.push(FNC2),
            CodeElement::FNC3 => result.push(FNC3),
            CodeElement::FNC4 => result.push(FNC4),
            CodeElement::CodeA => {
                // Code set changes are typically handled by the encoder
                // For rxing, we may need to handle this differently
            }
            CodeElement::CodeB => {
                // Code set changes are typically handled by the encoder
            }
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_code_set_switches_do_not_add_printable_data() {
        let elements = parse_special_chars(">8AB>9cd>;12");
        assert_eq!(elements_to_string(&elements), format!("ABcd{FNC1}12"));
    }

    #[test]
    fn test_special_char_shift() {
        let data = ">6ABC";
        let elements = parse_special_chars(data);
        assert_eq!(elements.len(), 4);
        assert_eq!(elements[0], CodeElement::Shift);
        assert_eq!(elements[1], CodeElement::Char('A'));
        assert_eq!(elements[2], CodeElement::Char('B'));
        assert_eq!(elements[3], CodeElement::Char('C'));
    }

    #[test]
    fn test_special_char_fnc1() {
        let data = ">;010123456789";
        let elements = parse_special_chars(data);
        assert_eq!(elements[0], CodeElement::FNC1);
        assert_eq!(elements[1], CodeElement::Char('0'));
        assert_eq!(elements[2], CodeElement::Char('1'));
    }

    #[test]
    fn test_special_char_fnc2() {
        let data = ">:MSG001";
        let elements = parse_special_chars(data);
        assert_eq!(elements[0], CodeElement::FNC2);
        assert_eq!(elements[1], CodeElement::Char('M'));
    }

    #[test]
    fn test_special_char_fnc3() {
        let data = ">5INIT";
        let elements = parse_special_chars(data);
        assert_eq!(elements[0], CodeElement::FNC3);
        assert_eq!(elements[1], CodeElement::Char('I'));
    }

    #[test]
    fn test_special_char_fnc4() {
        let data = ">7DATA";
        let elements = parse_special_chars(data);
        assert_eq!(elements[0], CodeElement::FNC4);
    }

    #[test]
    fn test_special_char_code_a() {
        let data = ">8ABC";
        let elements = parse_special_chars(data);
        assert_eq!(elements[0], CodeElement::CodeA);
    }

    #[test]
    fn test_special_char_code_b() {
        let data = ">9XYZ";
        let elements = parse_special_chars(data);
        assert_eq!(elements[0], CodeElement::CodeB);
    }

    #[test]
    fn test_multiple_special_chars() {
        let data = ">6ABC>6123";
        let elements = parse_special_chars(data);
        assert_eq!(elements.len(), 8);
        assert_eq!(elements[0], CodeElement::Shift);
        assert_eq!(elements[1], CodeElement::Char('A'));
        assert_eq!(elements[4], CodeElement::Shift);
        assert_eq!(elements[5], CodeElement::Char('1'));
    }

    #[test]
    fn test_non_special_greater_than() {
        let data = ">X";
        let elements = parse_special_chars(data);
        assert_eq!(elements.len(), 2);
        assert_eq!(elements[0], CodeElement::Char('>'));
        assert_eq!(elements[1], CodeElement::Char('X'));
    }

    #[test]
    fn test_elements_to_string_with_fnc1() {
        let elements = vec![
            CodeElement::FNC1,
            CodeElement::Char('0'),
            CodeElement::Char('1'),
        ];
        let result = elements_to_string(&elements);
        assert_eq!(result.chars().next(), Some(FNC1));
        assert_eq!(result.chars().nth(1), Some('0'));
    }

    #[test]
    fn test_complex_barcode_data() {
        let data = ">;382436>6CODE128>752375152";
        let elements = parse_special_chars(data);

        // Verify FNC1 at start
        assert_eq!(elements[0], CodeElement::FNC1);

        // Verify digits after FNC1
        assert_eq!(elements[1], CodeElement::Char('3'));
        assert_eq!(elements[2], CodeElement::Char('8'));

        // Verify SHIFT before CODE128
        let shift_pos = elements.iter().position(|e| *e == CodeElement::Shift);
        assert!(shift_pos.is_some());
    }
}
