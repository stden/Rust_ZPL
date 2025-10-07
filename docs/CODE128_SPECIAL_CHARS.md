# Code128 Special Characters Implementation

This document describes the implementation of Code128 special character support in the Rust_ZPL parser.

## Overview

The Code128 barcode symbology supports various special control characters that are represented in ZPL using escape sequences starting with `>`. These special characters include function codes (FNC1-FNC4), code set switches (CodeA, CodeB), and shift characters.

## Supported Special Sequences

| ZPL Sequence | Name | Code128 Value | Description |
|--------------|------|---------------|-------------|
| `>6` | SHIFT | 98 | Temporarily switch to another code set for next character |
| `>;` | FNC1 | 102 | GS1 Application Identifier separator |
| `>:` | FNC2 | 97 | Message append |
| `>5` | FNC3 | 96 | Initialize scanner |
| `>7` | FNC4 | 100 | Extended ASCII (Set A/B) |
| `>8` | CodeA | 101 | Switch to Code Set A |
| `>9` | CodeB | 100 | Switch to Code Set B |

## Implementation Details

### Module: `src/parser/code128_special.rs`

This module contains the core functionality for parsing and processing Code128 special characters:

1. **`CodeElement` enum**: Represents either a regular character or a special control code
2. **`parse_special_chars()`**: Parses a ZPL data string and converts special sequences to `CodeElement` instances
3. **`elements_to_string()`**: Converts parsed elements back to a string with Unicode control characters

The Unicode private use area characters (U+00F1 - U+00F4) are used to represent FNC1-FNC4, matching the approach used in the Go implementation.

### Integration: `src/parser/commands/field_separator.rs`

The field separator handler processes Code128 barcode data through the special character parser before creating the barcode element:

```rust
if matches!(barcode_type, BarcodeSymbology::Code128) {
    let elements = code128_special::parse_special_chars(&text);
    code128_special::elements_to_string(&elements)
}
```

This ensures that all Code128 barcodes automatically have their special sequences processed.

## Usage Examples

### FNC1 for GS1-128

```zpl
^XA
^BC100,N,100,N,U
^FD>;010123456789012345^FS
^XZ
```

The `>;` sequence is converted to FNC1 character (U+00F1), which marks this as a GS1-128 barcode.

### SHIFT Character

```zpl
^XA
^BC100,N,100,N,N
^FD>6ABC>6123^FS
^XZ
```

The `>6` sequences indicate temporary code set switches for the following character.

### Multiple Special Characters

```zpl
^XA
^FO50,50^BY3^BCN,100,Y,N,N
^FD>;382436>6CODE128>752375152^FS
^XZ
```

This example from the test data combines FNC1 (`>;`) and SHIFT (`>6`) characters.

## Testing

### Unit Tests

The module includes 11 unit tests in `src/parser/code128_special.rs`:
- Individual special character parsing (>6, >;, >:, >5, >7, >8, >9)
- Multiple special characters in one string
- Edge cases (non-special `>` characters)
- String conversion with FNC codes

### Integration Tests

Four integration tests in `tests/code128_special_chars_test.rs`:
- Parsing ZPL with special characters
- Parsing ZPL without special characters (ensuring backwards compatibility)
- Multiple special characters
- All FNC codes together

### Field Separator Tests

Three additional tests in `src/parser/commands/field_separator.rs`:
- Code128 with special chars produces correct Unicode characters
- Regular Code128 data is preserved unchanged

## Limitations

1. **SHIFT character**: Currently not fully encoded in the output string as the rxing library may not support all Code128 control characters directly. The parser recognizes it but the encoder may handle it differently.

2. **Code set switches**: CodeA and CodeB switches are parsed but may be handled automatically by the rxing encoder based on the data content.

3. **rxing library**: The implementation uses the rxing Rust library for barcode encoding, which has different capabilities than the Go code128 library used in zebrash.

## Future Enhancements

1. Add support for more sophisticated SHIFT handling if rxing library adds support
2. Implement code set optimization based on data analysis
3. Add support for Code128 subset selection hints
4. Improve integration with UCC/EAN modes that automatically insert FNC1

## Compatibility

This implementation is designed to be compatible with Zebra printer behavior and maintains the same special character sequences as the ZPL specification. The conversion to Unicode control characters follows the pattern established in the zebrash Go implementation.
