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
    let mut data = String::from_utf8_lossy(input).into_owned();
    // Remove all whitespace characters (newlines, tabs, spaces)
    data.retain(|c| !matches!(c, '\n' | '\r' | '\t'));

    // Handle escape sequences like \r\n that appear as literal strings in ZPL files
    // Replace \r\n, \r, \n, \t with empty string
    data = data.replace("\\r\\n", "");
    data = data.replace("\\r", "");
    data = data.replace("\\n", "");
    data = data.replace("\\t", "");

    if data.is_empty() {
        return Ok(Vec::new());
    }

    let mut caret = b'^';
    let mut tilde = b'~';
    let mut tokens = Vec::with_capacity(data.len() / 4);
    let bytes = data.as_bytes();
    let mut idx = 0;

    while idx < bytes.len() {
        let ch = bytes[idx];
        if ch == caret || ch == tilde || ch == b'^' || ch == b'~' {
            let start = idx;
            idx += 1;
            while idx < bytes.len() {
                let next = bytes[idx];
                if next == caret || next == tilde || next == b'^' || next == b'~' {
                    break;
                }
                idx += 1;
            }

            let mut end = idx;
            let mut raw = data[start..end].to_string();

            if (raw.starts_with("^CT")
                || raw.starts_with("^CC")
                || raw.starts_with("~CT")
                || raw.starts_with("~CC"))
                && raw.len() > 4
            {
                end = (start + 4).min(data.len());
                raw = data[start..end].to_string();
            }

            // For CC/CT commands, ensure we have exactly 4 bytes (^CC<char> or ^CT<char>)
            // Only append if we currently have 3 characters
            if (raw.starts_with("^CT")
                || raw.starts_with("^CC")
                || raw.starts_with("~CT")
                || raw.starts_with("~CC"))
                && raw.len() == 3
                && end < data.len()
            {
                raw.push(data.as_bytes()[end] as char);
                end += 1;
            }

            if raw.is_empty() {
                idx = end;
                continue;
            }

            idx = end;

            let normalized = normalize_command(&raw, tilde, caret);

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

fn normalize_command(raw: &str, tilde: u8, caret: u8) -> String {
    let trimmed = raw.trim_start();
    if trimmed.is_empty() {
        return String::new();
    }

    let mut normalized = String::with_capacity(trimmed.len());
    let first_byte = trimmed.as_bytes()[0];
    let normalized_first = if first_byte == caret && caret != b'^' {
        '^'
    } else if first_byte == tilde && tilde != b'~' {
        '~'
    } else {
        first_byte as char
    };
    normalized.push(normalized_first);
    normalized.push_str(&trimmed[1..]);
    normalized
}

#[cfg(test)]
mod tests {
    use super::*;

    fn normalize_vec(tokens: &[CommandToken]) -> Vec<String> {
        tokens.iter().map(|t| t.normalized.clone()).collect()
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
}
