# Rust_ZPL
Converter from ZPL (Zebra Printer Language) to PNG in Rust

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

