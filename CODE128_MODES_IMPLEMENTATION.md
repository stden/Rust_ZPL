# Code128 Modes Implementation

## Overview

This document describes the implementation of Code128 barcode modes (A/D/N/U) with proper ZPL escape sequence handling.

## Implemented Modes

### Mode A - Force Code Set A
- **Description**: Forces the encoder to use Code Set A exclusively
- **Use Case**: Uppercase letters, digits, and control characters
- **Implementation**: Sets `ForceCodeSet = "A"` hint in rxing encoder
- **ZPL Example**: `^BCN,200,N,N,N,A^FD>;123456^FS`

### Mode D - Default (Auto-select)
- **Description**: Automatically selects the optimal Code Set for minimal barcode width
- **Use Case**: General-purpose encoding with automatic optimization
- **Implementation**: Uses rxing's default auto-selection algorithm
- **ZPL Example**: `^BCN,200,N,N,N,D^FD123456^FS`

### Mode N - Normal (Auto-select)
- **Description**: Similar to Mode D, auto-selects optimal Code Set
- **Use Case**: Standard encoding with Code Set switching
- **Implementation**: Uses same algorithm as Mode D (rxing default)
- **ZPL Example**: `^BCN,200,N,N,N,N^FD>;123456^FS`

### Mode U - UCC/EAN-128
- **Description**: GS1-128 barcode with automatic FNC1 prefix
- **Use Case**: Supply chain, shipping labels with Application Identifiers
- **Implementation**: Prepends FNC1 character (`\u{00f1}`) before encoding
- **ZPL Example**: `^BCN,200,N,N,N,U^FD123456^FS`

## ZPL Escape Sequences

The implementation handles the following ZPL escape sequences:

| ZPL Sequence | Function | rxing Unicode | Description |
|--------------|----------|---------------|-------------|
| `>;` | FNC1 | `\u{00f1}` | GS1 Application Identifier separator |
| `>8` | FNC1 | `\u{00f1}` | Alternative FNC1 encoding |
| `>:` | FNC2 | `\u{00f2}` | Message Append |
| `>5` | FNC3 | `\u{00f3}` | Initialize/Reset |
| `>6` | SHIFT | (removed) | Temporary Code Set switch (handled automatically) |

## Architecture

### File: `src/drawers/barcodes.rs`

#### Function: `render_code128_with_mode`
Main rendering function that:
1. Preprocesses ZPL escape sequences
2. Sets up rxing encoding hints based on mode
3. Renders the barcode with calibrated dimensions

#### Function: `preprocess_code128_data`
Preprocesses data by:
1. Converting ZPL escape sequences to rxing Unicode characters
2. Adding FNC1 for Mode U
3. Removing SHIFT characters (auto-handled by rxing)

## Testing

### Unit Tests (9 tests in `src/drawers/barcodes.rs`)

- `test_preprocess_code128_data_mode_u_adds_fnc1`: Mode U adds FNC1
- `test_preprocess_code128_data_fnc1_escape`: `>;` converts to FNC1
- `test_preprocess_code128_data_fnc2_escape`: `>:` converts to FNC2
- `test_preprocess_code128_data_fnc3_escape`: `>5` converts to FNC3
- `test_preprocess_code128_data_shift_removed`: `>6` SHIFT is removed
- `test_preprocess_code128_data_mode_a_no_fnc1`: Mode A doesn't add FNC1
- `test_preprocess_code128_data_mode_d_no_fnc1`: Mode D doesn't add FNC1
- `test_preprocess_code128_data_multiple_escapes`: Multiple escapes handled
- `test_preprocess_code128_data_mode_u_with_fnc1_escape`: Mode U + FNC1 escape

### Integration Tests (3 tests in `tests/integration_tests.rs`)

- `test_code128_mode_rendering`: All 4 modes render without errors
- `test_code128_mode_a_with_fnc1`: Mode A with FNC1 escape sequence
- `test_code128_mode_u_adds_fnc1`: Mode U automatically adds FNC1

### Example Files Tested

- `data/zpl/barcode128_mode_a.zpl` - 93.24% match with Labelary
- `data/zpl/barcode128_mode_d.zpl` - 92.84% match with Labelary
- `data/zpl/barcode128_mode_n.zpl` - 92.92% match with Labelary
- `data/zpl/barcode128_mode_u.zpl` - 92.84% match with Labelary

## Comparison with Labelary

The implementation achieves 92-93% pixel match with Labelary reference images.
Remaining differences are primarily due to:
- Font rendering for interpretation lines
- Minor spacing/quiet zone differences
- Text positioning

The barcode data itself is correctly encoded according to Code128 specifications.

## Future Improvements

1. Implement additional ZPL escape sequences (`>7`, `>9`, `>:`, `>;` for position 1)
2. Fine-tune barcode width calibration for closer Labelary match
3. Optimize Code Set switching for better compression
4. Add support for forced Code Set B and C modes

## References

- [ZPL Programming Guide](https://www.zebra.com/content/dam/zebra/manuals/printers/common/programming/zpl-zbi2-pm-en.pdf)
- [Code 128 Specification](https://en.wikipedia.org/wiki/Code_128)
- [GS1-128 Standard](https://www.gs1.org/standards/barcodes/application-identifiers)
- [rxing Library](https://github.com/rxing-core/rxing)
