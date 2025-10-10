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
