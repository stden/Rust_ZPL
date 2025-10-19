use rust_zpl::{drawers::Drawer, parser::Parser as ZplParser};
use std::fs::File;
use std::io::{BufWriter, Write};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Read the ZPL file
    let zpl_bytes = std::fs::read("zpl/test.zpl")?;

    println!("Read {} bytes from zpl/test.zpl", zpl_bytes.len());

    // Parse it
    let mut parser = ZplParser::new();
    let labels = parser.parse(&zpl_bytes)?;

    println!("Parsed {} labels", labels.len());

    if labels.is_empty() {
        println!("No labels found");
        return Ok(());
    }

    for (i, label) in labels.iter().enumerate() {
        println!(
            "Label {}: print_width: {:?}, label_length: {:?}",
            i, label.print_width, label.label_length
        );
        println!("Label {} elements: {}", i, label.elements.len());
        println!("Label {} stored fonts: {}", i, label.stored_fonts.len());
        if !label.stored_fonts.is_empty() {
            let keys: Vec<_> = label.stored_fonts.keys().take(5).collect();
            println!("  Sample font keys: {:?}", keys);
        }

        // Show first few elements if any
        for (j, element) in label.elements.iter().take(3).enumerate() {
            println!("  Element {}: {:?}", j, element.kind);
        }
        if label.elements.len() > 3 {
            println!("  ... and {} more elements", label.elements.len() - 3);
        }
    }

    // Try to draw label 6 since it has the content
    if labels.len() > 6 {
        let label = &labels[6];
        println!(
            "\nDrawing label 6 which has print_width: {:?}, label_length: {:?} and {} elements",
            label.print_width,
            label.label_length,
            label.elements.len()
        );

        // Use default drawer options to see what dimensions it calculates
        let drawer = Drawer::new();
        println!("Drawer default options: {:?}", drawer.options);

        let file = File::create("debug_label6.png")?;
        let mut writer = BufWriter::new(file);
        drawer.draw_label_as_png(label, &mut writer)?;
        writer.flush()?;

        println!("Successfully created debug_label6.png");
    }

    Ok(())
}
