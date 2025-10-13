# Rust_ZPL Project Overview

Rust_ZPL is a command-line utility written in Rust for converting Zebra Printer Language (ZPL) files to PNG images. The project provides a complete parser and renderer for ZPL commands with a focus on achieving high compatibility with the Labelary API (a reference ZPL rendering service).

## Project Architecture

The project follows a modular architecture with the following key components:

- `src/lib.rs` - Main library with ZPL parsing functionality and unit tests
- `src/main.rs` - CLI interface built with clap for argument parsing
- `src/zebrash/` - Module structure for the ZPL parsing and rendering functionality:
  - `parser/` - ZPL command parsers and tokenizers
  - `drawers/` - PNG rendering components including barcode generation
  - `elements/` - Data structures for ZPL elements
  - `printers/` - Virtual printer state management
  - `hex/` - HEX encoding/decoding utilities
  - `utils/` - General utility functions

## Features

- Conversion of ZPL files to PNG images
- Customizable output image dimensions
- Support for 12+ ZPL commands including:
  - `^XA` / `^XZ` - Start/End of format
  - `^FO` - Field Origin for positioning
  - `^FD` / `^FS` - Field Data and Separator
  - `^GB` - Graphic Box
  - `^BC` - Code128 Barcode
  - `^BQ` - QR Code
  - `^PW` / `^LL` - Print Width and Label Length
  - `^LH` - Label Home
  - `^MM` - Media Mode
  - `^CI` - Change International Font/Encoding
  - `^A` / `^CF` - Font selection

## Supported Barcodes

- Code128 (modes A, B, C, D, N, U)
- Code39
- QR codes
- EAN13
- Codabar
- PDF417
- DataMatrix

## Building and Running

### Prerequisites
- Rust 2024 edition
- Cargo

### Build Commands
```bash
# Build debug version
cargo build

# Build release version
cargo build --release

# Run tests
cargo test

# Run linter
cargo clippy -- -D warnings

# Format code
cargo fmt
```

### Running the CLI
```bash
# Basic conversion
cargo run -- --input examples/hello_world.zpl --output output.png

# With custom dimensions
cargo run -- --input examples/hello_world.zpl --output output.png -w 800 -H 600

# With custom DPI
cargo run -- --input examples/hello_world.zpl --output output.png -d 300
```

### Comparison with Labelary
The project includes tools for comparing rendered output with Labelary (the reference ZPL renderer):
```bash
# Build comparison tool
cargo build --release --bin compare_with_labelary

# Run comparison on all test files
./target/release/compare_with_labelary
```

## Current Status

As of 2025-10-10:
- **Test files:** 96 ZPL files in `data/zpl/`
- **Successfully processed:** 85/96 (88.5%)
- **Average match rate:** 92.63%
- **Perfect matches (>99.9%):** 6 files
- **Good matches (≥95%):** 48 files
- **Parsing errors:** 11 files

## Project Roadmap

The project follows a four-phase plan to achieve 99.5% compatibility with Labelary:

### Phase 1: Critical fixes (P0) → 94.5% average
- Support for commands outside label (^CI, ^MN, ^MM before ^XA)
- Basic support for tilde commands (~TA, ~CD, ~CC) - ✅ COMPLETED
- Fix integer overflow in compare_with_labelary

### Phase 2: Code128 barcodes (P1) → 96.5% average
- Correct A/D/N/U modes implementation
- Special characters support (>6, >;, >:, >5)
- Implement ^BY command (Bar Code Field Default)

### Phase 3: Graphics and layout (P2) → 97.5% average
- Rounded corners algorithm fix for ^GB
- Graphic command implementation (^GC and ^GD)
- ^FB improvements (Field Block alignment and line breaks)

### Phase 4: Typography (P3) → 99.0% average
- Port Zebra raster fonts
- Typography metrics calibration

## Development Conventions

- Code follows Rust fmt conventions (snake_case for functions, PascalCase for types)
- All changes must pass `cargo fmt`, `cargo clippy -- -D warnings`, and `cargo test`
- Tests are written using the standard Rust testing framework with `#[test]` attributes
- Documentation follows Rust documentation standards
- CLI commands follow clap conventions for argument parsing
- New functionality should be added to the library first, then integrated into the CLI

## Testing

The project includes comprehensive tests:
- Parser tests: 23 command parsing tests
- Drawer tests: 23 rendering tests
- Integration tests: 18 integration tests
- Total: 96 test ZPL files for validation

Run all tests with:
```bash
cargo test

# With verbose output
cargo test -- --show-output

# Run specific test suites
cargo test --lib parser
cargo test drawer_tests
```

## CI/CD Pipeline

The project uses GitHub Actions for continuous integration:
- Build for Linux and Windows on each push
- Automated testing and linting
- Release creation for tagged versions (v*)
- Visual regression testing with automated diff artifacts