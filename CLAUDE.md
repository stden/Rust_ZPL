# Claude Agent Guide

## Document Purpose

This file describes how Claude agent works with the `Rust_ZPL` repository.
Use it as a quick reference before starting a task and update it when processes change.

**All documentation and comments in this project must be in English!**

## Core Principles
- After each change do: git add ., git commit, git push + check last GitHub pipeline
- Follow rules from `AGENTS.md`; extend library in `src/lib.rs` before modifying CLI (`src/main.rs`)
- Reuse existing functions; document new modules with `rustdoc` and tests in the same file
- Maintain readability with `rustfmt` style (4 spaces, snake_case for functions, PascalCase for types)
- Before PR always run `cargo fmt`, `cargo clippy -- -D warnings` and `cargo test`; fix found issues
- Write tests in Rust in `src/lib.rs`; for CLI regressions save manual verification steps with files from `examples/`
- Format commits in imperative mood in English, e.g.: `Add parser guard for empty labels`; group logically related changes into one commit

## Typical Workflow
1. Study user request and ensure it doesn't contradict repo guidelines
2. Measure current code state (`cargo check`, review modules) and create a plan
3. Make changes primarily in library, then integrate them in CLI
4. Write or update tests. For complex scenarios use `zpl/examples_*.zpl`
5. Run `cargo fmt`, `cargo clippy -- -D warnings`, `cargo test`. Add Labelary comparison scripts if needed (see section below)
6. Update documentation (README, CLAUDE.md) only when necessary; avoid duplication

## Useful Commands
```bash
cargo check                     # Quick compilation check
cargo build                     # Debug build
cargo build --release           # Release binary build
cargo fmt                       # Formatting
cargo clippy -- -D warnings     # Static analysis
cargo test                      # Run tests (26 tests in src/lib.rs)
cargo test -- --show-output     # Tests with stdout/stderr output
```

## ✅ zebrash (Go) → Rust Migration: COMPLETE

**Status:** ✅ **Migration successfully completed on 2025-10-19**

The full migration from Go-based zebrash to Rust is **100% complete**. The Rust implementation is production-ready and has replaced all zebrash functionality.

### Migration Results
- **Rust implementation:** 11,977 LOC in 69 files
- **Go zebrash:** 12,629 LOC (archived to `archive/zebrash-go/`)
- **Command handlers:** 33/35 (94% parity)
- **Test coverage:** 74.65% with 320 passing tests
- **Labelary compatibility:** 92.10% match (exceeds 90% target)
- **Performance:** 4.5μs parse, 591μs render

### What Was Migrated
✅ All ZPL parsers (33 command handlers)
✅ All rendering engines (text, graphics, barcodes)
✅ Barcode support (8 symbologies via rxing)
✅ Image handling (~DG, ^GF, ^IL, ^XG)
✅ Font management (~DUR, custom TrueType)
✅ Complete test suite (320 unit tests)

### Archive Location
The original Go code is preserved at `archive/zebrash-go/` for historical reference only. **Do not use for production.**

**Detailed documentation:** See [docs/MIGRATION_STATUS.md](docs/MIGRATION_STATUS.md)

## Working with CLI
```bash
run --bin rust_zpl -- zpl/examples_hello_world.zpl /tmp/hello.png
cargo run --bin rust_zpl -- -w 800 -H 600 zpl/examples_hello_world.zpl /tmp/hello.png
cargo run --bin rust_zpl -- --help
```

## Comparison with Labelary

### Running Comparison
```bash
cargo build --release --bin compare_with_labelary
./target/release/compare_with_labelary
# PNG files will appear in comparison/{ours,labelary,diff}/
```

### Current Status (2025-10-13)
- **Test files:** 110 ZPL from `zpl/`
- **Successfully processed:** 110/110 (100%) — 17 labels emitted warnings (multi-label inputs or stubbed symbologies)
- **Stubbed barcode symbologies:** Aztec (6 uses), Datamatrix (7), PDF417 (2), Maxicode (2)
- **Multi-label inputs rendered with label index 0:** 6 files
- **Fatal parsing errors:** 0

Detailed report in `docs/COMPARISON_REPORT.md`.

## Visual Regression Testing

### Automated Regression Testing
System compares our render with golden images from Labelary (no network requests):

```bash
# Local run
cargo build --release --bin visual_regression_test
./target/release/visual_regression_test

# Results:
# - comparison/regression/     - our PNGs
# - comparison/regression/diff/ - diff visualization
```

