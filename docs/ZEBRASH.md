# Zebrash Module Overview

`src/zebrash/` is the Rust landing zone for porting the mature **zebrash** ZPL
renderer from Go. The directory mirrors the Go package layout so the parser,
virtual printer, and drawing pipeline can be migrated feature by feature while
keeping the public API stable.

## Directory Layout

| Path | Role |
|------|------|
| `src/zebrash/mod.rs` | Top-level module that re-exports frequently used types and wires submodules together. |
| `src/zebrash/parser/` | Tokenisation (`tokenizer.rs`), the parser state machine (`mod.rs`), and individual command handlers (`commands/`). |
| `src/zebrash/printers/` | Virtual printer state (`mod.rs`) that persists label defaults, font settings, downloaded graphics, and field-level overrides. |
| `src/zebrash/elements/` | Shared data models (`LabelInfo`, `Element`, and friends) plus helper enums/structs used by both the parser and drawer. |
| `src/zebrash/drawers/` | Raster renderer (`mod.rs`) and barcode-specific routines (`barcodes.rs`). Consumes `LabelInfo` values produced by the parser. |
| `src/zebrash/barcodes/` | Placeholder namespace for future barcode encoders beyond Code128. |
| `src/zebrash/hex/` | Utility helpers for decoding Zebra hex and Z64 image payloads used by download commands (`~DG`, `~DGR`). |

The scaffolding intentionally uses small focused files (for example
`elements/line_color.rs`, `elements/media_tracking.rs`) so new command handlers
can depend on well-typed primitives without bloating any single module.

## Parsing Pipeline

1. **Command splitting** – `parser::tokenizer::split_zpl_commands` normalises a
   byte stream of ZPL into `CommandToken`s while tracking caret and tilde escape
   overrides (`~CC`, `~CT`). The output tokens retain both the raw text and a
   canonicalised `normalized` form used for matching.

2. **Parser loop** – `parser::Parser::parse` iterates the command tokens,
   toggling label boundaries on `^XA` / `^XZ`, updating the virtual printer
   (`PrinterState`), and dispatching commands to registered handlers. Immediate
   commands (prefixed with `~`) are handled up-front by `parser::immediate`.

3. **Command handlers** – each file inside `parser/commands/` implements
   `CommandHandler` for a specific instruction and returns `CommandOutput`.
   Examples:
   - `field_origin.rs` sets the next element origin in `PrinterState`.
   - `field_data.rs` buffers text until `^FS`.
   - `graphic_box.rs` creates `ElementKind::GraphicBox` records.
   - `barcode_code128.rs` interprets `^BC` into a `BarcodeElement`.

4. **Element creation** – after a handler emits one or more `ElementKind`
   values, the parser wraps them in `Element` structs with monotonically
   increasing `ElementId`s before pushing them into the current label.

5. **Label finalisation** – when `^XZ` is encountered, the parser snapshots
   accumulated elements and printer-level fields (width, length, print mode,
   label home) into a `LabelInfo` instance. Field state is reset ready for the
   next label.

Error handling mirrors the Go implementation: commands outside a label raise
`ParserError::UnexpectedCommand`, unsupported commands return
`ParserError::InvalidCommand`, and unported instructions are temporarily
captured by `RawCommandHandler` as `ElementKind::RawCommand`.

## Virtual Printer (`printers::PrinterState`)

`PrinterState` is the central coordination structure. It stores:

- Label defaults (`print_width`, `label_length`, `print_mode`, `label_home`).
- Font configuration and orientation (`default_font`, `default_orientation`).
- Field-level overrides (`current_origin`, `current_font`,
  `field_reverse_print`, `field_block_*`, barcode parameters).
- Persistent artefacts (`stored_graphics` map for `~DG`, default barcode
  module dimensions).

Helper methods such as `set_default_orientation`, `get_next_font_or_default`,
and `reset_field_state` keep parser code concise and enforce Go-compatible
behaviour. `reset_preserving_graphics` is used between labels so downloaded
graphics remain available.

## Element Model (`elements`)

Elements are strongly typed representations of ZPL constructs:

