//! Tokenization utilities ported from the Go `splitZplCommands` helper.
//!
//! Handles caret/tilde remapping (`^CC`, `^CT`) and normalises command
//! prefixes while producing command sequences suitable for the Rust parser.

use crate::zebrash::parser::ParserError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandToken {
    pub raw: String,
    pub normalized: String,
}

impl CommandToken {
    fn new(raw: String, normalized: String) -> Self {
        Self { raw, normalized }
    }
}

/// Split raw ZPL data into individual command tokens.
pub fn split_zpl_commands(input: &[u8]) -> Result<Vec<CommandToken>, ParserError> {
    let mut data = String::from_utf8_lossy(input).into_owned();
    // Remove all whitespace characters (newlines, tabs, spaces)
    data.retain(|c| !matches!(c, '\n' | '\r' | '\t'));

    if data.is_empty() {
        return Ok(Vec::new());
    }

    let mut caret = '^';
    let mut tilde = '~';
    let mut tokens = Vec::new();
    let bytes = data.as_bytes();
    let mut idx = 0;

    while idx < bytes.len() {
        let ch = bytes[idx] as char;
        if ch == caret || ch == tilde || ch == '^' || ch == '~' {
            let start = idx;
            idx += 1;
            while idx < bytes.len() {
                let next = bytes[idx] as char;
                if next == caret || next == tilde || next == '^' || next == '~' {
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

            if normalized.starts_with("^CT") || normalized.starts_with("~CT") {
                if normalized.len() >= 4 {
                    if let Some(new_tilde) = raw.chars().nth(3) {
                        tilde = new_tilde;
                    }
                }
            } else if normalized.starts_with("^CC") || normalized.starts_with("~CC") {
                if normalized.len() >= 4 {
                    if let Some(new_caret) = raw.chars().nth(3) {
                        caret = new_caret;
                    }
                }
            }

            tokens.push(CommandToken::new(raw.clone(), normalized));
        } else {
            idx += 1;
        }
    }

    Ok(tokens)
}

fn normalize_command(raw: &str, tilde: char, caret: char) -> String {
    let mut normalized = raw.to_string();

    if caret != '^' && normalized.starts_with(caret) {
        normalized.replace_range(0..1, "^");
    }

    if tilde != '~' && normalized.starts_with(tilde) {
        normalized.replace_range(0..1, "~");
    }

    normalized.trim_start().to_string()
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
