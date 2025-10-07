#!/bin/bash
# Calibration Test Script
# Tests different calibration values and compares results with Labelary

set -e

# Configuration
TEST_FILE="${1:-zpl/test.zpl}"
LABELARY_FILE="${2:-zpl/test_labelary.png}"
OUTPUT_DIR="calibration_test_output"

if [ ! -f "$TEST_FILE" ]; then
    echo "Error: Test file '$TEST_FILE' not found"
    echo "Usage: $0 <zpl_file> <labelary_reference>"
    exit 1
fi

mkdir -p "$OUTPUT_DIR"

echo "=== ZPL Rendering Calibration Test ==="
echo "Test file: $TEST_FILE"
echo "Reference: $LABELARY_FILE"
echo "Output directory: $OUTPUT_DIR"
echo ""

# Build the project
echo "Building rust_zpl..."
cargo build --release --quiet

# Function to test a calibration value
test_calibration() {
    local param_name=$1
    local param_value=$2
    local file_path=$3
    local line_num=$4
    local old_value=$5
    
    echo "Testing $param_name = $param_value..."
    
    # Backup original file
    cp "$file_path" "$file_path.bak"
    
    # Replace the value
    sed -i "${line_num}s/$old_value/$param_value/" "$file_path"
    
    # Rebuild
    cargo build --release --quiet 2>&1 | grep -i error || true
    
    # Render
    local output_file="$OUTPUT_DIR/${param_name}_${param_value}.png"
    ./target/release/rust_zpl "$TEST_FILE" "$output_file" 2>/dev/null || true
    
    # Compare if comparison tool exists
    if [ -f ./target/release/compare_png ] && [ -f "$LABELARY_FILE" ]; then
        echo -n "  Match: "
        ./target/release/compare_png "$output_file" "$LABELARY_FILE" 2>&1 | grep -i "match\|rmse" || echo "N/A"
    fi
    
    # Restore original
    mv "$file_path.bak" "$file_path"
}

# Test font scale factor
echo ""
echo "=== Testing LABELARY_SCALE_FACTOR ==="
FONT_FILE="src/drawers/font_metrics.rs"
FONT_LINE=$(grep -n "const LABELARY_SCALE_FACTOR" "$FONT_FILE" | cut -d: -f1)

for value in 0.93 0.94 0.95 0.96 0.97; do
    test_calibration "SCALE_FACTOR" "$value" "$FONT_FILE" "$FONT_LINE" "0\.95"
done

# Test horizontal offset
echo ""
echo "=== Testing LABELARY_HORIZONTAL_OFFSET ==="
MOD_FILE="src/drawers/mod.rs"
H_LINE=$(grep -n "const LABELARY_HORIZONTAL_OFFSET" "$MOD_FILE" | head -1 | cut -d: -f1)

for value in -8 -7 -6 -5 -4; do
    test_calibration "H_OFFSET" "$value" "$MOD_FILE" "$H_LINE" "-6"
done

# Test vertical calibration
echo ""
echo "=== Testing LABELARY_VERTICAL_CALIBRATION ==="
V_LINE=$(grep -n "const LABELARY_VERTICAL_CALIBRATION" "$MOD_FILE" | head -1 | cut -d: -f1)

for value in 6 7 8 9 10; do
    test_calibration "V_CALIBRATION" "$value" "$MOD_FILE" "$V_LINE" "8"
done

# Test barcode module width
echo ""
echo "=== Testing BARCODE_MODULE_WIDTH_CALIBRATION ==="
BARCODE_FILE="src/drawers/barcodes.rs"
B_LINE=$(grep -n "const BARCODE_MODULE_WIDTH_CALIBRATION" "$BARCODE_FILE" | cut -d: -f1)

for value in 0.90 0.95 1.00 1.05 1.10; do
    test_calibration "BARCODE_WIDTH" "$value" "$BARCODE_FILE" "$B_LINE" "1\.0"
done

# Rebuild with original values
echo ""
echo "Rebuilding with original values..."
cargo build --release --quiet

echo ""
echo "=== Test Complete ==="
echo "Results saved to: $OUTPUT_DIR/"
echo "Compare images manually or use image comparison tools"
echo ""
echo "To view results:"
echo "  ls -lh $OUTPUT_DIR/"
