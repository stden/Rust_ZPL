//! Immediate (tilde-prefixed) command handling.
//!
//! ZPL uses "tilde" commands that execute outside of the normal ^XA/^XZ
//! format blocks. The parser handles a subset of these commands to keep the
//! virtual printer state in sync with what a physical printer would do.

use super::ParserError;
use crate::hex::decode_graphic_field_data;
use crate::printers::{STORED_GRAPHICS_DEFAULT_PATH, StoredGraphic};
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

    // Check ~DGR (4 chars) BEFORE ~DG (3 chars) to avoid false matches
    if command.len() >= 4 && command[..4].eq_ignore_ascii_case("~DGR") {
        download_graphic(&command[4..], state)?;
        return Ok(true);
    }

    if command.len() >= 3 && command[..3].eq_ignore_ascii_case("~DG") {
        download_graphic(&command[3..], state)?;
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
        // Download Updates to RAM (~DUR) - downloads TrueType fonts to RAM.
        download_font(&command[4..], state)?;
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
    let raw_name = iter.next().unwrap_or("").trim();
    let total_bytes = iter
        .next()
        .and_then(|value| value.trim().parse::<usize>().ok())
        .unwrap_or(0);
    let mut row_bytes = iter
        .next()
        .and_then(|value| value.trim().parse::<usize>().ok())
        .unwrap_or(1)
        .min(99999);
    let data_segment = iter.next().unwrap_or("").trim();

    if row_bytes == 0 && total_bytes > 0 {
        row_bytes = total_bytes;
    }

    let graphic = decode_graphic_field_data(data_segment, row_bytes)
        .map_err(|e| ParserError::InvalidCommand(format!("~DG: {}", e)))?;

    let mut path = if raw_name.is_empty() {
        STORED_GRAPHICS_DEFAULT_PATH.to_string()
    } else {
        raw_name.to_string()
    };

    if let Some((base, _)) = path.split_once('.') {
        path = format!("{base}.GRF");
    } else {
        path.push_str(".GRF");
    }

    state.stored_graphics.insert(
        path,
        StoredGraphic {
            data: graphic.clone(),
            total_bytes: if total_bytes == 0 {
                graphic.len()
            } else {
                total_bytes
            },
            row_bytes,
        },
    );

    Ok(())
}

fn download_font(params: &str, state: &mut PrinterState) -> Result<(), ParserError> {
    // Parse: ~DUR:device,length,hex_data
    // Example: ~DUR:1,17364,<hex_data>
    // The device (1) becomes the font name that can be referenced as R:1.FNT, 1.FNT, or just 1

    let mut payload = params.trim_start();
    if payload.starts_with(':') {
        payload = &payload[1..];
    }

    if payload.is_empty() {
        return Ok(());
    }

    // Split by comma to extract device, length, and hex data
    let parts: Vec<&str> = payload.splitn(3, ',').collect();

    if parts.len() < 3 {
        return Ok(()); // Invalid format
    }

    // First part is the device/font identifier (e.g., "1")
    let device_id = parts[0].trim();
    let total_bytes = parts[1].trim().parse::<usize>().ok();
    let mut hex_data = parts[2].trim();

    if hex_data.is_empty() || device_id.is_empty() {
        return Ok(());
    }

    // IMPORTANT: According to ZPL spec, the 's' parameter is the number of
    // BINARY bytes, not hex characters. Since hex encoding uses 2 chars per byte,
    // we need to read s*2 hex characters.
    if let Some(expected_binary_len) = total_bytes {
        let expected_hex_len = expected_binary_len * 2;
        if hex_data.len() > expected_hex_len {
            hex_data = &hex_data[..expected_hex_len];
        }
    }

    // Decode hex data to binary
    let font_data = hex::decode(hex_data)
        .map_err(|e| ParserError::InvalidCommand(format!("~DUR hex decode error: {}", e)))?;

    // Verify that decoded binary size matches the specified parameter
    if let Some(expected_binary_len) = total_bytes
        && expected_binary_len != font_data.len()
    {
        // Log mismatch but proceed - printer accepts this
    }

    let font_obj = crate::printers::StoredFont {
        data: font_data.clone(),
        font_name: device_id.to_string(),
    };

    // Store font with multiple name variants so it can be found regardless of reference format:
    // - "1" (device ID)
    // - "1.FNT"
    // - "1.TTF"
    // - "R:1" (with device prefix)
    // - "R:1.FNT"
    // - "R:1.TTF"
    state
        .stored_fonts
        .insert(device_id.to_string(), font_obj.clone());
    state
        .stored_fonts
        .insert(format!("{}.FNT", device_id), font_obj.clone());
    state
        .stored_fonts
        .insert(format!("{}.TTF", device_id), font_obj.clone());
    state
        .stored_fonts
        .insert(format!("R:{}", device_id), font_obj.clone());
    state
        .stored_fonts
        .insert(format!("R:{}.FNT", device_id), font_obj.clone());
    state
        .stored_fonts
        .insert(format!("R:{}.TTF", device_id), font_obj);

    Ok(())
}

