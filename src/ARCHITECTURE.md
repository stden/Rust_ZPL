# Target Architecture for `rust_zpl`

## Design goals
- Provide a clear separation between **parsing**, **semantic modelling**, **layout**, and **raster output**, so Rust code can evolve independently of the Go reference implementation.
- Offer a small, ergonomic public API that supports streaming I/O, advanced label options, and future renderer backends.
- Centralise error handling so callers can distinguish recoverable parse issues, unsupported ZPL, and rendering failures.

## Module layout
| Module | Responsibility | Key types / traits | Notes |
| --- | --- | --- | --- |
| `crate::model` | Owns immutable domain objects (labels, elements, fonts, barcode configs). | `Label`, `Element`, `FontSpec`, `BarcodeSpec`, `ReversePrint`. | Replaces ad-hoc enums in `lib.rs` with structured data shared by parser and renderer. |
| `crate::parser` | Tokenises ZPL streams, resolves caret/tilde escapes, populates `model` instances. | `parse_labels<R: Read>`, `parse_commands`, internal `CommandHandler` registry. | Mirrors Zebrash command coverage but returns Rust-native types and attaches span metadata for diagnostics. |
| `crate::state` | Tracks mutable printer defaults during parsing. | `PrinterState`, `StoredGraphic`, charset tables. | Thin port of `VirtualPrinter` semantics to Rust. |
| `crate::layout` | Converts parsed elements into positioned draw instructions (mm → dots, text wrapping, justification). | `LayoutEngine`, `LayoutContext`. | Allows plugging in alternate output backends; handles print-width centring before rasterization. |
| `crate::render` | Raster backends (PNG today, PDF/SVG later). | `RasterRenderer`, `PngRenderer`, trait `Renderer`. | Uses `image` + `resvg`/`tiny-skia` when enabled. |
| `crate::assets` | Embeds and exposes bundled fonts and symbol resources. | `Fonts`, `FontFamily`, helpers to load optional overrides. | Single source of truth for font metadata; gated by cargo features for licensing flexibility. |
| `crate::error` | Unified error type hierarchy. | `RustZplError`, sub-enums `ParseError`, `RenderError`, `UnsupportedFeature`. | Implements `std::error::Error`, `Display`, and conversion from IO/font/image errors. |
| `crate::cli` (binary only) | Argument parsing, CLI orchestration. | `run_cli(args)`, `CliOptions`. | Lives under `src/bin/rust_zpl.rs` or `src/main.rs` delegating to library API. |

`lib.rs` should re-export `model::{Label, Element}`, `parser::parse_labels`, `render::{PngRenderer, Renderer}`, and the root error type to give consumers a concise surface.

## Public API surface
```rust
pub use crate::error::RustZplError;

pub struct ParseOptions {
    pub charset_override: Option<CharsetTable>,
    pub fail_on_unsupported: bool,
}

pub fn parse_labels<R: std::io::Read>(input: R, opts: ParseOptions) -> Result<Vec<model::Label>, RustZplError>;

pub struct RenderOptions {
    pub label_width_mm: f32,
    pub label_height_mm: f32,
    pub dpmm: f32,
    pub monochrome_threshold: u8,
}

pub trait Renderer {
    fn render<W: std::io::Write>(
        &self,
        label: &model::Label,
        options: &RenderOptions,
        out: W,
    ) -> Result<(), RustZplError>;
}

pub struct PngRenderer { /* caches fonts, layout scratch buffers */ }

impl Renderer for PngRenderer { /* delegates to layout + raster modules */ }
```

Additional helper APIs:
- `model::Label::into_commands()` for round-tripping.
- `render::RasterRenderer::render_to_image_buffer()` returning `image::GrayImage` for downstream compositing.
- Feature-gated `serde` derives on `model` structs for serialisation.

## Error model
```rust
enum RustZplError {
    Parse(ParseError),
    Layout(LayoutError),
    Render(RenderError),
    Io(std::io::Error),
}

enum ParseError {
    UnexpectedEof { position: Span },
    InvalidCommand { code: String, message: String, span: Span },
    UnsupportedFeature { code: String, details: &'static str },
    CharsetDecode { charset: Charset, source: anyhow::Error },
}

enum RenderError {
    FontUnavailable { name: String },
    BarcodeGeneration { symbology: Symbology, source: anyhow::Error },
    ImageEncoding { source: image::ImageError },
}
```
- `Span` captures byte offset and command index to map errors back to input for diagnostics.
- `RustZplError` implements `From<std::io::Error>`/`From<image::ImageError>` to streamline pipeline code.
- `UnsupportedFeature` can be downgraded to warnings via `ParseOptions::fail_on_unsupported`.

## Cargo feature plan
| Feature | Purpose | Dependencies |
| --- | --- | --- |
| `default` | PNG output with embedded fonts. | `image`, `fontdue`, `ttf-parser`, `once_cell`. |
| `cli` | Enables Clap-based binary with progress logging. | `clap`, `indicatif`. |
| `pdf` | Experimental vector output. | `printpdf` or `pdf-writer`. |
| `web` | WASM-safe renderer (no `std::fs`). | `wasm-bindgen`, `console_error_panic_hook`. |
| `serde` | Serialise/deserialise label model. | `serde`, `serde_json` (dev). |

Additional direct dependencies to add in `Cargo.toml`:
- `image` for PNG encoding and pixel buffers (replacing handwritten grayscale conversion).
- `fontdue` + `ttf-parser` for pure-Rust font rasterisation.
- `once_cell` for lazily initialised font handles.
- `thiserror` to derive `Error` implementations for `RustZplError` and nested enums.
- Dev-dependencies: `insta` for snapshot testing parsed labels and rendered images.

## Migration roadmap
1. **Model extraction:** introduce `model` module and migrate existing enums/structs, ensuring current tests continue to pass.
2. **Parser refactor:** port command handlers into `parser` using the new `PrinterState`. Keep parity tests against `zebrash` fixtures.
3. **Layout separation:** move unit conversion, wrapping, and reverse-print logic into `layout`. Expose golden tests comparing with Go output.
4. **Renderer abstraction:** wrap current drawer logic inside `render::PngRenderer`. Replace bespoke PNG code with `image` crate once feature complete.
5. **Error harmonisation:** adopt `RustZplError` across parser and renderer, update CLI to surface detailed diagnostics.
6. **Optional outputs:** gate future PDF/WASM backends behind cargo features without affecting CLI footprint.
