//! Test program to generate PNGs using zebrash parser and drawer.

use std::fs;
use std::path::PathBuf;

use rust_zpl::zebrash::{
    drawers::{Drawer, DrawerOptions},
    parser::Parser,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Test files
    let test_files = vec![
        ("examples/hello_world.zpl", "hello_world_zebrash.png"),
        ("examples/shipping_label.zpl", "shipping_label_zebrash.png"),
        ("examples/simple_receipt.zpl", "simple_receipt_zebrash.png"),
    ];

    // Create output directory
    let output_dir = PathBuf::from("test_output");
    fs::create_dir_all(&output_dir)?;

    // Configure drawer with Labelary-like settings
    // Labelary default is 8 dpmm (203 DPI) for 4x6 inch labels
    let options = DrawerOptions {
        label_width_mm: 101.6,  // 4 inches
        label_height_mm: 152.4, // 6 inches
        dpmm: 8,                // 203 DPI
    };

    let drawer = Drawer::with_options(options);
    let mut parser = Parser::new();

    for (input_path, output_name) in test_files {
        println!("Processing: {input_path}");

        // Read ZPL file
        let zpl_content = match fs::read(input_path) {
            Ok(content) => content,
            Err(e) => {
                eprintln!("  Skipping (file not found): {e}");
                continue;
            }
        };

        // Parse ZPL
        let labels = match parser.parse(&zpl_content) {
            Ok(labels) => labels,
            Err(e) => {
                eprintln!("  Parse error: {e}");
                continue;
            }
        };

        if labels.is_empty() {
            eprintln!("  No labels found");
            continue;
        }

        // Render first label to PNG
        let output_path = output_dir.join(output_name);
        let mut output_file = fs::File::create(&output_path)?;

        drawer.draw_label_as_png(&labels[0], &mut output_file)?;

        println!("  ✓ Generated: {}", output_path.display());
    }

    println!("\nAll test images generated in {}/", output_dir.display());
    println!("Compare these with Labelary output at: http://labelary.com/viewer.html");

    Ok(())
}
