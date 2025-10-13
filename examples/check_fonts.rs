use rust_zpl::elements::ElementKind;
use rust_zpl::parser::Parser;

fn main() {
    let zpl_bytes = std::fs::read("zpl/test.zpl").expect("Failed to read test.zpl");
    let mut parser = Parser::new();
    let labels = parser.parse(&zpl_bytes).expect("Parse failed");

    let label = &labels[6];

    println!("=== Font Analysis ===");
    println!("Stored fonts in label: {}", label.stored_fonts.len());
    for (name, data) in &label.stored_fonts {
        println!("  Font '{}': {} bytes", name, data.len());
    }
    println!();

    println!("Text elements and their fonts:");
    for (i, elem) in label.elements.iter().enumerate() {
        if let ElementKind::Text(t) = &elem.kind {
            let text_preview = if t.text.len() > 20 {
                format!("{}...", &t.text[..20])
            } else {
                t.text.clone()
            };
            println!("  {:2}: \"{}\" -> font: {:?}", i, text_preview, t.font);
        }
    }
}
