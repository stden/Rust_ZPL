#!/bin/bash

# Create directories for output and diffs if they don't exist
mkdir -p data/png/local
mkdir -p data/png/diff

# Loop through all ZPL files in the data/zpl directory
for zpl_file in data/zpl/*.zpl; do
    # Get the base name of the file (without extension)
    base_name=$(basename "$zpl_file" .zpl)

    # Define file paths
    input_zpl="data/zpl/$base_name.zpl"
    output_png="data/png/local/$base_name.png"
    labelary_png="data/png/${base_name}_labelary.png"
    diff_png="data/png/diff/${base_name}_diff.png"

    # Check if the Labelary PNG exists
    if [ ! -f "$labelary_png" ]; then
        # Try to find a labelary png with a different name convention
        labelary_png="data/png/${base_name}.png"
        if [ ! -f "$labelary_png" ]; then
            echo "Skipping $base_name: Labelary PNG not found."
            continue
        fi
    fi

    # Run the rust_zpl command to generate the PNG
        cargo run --bin rust_zpl -- --input "$input_zpl" --output "$output_png"

    # Compare the generated PNG with the Labelary PNG
    if ! compare -metric AE -fuzz 1% "$output_png" "$labelary_png" "$diff_png" 2>/tmp/compare_err; then
        # The images are different
        echo "Difference found for $base_name"
    else
        # The images are the same
        echo "OK: $base_name"
        rm "$diff_png" # Remove the diff file if there are no differences
    fi
done