// decode_graphic_data is now replaced by decode_graphic_field_data from hex/decode.rs

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stores_downloaded_unbounded_font() {
        let mut state = PrinterState::default();
        let command = "~DUR:TEST.FNT,6,414243444546";
        let mut in_label = false;
        let mut elements = vec![];
        let mut label_aborted = false;
        handle_immediate_command(
            command,
            &mut state,
            &mut in_label,
            &mut elements,
            &mut label_aborted,
        )
        .unwrap();

        let stored = state
            .stored_fonts
            .get("TEST.FNT")
            .cloned()
            .expect("font should be stored");
        assert_eq!(stored.data, b"ABCDEF");
    }

    #[test]
    fn test_dur_stores_font_with_all_name_variants() {
        let mut state = PrinterState::default();
        let command = "~DUR:1,3,414243";
        let mut in_label = false;
        let mut elements = vec![];
        let mut label_aborted = false;

        handle_immediate_command(
            command,
            &mut state,
            &mut in_label,
            &mut elements,
            &mut label_aborted,
        )
        .unwrap();

        // Should store font with all name variants
        assert!(state.stored_fonts.contains_key("1"));
        assert!(state.stored_fonts.contains_key("1.FNT"));
        assert!(state.stored_fonts.contains_key("1.TTF"));
        assert!(state.stored_fonts.contains_key("R:1"));
        assert!(state.stored_fonts.contains_key("R:1.FNT"));
        assert!(state.stored_fonts.contains_key("R:1.TTF"));

        // All variants should have same data
        assert_eq!(state.stored_fonts.get("1").unwrap().data, b"ABC");
        assert_eq!(state.stored_fonts.get("R:1.FNT").unwrap().data, b"ABC");
    }

    #[test]
    fn test_dur_with_device_id_prefix() {
        let mut state = PrinterState::default();
        let command = "~DUR:R:2,4,41424344";
        let mut in_label = false;
        let mut elements = vec![];
        let mut label_aborted = false;

        handle_immediate_command(
            command,
            &mut state,
            &mut in_label,
            &mut elements,
            &mut label_aborted,
        )
        .unwrap();

        // Should store with the device name as-is
        assert!(state.stored_fonts.contains_key("R:2"));
        assert_eq!(state.stored_fonts.get("R:2").unwrap().data, b"ABCD");
    }

    #[test]
    fn test_dur_case_insensitive_command() {
        let mut state = PrinterState::default();
        let test_cases = vec!["~DUR:1,2,4142", "~dur:1,2,4142", "~Dur:1,2,4142"];

        for command in test_cases {
            state.stored_fonts.clear();
            let mut in_label = false;
            let mut elements = vec![];
            let mut label_aborted = false;

            let result = handle_immediate_command(
                command,
                &mut state,
                &mut in_label,
                &mut elements,
                &mut label_aborted,
            );

            assert!(result.is_ok());
            assert!(state.stored_fonts.contains_key("1"));
            assert_eq!(state.stored_fonts.get("1").unwrap().data, b"AB");
        }
    }

    #[test]
    fn test_dur_invalid_hex_data() {
        let mut state = PrinterState::default();
        let command = "~DUR:1,2,GGGG"; // Invalid hex
        let mut in_label = false;
        let mut elements = vec![];
        let mut label_aborted = false;

        let result = handle_immediate_command(
            command,
            &mut state,
            &mut in_label,
            &mut elements,
            &mut label_aborted,
        );

        // Should return error
        assert!(result.is_err());
    }

    #[test]
    fn test_dur_empty_device_name() {
        let mut state = PrinterState::default();
        let command = "~DUR:,4,41424344";
        let mut in_label = false;
        let mut elements = vec![];
        let mut label_aborted = false;

        let result = handle_immediate_command(
            command,
            &mut state,
            &mut in_label,
            &mut elements,
            &mut label_aborted,
        );

        // Should succeed but not store anything (empty name)
        assert!(result.is_ok());
        assert!(state.stored_fonts.is_empty());
    }

    #[test]
    fn test_dur_missing_parameters() {
        let mut state = PrinterState::default();
        let test_cases = vec!["~DUR:", "~DUR:1", "~DUR:1,2"];

        for command in test_cases {
            let mut in_label = false;
            let mut elements = vec![];
            let mut label_aborted = false;

            let result = handle_immediate_command(
                command,
                &mut state,
                &mut in_label,
                &mut elements,
                &mut label_aborted,
            );

            // Should succeed but not store (invalid format)
            assert!(result.is_ok());
        }
    }

    #[test]
    fn test_dur_length_mismatch() {
        let mut state = PrinterState::default();
        // Specify 10 bytes but only provide 3 bytes (6 hex chars)
        let command = "~DUR:1,10,414243";
        let mut in_label = false;
        let mut elements = vec![];
        let mut label_aborted = false;

        let result = handle_immediate_command(
            command,
            &mut state,
            &mut in_label,
            &mut elements,
            &mut label_aborted,
        );

        // Should succeed and store what was provided
        assert!(result.is_ok());
        assert!(state.stored_fonts.contains_key("1"));
        assert_eq!(state.stored_fonts.get("1").unwrap().data, b"ABC");
    }

    #[test]
    fn test_dur_multiple_fonts() {
        let mut state = PrinterState::default();
        let commands = vec!["~DUR:1,2,4142", "~DUR:2,2,4344", "~DUR:3,2,4546"];

        for command in commands {
            let mut in_label = false;
            let mut elements = vec![];
            let mut label_aborted = false;

            handle_immediate_command(
                command,
                &mut state,
                &mut in_label,
                &mut elements,
                &mut label_aborted,
            )
            .unwrap();
        }

        // Should have all three fonts
        assert!(state.stored_fonts.contains_key("1"));
        assert!(state.stored_fonts.contains_key("2"));
        assert!(state.stored_fonts.contains_key("3"));

        assert_eq!(state.stored_fonts.get("1").unwrap().data, b"AB");
        assert_eq!(state.stored_fonts.get("2").unwrap().data, b"CD");
        assert_eq!(state.stored_fonts.get("3").unwrap().data, b"EF");
    }

    #[test]
    fn test_dur_font_overwrite() {
        let mut state = PrinterState::default();
        let mut in_label = false;
        let mut elements = vec![];
        let mut label_aborted = false;

        // First font
        handle_immediate_command(
            "~DUR:1,2,4142",
            &mut state,
            &mut in_label,
            &mut elements,
            &mut label_aborted,
        )
        .unwrap();

        assert_eq!(state.stored_fonts.get("1").unwrap().data, b"AB");

        // Overwrite with new data
        handle_immediate_command(
            "~DUR:1,2,4344",
            &mut state,
            &mut in_label,
            &mut elements,
            &mut label_aborted,
        )
        .unwrap();

        // Should be updated
        assert_eq!(state.stored_fonts.get("1").unwrap().data, b"CD");
    }

    #[test]
    fn test_dur_preserved_across_reset() {
        let mut state = PrinterState::default();
        let mut in_label = false;
        let mut elements = vec![];
        let mut label_aborted = false;

        // Store font
        handle_immediate_command(
            "~DUR:1,2,4142",
            &mut state,
            &mut in_label,
            &mut elements,
            &mut label_aborted,
        )
        .unwrap();

        assert!(state.stored_fonts.contains_key("1"));

        // Reset preserving graphics (should also preserve fonts)
        state.reset_preserving_graphics();

        // Font should still be there
        assert!(state.stored_fonts.contains_key("1"));
        assert_eq!(state.stored_fonts.get("1").unwrap().data, b"AB");
    }

    #[test]
    fn test_sp1_resumes_printing() {
        let mut state = PrinterState::default();
        let mut in_label = true;
        let mut elements = vec![];
        let mut label_aborted = false;

        let result = handle_immediate_command(
            "~SP1",
            &mut state,
            &mut in_label,
            &mut elements,
            &mut label_aborted,
        );
        assert!(result.is_ok());
        assert!(!label_aborted);
    }

    #[test]
    fn test_sp2_aborts_label() {
        let mut state = PrinterState::default();
        let mut in_label = true;
        let mut elements = vec![Element::new(
            crate::ElementId(0),
            crate::elements::ElementKind::RawCommand("test".to_string()),
        )];
        let mut label_aborted = false;

        let result = handle_immediate_command(
            "~SP2",
            &mut state,
            &mut in_label,
            &mut elements,
            &mut label_aborted,
        );
        assert!(result.is_ok());
        assert!(label_aborted);
        assert!(elements.is_empty());
    }

    #[test]
    fn test_bare_tilde_is_noop() {
        let mut state = PrinterState::default();
        let mut in_label = false;
        let mut elements = vec![];
        let mut label_aborted = false;

        let result = handle_immediate_command(
            "~",
            &mut state,
            &mut in_label,
            &mut elements,
            &mut label_aborted,
        );
        assert!(result.is_ok());
        assert!(result.unwrap());
    }

    #[test]
    fn test_short_tilde_command_is_noop() {
        let mut state = PrinterState::default();
        let mut in_label = false;
        let mut elements = vec![];
        let mut label_aborted = false;

        let result = handle_immediate_command(
            "~X",
            &mut state,
            &mut in_label,
            &mut elements,
            &mut label_aborted,
        );
        assert!(result.is_ok());
        assert!(result.unwrap());
    }

    #[test]
    fn test_unknown_tilde_returns_false() {
        let mut state = PrinterState::default();
        let mut in_label = false;
        let mut elements = vec![];
        let mut label_aborted = false;

        let result = handle_immediate_command(
            "~ZZZ",
            &mut state,
            &mut in_label,
            &mut elements,
            &mut label_aborted,
        );
        assert!(result.is_ok());
        assert!(!result.unwrap());
    }

    #[test]
    fn test_download_graphic_empty_params() {
        let mut state = PrinterState::default();
        let mut in_label = false;
        let mut elements = vec![];
        let mut label_aborted = false;

        let result = handle_immediate_command(
            "~DG",
            &mut state,
            &mut in_label,
            &mut elements,
            &mut label_aborted,
        );
        assert!(result.is_ok());
    }

    #[test]
    fn test_download_graphic_empty_name() {
        let mut state = PrinterState::default();
        let mut in_label = false;
        let mut elements = vec![];
        let mut label_aborted = false;

        let result = handle_immediate_command(
            "~DG,4,2,FFFFFFFF",
            &mut state,
            &mut in_label,
            &mut elements,
            &mut label_aborted,
        );
        assert!(result.is_ok());
    }

    #[test]
    fn test_ct_command() {
        let mut state = PrinterState::default();
        let mut in_label = false;
        let mut elements = vec![];
        let mut label_aborted = false;

        let result = handle_immediate_command(
            "~CT#",
            &mut state,
            &mut in_label,
            &mut elements,
            &mut label_aborted,
        );
        assert!(result.is_ok());
        assert!(result.unwrap());
    }

    #[test]
    fn test_dy_command() {
        let mut state = PrinterState::default();
        let mut in_label = false;
        let mut elements = vec![];
        let mut label_aborted = false;

        let result = handle_immediate_command(
            "~DYTMP.GRF,4,2,FFFFFFFF",
            &mut state,
            &mut in_label,
            &mut elements,
            &mut label_aborted,
        );
        assert!(result.is_ok());
        assert!(state.stored_graphics.contains_key("TMP.GRF"));
    }

    #[test]
    fn test_dgr_command() {
        let mut state = PrinterState::default();
        let mut in_label = false;
        let mut elements = vec![];
        let mut label_aborted = false;

        let result = handle_immediate_command(
            "~DGR:TEST.GRF,2,1,FFFF",
            &mut state,
            &mut in_label,
            &mut elements,
            &mut label_aborted,
        );
        assert!(result.is_ok());
        assert!(state.stored_graphics.contains_key("TEST.GRF"));
    }

    #[test]
    fn test_dur_empty_payload() {
        let mut state = PrinterState::default();
        let mut in_label = false;
        let mut elements = vec![];
        let mut label_aborted = false;

        let result = handle_immediate_command(
            "~DUR:",
            &mut state,
            &mut in_label,
            &mut elements,
            &mut label_aborted,
        );
        assert!(result.is_ok());
        assert!(state.stored_fonts.is_empty());
    }

    #[test]
    fn test_dur_empty_hex_data() {
        let mut state = PrinterState::default();
        let mut in_label = false;
        let mut elements = vec![];
        let mut label_aborted = false;

        let result = handle_immediate_command(
            "~DUR:1,0,",
            &mut state,
            &mut in_label,
            &mut elements,
            &mut label_aborted,
        );
        assert!(result.is_ok());
    }
}