- `LabelInfo` holds global label metadata and a list of `Element`s.
- `ElementKind` distinguishes between text, graphic primitives, barcodes,
  Maxicode, raw image payloads, and temporary `RawCommand` placeholders.
- Supporting structs (`GraphicBoxElement`, `TextElement`, `BarcodeElement`,
  etc.) capture fields used during rendering.

Additional helper enums (`LineColor`, `PrintOrientation`, `MediaTracking`,
`FieldAlignment`, …) live in dedicated files inside the module. This keeps
cross-module imports manageable and allows individual command handlers to pull
in only what they need.

## Rendering Pipeline (`drawers`)

The drawer consumes `LabelInfo` values and rasterises them to `image::RgbaImage`
frames:

1. `DrawerOptions` controls target geometry in millimetres and dots-per-mm.
   `with_defaults` applies Labelary-compatible defaults (4×6" @ 203 dpi).
2. `Drawer::draw_label` picks effective pixel dimensions using label metadata
   when provided (`^PW`, `^LL`), falls back to options, and creates a white
   canvas.
3. Elements are rendered iteratively:
   - Text uses the embedded `DejaVuSans.ttf` via `ab_glyph`.
   - Graphic boxes/circles/diagonals use `imageproc` primitives and respect
     rounded corners, border thickness, and reverse-print flags.
   - Barcode rendering is wired through `drawers/barcodes.rs`, currently focused
     on Code128 with hooks for additional symbologies.
4. Label home offsets (`^LH`) are applied to element coordinates before
   drawing.

Future work (mirroring Go) includes Maxicode, stored graphic playback, and
reverse/background rendering beyond monochrome fills.

## Hex Utilities (`hex`)

Zebra printers allow image data to be embedded either as ASCII hex or Z64
(base64 + zlib). The `hex::decode_hex` helper understands the caret-controlled
escape character (`_` by default) and recognises the `_z..._` Z64 sequence by
delegating to `hex::decode_z64`. Both helpers surface precise errors to aid
debugging malformed graphic downloads.

## Supported Command Handlers

The Go implementation wires every handler explicitly when the parser is
constructed, so the precedence in `NewParser` doubles as the authoritative
command list for parity checks.【F:zebrash/parser.go†L16-L61】 The table below
summarises each handler, the ZPL mnemonic it services, and the artefact it
produces or mutates.

| Command | Handler | Purpose | Result |
|---------|---------|---------|--------|
| `^XA` / `^XZ` | implicit in `Parser.Parse` | Frame label boundaries and reset printer state when a label is closed.【F:zebrash/parser.go†L33-L63】 | Adds `elements.LabelInfo` entries and clears temporary state. |
| `^LH` | `label_home.go` | Override label-home offsets that are added to every subsequent origin.【F:zebrash/internal/parsers/label_home.go†L9-L33】 | Updates `PrinterState.LabelHomePosition`. |
| `^LR` | `label_reverse_print.go` | Toggle full-label reverse print so subsequent elements draw inverted.【F:zebrash/internal/parsers/label_reverse_print.go†L9-L21】 | Sets `PrinterState.LabelReverse`. |
| `^GB` | `graphic_box.go` | Buffer rectangle metadata (size, border, rounding) for the next `^FS`. | Stores an `elements.GraphicBox` in printer state. |
| `^GC` | `graphic_circle.go` | Buffer circle/ellipse geometry prior to `^FS`. | Stores an `elements.GraphicCircle`. |
| `^GD` | `graphic_diagonal_line.go` | Buffer diagonal line dimensions and orientation. | Stores an `elements.GraphicDiagonalLine`. |
| `^GF` | `graphic_field.go` | Decode inline hex/ASCII graphic payloads (including Z64) and bind them to the current position.【F:zebrash/internal/parsers/graphic_field.go†L13-L69】 | Returns `elements.GraphicField` ready for rendering. |
| `^GS` | `graphic_symbol.go` | Configure one of the predefined trademark/copyright glyphs with scaling info.【F:zebrash/internal/parsers/graphic_symbol.go†L13-L37】 | Stores an `elements.GraphicSymbol`. |
| `~DG` | `download_graphics.go` | Persist a decompressed graphic in printer memory so it can be recalled later.【F:zebrash/internal/parsers/download_graphics.go†L13-L54】 | Updates `PrinterState.StoredGraphics`. |
| `^IL` | `image_load.go` | Retrieve stored graphics into a drawable field without magnification support beyond ×1.【F:zebrash/internal/parsers/image_load.go†L9-L36】 | Returns `elements.GraphicField` with stored bitmap bytes. |
| `^XG` | `recall_graphics.go` | Recall stored graphics with optional magnification, respecting reverse-print flags.【F:zebrash/internal/parsers/recall_graphics.go†L13-L47】 | Returns a magnified `elements.GraphicField`. |
| `^CF` | `change_default_font.go` | Promote a font selection (name, height, width) to the global defaults.【F:zebrash/internal/parsers/change_default_font.go†L13-L37】 | Mutates `PrinterState.DefaultFont`. |
| `^A` | `change_font.go` | Override font settings for the next field only, optionally changing orientation.【F:zebrash/internal/parsers/change_font.go†L13-L42】 | Sets `PrinterState.NextFont`. |
| `^CI` | `change_charset.go` | Select a code page that will be honoured when the next field closes.【F:zebrash/internal/parsers/change_charset.go†L13-L30】 | Sets `PrinterState.CurrentCharset`. |
| `^FO` | `field_origin.go` | Place the next field at an absolute origin measured from the top-left.【F:zebrash/internal/parsers/field_origin.go†L13-L40】 | Updates `PrinterState.NextElementPosition`. |
| `^FT` | `field_typeset.go` | Place the next field relative to the bottom edge and optionally pin alignment.【F:zebrash/internal/parsers/field_typeset.go†L13-L43】 | Updates `NextElementPosition` and pending alignment. |
| `^FB` | `field_block.go` | Configure multi-line text block geometry and alignment before text is provided.【F:zebrash/internal/parsers/field_block.go†L13-L46】 | Stores an `elements.FieldBlock`. |
| `^FW` | `field_orientation.go` | Change default orientation/alignment for future fields.【F:zebrash/internal/parsers/field_orientation.go†L13-L33】 | Mutates defaults in printer state. |
| `^FR` | `field_reverse_print.go` | Flag the next field for reverse printing.【F:zebrash/internal/parsers/field_reverse_print.go†L13-L21】 | Enables `PrinterState.NextElementFieldReverse`. |
| `^FH` | `hex_escape.go` | Declare the escape character for inline hex sequences (defaults to `_`).【F:zebrash/internal/parsers/hex_escape.go†L13-L29】 | Sets `PrinterState.NextHexEscapeChar`. |
| `^FD` | `field_data.go` | Capture literal field data, decoding escaped hex sequences when requested.【F:zebrash/internal/parsers/field_data.go†L9-L27】 | Populates `PrinterState.NextElementFieldData`. |
| `^FV` | `field_value.go` | Alias for `^FD` used by some templates.【F:zebrash/internal/parsers/field_value.go†L9-L21】 | Populates `NextElementFieldData`. |
| `^FS` | `field_separator.go` | Materialise buffered metadata + field data into concrete elements (text, barcodes, Maxicode, graphics).【F:zebrash/internal/parsers/field_separator.go†L13-L76】【F:zebrash/internal/parsers/field_separator.go†L95-L129】 | Emits `elements.TextField`, barcode wrappers, or Maxicode payloads. |
| `^BY` | `barcode_field_defaults.go` | Change default module width/ratio/height for barcode renderers.【F:zebrash/internal/parsers/barcode_field_defaults.go†L13-L38】 | Updates `PrinterState.DefaultBarcodeDimensions`. |
| `^BC` | `barcode_128.go` | Buffer Code 128 parameters (orientation, height, line flags, mode).【F:zebrash/internal/parsers/barcode_128.go†L13-L43】 | Stores `elements.Barcode128`. |
| `^B2` | `barcode_2of5.go` | Buffer Interleaved 2 of 5 barcode options including checksum/height.【F:zebrash/internal/parsers/barcode_2of5.go†L13-L44】 | Stores `elements.Barcode2of5`. |
| `^B3` | `barcode_39.go` | Buffer Code 39 settings (orientation, height, interpretation line).【F:zebrash/internal/parsers/barcode_39.go†L13-L41】 | Stores `elements.Barcode39`. |
| `^B7` | `barcode_pdf417.go` | Buffer PDF417 parameters (orientation, row/column counts).【F:zebrash/internal/parsers/barcode_pdf417.go†L13-L60】 | Stores `elements.BarcodePdf417`. |
| `^BO` | `barcode_aztec.go` | Buffer Aztec barcode mode/error correction size.【F:zebrash/internal/parsers/barcode_aztec.go†L13-L46】 | Stores `elements.BarcodeAztec`. |
| `^BX` | `barcode_datamatrix.go` | Buffer Data Matrix sizing/format hints.【F:zebrash/internal/parsers/barcode_datamatrix.go†L13-L44】 | Stores `elements.BarcodeDatamatrix`. |
| `^BQ` | `barcode_qr.go` | Buffer QR-code error correction/rotation.【F:zebrash/internal/parsers/barcode_qr.go†L13-L43】 | Stores `elements.BarcodeQr`. |
| `^BD` | `maxicode.go` | Buffer Maxicode mode for the next symbol.【F:zebrash/internal/parsers/maxicode.go†L13-L32】 | Stores `elements.Maxicode`. |
| `^PW` | `print_width.go` | Clamp printer image width to match physical stock when rendering.【F:zebrash/internal/parsers/print_width.go†L13-L27】 | Sets `PrinterState.PrintWidth`. |

Command registration order matters whenever multiple handlers could claim the
same prefix (for example, `^B` handlers are evaluated before `^BY`). Keeping
parity with this table makes it straightforward to audit Rust coverage.

## External Dependencies

`go.mod` expresses the runtime requirements that the Rust port must mirror.
- **`github.com/fogleman/gg`** – immediate-mode 2D drawing context that backs
  every element drawer.【F:zebrash/drawer.go†L4-L31】
- **`golang.org/x/image`** – palette helpers and PNG encoding utilities used by
  the monochrome encoder and reverse-print helpers.【F:zebrash/internal/images/monochrome.go†L1-L33】【F:zebrash/internal/images/reverse_print.go†L1-L27】
- **`github.com/golang/freetype`** – TrueType parsing for text rendering.
  Rust will rely on `ab_glyph`/`ttf-parser` for an equivalent role, but font
  metrics and kerning must stay consistent with Go expectations.【F:zebrash/internal/drawers/text_field.go†L1-L54】
- **`github.com/ingridhq/maxicode`** – Maxicode encoder invoked by the
  dedicated drawer (mirrored by Rust’s `rxing` usage).【F:zebrash/drawer.go†L20-L31】
- **`golang.org/x/text`** – Code-page conversion for the CP850 family during
  field finalisation.【F:zebrash/internal/parsers/field_separator.go†L13-L129】
- **`github.com/google/go-cmp`** – Test-only dependency for golden comparisons
  (`parser_test.go`).

## Input and Output Contracts

*Parsing.* `Parser.Parse` consumes raw ZPL bytes, splits them into canonicalised
commands (respecting `~CT`/`~CC` overrides), and yields one `elements.LabelInfo`
per `^XA…^XZ` block with the label name, print width hint, and a heterogenous
element list.【F:zebrash/parser.go†L16-L81】 `LabelInfo` presently holds opaque
`any` payloads but the Rust port should replace them with enums for stronger
typing.【F:zebrash/elements/label_info.go†L1-L7】

*Rendering.* `Drawer.DrawLabelAsPng` accepts a `LabelInfo`, derives the canvas
size from drawer options and label metadata, paints onto a `gg.Context`, then
projects the content into a monochrome PNG via `images.EncodeMonochrome`. The
routine creates a scratch buffer whenever reverse-print elements are detected to
invert pixels after drawing.【F:zebrash/drawer.go†L1-L83】【F:zebrash/internal/images/monochrome.go†L1-L33】【F:zebrash/internal/images/reverse_print.go†L1-L27】

The drawer honours `PrintWidth` by centring narrow output on a wider label,
mirroring physical printer behaviour. `DrawerOptions` provide millimetre-to-dot
conversion defaults that emulate a 4×6 inch, 203 dpi printer.

## Rendering Specifics

Element drawers are registered in priority order and decide at runtime whether a
given element matches their responsibility.【F:zebrash/drawer.go†L18-L31】

- **Text** – Uses embedded TrueType fonts (`HelveticaBoldCondensedCustom` and
  DejaVu Sans Mono variants), applies auto-positioning via `DrawerState`, and
  supports wrapping/justification for `^FB` blocks.【F:zebrash/internal/drawers/text_field.go†L1-L82】
- **Graphics** – Primitives (`^GB`, `^GC`, `^GD`) leverage `gg` path operations
  and shared helpers to rotate about the element origin.【F:zebrash/internal/drawers/graphic_box.go†L1-L80】【F:zebrash/internal/drawers/element_drawer.go†L1-L56】
- **Barcodes** – Delegated to per-symbology drawers, with module width/ratio
  pulled from printer defaults or overrides.【F:zebrash/drawer.go†L20-L31】【F:zebrash/internal/parsers/barcode_field_defaults.go†L13-L38】
- **Maxicode** – Drawn via the dedicated drawer (mirroring Ingrid’s Go helper),
  keyed off the `elements.MaxicodeWithData` payload.【F:zebrash/drawer.go†L24-L31】【F:zebrash/internal/parsers/field_separator.go†L16-L33】
- **Reverse print** – Graphics and text flagged via `^FR` or `^LR` draw onto an
  RGBA scratch canvas before inversion, ensuring the background remains white.

Image encoding thresholds (≥125 = white) match Zebra’s monochrome head, so any
Rust renderer must keep the same logic for regression parity.【F:zebrash/internal/images/monochrome.go†L1-L33】

## Embedded Fonts and Glyph Strategy

The Go project embeds three fonts to mirror Zebra’s internal assets:

- `HelveticaBoldCondensedCustom.ttf` – Modified to include extra glyphs used by
  carriers.【F:zebrash/internal/assets/assets.go†L1-L15】
- `DejaVuSansMono.ttf` – Standard fallback for proportional text.
- `DejaVuSansMonoBold.ttf` – Used for `^FB` blocks with `B` font code.

Font codes `0`, `B`, and default map to those blobs in `text_field.go`, with
uppercase enforcement for the bold condensed face.【F:zebrash/internal/drawers/text_field.go†L1-L54】【F:zebrash/internal/drawers/text_field.go†L60-L90】 Any Rust port must embed or load
equivalent fonts and reproduce the orientation/scale adjustments performed by
`FontInfo.WithAdjustedSizes` in the Go model.【F:zebrash/internal/parsers/change_font.go†L21-L40】

## Graphics and Hex Handling

`^GF` and `~DG` both rely on shared helpers under `internal/hex` to decode ASCII
hex payloads and the `_z…_` compressed format before rendering or caching.【F:zebrash/internal/parsers/graphic_field.go†L13-L69】【F:zebrash/internal/parsers/download_graphics.go†L13-L54】 Hex escape control sequences are driven by `^FH` and automatically reset after
`^FS`, so the Rust implementation needs to preserve per-field escape state for
parity.【F:zebrash/internal/printers/virtual.go†L7-L47】【F:zebrash/internal/parsers/field_separator.go†L13-L76】

## Extending the Module

To add a new command:

1. Introduce or reuse data structures in `elements/` (prefer smaller files for
   single concepts).
2. Create a handler under `parser/commands/` implementing `CommandHandler`.
3. Register the handler in `parser::Parser::new()` in precedence order.
4. Update the drawer to consume the new `ElementKind` payload.
5. Add parser unit tests beside the handler and rendering tests (or manual
   examples) as needed.

Tests live alongside their modules, following the Go-to-Rust migration
playbook. Parser tests focus on command behaviour, while drawer tests validate
pixel-level output when feasible.

This structure keeps the Rust implementation in lock-step with the original Go
codebase while enabling idiomatic Rust ergonomics for future contributors.
