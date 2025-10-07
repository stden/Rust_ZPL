# Target Architecture for `src/`

This document sketches the Rust-side architecture that should mirror the Go
`zebrash` package while offering a clean public API for consumers of the
`rust_zpl` crate.

## Goals

- **Parity with Go behaviour.** Each Rust module should have a one-to-one
  counterpart with the Go structures so the semantics of parsing, printer state,
  and rendering remain identical.【F:zebrash/parser.go†L16-L81】【F:zebrash/drawer.go†L1-L83】
- **Ergonomic library API.** Consumers should not need to understand the
  migration scaffolding. High-level helpers in `lib.rs` must expose parsing and
  rendering in a few obvious calls.
- **Testability.** Fine-grained modules allow targeted unit tests that reproduce
  the existing Go coverage in `parser_test.go` while adding image regression
  tests on the Rust side.【F:zebrash/parser_test.go†L1-L41】

## Module Layout

```
src/
├── lib.rs
├── main.rs
├── parser/
│   ├── mod.rs
│   ├── tokenizer.rs
│   ├── dispatcher.rs
│   └── commands/
│       ├── field_data.rs
│       ├── field_separator.rs
│       ├── … (per command handler)
├── printers/
│   ├── mod.rs
│   └── state.rs
├── elements/
│   ├── mod.rs
│   ├── text.rs
│   ├── graphics.rs
│   ├── barcodes.rs
│   ├── maxicode.rs
│   └── stored_graphics.rs
├── drawers/
│   ├── mod.rs
│   ├── raster.rs
│   ├── text.rs
│   ├── graphics.rs
│   └── barcodes/
│       ├── code128.rs
│       ├── two_of_five.rs
│       └── …
├── assets/
│   ├── mod.rs
│   └── fonts.rs
├── hex/
│   ├── mod.rs
│   └── z64.rs
├── charset/
│   └── cp850.rs
├── error.rs
└── utils/
    └── geometry.rs
```

This mirrors the Go package layout (`internal/parsers`, `internal/printers`,
`internal/drawers`, etc.) so contributors can translate logic file-by-file
without guessing the Rust location.【F:zebrash/internal/printers/virtual.go†L1-L47】【F:zebrash/internal/drawers/text_field.go†L1-L54】

## Module Responsibilities

### `lib.rs`

- Re-export `parser`, `drawers`, `elements`, and `PrinterState` for external use.
- Provide façade helpers:
  - `pub fn parse_labels(zpl: &str) -> Result<Vec<Label>, ParseError>` – thin
    wrapper over `Parser::parse` that normalises newlines and handles
    UTF-8/CP850 negotiation using the charset module.【F:zebrash/parser.go†L33-L81】【F:zebrash/internal/parsers/field_separator.go†L13-L129】
  - `pub fn render_to_png(label: &Label, options: &RenderOptions) -> Result<Vec<u8>, RenderError>` – allocate an in-memory
    buffer, call the drawer, and return PNG bytes.
  - `pub fn render_all(zpl: &str, options: &RenderOptions) -> Result<Vec<Vec<u8>>, ZplError>` – convenience for CLI parity.
- Gate optional features (e.g., `serde` for serialising `Label`/`Element`).

### `parser`

- `tokenizer.rs` – Implements caret/tilde override aware splitting (ported from
  `splitZplCommands`).【F:zebrash/parser.go†L63-L81】 Expose `CommandToken` with both raw and
  normalised text.
- `dispatcher.rs` – Houses the `CommandHandler` trait and iterates through the
  registration list, echoing Go’s `CommandParser` struct.【F:zebrash/internal/parsers/command_parser.go†L1-L69】
- `commands/` – One file per ZPL command, each returning a strongly typed
  `CommandOutcome` enum that either mutates `PrinterState` or yields an
  `Element`.
- `mod.rs` – `pub struct Parser` with `fn parse(&mut self, data: &[u8]) -> Result<Vec<Label>, ParseError>` that wires tokens,
  printer state, and element creation. The struct should own a `PrinterState`
  like Go’s `Parser` and reset the field state between labels.【F:zebrash/parser.go†L16-L63】

### `printers`

- `state.rs` – Port of Go’s `VirtualPrinter`: stores label home, defaults,
  barcode dimensions, stored graphics, charset, and print width hints.【F:zebrash/internal/printers/virtual.go†L1-L47】 Provide
  builders and accessors (e.g., `fn next_font_or_default(&self) -> FontInfo`).
- `mod.rs` – Re-export `PrinterState` and helper structs (e.g., `BarcodeDefaults`).

### `elements`

- Define enums/structs for every drawable unit. Replace Go’s `any` vectors with
  `enum ElementKind` to improve type safety.【F:zebrash/elements/label_info.go†L1-L7】
- Separate files keep the module approachable: `text.rs` for `TextElement` and
  `FieldBlock`, `graphics.rs` for `GraphicBox`, `GraphicField`, etc., and
  `barcodes.rs` for all barcode payloads.
- Provide constructors that apply Go’s `FontInfo.WithAdjustedSizes`
  normalisations so drawers can trust the metrics.【F:zebrash/internal/parsers/change_font.go†L13-L42】

### `drawers`

- `mod.rs` – Public `Drawer` struct with `draw_label` and helpers to render to an
  `image::RgbaImage` or directly into a writer.
- `raster.rs` – Shared utilities: label size calculation, reverse-print buffers,
  centring wider media (ported from `Drawer.DrawLabelAsPng`).【F:zebrash/drawer.go†L37-L83】
