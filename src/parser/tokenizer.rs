//! Tokenization utilities ported from the Go `splitZplCommands` helper.
//!
//! Handles caret/tilde remapping (`^CC`, `^CT`) and normalises command
//! prefixes while producing command sequences suitable for the Rust parser.

use crate::parser::ParserError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandToken {
    pub normalized: String,
}

impl CommandToken {
    fn new(normalized: String) -> Self {
        Self { normalized }
    }
}

/// Split raw ZPL data into individual command tokens.
pub fn split_zpl_commands(input: &[u8]) -> Result<Vec<CommandToken>, ParserError> {
    let Some(data) = sanitize_input(input) else {
        return Ok(Vec::new());
    };

    let bytes = data.as_bytes();
    let mut caret = b'^';
    let mut tilde = b'~';
    let mut tokens = Vec::with_capacity(bytes.len().saturating_sub(1) / 4 + 1);
    let mut idx = 0;

    while idx < bytes.len() {
        let ch = bytes[idx];
        if ch == caret || ch == tilde || ch == b'^' || ch == b'~' {
            let start = idx;
            idx += 1;

            // Check for ~DUR command which needs special handling for embedded data
            let is_dur = idx + 3 <= bytes.len()
                && (bytes[start] == tilde || bytes[start] == b'~')
                && bytes[idx..idx + 3].eq_ignore_ascii_case(b"DUR");

            if is_dur {
                // Parse ~DUR:device,length,hexdata format
                idx += 3; // Skip "DUR"

                if idx < bytes.len() && bytes[idx] == b':' {
                    idx += 1;
                }

                while idx < bytes.len() && bytes[idx] != b',' {
                    idx += 1;
                }
                if idx < bytes.len() {
                    idx += 1;
                }

                let length_start = idx;
                while idx < bytes.len() && bytes[idx] != b',' {
                    idx += 1;
                }

                if idx < bytes.len() {
                    let length_str = std::str::from_utf8(&bytes[length_start..idx])
                        .unwrap_or("0")
                        .trim();
                    if let Ok(byte_count) = length_str.parse::<usize>() {
                        idx += 1; // Skip second comma
                        let hex_chars = byte_count * 2;
                        idx += hex_chars.min(bytes.len().saturating_sub(idx));
                    }
                }

                let end = idx;
                let raw = &data[start..end];
                let mut normalized = normalize_command(raw, tilde, caret);

                if raw.starts_with('~') && normalized.starts_with("^DUR") {
                    normalized.replace_range(0..1, "~");
                }

                tokens.push(CommandToken::new(normalized));
                continue;
            }

            while idx < bytes.len() {
                let next = bytes[idx];
                if next == caret || next == tilde || next == b'^' || next == b'~' {
                    break;
                }
                idx += 1;
            }

            let mut end = idx;
            let tail = &data[start..];
            if is_delimiter_assignment(tail) {
                if end - start > 4 {
                    end = (start + 4).min(data.len());
                }
                if end - start == 3 && end < data.len() {
                    end += 1;
                }
            }

            // The prefix was consumed before scanning, even for a lone '^' or '~'.
            let raw = &data[start..end];
            idx = end;

            let normalized = normalize_command(raw, tilde, caret);

            if (normalized.starts_with("^CT") || normalized.starts_with("~CT"))
                && normalized.len() >= 4
                && let Some(&new_tilde) = raw.as_bytes().get(3)
            {
                tilde = new_tilde;
            } else if (normalized.starts_with("^CC") || normalized.starts_with("~CC"))
                && normalized.len() >= 4
                && let Some(&new_caret) = raw.as_bytes().get(3)
            {
                caret = new_caret;
            }

            tokens.push(CommandToken::new(normalized));
        } else {
            idx += 1;
        }
    }

    Ok(tokens)
}

const UTF8_BOM: [u8; 3] = [0xEF, 0xBB, 0xBF];

