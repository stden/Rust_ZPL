# Zebrash Library Overview

## High-level pipeline
- **Parser (`zebrash/parser.go`)** splits raw ZPL into commands, normalises caret/tilde escapes, and converts each label into an `elements.LabelInfo` containing parsed drawing primitives and metadata like download format name and print width.【F:zebrash/parser.go†L17-L170】
- **Virtual printer state** keeps track of fonts, positions, stored graphics, orientation, barcode defaults, and other per-label settings required by command parsers.【F:zebrash/internal/printers/virtual.go†L7-L80】
- **Drawer (`zebrash/drawer.go`)** walks parsed elements, dispatches them to specialised drawers, applies optional reverse-print passes, honours print-width vs label-width, and emits a monochrome PNG using defaults from `drawers.DrawerOptions`.【F:zebrash/drawer.go†L19-L110】【F:zebrash/drawers/drawer_options.go†L3-L27】
- **Image helpers** convert RGBA canvases into thresholded grayscale output and apply reverse-print masking semantics defined by ZPL.【F:zebrash/internal/images/monochrome.go†L10-L32】【F:zebrash/internal/images/reverse_print.go†L8-L33】

## Supported commands
| Command | Purpose (parser) | Notes |
| --- | --- | --- |
| `^LH` | Set label home reference point (`NewLabelHomeParser`). | Updates printer label origin and cascades into element positions.【F:zebrash/internal/parsers/label_home.go†L10-L40】 |
| `^LR` | Toggle default reverse-print for subsequent fields (`NewLabelReversePrintParser`). | Stored in `VirtualPrinter.LabelReverse`.【F:zebrash/internal/parsers/label_reverse_print.go†L8-L23】 |
| `^GB` | Draw rectangle (`NewGraphicBoxParser`). | Produces `GraphicBox` element with size, thickness, colour, rounding inputs.【F:zebrash/internal/parsers/graphic_box.go†L11-L78】 |
| `^GC` | Draw circle (`NewGraphicCircleParser`). | Configures diameter, border thickness, colour.【F:zebrash/internal/parsers/graphic_circle.go†L11-L67】 |
| `^GF` | Inline graphic field (`NewGraphicFieldParser`). | Decodes bitmap payload and optional compression.【F:zebrash/internal/parsers/graphic_field.go†L14-L160】 |
| `^GD` | Draw diagonal line (`NewGraphicDiagonalLineParser`). | Supports orientations, line thickness, colour.【F:zebrash/internal/parsers/graphic_diagonal_line.go†L11-L94】 |
| `^GS` | Graphic symbol (`NewGraphicSymbolParser`). | Handles UPS MaxiCode-like stored symbols.【F:zebrash/internal/parsers/graphic_symbol.go†L12-L116】 |
| `^CF` | Change default font (`NewChangeDefaultFontParser`). | Persists font attributes and orientation defaults.【F:zebrash/internal/parsers/change_default_font.go†L12-L47】 |
| `^A` | Change font for next field (`NewChangeFontParser`). | Applies field orientation, width/height overrides, and standard font fallback logic.【F:zebrash/internal/parsers/change_font.go†L12-L54】 |
| `^CI` | Change international charset (`NewChangeCharsetParser`). | Updates `VirtualPrinter.CurrentCharset` and clears cached field data when needed.【F:zebrash/internal/parsers/change_charset.go†L11-L49】 |
| `^FO` | Set absolute field origin (`NewFieldOriginParser`). | Records next element XY relative to label home.【F:zebrash/internal/parsers/field_origin.go†L9-L53】 |
| `^FT` | Set text baseline origin (`NewFieldTypesetParser`). | Supports justification and moves positions relative to current label home.【F:zebrash/internal/parsers/field_typeset.go†L9-L79】 |
| `^FB` | Multi-line text block (`NewFieldBlockParser`). | Configures width, line count, line spacing, justification for text wrapping.【F:zebrash/internal/parsers/field_block.go†L11-L102】 |
| `^FS` | Field separator (`NewFieldSeparatorParser`). | Commits buffered field data into a drawable element and resets transient printer state.【F:zebrash/internal/parsers/field_separator.go†L13-L83】 |
| `^FD` | Field data (`NewFieldDataParser`). | Accumulates text payload, honouring hex escape sequences and charset mapping.【F:zebrash/internal/parsers/field_data.go†L11-L95】 |
| `^FV` | Field value (`NewFieldValueParser`). | Similar to `^FD` but allows numeric defaults and format overrides.【F:zebrash/internal/parsers/field_value.go†L8-L91】 |
| `^FW` | Field orientation (`NewFieldOrientationParser`). | Sets default orientation for following fields and fonts.【F:zebrash/internal/parsers/field_orientation.go†L8-L61】 |
| `^FR` | Field reverse print toggle (`NewFieldReversePrintParser`). | Marks subsequent element as reverse-printed unless reset.【F:zebrash/internal/parsers/field_reverse_print.go†L8-L30】 |
| `^FH` | Hex escape prefix (`NewHexEscapeParser`). | Defines lead-in byte for escaped sequences used by `^FD`/`^FV`.【F:zebrash/internal/parsers/hex_escape.go†L7-L23】 |
| `^BD` | MaxiCode barcode (`NewMaxicodeParser`). | Emits MaxiCode element with mode, country, postal info, and data payloads.【F:zebrash/internal/parsers/maxicode.go†L11-L84】 |
| `^BC` | Code 128 barcode (`NewBarcode128Parser`). | Configures orientation, height, interpretation line and check digit behaviour.【F:zebrash/internal/parsers/barcode_128.go†L13-L114】 |
| `^B2` | Code 2 of 5 barcode (`NewBarcode2of5Parser`). | Supports module width, height, interpretation, checksum flags.【F:zebrash/internal/parsers/barcode_2of5.go†L13-L120】 |
| `^B3` | Code 39 barcode (`NewBarcode39Parser`). | Handles orientation, height, check digit, start/stop print toggles.【F:zebrash/internal/parsers/barcode_39.go†L13-L112】 |
| `^B7` | PDF417 barcode (`NewBarcodePdf417Parser`). | Accepts security, aspect ratio, row/column hints.【F:zebrash/internal/parsers/barcode_pdf417.go†L11-L128】 |
| `^BO` | Aztec barcode (`NewBarcodeAztecParser`). | Covers error correction, layer count, format (compact/full).【F:zebrash/internal/parsers/barcode_aztec.go†L11-L86】 |
| `^BX` | DataMatrix barcode (`NewBarcodeDatamatrixParser`). | Configures format, sizing, quality, data encoding mode.【F:zebrash/internal/parsers/barcode_datamatrix.go†L13-L154】 |
| `^BQ` | QR Code barcode (`NewBarcodeQrParser`). | Handles model, magnification, error correction level.【F:zebrash/internal/parsers/barcode_qr.go†L12-L124】 |
| `~DG` | Download graphics (`NewDownloadGraphicsParser`). | Stores raw GRF assets in virtual printer memory for reuse.【F:zebrash/internal/parsers/download_graphics.go†L13-L59】 |
| `^IL` | Load stored image (`NewImageLoadParser`). | Retrieves stored GRF bitmap as inline graphic element.【F:zebrash/internal/parsers/image_load.go†L8-L37】 |
| `^XG` | Recall stored graphic (`NewRecallGraphicsParser`). | Places stored GRF at current field position with magnification and reverse-print support.【F:zebrash/internal/parsers/recall_graphics.go†L10-L53】 |
| `^BY` | Barcode defaults (`NewBarcodeFieldDefaults`). | Sets module width, wide bar ratio, height for upcoming barcodes.【F:zebrash/internal/parsers/barcode_field_defaults.go†L11-L60】 |
| `^PW` | Print width (`NewPrintWidthParser`). | Limits rendered width to printer capability while centring on wider labels.【F:zebrash/internal/parsers/print_width.go†L10-L30】 |

