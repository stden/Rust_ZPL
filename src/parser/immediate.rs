//! Immediate (tilde-prefixed) command handling.
//!
//! ZPL uses "tilde" commands that execute outside of the normal ^XA/^XZ
//! format blocks. The parser handles a subset of these commands to keep the
//! virtual printer state in sync with what a physical printer would do.

use std::io::Read;

use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64_STANDARD;
use flate2::read::ZlibDecoder;

use super::ParserError;
use crate::{Element, PrinterState};

/// Attempt to handle an immediate (tilde-prefixed) command.
///
/// Returns `Ok(true)` when the command is recognised and processed, `Ok(false)`
/// when the caller should treat it as unsupported.
pub fn handle_immediate_command(
    command: &str,
    state: &mut PrinterState,
    in_label: &mut bool,
    elements: &mut Vec<Element>,
    label_aborted: &mut bool,
) -> Result<bool, ParserError> {
    if command.eq_ignore_ascii_case("~JO") {
        state.reset_preserving_graphics();
        elements.clear();
        *in_label = false;
        *label_aborted = true;
        return Ok(true);
    }

    if command.len() >= 3 && command[..3].eq_ignore_ascii_case("~CC") {
        // Tokenizer already updated the caret character. No additional state
        // changes are necessary here.
        return Ok(true);
    }

    if command.len() >= 3 && command[..3].eq_ignore_ascii_case("~CT") {
        // Similar to ~CC: the tokenizer remaps the tilde character, so there is
        // nothing else to track in the printer state.
        return Ok(true);
    }

    if command.len() >= 3 && command[..3].eq_ignore_ascii_case("~DG") {
        download_graphic(&command[3..], state)?;
        return Ok(true);
    }

    if command.len() >= 4 && command[..4].eq_ignore_ascii_case("~DGR") {
        download_graphic(&command[4..], state)?;
        return Ok(true);
    }

    if command.len() >= 3 && command[..3].eq_ignore_ascii_case("~DY") {
        download_graphic(&command[3..], state)?;
        return Ok(true);
    }

    if command.len() >= 3 && command[..3].eq_ignore_ascii_case("~HS") {
        // Host status query; no state mutation required for offline parsing.
        return Ok(true);
    }

    if command.len() >= 3 && command[..3].eq_ignore_ascii_case("~SP") {
        let mode = command[3..].chars().next().unwrap_or('1');
        if matches!(mode, '0' | '2') {
            state.reset_preserving_graphics();
            elements.clear();
            *in_label = false;
            *label_aborted = true;
        } else if mode == '1' {
            *label_aborted = false;
        }
        return Ok(true);
    }

    if command.len() >= 3 && command[..3].eq_ignore_ascii_case("~TA") {
        // Template Allocation (~TA) - allocates memory for templates.
        // For offline parsing we don't manage printer memory, so treat as no-op.
        return Ok(true);
    }

    if command.len() >= 3 && command[..3].eq_ignore_ascii_case("~CD") {
        // Change Delimiter (~CD) - changes the delimiter character.
        // The tokenizer doesn't currently use delimiters for splitting,
        // so we accept this command but treat it as a no-op.
        return Ok(true);
    }

    if command.len() >= 4 && command[..4].eq_ignore_ascii_case("~JSN") {
        // Job Status - no state mutation required for offline parsing.
        return Ok(true);
    }

    if command.len() >= 3 && command[..3].eq_ignore_ascii_case("~SD") {
        // Set Darkness (~SD) - sets print darkness.
        // For offline parsing we don't control printer hardware, so treat as no-op.
        return Ok(true);
    }

    if command.len() >= 4 && command[..4].eq_ignore_ascii_case("~DUR") {
        // Download Updates to RAM (~DUR) - downloads resources (fonts, graphics) to RAM.
        // For offline parsing we don't need to process these resources, treat as no-op.
        return Ok(true);
    }

    // Handle bare ~ or very short tilde commands (tokenizer artifacts)
    // These can occur when the tokenizer splits on ~ characters inside field data
    if command.len() <= 2 && command.starts_with('~') {
        // Treat as no-op - likely part of field data that was incorrectly tokenized
        return Ok(true);
    }

    Ok(false)
}

fn download_graphic(params: &str, state: &mut PrinterState) -> Result<(), ParserError> {
    let mut payload = params.trim_start();
    if payload.starts_with(':') {
        payload = &payload[1..];
    }

    if payload.is_empty() {
        return Ok(());
    }

    let mut iter = payload.splitn(4, ',');
    let name = iter.next().unwrap_or("").trim();
    let total_bytes = iter
        .next()
        .and_then(|value| value.trim().parse::<usize>().ok());
    let _bytes_per_row = iter
        .next()
        .and_then(|value| value.trim().parse::<usize>().ok());
    let data_segment = iter.next().unwrap_or("").trim();

    if name.is_empty() || data_segment.is_empty() {
        return Ok(());
    }

    let graphic = decode_graphic_data(data_segment)?;

    if let Some(expected) = total_bytes
        && expected != graphic.len()
    {
        // Zebra printers accept commands even when the byte count does not
        // match, but logging a mismatch helps to spot malformed fixtures.
        // We keep the decoded data regardless of this discrepancy.
    }

    let row_bytes = _bytes_per_row.unwrap_or(0);
    state.stored_graphics.insert(
        name.to_string(),
        crate::printers::StoredGraphic {
            data: graphic.clone(),
            total_bytes: total_bytes.unwrap_or(graphic.len()),
            row_bytes,
        },
    );

    Ok(())
}

fn decode_graphic_data(data: &str) -> Result<Vec<u8>, ParserError> {
    let cleaned = data.trim();
    if let Some(rest) = cleaned.strip_prefix(":Z64:") {
        let (encoded, _) = rest.split_once(':').unwrap_or((rest, ""));
        let bytes = BASE64_STANDARD
            .decode(encoded)
            .map_err(|_| ParserError::InvalidCommand("~DGR".to_string()))?;
        let mut decoder = ZlibDecoder::new(&bytes[..]);
        let mut output = Vec::new();
        decoder
            .read_to_end(&mut output)
            .map_err(|_| ParserError::InvalidCommand("~DGR".to_string()))?;
        return Ok(output);
    }

    let mut ascii = String::with_capacity(cleaned.len());
    for ch in cleaned.chars() {
        if !ch.is_ascii_whitespace() {
            ascii.push(ch);
        }
    }

    if ascii.is_empty() {
        return Ok(Vec::new());
    }

    let decoded =
        hex::decode(ascii).map_err(|_| ParserError::InvalidCommand("~DGR".to_string()))?;
    Ok(decoded)
}