- `text.rs`, `graphics.rs`, `barcodes/` – Mirror Go’s element drawers so each
  type has an isolated renderer. Register them in a vector akin to Go’s
  `elementDrawers` order.【F:zebrash/drawer.go†L18-L31】
- `barcodes/` should wrap `rxing` encoders and apply printer defaults (`^BY`).【F:zebrash/internal/parsers/barcode_field_defaults.go†L13-L38】

### `assets`

- Provide `lazy_static`/`once_cell` access to embedded fonts (Helvetica custom,
  DejaVu mono regular/bold) and expose safe handles to `ab_glyph`.【F:zebrash/internal/assets/assets.go†L1-L15】【F:zebrash/internal/drawers/text_field.go†L1-L54】
- Offer helper `fn resolve_font(code: FontCode) -> FontFace` used by the text
  drawer and parser when normalising font info.

### `hex`

- Implement ASCII-hex and Z64 decoding mirroring `internal/hex` so `^GF` and
  `~DG` share logic with stored graphics caching.【F:zebrash/internal/parsers/graphic_field.go†L13-L69】【F:zebrash/internal/parsers/download_graphics.go†L13-L54】
- Return rich errors that surface row-byte mismatches or malformed data.

### `charset`

- House CP850 conversion tables and helper methods to translate printable
  control sequences, equivalent to Go’s use of `golang.org/x/text/encoding/charmap`.【F:zebrash/internal/parsers/field_separator.go†L95-L129】
- Expose `fn decode(&self, raw: &str, charset: Charset) -> Result<Cow<'_, str>, CharsetError>` for use in the parser.

### `error.rs`

- Define shared error enums:
  - `enum ParseError { UnexpectedCommand { command: String }, InvalidCommand { command: String }, Charset(CharsetError), Hex(DecodeError), Io(std::io::Error) }`
  - `enum RenderError { UnsupportedElement(ElementDebug), Font(FontError), Raster(RasterError), Image(image::ImageError) }`
  - `enum ZplError { Parse(ParseError), Render(RenderError) }`
- Derive `thiserror::Error` and convert between them for ergonomic `?` usage.

### `utils`

- Miscellaneous helpers that do not fit elsewhere, e.g., geometry transforms
  shared by multiple drawers (rotation, alignment).【F:zebrash/internal/drawers/element_drawer.go†L1-L56】

## Public API Surface

Expose the following from `lib.rs`:

```rust
pub use crate::elements::{Label, Element, ElementKind, TextElement, GraphicElement, BarcodeElement};
pub use crate::printers::{PrinterState, BarcodeDefaults};

pub fn parse_labels(zpl: &str) -> Result<Vec<Label>, ParseError>;
pub fn render_to_png(label: &Label, options: &RenderOptions) -> Result<Vec<u8>, RenderError>;
pub fn render_all(zpl: &str, options: &RenderOptions) -> Result<Vec<Vec<u8>>, ZplError>;
```

`RenderOptions` should mirror Go’s `drawers.DrawerOptions` (label width/height in
mm, dots-per-mm) and supply `impl Default` for Labelary-compatible settings.【F:zebrash/drawers/drawer_options.go†L1-L23】

The CLI in `main.rs` can build on these functions without dipping into internal
modules, keeping the binary thin.

## Error Model

- `ParseError` carries the offending command and wraps lower-level issues such as
  charset conversion failures or malformed hex payloads, matching Go’s practise
  of contextualising `fmt.Errorf` messages.【F:zebrash/parser.go†L48-L57】【F:zebrash/internal/parsers/graphic_field.go†L39-L69】
- `RenderError` isolates problems that occur after parsing (missing fonts,
  barcode encoder failures, PNG encoding issues). Reverse-print errors should be
  mapped to this type so callers can differentiate parsing from raster
  exceptions.【F:zebrash/internal/images/reverse_print.go†L1-L27】
- `ZplError` is a convenience enum for functions that may perform both phases.

All errors should implement `std::error::Error` and preserve enough detail for
CLI diagnostics (e.g., original command text, byte offsets).

## Cargo.toml Additions

- **`encoding_rs`** – Provides efficient, pure-Rust charset decoding for CP850
  and friends, replacing Go’s `golang.org/x/text/encoding/charmap` usage in the
  parser.【F:zebrash/internal/parsers/field_separator.go†L95-L129】
- **`once_cell`** (or `lazy_static`) – Lazily initialises font faces to avoid
  reparsing embedded TTF data on every render, mirroring Go’s global font
  variables in `text_field.go`.【F:zebrash/internal/drawers/text_field.go†L1-L54】
- **`png` (optional feature)** – If direct control over PNG encoding becomes
  necessary (e.g., to match Go’s monochrome thresholding), enabling the
  lightweight `png` crate allows writing buffers without going through `image`’s
  defaults, which simplifies parity testing.【F:zebrash/internal/images/monochrome.go†L1-L33】

Existing dependencies such as `image`, `imageproc`, `ab_glyph`, `flate2`, `base64`,
and `rxing` already cover the remaining functionality surfaced by Go’s modules.

## Future Extensions

- Implement element enum variants for unsupported commands (e.g., `^FO` with
  relative offsets, `^GB` round-corner fill) so they can be stubbed without
  panicking.
- Add feature flags for heavyweight barcode encoders to keep the core library
  lightweight for users that only require text/graphics rendering.
- Wire integration tests that render a curated subset of `zebrash/testdata` and
  compare them against PNG fixtures for pixel parity.
