# Zebrash Migration Scope – Step 1

This note completes the "Scope Definition" task from the Go → Rust roadmap. It captures the public API surface exposed by the Go module and maps external dependencies to candidate Rust solutions or porting requirements.

## Public Go API Surface

| Component | Location | Signature / Fields | Notes for Rust Port |
|-----------|----------|--------------------|---------------------|
| `Parser` struct | `zebrash/parser.go` | Holds `printer *VirtualPrinter`, `commandParsers []*CommandParser` (internal) | Structure remains internal; expose equivalent high-level parser in Rust with owned state. |
| `NewParser()` | `zebrash/parser.go` | `func NewParser() *Parser` | Constructor wiring command parsers; Rust analogue should populate parser registry during `Parser::new()`. |
| `Parse()` | `zebrash/parser.go` | `func (p *Parser) Parse([]byte) ([]elements.LabelInfo, error)` | Primary entry point; returns parsed labels plus download metadata. Needs `Vec<LabelInfo>` result in Rust. |
| `Drawer` struct | `zebrash/drawer.go` | Maintains `elementDrawers []*internal.ElementDrawer` | Backed by multiple concrete drawers; Rust version likely uses enum dispatch or trait objects. |
| `NewDrawer()` | `zebrash/drawer.go` | `func NewDrawer() *Drawer` | Bootstraps drawer registry; Rust equivalent should set up per-element renderers. |
| `DrawLabelAsPng()` | `zebrash/drawer.go` | `func (d *Drawer) DrawLabelAsPng(label elements.LabelInfo, output io.Writer, options drawers.DrawerOptions) error` | Core rendering hook; Rust path should accept `&LabelInfo` and writer/`Path` target, honoring options and reverse-print workflow. |
| `DrawerOptions` struct | `zebrash/drawers/drawer_options.go` | Fields: `LabelWidthMm float64`, `LabelHeightMm float64`, `Dpmm int` | Translate to Rust struct with `f64` / `u32`. |
| `DrawerOptions.WithDefaults()` | `zebrash/drawers/drawer_options.go` | Applies default label geometry (4"×8" @ 203 dpi) | Implement as `impl DrawerOptions { fn with_defaults(self) -> Self }` ensuring identical defaults. |
| `LabelInfo` struct | `zebrash/elements/label_info.go` | Fields: `DownloadFormatName string`, `PrintWidth int`, `Elements []any` | Must become strongly-typed Rust struct; `Elements` will turn into enum collection (`Vec<Element>`). |

_Note:_ Other exported types reside under `zebrash/internal/...` but follow lower-case package names making them internal to Go. Only the elements declared above form the external contract consumed by applications.

## External Dependencies and Rust Mapping

| Go Dependency | Usage in Go Code | Rust Strategy |
|---------------|------------------|---------------|
| `github.com/fogleman/gg` | Immediate-mode 2D drawing context, raster output | Reuse existing `image` + `imageproc` stack already adopted by `rust_zpl`, or evaluate `tiny-skia`/`raqote` if vector accuracy is needed. Prototype with `imageproc` to minimise new deps. |
| `github.com/golang/freetype` | Font rasterisation + metrics | Continue using `ab_glyph` (already bundled in CLI) or switch to `fontdue` for metric access. Confirm it satisfies reverse-print requirements. |
| `github.com/google/go-cmp` | Test assertions/diffs | Replace with `assert_eq!` + `pretty_assertions` (optional) in Rust tests; no runtime impact. |
| `github.com/ingridhq/maxicode` | Maxicode encoder | No well-supported Rust crate; plan to port the Go implementation or wrap existing C library via FFI. Flagged as **requires port**. |
| `golang.org/x/image` | Color helpers, image manipulation (monochrome, scaling, reverse print) | Map to `image`, `imageproc`, and bespoke utilities. Existing CLI already covers monochrome drawing. |
| `golang.org/x/text` | Character set handling, encoding conversions | Prefer `encoding_rs` or `chardetng` depending on requirements; evaluate during parser translation. |

_Internal packages such as `internal/barcodes/*`, `internal/images/*`, and `internal/parsers/*` are vendorised logic. They will either be replaced by Rust crates (where available) or ported module-by-module._

## Open Questions

- Confirm whether any third-party consumers rely on additional symbols (e.g., Go build tags) before freezing the Rust API surface.
- Determine acceptable crate licences for barcode replacements (MIT/Apache preferred to match project). |
- Validate Maxicode requirements early; absence of a Rust crate may dictate priority for porting that module.

This catalog can be extended as deeper modules are migrated. It serves as the baseline reference for subsequent roadmap steps.

## Rust Module Skeleton (Step 2)

The following Rust modules are now scaffolded to mirror Go packages and host upcoming ports:

| Rust Module | Purpose | Go Counterpart |
|-------------|---------|----------------|
| `src/zebrash/mod.rs` | Aggregates submodules and re-exports shared types | root `zebrash` package |
| `src/zebrash/elements` | Defines `LabelInfo`, `Element`, geometry structs, and basic enums for symbologies | `elements` |
| `src/zebrash/parser` | Hosts `Parser`, `ParserConfig`, and `CommandHandler` trait stubs | `parser.go` + `internal/parsers` |
| `src/zebrash/drawers` | Provides `Drawer`, `DrawerOptions`, and placeholder renderer entry point | `drawer.go` + `drawers` |
| `src/zebrash/printers` | Captures `PrinterState` (print width, stored graphics, default font) | `internal/printers` |

Each module exposes TODO markers aligned with the roadmap so features can be implemented incrementally without churn to downstream callers.

## Tokenizer Progress (Step 3)

- Added `src/zebrash/parser/tokenizer.rs` with a Rust port of the Go `splitZplCommands` helper.
- Handles command prefix remapping (`^CC`, `^CT`) while normalising subsequent commands back to canonical `^`/`~` prefixes for compatibility with existing handlers.
- Introduced unit tests covering basic splitting, caret reassignment, and tilde reassignment scenarios.

## Parser Loop Progress (Step 4)

- `Parser::parse` now walks tokenized commands, tracks label boundaries (`^XA`/`^XZ`), and aggregates `LabelInfo` records.
- Added a fallback `RawCommandHandler` that captures unimplemented commands as `ElementKind::RawCommand`, keeping the pipeline functional while specialised handlers are ported.
- Parser tests ensure empty labels succeed, basic command sequences produce raw elements, and commands outside a label raise `UnexpectedCommand` errors.
- Initial geometry/media support: handlers for `^PW`, `^LL`, `^LH`, and `^MM` update printer state, enabling accurate label sizing and home offsets during rendering.
