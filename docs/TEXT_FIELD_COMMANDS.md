# Text Field Commands Implementation

This document describes the implementation of five ZPL text field commands: ^FT, ^FV, ^FH, ^FR, and ^LR.

## Implemented Commands

### 1. ^FV - Field Value
**Purpose:** Alternative to ^FD for specifying field data.

**Syntax:** `^FVtext`

**Example:**
```zpl
^XA
^FO50,50^A0,30^FVHello World^FS
^XZ
```

**Implementation:** See `src/parser/commands/field_value.rs`

---

### 2. ^FH - Field Hex
**Purpose:** Enable hex character encoding in field data using escape sequences.

**Syntax:** `^FH[escape_char]`
- Default escape character is `_` (underscore)
- Custom escape character can be specified

**Example:**
```zpl
^XA
^FO50,50^A0,30^FH^FD_41_42_43^FS     ^! Renders as "ABC"
^FO50,100^A0,30^FH_^FD_C4_D6_DC^FS   ^! Renders as "ÄÖÜ"
^XZ
```

**Hex Encoding:**
- `_XX` where XX are hex digits represents a single byte
- Example: `_41` = 'A' (hex 0x41 = decimal 65)
- UTF-8 characters can be encoded using multiple hex sequences

**Implementation:** 
- Parser: `src/parser/commands/field_hex.rs`
- Decoder: `src/hex/decode.rs` (reused existing infrastructure)

---

### 3. ^FR - Field Reverse
**Purpose:** Invert colors within a specific field (black text becomes white, white becomes black).

**Syntax:** `^FR`

**Example:**
```zpl
^XA
^FO50,50^A0,30^FDNormal Text^FS
^FO50,100^FR^A0,30^FDReversed Text^FS
^XZ
```

**Behavior:**
- On normal labels: black text becomes white text (with black background for that field)
- On reversed labels (^LR): white text becomes black text
- Only affects the current field, reset by ^FS

**Implementation:** See `src/parser/commands/field_reverse.rs`

---

### 4. ^LR - Label Reverse
**Purpose:** Reverse the entire label (black background, white elements).

**Syntax:** `^LR[Y|N]`
- `^LRY` or `^LR`: Enable label reverse
- `^LRN`: Disable label reverse (return to normal)

**Example:**
```zpl
^XA
^LRY
^FO50,50^A0,30^FDWhite on Black^FS
^FO50,100^A0,25^FDEntire label is reversed^FS
^XZ
```

**Implementation:**
- Parser: `src/parser/commands/label_reverse.rs`
- Drawer: `src/drawers/mod.rs` (background and default colors inverted)

---

### 5. ^FT - Field Typeset
**Purpose:** Position text from baseline instead of top-left corner (like ^FO).

**Syntax:** `^FTx,y[,j]`
- `x`: horizontal position (dots)
- `y`: vertical position (dots) - measured from baseline
- `j`: justification (optional, 0-2)

**Example:**
```zpl
^XA
^FO50,50^A0,30^FDPositioned from top-left^FS
^FT100,150^A0,30^FDPositioned from baseline^FS
^XZ
```

**Current Implementation:**
- Positions are set correctly
- Full baseline adjustment based on font metrics is a future enhancement
- Currently behaves similarly to ^FO

**Implementation:** See `src/parser/commands/field_typeset.rs`

---

## Technical Details

### State Management
All commands properly integrate with `PrinterState`:
- `next_hex_escape_char`: Set by ^FH, consumed by ^FS
- `field_reverse_print`: Set by ^FR, consumed and reset by ^FS
- `label_reverse`: Set by ^LR, persists for entire label
- `next_element_position`: Set by ^FT, used by field separator
- `current_origin`: Set by both ^FO and ^FT

### Integration with Field Separator (^FS)
The field separator handler (`src/parser/commands/field_separator.rs`) processes:
1. Hex decoding if `next_hex_escape_char` is set
2. Field reverse print flag
3. Resets field-level state after creating element

### Rendering
The drawer (`src/drawers/mod.rs`) handles:
- Label reverse: inverts background and default drawing colors
- Field reverse: inverts text color for specific elements
- Proper color calculation: `label_reverse XOR field_reverse`

### Test Coverage
Each command has:
- Unit tests in its respective handler file
- Integration tests in `tests/integration_tests.rs`
- Example files in `examples/` directory

### Examples
See the following files for working examples:
- `examples/text_field_commands.zpl` - Demonstrates all 5 commands
- `examples/label_reverse.zpl` - Label reverse example

## Future Enhancements

### ^FT Baseline Positioning
Full baseline positioning would require:
1. Font metrics calculation for each font type
2. Adjusting Y coordinate based on font ascent/descent
3. Different handling for TrueType vs bitmap fonts

This is documented as a future enhancement but the command parsing and basic positioning is complete.

## References
- Go implementation: `zebrash/internal/parsers/field_*.go`
- ZPL Programming Guide: Zebra Technologies documentation
- Issue: [P1] Port text field commands: ^FT, ^FV, ^FH, ^FR, ^LR