fn sanitize_input(input: &[u8]) -> Option<String> {
    if input.is_empty() {
        return None;
    }

    let mut cleaned = Vec::with_capacity(input.len());
    let mut idx = 0;
    while idx < input.len() {
        if input[idx..].starts_with(&UTF8_BOM) {
            idx += UTF8_BOM.len();
            continue;
        }

        match input[idx] {
            b'\n' | b'\r' | b'\t' => {
                idx += 1;
                continue;
            }
            b'\\' => {
                if let Some(&next) = input.get(idx + 1)
                    && matches!(next, b'r' | b'n' | b't')
                {
                    idx += 2;
                    continue;
                }
            }
            _ => {}
        }

        cleaned.push(input[idx]);
        idx += 1;
    }

    if cleaned.is_empty() {
        return None;
    }

    let data = match String::from_utf8(cleaned) {
        Ok(s) => s,
        Err(err) => String::from_utf8_lossy(err.as_bytes()).into_owned(),
    };

    if data.is_empty() { None } else { Some(data) }
}

fn is_delimiter_assignment(command: &str) -> bool {
    command.starts_with("^CT")
        || command.starts_with("^CC")
        || command.starts_with("~CT")
        || command.starts_with("~CC")
}

fn normalize_command(raw: &str, tilde: u8, caret: u8) -> String {
    let trimmed = raw.trim_start();
    if trimmed.is_empty() {
        return String::new();
    }

    let mut chars = trimmed.chars();
    let first_char = chars.next().unwrap();
    let first_byte = first_char as u8;
    let mut normalized = String::with_capacity(trimmed.len());

    let normalized_first = if first_byte == caret && caret != b'^' {
        '^'
    } else if first_byte == tilde && tilde != b'~' {
        '~'
    } else {
        first_char
    };
    normalized.push(normalized_first);

    let rest = chars.as_str();
    if rest
        .get(..3)
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case("DUR"))
    {
        normalized.push_str("DUR");
        normalized.push_str(&rest[3..]);
    } else {
        normalized.push_str(rest);
    }

    normalized
}

#[cfg(test)]
mod tests {
    use super::*;

    fn normalize_vec(tokens: &[CommandToken]) -> Vec<String> {
        tokens.iter().map(|t| t.normalized.clone()).collect()
    }