## Dependencies
- Rendering uses `github.com/fogleman/gg` for immediate-mode drawing, `golang.org/x/image` utilities, and embedded font rasterization via `github.com/golang/freetype` and Truetype helpers.【F:zebrash/go.mod†L5-L11】
- MaxiCode generation relies on `github.com/ingridhq/maxicode`; barcode support pulls algorithms from `boombuler/barcode` and `makiuchi-d/gozxing` ports vendored under `internal/barcodes`.【F:zebrash/README.md†L6-L13】
- Testing uses `github.com/google/go-cmp` for fixture comparisons.【F:zebrash/go.mod†L5-L11】

## Input and output formats
- Input: byte slices containing one or more ZPL formats. Commands are normalised to uppercase tokens and split at caret/tilde boundaries while honouring `^CT`/`^CC` escape redefinitions.【F:zebrash/parser.go†L61-L170】
- Output: `Parse` returns `[]elements.LabelInfo` containing element lists for each `^XA`/`^XZ` block. The drawer converts a single `LabelInfo` into a monochrome PNG stream using user-specified label dimensions and density.【F:zebrash/parser.go†L57-L105】【F:zebrash/drawer.go†L43-L110】

## Rendering specifics and fonts
- Canvas initialised as white RGBA buffer sized by label width/height (converted from millimetres and dpmm). Print width narrower than label width produces centred content on a larger canvas.【F:zebrash/drawer.go†L47-L108】
- Reverse-print elements are rendered in an off-screen buffer and applied by inverting pixels above an alpha threshold of 30, matching ZPL expectation.【F:zebrash/drawer.go†L65-L95】【F:zebrash/internal/images/reverse_print.go†L8-L33】
- Final PNG is grayscale; pixel luminance above threshold 125 becomes white, otherwise black.【F:zebrash/internal/images/monochrome.go†L10-L32】
- Embedded fonts include a custom Helvetica Bold Condensed derivative plus DejaVu Sans Mono regular and bold, used to emulate Zebra fonts 0 and A–H. The text drawer selects faces based on requested font and orientation.【F:zebrash/internal/assets/assets.go†L7-L16】【F:zebrash/internal/drawers/text_field.go†L14-L107】
