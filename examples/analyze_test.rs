use rust_zpl::elements::ElementKind;
use rust_zpl::parser::Parser;

fn main() {
    let zpl_bytes = std::fs::read("zpl/test.zpl").expect("Failed to read test.zpl");
    let mut parser = Parser::new();
    let labels = parser.parse(&zpl_bytes).expect("Parse failed");

    println!("\n=== test.zpl Analysis ===");
    println!("Total labels: {}\n", labels.len());

    // Focus on label 6 which has content
    let label = &labels[6];
    println!("Label 6 details:");
    println!("  Elements: {}", label.elements.len());
    println!("  Stored fonts: {}", label.stored_fonts.len());
    println!("  Print width: {:?}", label.print_width);
    println!("  Label length: {:?}", label.label_length);
    println!();

    // Count element types
    let mut text_count = 0;
    let mut barcode_count = 0;
    let mut graphic_box_count = 0;
    let mut raw_count = 0;

    for elem in &label.elements {
        match &elem.kind {
            ElementKind::Text(_) => text_count += 1,
            ElementKind::Barcode(_) => barcode_count += 1,
            ElementKind::GraphicBox(_) => graphic_box_count += 1,
            ElementKind::RawCommand(_) => raw_count += 1,
            _ => {}
        }
    }

    println!("Element breakdown:");
    println!("  Text elements: {}", text_count);
    println!("  Barcode elements: {}", barcode_count);
    println!("  GraphicBox elements: {}", graphic_box_count);
    println!("  RawCommand elements: {}", raw_count);
    println!();

    // Show first 15 elements
    println!("First 15 elements:");
    for (j, elem) in label.elements.iter().enumerate().take(15) {
        match &elem.kind {
            ElementKind::Text(t) => {
                let text_preview = if t.text.len() > 30 {
                    format!("{}...", &t.text[..30])
                } else {
                    t.text.clone()
                };
                println!("  {:2}: Text(\"{}\") at {:?}", j, text_preview, t.origin);
            }
            ElementKind::GraphicBox(g) => {
                println!(
                    "  {:2}: GraphicBox({}×{}, border={}) at {:?}",
                    j, g.width, g.height, g.border_thickness, g.origin
                );
            }
            ElementKind::Barcode(b) => {
                println!(
                    "  {:2}: Barcode({:?}, data_len={}) at {:?}",
                    j,
                    b.symbology,
                    b.data.len(),
                    b.origin
                );
            }
            ElementKind::RawCommand(rc) => {
                let preview = if rc.len() > 40 {
                    format!("{}...", &rc[..40])
                } else {
                    rc.clone()
                };
                println!("  {:2}: RawCommand(\"{}\")", j, preview);
            }
            other => {
                println!("  {:2}: {:?}", j, other);
            }
        }
    }

    if label.elements.len() > 15 {
        println!("  ... and {} more elements", label.elements.len() - 15);
    }
}