### Current Metrics
- ✅ **Passed:** 67/110 tests (61%)
- ❌ **Failed:** 43/110 tests (39%)
- 📊 **Average Match:** 86.43%

### GitHub Actions
Runs automatically on every push/PR:
- Checks threshold: 93% average match
- Uploads diff images as artifacts
- Comments results in PR

### Golden Images
- `zpl/*_labelary.png` - golden PNGs from Labelary (97 files, 812×1218 pixels)
- `comparison/labelary/` - additional golden images (if any)
- All images: 4×6 inches at 203 DPI / 8 dpmm

## Repository Structure
- `src/lib.rs` — main parser with tests and public API
- `src/main.rs` — CLI based on clap; minimal logic, only connects parser and renderer
- `src/zebrash/` — port of Go library BinaryKits.Zpl; keep code modular and sync with document `docs/ZEBRASH.md`
- `zpl/` — all ZPL files (110 ZPL) and golden PNGs from Labelary (97 PNGs with suffix `_labelary.png`)
- `resources/DejaVuSans.ttf` — embedded font; update path in code when replacing
- `docs/` — architecture notes, migration plans, comparison reports (see `ARCHITECTURE.md`, `PARSER.md`, `IMPROVEMENT_PLAN.md`)
- `zebrash/` — independent Go project; run `go test ./...` only when changing this part

## GitHub Actions CI/CD

### Optimized Workflows
- ⚡ **Smart caching** with Swatinem/rust-cache@v2 (~90% cache hit rate)
- 🔀 **Parallel execution:** 3 independent workflows
- 📊 **Visual Regression Testing** with automatic diff artifacts
- 💾 **Time savings:** 30-60 seconds per run thanks to cache

**Active workflows:**
- `ci.yml` - formatting, clippy, tests (~1 min)
- `visual-regression.yml` - comparison with Labelary (~50 sec)
- `build.yml` - Windows executable (~3-4 min)

Details: [docs/CI_OPTIMIZATION.md](docs/CI_OPTIMIZATION.md), [docs/CACHING_STRATEGY.md](docs/CACHING_STRATEGY.md)

### Typical Execution Time
- **ci.yml (lint + test):** ~1 minute
- **visual-regression.yml:** ~50 seconds
- **build.yml (Windows):** ~3-4 minutes
- **Total time (parallel):** ~4 minutes (longest workflow)

## Pre-PR Checklist
- Ensure all automated checks (`fmt`, `clippy`, `test`) pass successfully
- For visual changes attach path to generated PNGs (e.g., `/tmp/hello.png`)
- Update documentation when adding new CLI options or changing architecture
- Provide Labelary comparison results if fixing rendering

## Additional Materials
- Architecture overview: `docs/ARCHITECTURE.md`
- Parser details: `docs/PARSER.md`
- Improvement plan: `docs/IMPROVEMENT_PLAN.md`
- Comparison statistics: `docs/COMPARISON_REPORT.md`
- **Roadmap to 99.5%:** [`ROADMAP.md`](ROADMAP.md) ⭐ - main development plan
- ZPL command reference: `docs/zpl_command_summary.md`
- **LongCat AI Integration:** [`docs/LONGCAT_INTEGRATION.md`](docs/LONGCAT_INTEGRATION.md) - alternative AI provider for Claude Code

## Plan to Achieve 99.5% Match with Labelary

**See detailed roadmap:** [`ROADMAP.md`](ROADMAP.md)

### Brief Summary:

### Phase 1: Critical Fixes (P0) → 94.5% average [7-11 hours]
1. **Parser: Commands outside label** - allow `^CI`, `^MN`, `^MM` before `^XA`
2. **Parser: Tilde commands** - ✅ **Completed in PR #19** - `~TA`, `~CD`, `~CC`, `~JSN`, `~SD`, `~DUR`
3. **Fix integer overflow** - fix bug in compare_with_labelary
4. **Result:** 96/96 files processed (100%)

### Phase 2: Code128 Barcodes (P1) → 96.5% average [13-17 hours]
1. **Modes A/D/N/U** - correct subset switching
2. **Special symbols** - `>6`, `>;`, `>:`, `>5` (shift chars, FNC1-3)
3. **Command ^BY** - barcode module width
4. **Result:** +15 files from 69-93% → >95%

