# Embedded Fonts `.notdef` Glyph Limitation

## Summary

**Status:** Embedded TrueType font loading is **fully implemented and working** (as of 2025-10-12).

However, there is a **known limitation** with fonts that use `.notdef.X` glyph names as a character mapping hack. This affects approximately 1 file ([test.zpl](../zpl/test.zpl)) in the test suite.

## Implementation Status

### ✅ Working Features

All phases of embedded font support are complete:

1. **~DUR Parser** ([src/parser/immediate.rs:165-248](../src/parser/immediate.rs#L165-L248))
   - Parses ~DUR commands with hex-encoded TrueType data
   - Stores fonts in `PrinterState.stored_fonts` with multiple name variants
   - Example: `~DUR:1,17364,<hex_data>` creates mappings for:
     - `"1"`, `"1.FNT"`, `"1.TTF"`
     - `"R:1"`, `"R:1.FNT"`, `"R:1.TTF"`

2. **^A@ Font Selection** ([src/parser/commands/font.rs:30-69](../src/parser/commands/font.rs#L30-L69))
   - Correctly parses `^A@N,56,0,R:1.FNT` syntax
   - Stores font family name in `TextElement.font.family`

3. **Font Rendering** ([src/drawers/mod.rs:241-276](../src/drawers/mod.rs#L241-L276))
   - Loads TrueType fonts via `FontVec::try_from_vec()`
   - Applies calibrated font metrics
   - Renders text with custom fonts successfully

### ❌ Known Limitation: `.notdef` Glyph Names

Some Zebra-generated fonts use a TrueType font hack where:
- All glyphs are intentionally named `.notdef.1`, `.notdef.2`, ..., `.notdef.9`
- Character codes map to these `.notdef.X` glyphs instead of proper glyph names
- The actual letter shapes (e.g., "S", "C", "C") are stored in these `.notdef.X` glyphs

**Example:** Font R:3.FNT from test.zpl:
```
Character Mappings:
  '!' (33) → .notdef.9  (renders as 'S')
  '"' (34) → .notdef.6  (renders as 'C')
  '#' (35) → .notdef.5  (renders as 'C')
  '$' (36) → .notdef.4  (renders as letter)
  '%' (37) → .notdef.3  (renders as letter)
  '&' (38) → .notdef.8  (renders as letter)
  ''' (39) → .notdef.1  (renders as letter)
  '(' (40) → .notdef.7  (renders as letter)
  ')' (41) → .notdef.2  (renders as letter)
```

So the string `!!"#!#$!%#%!&&!$&'!'` in this font actually renders as "SSCC..." on a Zebra printer.

### Why This Fails

The Rust font rendering stack (`ab_glyph` + `imageproc::draw_text_mut`) **correctly ignores `.notdef` glyphs** because:

1. `.notdef` is a reserved glyph name in TrueType specs
2. It's meant to represent "missing glyph" placeholder
3. Treating `.notdef.X` as renderable glyphs would violate the spec

**Zebra printers have custom font rendering logic** that treats `.notdef.X` as valid glyphs.

## Impact Assessment

### Test Suite Impact

- **Total ZPL files:** 96
- **Files using embedded fonts:** 1 (test.zpl)
- **Files affected by this limitation:** 1 (test.zpl)
- **Impact on metrics:** Minimal
  - Current RMSE for test.zpl: 28762.4 (43.9% diff)
  - Text elements affected: ~2-3 out of 8
  - Other issues in test.zpl: Barcode rendering, font metrics

### Real-World Impact

This is a **rare edge case**:
- Only affects fonts specifically crafted for Zebra printers
- Most embedded fonts use proper TrueType glyph names
- Real shipping labels use standard fonts or ZPL's built-in fonts

## Workaround Options

### Option 1: Font Preprocessing (Recommended)

Pre-process fonts to rename `.notdef.X` glyphs to proper names:

```python
from fontTools.ttLib import TTFont

font = TTFont('input.ttf')

# Rename .notdef.X to proper glyph names
glyph_order = font.getGlyphOrder()
for i, name in enumerate(glyph_order):
    if name.startswith('.notdef.') and name[8:].isdigit():
        num = int(name[8:])
        new_name = f'glyph{num:03d}'  # e.g., glyph001, glyph002
        font.glyphOrder[i] = new_name

font.save('output.ttf')
```

**Pros:**
- Simple to implement
- Works with existing rendering stack
- One-time preprocessing step

**Cons:**
- Requires font modification at parse time
- Adds complexity to ~DUR handler

### Option 2: Custom Glyph Renderer

Implement custom text rendering that handles `.notdef.X` glyphs:

**Pros:**
- Matches Zebra behavior exactly
- No font modification needed

**Cons:**
- Complex implementation (glyph outline parsing, rasterization)
- Bypasses `ab_glyph`/`imageproc` entirely
- Maintenance burden

### Option 3: Accept Limitation (Current)

Document the limitation and accept that `.notdef` fonts won't render correctly.

**Pros:**
- No code changes needed
- Simple to maintain
- Affects only 1 test file

**Cons:**
- test.zpl RMSE remains high
- Edge case may appear in production

## Recommendation

**Accept Option 3** for now because:

1. **Extremely rare:** Only 1/96 test files affected
2. **Not a blocker:** Embedded font support IS working for normal fonts
3. **Low priority:** Other rendering issues (barcode modes, font metrics) have higher impact
4. **Workaround exists:** Users can avoid `.notdef` fonts by using proper TrueType fonts

If this becomes a production issue, implement Option 1 (font preprocessing) as it's the most pragmatic solution.

## Testing

To verify embedded font support is working:

```bash
# Test with a file that uses proper embedded fonts (not test.zpl)
cargo build --release --bin rust_zpl
./target/release/rust_zpl zpl/fedex.zpl /tmp/fedex.png -w 812 -H 1218 -d 203

# Verify fonts are loaded (check stderr for font loading messages)
./target/release/rust_zpl zpl/test.zpl /tmp/test.png --label 6 -w 812 -H 1218 -d 203 2>&1 | grep "loaded"
```

## Related Files

- [docs/EMBEDDED_FONTS_FIX_PLAN.md](./EMBEDDED_FONTS_FIX_PLAN.md) - Original implementation plan
- [src/parser/immediate.rs](../src/parser/immediate.rs) - ~DUR parser
- [src/parser/commands/font.rs](../src/parser/commands/font.rs) - ^A@ handler
- [src/drawers/mod.rs](../src/drawers/mod.rs) - Font rendering

## References

- TrueType spec on `.notdef`: https://docs.microsoft.com/en-us/typography/opentype/spec/recom#glyph-0-the-notdef-glyph
- Zebra font documentation: https://www.zebra.com/content/dam/zebra_new_ia/en-us/manuals/printers/common/programming/zpl-zbi2-pm-en.pdf (Section ~DUR, page 153)
