use ab_glyph::{Font, FontVec};
use rust_zpl::{drawers::{notdef_decoder, Drawer}, parser::Parser as ZplParser};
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
        println!("Label {} home: {:?}", i, label.label_home);
        println!("Label {} elements: {}", i, label.elements.len());
        println!("Label {} stored fonts: {}", i, label.stored_fonts.len());
        for (name, data) in &label.stored_fonts {
            let preview: Vec<String> = data.iter().take(4).map(|b| format!("{:02X}", b)).collect();
            println!("  Font {} len={} head={:?}", name, data.len(), preview);
        }

        for (j, element) in label.elements.iter().enumerate() {
            println!("  Element {}: {:?}", j, element.kind);
            if let rust_zpl::elements::ElementKind::Text(text) = &element.kind {
                if let Some(font) = &text.font && let Some(name) = &font.family {
                    let decoded = notdef_decoder::decode_notdef_text(&text.text, name);
                    println!("    decoded: {}", decoded);
                }
            }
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

        if let Some(font_data) = label.stored_fonts.get("R:1.FNT") {
            if let Ok(font) = FontVec::try_from_vec(font_data.clone()) {
                println!("Glyph IDs for R:1.FNT:");
                for ch in "!\"#$%&'()*+,-./0123456789:;<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ".chars() {
                    let glyph = font.glyph_id(ch);
                    print!("{}:{} ", ch, glyph.0);
                }
                println!();
            }
        }
    }

    Ok(())
}
