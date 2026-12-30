# ZPL Examples

This directory contains sample ZPL files that demonstrate the capabilities of the Rust_ZPL converter.

## Files

### hello_world.zpl
A simple example demonstrating:
- Text rendering with `^FD`
- Positioning with `^FO`
- Graphic boxes with `^GB`

To convert:
```bash
rust_zpl --input examples/hello_world.zpl --output hello_world.png
```

### shipping_label.zpl
A shipping label example showing:
- Multiple text fields
- Horizontal lines using graphic boxes
- Formatted address layout

To convert:
```bash
rust_zpl --input examples/shipping_label.zpl --output shipping_label.png
```

### simple_receipt.zpl
A simple receipt demonstrating:
- Product information
- Boxes around totals
- Text within boxes

To convert:
```bash
rust_zpl --input examples/simple_receipt.zpl --output simple_receipt.png
```

## Supported ZPL Commands

The current implementation supports the following ZPL commands:

- `^XA` - Start format
- `^XZ` - End format
- `^FO x,y` - Field Origin (set position)
- `^FD text` - Field Data (display text)
- `^GB width,height,thickness` - Graphic Box (draw rectangle)
- `^FS` - Field Separator

## Creating Your Own ZPL Files

ZPL files are text files that contain ZPL commands. Each command starts with `^` (caret). A basic structure is:

```zpl
^XA
^FO50,50
^FDYour text here^FS
^XZ
```

Where:
- `^XA` marks the beginning of the label format
- `^FO50,50` sets the position to x=50, y=50
- `^FDYour text here^FS` displays "Your text here" at that position
- `^XZ` marks the end of the label format
