use rust_zpl::parser::Parser;
use std::fs;

fn main() {
    let zpl_bytes = fs::read("zpl/test.zpl").expect("Failed to read test.zpl");
    let mut parser = Parser::new();
    let labels = parser.parse(&zpl_bytes).expect("Parse failed");

    let label = &labels[6];

    // Extract R:1 font
    if let Some(font_data) = label.stored_fonts.get("R:1") {
        fs::write("/tmp/r1_font.ttf", font_data).expect("Failed to write font");
        println!(
            "Extracted R:1 font ({} bytes) to /tmp/r1_font.ttf",
            font_data.len()
        );
    }

    // Extract R:2 font
    if let Some(font_data) = label.stored_fonts.get("R:2") {
        fs::write("/tmp/r2_font.ttf", font_data).expect("Failed to write font");
        println!(
            "Extracted R:2 font ({} bytes) to /tmp/r2_font.ttf",
            font_data.len()
        );
    }

    // Extract R:3 font
    if let Some(font_data) = label.stored_fonts.get("R:3") {
        fs::write("/tmp/r3_font.ttf", font_data).expect("Failed to write font");
        println!(
            "Extracted R:3 font ({} bytes) to /tmp/r3_font.ttf",
            font_data.len()
        );
    }
}
