# Zebrash Go Implementation - DEPRECATED

**Status:** ⚠️ **ARCHIVED - DO NOT USE**

This directory contains the original Go-based zebrash ZPL parser and renderer that has been **completely replaced** by the Rust implementation in `../../src/`.

## Why This Code Was Archived

1. **Migration Complete**: All functionality has been successfully migrated to Rust
2. **No Go Toolchain**: Go is not installed in the build environment
3. **Not Maintained**: This code is frozen and will not receive updates
4. **Reference Only**: Kept for historical reference and ZPL command semantics

## Replacement

**Use the Rust implementation instead:**

```bash
# Build Rust version
cargo build --release

# Run Rust CLI
./target/release/rust_zpl input.zpl output.png
```

## Migration Details

See [docs/MIGRATION_STATUS.md](../../docs/MIGRATION_STATUS.md) for complete migration documentation:

- **Rust LOC**: 11,977 lines (vs 12,629 Go)
- **Test Coverage**: 74.65% (320 tests) vs minimal in Go
- **Performance**: 4.5μs parse, 591μs render (benchmarked)
- **Labelary Match**: 92.10% (validated against commercial renderer)

## What This Code Contains

- **141 Go files** with ZPL parser and renderer
- **Barcode encoders**: Aztec, Code128, DataMatrix, PDF417, QR, etc.
- **Command handlers**: ~35 ZPL commands
- **Test data**: Sample ZPL files in `testdata/`

## Historical Value

This code is valuable for:
- Understanding ZPL command semantics
- Reference implementation for edge cases
- Test case generation
- Academic/learning purposes

**Do not use for production - use the Rust implementation.**

---

**Archived:** 2025-10-19
**Reason:** Replaced by complete Rust implementation
**See:** [docs/MIGRATION_STATUS.md](../../docs/MIGRATION_STATUS.md)
