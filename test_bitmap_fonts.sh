#!/bin/bash
# Test script to demonstrate bitmap font rendering

set -e

echo "=== Bitmap Font Rendering Test ==="
echo ""

# Create a simple ZPL file with Font A
cat > /tmp/test_font_a.zpl << 'EOF'
^XA
^FO50,50
^AA,27,15
^FDHELLO WORLD^FS
^FO50,100
^AA,18,10
^FD0123^FS
^FO50,150
^AA,9,5
^FDABCDE^FS
^XZ
EOF

echo "Created test ZPL file: /tmp/test_font_a.zpl"
cat /tmp/test_font_a.zpl
echo ""

# Build the project
echo "Building project..."
cargo build --release 2>&1 | grep -E "(Compiling|Finished)" || true
echo ""

# Convert ZPL to PNG using the CLI
echo "Converting ZPL to PNG..."
if [ -f "target/release/rust_zpl" ]; then
    target/release/rust_zpl --input /tmp/test_font_a.zpl --output /tmp/test_font_a.png
    echo "Generated: /tmp/test_font_a.png"
    
    if [ -f "/tmp/test_font_a.png" ]; then
        ls -lh /tmp/test_font_a.png
        echo ""
        echo "✓ Bitmap font rendering test complete!"
        echo "  View the output: /tmp/test_font_a.png"
    fi
else
    echo "Binary not found. Run 'cargo build --release' first."
fi