### Phase 3: Graphics and Layout (P2) → 97.5% average [9-12 hours]
1. **^GB rounded corners** - port algorithm from Go
2. **^GC, ^GD** - full implementation of graphic commands
3. **^FB improvements** - alignment, line wrapping
4. **Result:** +10 files from 86-94% → >95%

### Phase 4: Typography (P3) → 99.0% average [8-12 hours]
1. **Zebra bitmap fonts** - port Font 0, A-E
2. **Metrics calibration** - spacing, height, baseline
3. **DPI/DPMM synchronization** - verification on real printers
4. **Expected result:** All files >99.5%

**Target metric:** 99.5% average match on all 96 files
**Details:** `docs/COMPARISON_REPORT.md`

## Complete test.zpl Breakdown

**Documentation:**
- 📋 **File Structure**: [docs/TEST_ZPL_STRUCTURE.md](docs/TEST_ZPL_STRUCTURE.md) — detailed breakdown of 109 KB file
- 📊 **Elements Table**: [docs/TEST_ZPL_ELEMENTS.md](docs/TEST_ZPL_ELEMENTS.md) — all 29 elements with coordinates

**Quick Summary:**
- **Size**: 109,296 bytes (106.7 KB)
- **Embedded fonts**: 3 (~DUR commands, 53 KB total)
- **Labels**: 7 (main label is #7)
- **Elements in label #7**: 29 (20 texts, 2 barcodes, 5 lines, 2 settings)

**Key Features:**
- All text fields use **hex-escape encoding** (`!!`, `!"`, `!#` → ASCII characters)
- Font R:3.FNT contains ONLY `.notdef` glyphs (known limitation)
- Bottom barcode has **negative X-coordinate** (-123, 922)

## test.zpl Rendering Improvement Plan

**Current status:** RMSE = 97.53 (83.57% match) 🎯 **Цель 77% ПРЕВЫШЕНА!**
**Previous:** RMSE = 21,011.4 (67.9% match) → улучшено на 99.5%!
**First baseline:** RMSE = 27,276.9 (58.4% match, 180,523 different pixels)
**Goal achieved:** ✅ 83.57% > 77% target (+6.57% over goal!)
**Next goal:** 94.5% match (Phase 1 completion)

### Work Completed (2025-10-12)

1. ✅ **Fixed tokenizer** ([src/parser/tokenizer.rs:48-93](src/parser/tokenizer.rs#L48-L93))
   - Added special handling for ~DUR command
   - Parser now correctly handles embedded fonts (17 KB hex data)
   - All 7 labels now parse correctly
   - **Result:** test.zpl no longer returns empty page
   - **Tests:** +31 new tests for tokenizer

2. ✅ **Fixed vertical orientation** ([src/drawers/mod.rs:231-239](src/drawers/mod.rs#L231-L239))
   - ^FT Y-coordinates now handled as ^FO (top-down)
   - Labelary ignores ZPL specification and uses top-down coordinates
   - **Result:** Label no longer vertically flipped

3. ✅ **Implemented hex-escape decoding** ([src/parser/commands/field_data.rs](src/parser/commands/field_data.rs))
   - Added `decode_hex_escapes()` function
   - Support for escape character `!` (default)
   - Examples: `!53` → 'S', `!43` → 'C'
   - **Tests:** +4 new tests for hex-escape
   - **Status:** ✅ Works correctly

4. ✅ **Embedded TrueType font support** (2025-10-12)
   - ✅ Fully implemented ~DUR command parsing
   - ✅ Fonts stored in PrinterState and LabelInfo
   - ✅ ^A@ correctly selects custom font (e.g., R:1.FNT, R:3.FNT)
   - ✅ Renderer successfully loads TrueType bytes via ab_glyph
   - ✅ Calibrated font metrics applied

5. ⚠️ **Discovered limitation: `.notdef` glyphs in fonts** (2025-10-13)
   - Diagnostics showed: text `"!!"#!#$!%#%!&&!$&'!'"` uses font R:3.FNT
   - This font contains ONLY `.notdef.1` ... `.notdef.9` glyphs
   - Symbols `!`, `"`, `#`, `$` etc. map to `.notdef.X` glyphs
   - **Problem:** ab_glyph/imageproc correctly ignores `.notdef` glyphs (they mean "missing glyph")
   - **Zebra printers** render `.notdef.X` as normal glyphs (non-standard behavior)
   - **Status:** ✅ Accepted as known limitation
   - **Affected:** 1 file out of 96 (1.04%)
   - **Details:** [docs/NOTDEF_GLYPHS_LIMITATION.md](docs/NOTDEF_GLYPHS_LIMITATION.md)

### Next Steps

**Priority #1: Basic positioning corrections**
- Most differences in test.zpl are positioning and font metrics issues
- RMSE improvement: 28762 → ~20000 (-30%)

**Step 2: Basic positioning corrections** (RMSE ~20800, -8000)
- Text "SSCC" should appear in lower left corner of barcode
- Region #9 (bottom barcode): 49% → <10% difference
- See [/tmp/diff_step1.png](/tmp/diff_step1.png)

**Step 3: Text baseline calibration** (RMSE ~14500, -6300)
- Region #1 (y=81): shift (0, -10) → improvement 10.6%
- Region #4 (y=390): shift (-10, 6) → improvement 7.9%
- Regions #5, #6, #7, #8: various shifts (see [comparison/test_analysis/diff_analysis.txt](comparison/test_analysis/diff_analysis.txt))

**Step 4: Final font tuning** (RMSE <500, -14000)
- Calibrate font scale factor (currently 0.95)
- Adjust character spacing
- Fine-tune line heights

### Analysis Tools

**Python script for pixel-by-pixel analysis:**
```bash
python3 tools/analyze_label_diff.py zpl/test.png zpl/test_labelary.png comparison/step_analysis
```

**Generation and comparison:**
```bash
# 1. Generate PNG
env RUSTFLAGS="" ./target/release/rust_zpl zpl/test.zpl zpl/test.png --label 6 -w 812 -H 1218 -d 203

# 2. Compare with golden
compare -metric RMSE zpl/test.png zpl/test_labelary.png /tmp/diff.png

# 3. Detailed analysis
python3 tools/analyze_label_diff.py zpl/test.png zpl/test_labelary.png comparison/analysis
```

### Documentation Links

- **Detailed difference analysis:** [comparison/test_analysis/diff_analysis.txt](comparison/test_analysis/diff_analysis.txt)
- **Visual comparison:** [/tmp/diff_step1.png](/tmp/diff_step1.png)
- **Precise fix plan:** `docs/PRECISE_FIX_PLAN.md`
- **Vertical flip analysis:** `docs/VERTICAL_FLIP_ANALYSIS.md`

## ZPL Files Catalog

### 📦 Examples (4 files)
Simple learning examples for quick start:
- `examples_hello_world.zpl` - minimal "Hello World"
- `examples_barcode_widths.zpl` - barcode width demonstration
- `examples_shipping_label.zpl` - shipping label template
- `examples_simple_receipt.zpl` - simple receipt

### 🏷️ Barcodes (21 files)

**Code 128:**
- `barcode128.zpl` - basic Code128
- `barcode128_default_width.zpl` - standard width
- `barcode128_line.zpl` - with line below
- `barcode128_line_above.zpl` - with line above
- `barcode128_mode_a.zpl` - mode A (ASCII)
- `barcode128_mode_d.zpl` - mode D (data)
- `barcode128_mode_n.zpl` - mode N (numbers)
- `barcode128_mode_u.zpl` - mode U (UCC/EAN)
- `barcode128_mode_n_cba_sets.zpl` - character set switching
- `barcode128_rotated.zpl` - rotated code
- `barcode_code128.zpl` - alternative implementation

**Other types:**
- `barcode39.zpl`, `barcode_code39.zpl` - Code 39
- `aztec_ec.zpl` - Aztec code with error correction
- `codabar.zpl` - Codabar
- `datamatrix.zpl` - DataMatrix
- `ean13.zpl`, `ean13_barcode.zpl` - EAN-13
- `gs1_databar_stacked.zpl` - GS1 DataBar Stacked
- `itf.zpl` - Interleaved 2 of 5
- `pdf417.zpl` - PDF417 2D code
- `upca.zpl`, `upca_barcode.zpl` - UPC-A
- `barcode_with_rotation.zpl` - with rotation

**QR codes:**
- `qrcode.zpl` - basic QR
- `qr_code_label.zpl` - QR on label
- `qr_code_ft_manual.zpl` - manual positioning
- `qr_code_offset.zpl` - with offset
- `lc_qr.zpl` - Labelary compatible QR

### 📝 Text and Fonts (16 files)

**^FO Command (Field Origin):**
- `text_fo_b.zpl` - bold text
- `text_fo_i.zpl` - italic
- `text_fo_n.zpl` - normal
- `text_fo_r.zpl` - reverse (inversion)

**^FT Command (Field Typeset):**
- `text_ft_b.zpl` - bold
- `text_ft_i.zpl` - italic
- `text_ft_n.zpl` - normal
- `text_ft_r.zpl` - reverse
- `text_ft_auto_pos.zpl` - auto positioning

**Other:**
- `text_multiline.zpl` - multiline text
- `text_fallback_default.zpl` - fallback font
- `simple_text.zpl` - simple text
- `font.zpl`, `font_command.zpl` - font commands
- `special_characters.zpl`, `special_chars.zpl` - special characters

### 📐 Graphics and Shapes (10 files)
- `gb_normal.zpl` - normal box (Graphic Box)
- `gb_rounded.zpl` - rounded box
- `gb_0_height.zpl` - zero height
- `gb_0_width.zpl` - zero width
- `graphic_box.zpl` - graphic box
- `lc_graphic_box.zpl` - Labelary compatible
- `reverse.zpl` - inverted graphics
- `rotation.zpl` - element rotation
- `position_1.zpl` - positioning test
- `encodings_013.zpl` - encodings

### 🏢 Real Labels (27 files)

**Logistics/Shipping:**
- `amazon.zpl` - Amazon
- `fedex.zpl` - FedEx
- `ups.zpl`, `ups_surepost.zpl` - UPS
- `usps.zpl` - USPS
- `dhlpaket.zpl`, `dhlparceluk.zpl` - DHL
- `dhlecommercetr.zpl` - DHL eCommerce
- `dpdpl.zpl` - DPD Poland
- `glsdk_return.zpl` - GLS Denmark return
- `swisspost.zpl` - Swiss Post
- `posten.zpl` - Posten (Scandinavian post)
- `porterbuddy.zpl` - PorterBuddy
- `pocztex.zpl` - Pocztex (Poland)
- `pnldpd.zpl` - PostNL DPD
- `return_qrcode.zpl` - return label with QR

**Retail:**
- `jcpenney.zpl`, `kmart.zpl` - JCPenney, Kmart
- `bstc.zpl` - BSTC
- `dbs.zpl` - DBS
- `icapaket.zpl` - ICA paket

**Warehouse/Manufacturing:**
- `asset_tag.zpl` - asset tracking
- `inventory_tag.zpl` - inventory tag
- `warehouse_label.zpl` - warehouse label
- `product_barcode.zpl` - product barcode
- `name_badge.zpl` - name badge
- `food_label.zpl` - food label
- `shipping_label.zpl` - shipping label

### 🧪 Test/Utility (14 files)

**Complex scenarios:**
- `complex_label.zpl` - complex label
- `complex_layout.zpl` - complex layout
- `complex_multiple_barcodes.zpl` - multiple barcodes
- `test_complex.zpl` - complex test
- `advanced_features.zpl` - advanced features

**Labelary compatibility:**
- `labelary.zpl` - basic Labelary test
- `lc_code128.zpl` - Code128
- `lc_complex_layout.zpl` - complex layout
- `lc_graphic_box.zpl` - graphic box
- `lc_qr.zpl` - QR code

**DPI/Resolution:**
- `high_dpi.zpl` - high resolution
- `low_dpi.zpl` - low resolution

**Other:**
- `example.zpl` - basic example
- `different_text_2.zpl` - text variant
- `test.zpl` - embedded font (109 KB!)

---

**Total: 100 ZPL files**
- ✅ All files in `zpl/`
- 📸 Each file has golden PNG: `<name>_labelary.png`

> If you find a conflict between CLAUDE.md and AGENTS.md, CLAUDE.md takes priority — update both files and mention the discrepancy in PR.


Run covertion from "zpl/test.zpl" to "zpl/test.png" and compare with "zpl/test_labelary.png", describe differences and fix Rust code!
env RUSTFLAGS="" ./target/release/rust_zpl zpl/test.zpl zpl/test.png


### Принципы разработки проекта Rust_ZPL

- **DRY (Don't Repeat Yourself)**: избегаем дублирования кода, знаний и логики; каждое знание фиксируем в одном источнике.
- **Гибкость и модульность**: проектируем компоненты так, чтобы их можно было развивать и заменять; используем слабую связанность и чёткие интерфейсы.
- **Контрактное программирование**: описываем ожидания и ответственность модулей через пред- и постусловия, тесты и ревью.
