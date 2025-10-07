# Rust_ZPL
Converter from ZPL (Zebra Printer Language) to PNG in Rust

## Description

This is a command-line utility that converts ZPL (Zebra Printer Language) files to PNG images. It supports basic ZPL commands including text rendering and graphic boxes.

## Features

- Convert ZPL files to PNG images
- Customizable output dimensions
- Support for basic ZPL commands:
  - `^FO` - Field Origin (positioning)
  - `^FD` - Field Data (text)
  - `^GB` - Graphic Box
  - `^FS` - Field Separator

## Installation

### From Pre-built Binaries

Download the latest release for your platform from the [Releases](https://github.com/stden/Rust_ZPL/releases) page:
- `rust_zpl-linux-x86_64` - Linux executable
- `rust_zpl-windows-x86_64.exe` - Windows executable

### Build from Source

1. Install Rust: https://rustup.rs/
2. Clone this repository:
   ```bash
   git clone https://github.com/stden/Rust_ZPL.git
   cd Rust_ZPL
   ```
3. Build the project:
   ```bash
   cargo build --release
   ```
4. The executable will be in `target/release/rust_zpl` (or `rust_zpl.exe` on Windows)

## Usage

```bash
rust_zpl --input <INPUT_FILE> --output <OUTPUT_FILE> [OPTIONS]
```

### Options

- `-i, --input <INPUT>` - Input ZPL file path (required)
- `-o, --output <OUTPUT>` - Output PNG file path (required)
- `-w, --width <WIDTH>` - Image width in pixels (default: 600)
- `-H, --height <HEIGHT>` - Image height in pixels (default: 400)
- `-d, --dpi <DPI>` - DPI for rendering (default: 203)
- `-h, --help` - Print help information
- `-V, --version` - Print version information

### Example

```bash
# Convert a ZPL file to PNG
rust_zpl --input label.zpl --output label.png

# Convert with custom dimensions
rust_zpl --input label.zpl --output label.png --width 800 --height 600
```

### Sample ZPL File

Create a file named `sample.zpl`:

```zpl
^XA
^FO50,50
^FDHello World!^FS
^FO50,100
^FDZPL to PNG Converter^FS
^FO50,150
^GB200,100,5^FS
^FO300,150
^FDBox Demo^FS
^XZ
```

Then convert it:

```bash
rust_zpl --input sample.zpl --output sample.png
```

## Continuous Integration

The project uses GitHub Actions to automatically build executables for Windows and Linux on every push to the main branch. The workflow also creates releases when tags starting with `v` are pushed (e.g., `v1.0.0`).

## License

This project is open source and available under the MIT License.
## Overview
This library provides basic functionality to parse and convert ZPL (Zebra Printer Language) commands. ZPL is commonly used for printing labels on Zebra printers.

## Features
- Parse ZPL documents
- Validate ZPL format (must start with `^XA` and end with `^XZ`)
- Support for common ZPL commands:
  - `^XA` - Start of format
  - `^XZ` - End of format
  - `^FO` - Field Origin (x, y coordinates)
  - `^A` - Font selection
  - `^FD` - Field Data
  - `^FS` - Field Separator
- Convert ZPL documents back to ZPL string format

## Building
```bash
cargo build
```

## Testing
The project includes comprehensive unit tests covering:
- ZPL document creation and validation
- ZPL command parsing
- ZPL string generation
- Round-trip parsing (parse → generate → parse)
- Error handling for invalid ZPL formats

Run tests with:
```bash
cargo test
```

Run tests with verbose output:
```bash
cargo test -- --show-output
```

## Linting
The project uses Clippy for linting:
```bash
cargo clippy -- -D warnings
```

## Example Usage
```rust
use rust_zpl::{ZplDocument, ZplCommand};

// Create a new ZPL document
let mut doc = ZplDocument::new();
doc.add_command(ZplCommand::StartFormat);
doc.add_command(ZplCommand::FieldOrigin { x: 100, y: 200 });
doc.add_command(ZplCommand::FieldData("Hello World".to_string()));
doc.add_command(ZplCommand::FieldSeparator);
doc.add_command(ZplCommand::EndFormat);

// Validate the document
assert!(doc.is_valid());

// Convert to ZPL string
let zpl_string = doc.to_zpl();
println!("{}", zpl_string); // ^XA^FO100,200^FDHello World^FS^XZ

// Parse ZPL string
let parsed_doc = ZplDocument::parse("^XA^FO50,100^FDTest^FS^XZ").unwrap();
assert!(parsed_doc.is_valid());
```

## Test Coverage
The project includes 19 comprehensive unit tests:
- Document creation and validation
- ZPL command handling
- Parsing various ZPL formats
- Error handling for invalid inputs
- Round-trip conversion verification

