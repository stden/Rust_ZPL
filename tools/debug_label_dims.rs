use rust_zpl::parser::Parser as ZplParser;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let zpl_bytes = std::fs::read("zpl/test.zpl")?;
    let mut parser = ZplParser::new();

    // Print initial state
    println!("Initial printer state:");
    println!("  print_width: {:?}", parser.printer_state.print_width);
    println!("  label_length: {:?}", parser.printer_state.label_length);

    let labels = parser.parse(&zpl_bytes)?;

    println!("After parsing:");
    println!(
        "  printer state print_width: {:?}",
        parser.printer_state.print_width
    );
    println!(
        "  printer state label_length: {:?}",
        parser.printer_state.label_length
    );

    if !labels.is_empty() {
        let label = &labels[0]; // Look at first label
        println!("\nFirst label:");
        println!("  Print Width: {:?}", label.print_width);
        println!("  Label Length: {:?}", label.label_length);
        println!("  Number of elements: {}", label.elements.len());

        // Print a few elements to make sure parsing is working
        for (i, element) in label.elements.iter().take(5).enumerate() {
            println!("  Element {}: {:?}", i, element.kind);
        }
    } else {
        println!("No labels found");
    }

    Ok(())
}