    #[test]
    fn test_bom_and_invalid_utf8_in_field_text() {
        let tokens = split_zpl_commands(b"\xef\xbb\xbf^XA^FDA\xffB\xef\xbb\xbf^FS^XZ").unwrap();
        assert_eq!(normalize_vec(&tokens), ["^XA", "^FDA�B", "^FS", "^XZ"]);
        assert!(
            split_zpl_commands(b"\xef\xbb\xbf\r\n\t")
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn test_reassigned_tilde_and_trailing_delimiters() {
        let tokens = split_zpl_commands(b"^CT!!HS^XA^^XZ~").unwrap();
        assert_eq!(
            normalize_vec(&tokens),
            ["^CT!", "~HS", "^XA", "^", "^XZ", "~"]
        );
        assert_eq!(normalize_command("  ", b'~', b'^'), "");
    }

    #[test]
    fn basic_split() {
        let zpl = b"^XA^FO10,10^FDHello^FS^XZ";
        let tokens = split_zpl_commands(zpl).unwrap();
        let normalized = normalize_vec(&tokens);
        assert_eq!(
            normalized,
            vec!["^XA", "^FO10,10", "^FDHello", "^FS", "^XZ"]
        );
    }

    #[test]
    fn caret_reassignment() {
        let zpl = b"^XA^CC~~FO10,10~FDTest~FS^XZ";
        let tokens = split_zpl_commands(zpl).unwrap();
        let normalized = normalize_vec(&tokens);
        assert_eq!(
            normalized,
            vec!["^XA", "^CC~", "^FO10,10", "^FDTest", "^FS", "^XZ"]
        );
    }

    #[test]
    fn tilde_reassignment() {
        let zpl = b"^XA^CT#^FO10,10^FDTest^FS^XZ";
        let tokens = split_zpl_commands(zpl).unwrap();
        let normalized = normalize_vec(&tokens);
        assert_eq!(
            normalized,
            vec!["^XA", "^CT#", "^FO10,10", "^FDTest", "^FS", "^XZ"]
        );
    }

    #[test]
    fn immediate_caret_reassignment() {
        let zpl = b"~CC!!XA!FDHi!FS!XZ";
        let tokens = split_zpl_commands(zpl).unwrap();
        let normalized = normalize_vec(&tokens);
        assert_eq!(normalized, vec!["~CC!", "^XA", "^FDHi", "^FS", "^XZ"]);
    }

    #[test]
    fn test_test_zpl_delimiters() {
        let zpl = b"~CC^~CD,~CT~";
        let tokens = split_zpl_commands(zpl).unwrap();
        let normalized = normalize_vec(&tokens);
        assert_eq!(normalized, vec!["~CC^", "~CD,", "~CT~"]);
    }

    #[test]
    fn test_dur_command_with_embedded_data() {
        // Test that ~DUR correctly parses length and stops after hex data
        let zpl = b"~DUR:1,6,414243444546^XA^FDHello^FS^XZ";
        let tokens = split_zpl_commands(zpl).unwrap();
        let normalized = normalize_vec(&tokens);
        assert_eq!(
            normalized,
            vec!["~DUR:1,6,414243444546", "^XA", "^FDHello", "^FS", "^XZ"]
        );
    }

    #[test]
    fn test_dur_command_stops_at_correct_length() {
        // Verify that DUR stops exactly at the specified byte length (hex chars = bytes * 2)
        // 3 bytes = 6 hex chars: "ABCDEF"
        // Everything after should be a separate command
        let zpl = b"~DUR:FONT,3,ABCDEF^XA^XZ";
        let tokens = split_zpl_commands(zpl).unwrap();
        let normalized = normalize_vec(&tokens);
        assert_eq!(normalized, vec!["~DUR:FONT,3,ABCDEF", "^XA", "^XZ"]);
    }

    #[test]
    fn test_multiple_dur_commands() {
        // Test parsing multiple DUR commands in sequence
        let zpl = b"~DUR:1,2,ABCD~DUR:2,3,123456^XA^XZ";
        let tokens = split_zpl_commands(zpl).unwrap();
        let normalized = normalize_vec(&tokens);
        assert_eq!(
            normalized,
            vec!["~DUR:1,2,ABCD", "~DUR:2,3,123456", "^XA", "^XZ"]
        );
    }

    #[test]
    fn test_real_test_zpl_file_parsing() {
        // Test that the real test.zpl file gets properly tokenized
        // It should have: tilde commands, DUR with large font data, then rendering commands
        let test_zpl = std::fs::read("zpl/test.zpl");
        if let Ok(data) = test_zpl {
            let tokens = split_zpl_commands(&data).unwrap();

            // File should have more than just the initial commands - there should be
            // rendering commands after the font data
            assert!(
                tokens.len() > 10,
                "test.zpl should have many tokens, got {}",
                tokens.len()
            );

            // Should start with ~CC, ~CD, ~CT
            assert!(tokens[0].normalized.starts_with("~CC"));
            assert!(tokens[1].normalized.starts_with("~CD"));
            assert!(tokens[2].normalized.starts_with("~CT"));

            // Should have ^XA labels after the font setup
            let xa_count = tokens.iter().filter(|t| t.normalized == "^XA").count();
            assert!(
                xa_count >= 7,
                "test.zpl should have 7+ ^XA tokens (one per label), got {}",
                xa_count
            );

            // Should have rendering commands like ^FO, ^FT, ^GB, ^BC
            let has_fo = tokens.iter().any(|t| t.normalized.starts_with("^FO"));
            let has_ft = tokens.iter().any(|t| t.normalized.starts_with("^FT"));
            let has_gb = tokens.iter().any(|t| t.normalized.starts_with("^GB"));
            let has_bc = tokens.iter().any(|t| t.normalized.starts_with("^BC"));

            assert!(has_fo, "test.zpl should contain ^FO commands");
            assert!(has_ft, "test.zpl should contain ^FT commands");
            assert!(has_gb, "test.zpl should contain ^GB commands");
            assert!(has_bc, "test.zpl should contain ^BC commands");
        }
    }

    #[test]
    fn test_empty_input() {
        let result = split_zpl_commands(b"").unwrap();
        assert_eq!(result.len(), 0);
    }

    #[test]
    fn test_whitespace_only() {
        let result = split_zpl_commands(b"   \n\r\t  ").unwrap();
        assert_eq!(result.len(), 0);
    }

    #[test]
    fn test_no_commands() {
        let result = split_zpl_commands(b"random text without commands").unwrap();
        assert_eq!(result.len(), 0);
    }

    #[test]
    fn test_mixed_whitespace() {
        let zpl = b"^XA\n^FO10,10\r\n^FDHello\t^FS\r^XZ";
        let tokens = split_zpl_commands(zpl).unwrap();
        let normalized = normalize_vec(&tokens);
        assert_eq!(
            normalized,
            vec!["^XA", "^FO10,10", "^FDHello", "^FS", "^XZ"]
        );
    }

    #[test]
    fn test_escaped_whitespace_literals() {
        // Test that literal "\r\n" strings are removed
        let zpl = b"^XA\\r\\n^FO10,10\\t^FDTest\\n^FS^XZ";
        let tokens = split_zpl_commands(zpl).unwrap();
        let normalized = normalize_vec(&tokens);
        assert_eq!(normalized, vec!["^XA", "^FO10,10", "^FDTest", "^FS", "^XZ"]);
    }

    #[test]
    fn test_command_without_parameters() {
        let zpl = b"^XA^FS^XZ";
        let tokens = split_zpl_commands(zpl).unwrap();
        let normalized = normalize_vec(&tokens);
        assert_eq!(normalized, vec!["^XA", "^FS", "^XZ"]);
    }

    #[test]
    fn test_complex_parameters() {
        let zpl = b"^XA^FO100,200^A0,30,28^FDHello World^FS^XZ";
        let tokens = split_zpl_commands(zpl).unwrap();
        let normalized = normalize_vec(&tokens);
        assert_eq!(
            normalized,
            vec![
                "^XA",
                "^FO100,200",
                "^A0,30,28",
                "^FDHello World",
                "^FS",
                "^XZ"
            ]
        );
    }

    #[test]
    fn test_barcode_commands() {
        let zpl = b"^XA^BY2,3,10^BCN,100,Y,N,N^FD123456^FS^XZ";
        let tokens = split_zpl_commands(zpl).unwrap();
        let normalized = normalize_vec(&tokens);
        assert_eq!(
            normalized,
            vec![
                "^XA",
                "^BY2,3,10",
                "^BCN,100,Y,N,N",
                "^FD123456",
                "^FS",
                "^XZ"
            ]
        );
    }

    #[test]
    fn test_graphic_box_commands() {
        let zpl = b"^XA^FO50,50^GB100,100,5,B^FS^XZ";
        let tokens = split_zpl_commands(zpl).unwrap();
        let normalized = normalize_vec(&tokens);
        assert_eq!(
            normalized,
            vec!["^XA", "^FO50,50", "^GB100,100,5,B", "^FS", "^XZ"]
        );
    }

    #[test]
    fn test_field_block_commands() {
        let zpl = b"^XA^FO10,10^FB200,4,0,L,0^FDMulti-line text^FS^XZ";
        let tokens = split_zpl_commands(zpl).unwrap();
        let normalized = normalize_vec(&tokens);
        assert_eq!(
            normalized,
            vec![
                "^XA",
                "^FO10,10",
                "^FB200,4,0,L,0",
                "^FDMulti-line text",
                "^FS",
                "^XZ"
            ]
        );
    }

    #[test]
    fn test_qr_code_commands() {
        let zpl = b"^XA^FO100,100^BQN,2,5^FDQA,http://example.com^FS^XZ";
        let tokens = split_zpl_commands(zpl).unwrap();
        let normalized = normalize_vec(&tokens);
        assert_eq!(
            normalized,
            vec![
                "^XA",
                "^FO100,100",
                "^BQN,2,5",
                "^FDQA,http://example.com",
                "^FS",
                "^XZ"
            ]
        );
    }

    #[test]
    fn test_multiple_labels() {
        let zpl = b"^XA^FDLabel1^FS^XZ^XA^FDLabel2^FS^XZ";
        let tokens = split_zpl_commands(zpl).unwrap();
        let normalized = normalize_vec(&tokens);
        assert_eq!(
            normalized,
            vec![
                "^XA",
                "^FDLabel1",
                "^FS",
                "^XZ",
                "^XA",
                "^FDLabel2",
                "^FS",
                "^XZ"
            ]
        );
    }

    #[test]
    fn test_caret_change_mid_label() {
        let zpl = b"^XA^FO10,10^FDStart^FS^CC!^FO20,20!FDMiddle!FS^CC^^FO30,30^FDEnd^FS^XZ";
        let tokens = split_zpl_commands(zpl).unwrap();
        let normalized = normalize_vec(&tokens);
        assert_eq!(
            normalized,
            vec![
                "^XA",
                "^FO10,10",
                "^FDStart",
                "^FS",
                "^CC!",
                "^FO20,20",
                "^FDMiddle",
                "^FS",
                "^CC^",
                "^FO30,30",
                "^FDEnd",
                "^FS",
                "^XZ"
            ]
        );
    }

    #[test]
    fn test_tilde_change_mid_label() {
        let zpl = b"^XA~TA000^FO10,10^FDTest^FS^CT#^FO20,20^FDAfter^FS^XZ";
        let tokens = split_zpl_commands(zpl).unwrap();
        let normalized = normalize_vec(&tokens);
        assert_eq!(
            normalized,
            vec![
                "^XA", "~TA000", "^FO10,10", "^FDTest", "^FS", "^CT#", "^FO20,20", "^FDAfter",
                "^FS", "^XZ"
            ]
        );
    }

    #[test]
    fn test_dur_with_zero_length() {
        let zpl = b"~DUR:1,0,^XA^FDTest^FS^XZ";
        let tokens = split_zpl_commands(zpl).unwrap();
        let normalized = normalize_vec(&tokens);
        assert_eq!(
            normalized,
            vec!["~DUR:1,0,", "^XA", "^FDTest", "^FS", "^XZ"]
        );
    }

    #[test]
    fn test_dur_without_colon() {
        let zpl = b"~DUR1,4,ABCDEFGH^XA^XZ";
        let tokens = split_zpl_commands(zpl).unwrap();
        let normalized = normalize_vec(&tokens);
        assert_eq!(normalized, vec!["~DUR1,4,ABCDEFGH", "^XA", "^XZ"]);
    }

    #[test]
    fn test_special_chars_in_field_data() {
        let zpl = b"^XA^FO10,10^FD!@#$%^&*()^FS^XZ";
        let tokens = split_zpl_commands(zpl).unwrap();
        let normalized = normalize_vec(&tokens);
        // Note: the ^&* part contains ^& which might be interpreted as command start
        // but since we're inside FD...FS, it should be treated as data
        assert!(normalized.contains(&"^FO10,10".to_string()));
        assert!(normalized.contains(&"^XA".to_string()));
        assert!(normalized.contains(&"^XZ".to_string()));
    }

    #[test]
    fn test_unicode_at_start_of_field_data() {
        for text in ["©", "é", "界", "🙂"] {
            let zpl = format!("^XA^FD{text}^FS^XZ");
            let tokens = split_zpl_commands(zpl.as_bytes()).unwrap();

            assert_eq!(tokens[1].normalized, format!("^FD{text}"));
        }
    }

    #[test]
    fn test_consecutive_commands_no_space() {
        let zpl = b"^XA^FO0,0^A0N,30,28^FDTest^FS^FO0,40^A0N,20,18^FDMore^FS^XZ";
        let tokens = split_zpl_commands(zpl).unwrap();
        assert!(tokens.len() >= 10);
        let normalized = normalize_vec(&tokens);
        assert!(normalized.contains(&"^XA".to_string()));
        assert!(normalized.contains(&"^FO0,0".to_string()));
        assert!(normalized.contains(&"^FO0,40".to_string()));
    }

    #[test]
    fn test_image_move_commands() {
        let zpl = b"^XA^MMT^LS0^LH0,0^PW812^LL1218^FO10,10^FDTest^FS^XZ";
        let tokens = split_zpl_commands(zpl).unwrap();
        let normalized = normalize_vec(&tokens);
        assert!(normalized.contains(&"^MMT".to_string()));
        assert!(normalized.contains(&"^LS0".to_string()));
        assert!(normalized.contains(&"^LH0,0".to_string()));
        assert!(normalized.contains(&"^PW812".to_string()));
        assert!(normalized.contains(&"^LL1218".to_string()));
    }

    #[test]
    fn test_font_commands() {
        let zpl = b"^XA^FO10,10^A@N,30,30,R:ARIAL.FNT^FDTest^FS^XZ";
        let tokens = split_zpl_commands(zpl).unwrap();
        let normalized = normalize_vec(&tokens);
        assert!(normalized.contains(&"^A@N,30,30,R:ARIAL.FNT".to_string()));
    }

    #[test]
    fn test_reverse_print_commands() {
        let zpl = b"^XA^FO10,10^FR^A0N,30^FDReversed^FS^XZ";
        let tokens = split_zpl_commands(zpl).unwrap();
        let normalized = normalize_vec(&tokens);
        assert!(normalized.contains(&"^FR".to_string()));
    }

    #[test]
    fn test_rotation_commands() {
        let zpl = b"^XA^FO100,100^FWR^A0N,30^FDRotated^FS^XZ";
        let tokens = split_zpl_commands(zpl).unwrap();
        let normalized = normalize_vec(&tokens);
        assert!(normalized.contains(&"^FWR".to_string()));
    }

    // ===== Additional ~DUR Tokenizer Tests =====

    #[test]
    fn test_dur_real_font_size() {
        // Test with realistic font size (17KB = 17364 bytes)
        // Create minimal TrueType header (first 32 bytes as hex)
        let mut hex_data = String::new();
        for _ in 0..17364 {
            hex_data.push_str("FF");
        }
        let zpl = format!("~DUR:R:1.FNT,17364,{}^XA^XZ", hex_data);
        let tokens = split_zpl_commands(zpl.as_bytes()).unwrap();
        let normalized = normalize_vec(&tokens);

        // Should have 3 tokens: ~DUR, ^XA, ^XZ
        assert_eq!(normalized.len(), 3, "Should have exactly 3 tokens");
        assert!(normalized[0].starts_with("~DUR:R:1.FNT,17364,"));
        assert_eq!(normalized[1], "^XA");
        assert_eq!(normalized[2], "^XZ");
    }

    #[test]
    fn test_dur_multiple_fonts_then_labels() {
        // Test the pattern from test.zpl: multiple ~DUR, then ~ID, then labels
        let zpl = b"~DUR:1,4,ABCDEFGH~DUR:2,4,12345678~ID1:FONT1~ID2:FONT2^XA^FDTest^FS^XZ";
        let tokens = split_zpl_commands(zpl).unwrap();
        let normalized = normalize_vec(&tokens);

        assert_eq!(normalized[0], "~DUR:1,4,ABCDEFGH");
        assert_eq!(normalized[1], "~DUR:2,4,12345678");
        assert!(normalized.contains(&"^XA".to_string()));
    }

    #[test]
    fn test_dur_with_device_naming_formats() {
        // Test various device naming formats: numeric, alphanumeric, with extensions
        let test_cases = vec![
            (b"~DUR:1,2,ABCD^XA^XZ" as &[u8], "~DUR:1,2,ABCD"),
            (b"~DUR:R:1,2,ABCD^XA^XZ", "~DUR:R:1,2,ABCD"),
            (b"~DUR:R:1.FNT,2,ABCD^XA^XZ", "~DUR:R:1.FNT,2,ABCD"),
            (b"~DUR:MYFONT,2,ABCD^XA^XZ", "~DUR:MYFONT,2,ABCD"),
        ];

        for (input, expected_first) in test_cases {
            let tokens = split_zpl_commands(input).unwrap();
            let normalized = normalize_vec(&tokens);
            assert_eq!(
                normalized[0],
                expected_first,
                "Failed for input: {:?}",
                std::str::from_utf8(input)
            );
        }
    }

    #[test]
    fn test_dur_boundary_after_caret_change() {
        // Test ~DUR after ^CC caret change
        let zpl = b"^CC~^XA^FDTest^FS^XZ~DUR:1,4,ABCDEFGH^XA^XZ";
        let tokens = split_zpl_commands(zpl).unwrap();
        let normalized = normalize_vec(&tokens);

        assert!(normalized.iter().any(|t| t.starts_with("~DUR:1,4,")));
        assert_eq!(normalized.iter().filter(|t| *t == "^XA").count(), 2);
    }

    #[test]
    fn test_dur_with_trailing_data() {
        // Ensure DUR doesn't consume more data than specified length
        let zpl = b"~DUR:1,2,ABCD1234EXTRA^XA^XZ";
        let tokens = split_zpl_commands(zpl).unwrap();
        let normalized = normalize_vec(&tokens);

        // Should stop after 2 bytes = 4 hex chars "ABCD"
        assert_eq!(normalized[0], "~DUR:1,2,ABCD");
        // "1234EXTRA" should be ignored or cause next token
    }

    #[test]
    fn test_dur_then_immediate_font_use() {
        // Test pattern: ~DUR loads font, then ^A@ uses it immediately
        let zpl = b"~DUR:1,4,ABCDEFGH^XA^FO10,10^A@N,30,0,R:1.FNT^FDTest^FS^XZ";
        let tokens = split_zpl_commands(zpl).unwrap();
        let normalized = normalize_vec(&tokens);

        assert!(normalized[0].starts_with("~DUR:1,4,"));
        assert!(normalized.iter().any(|t| t.starts_with("^A@")));
    }

    #[test]
    fn test_dur_case_insensitive() {
        // ZPL commands are case-insensitive
        let test_cases = vec![
            b"~DUR:1,2,ABCD^XA^XZ" as &[u8],
            b"~dur:1,2,ABCD^XA^XZ",
            b"~Dur:1,2,ABCD^XA^XZ",
            b"~dUr:1,2,ABCD^XA^XZ",
        ];

        for input in test_cases {
            let tokens = split_zpl_commands(input).unwrap();
            assert!(
                tokens.len() >= 3,
                "Failed for: {:?}",
                std::str::from_utf8(input)
            );
            let normalized = normalize_vec(&tokens);
            assert!(normalized[0].starts_with("~DUR:") || normalized[0].starts_with("~dur:"));
        }
    }

    #[test]
    fn test_dur_malformed_no_commas() {
        // Test DUR with missing commas - should still tokenize without panic
        let zpl = b"~DUR:1^XA^XZ";
        let result = split_zpl_commands(zpl);
        assert!(result.is_ok());
    }

    #[test]
    fn test_dur_empty_device_name() {
        // Test DUR with empty device name
        let zpl = b"~DUR:,4,ABCDEFGH^XA^XZ";
        let tokens = split_zpl_commands(zpl).unwrap();
        let normalized = normalize_vec(&tokens);
        assert!(normalized[0].starts_with("~DUR:,4,"));
    }

    #[test]
    fn test_dur_large_length_truncated() {
        // Test DUR with length larger than available data
        let zpl = b"~DUR:1,1000,ABCD^XA^XZ";
        let tokens = split_zpl_commands(zpl).unwrap();
        // Should not panic, should consume what's available
        assert!(!tokens.is_empty());
    }

    #[test]
    fn test_consecutive_dur_commands() {
        // Test multiple DUR commands back-to-back
        let zpl = b"~DUR:1,1,AB~DUR:2,1,CD~DUR:3,1,EF^XA^XZ";
        let tokens = split_zpl_commands(zpl).unwrap();
        let normalized = normalize_vec(&tokens);

        let dur_count = normalized.iter().filter(|t| t.starts_with("~DUR")).count();
        assert_eq!(dur_count, 3, "Should have 3 DUR commands");
    }

    #[test]
    fn test_dur_after_label() {
        // Test DUR appearing after a complete label (unusual but valid)
        let zpl = b"^XA^FDTest^FS^XZ~DUR:1,2,ABCD^XA^XZ";
        let tokens = split_zpl_commands(zpl).unwrap();
        let normalized = normalize_vec(&tokens);

        assert!(normalized.iter().any(|t| t.starts_with("~DUR")));
        assert_eq!(normalized.iter().filter(|t| *t == "^XA").count(), 2);
    }
}
