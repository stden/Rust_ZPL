//! Simple performance test for ZPL parsing and rendering.

use rust_zpl::zebrash::{
    drawers::{Drawer, DrawerOptions},
    parser::Parser,
};
use std::time::Instant;

const SIMPLE_ZPL: &[u8] = b"^XA^FO50,50^FDHello^FS^XZ";
const COMPLEX_ZPL: &[u8] = b"^XA\
    ^FO50,50^FDHello World!^FS\
    ^FO50,100^FDZPL to PNG Converter^FS\
    ^FO50,150^GB200,100,5^FS\
    ^FO300,150^FDBox Demo^FS\
    ^FO50,300^A0,30^FDLarge Text^FS\
    ^FO50,350^A0,20^FDMedium Text^FS\
    ^FO50,400^GB300,50,3^FS\
    ^FO400,400^GB50,50,2^FS\
    ^XZ";

fn main() {
    println!("=== ZPL Performance Test ===\n");

    // Test parsing performance
    println!("Parsing Performance:");
    let mut parser = Parser::new();

    let start = Instant::now();
    for _ in 0..10000 {
        let _ = parser.parse(SIMPLE_ZPL).unwrap();
    }
    let duration = start.elapsed();
    println!(
        "  Simple ZPL (10k iterations): {:?} ({:.2} µs/op)",
        duration,
        duration.as_micros() as f64 / 10000.0
    );

    let start = Instant::now();
    for _ in 0..10000 {
        let _ = parser.parse(COMPLEX_ZPL).unwrap();
    }
    let duration = start.elapsed();
    println!(
        "  Complex ZPL (10k iterations): {:?} ({:.2} µs/op)",
        duration,
        duration.as_micros() as f64 / 10000.0
    );

    // Test rendering performance
    println!("\nRendering Performance:");
    let options = DrawerOptions {
        label_width_mm: 101.6,
        label_height_mm: 152.4,
        dpmm: 8,
    };
    let drawer = Drawer::with_options(options);

    let simple_label = parser
        .parse(SIMPLE_ZPL)
        .unwrap()
        .into_iter()
        .next()
        .unwrap();
    let start = Instant::now();
    for _ in 0..1000 {
        let _ = drawer.draw_label(&simple_label).unwrap();
    }
    let duration = start.elapsed();
    println!(
        "  Simple label (1k iterations): {:?} ({:.2} µs/op)",
        duration,
        duration.as_micros() as f64 / 1000.0
    );

    let complex_label = parser
        .parse(COMPLEX_ZPL)
        .unwrap()
        .into_iter()
        .next()
        .unwrap();
    let start = Instant::now();
    for _ in 0..1000 {
        let _ = drawer.draw_label(&complex_label).unwrap();
    }
    let duration = start.elapsed();
    println!(
        "  Complex label (1k iterations): {:?} ({:.2} µs/op)",
        duration,
        duration.as_micros() as f64 / 1000.0
    );

    // Test end-to-end performance
    println!("\nEnd-to-End Performance:");
    let start = Instant::now();
    for _ in 0..1000 {
        let mut p = Parser::new();
        let d = Drawer::with_options(options);
        let labels = p.parse(SIMPLE_ZPL).unwrap();
        let _ = d.draw_label(&labels[0]).unwrap();
    }
    let duration = start.elapsed();
    println!(
        "  Simple ZPL→PNG (1k iterations): {:?} ({:.2} µs/op)",
        duration,
        duration.as_micros() as f64 / 1000.0
    );

    let start = Instant::now();
    for _ in 0..100 {
        let mut p = Parser::new();
        let d = Drawer::with_options(options);
        let labels = p.parse(COMPLEX_ZPL).unwrap();
        let _ = d.draw_label(&labels[0]).unwrap();
    }
    let duration = start.elapsed();
    println!(
        "  Complex ZPL→PNG (100 iterations): {:?} ({:.2} µs/op)",
        duration,
        duration.as_micros() as f64 / 100.0
    );

    // Test different resolutions
    println!("\nResolution Scaling (Complex Label, 100 iterations each):");
    for dpmm in [4, 6, 8, 12, 16] {
        let opts = DrawerOptions {
            label_width_mm: 101.6,
            label_height_mm: 152.4,
            dpmm,
        };
        let d = Drawer::with_options(opts);

        let start = Instant::now();
        for _ in 0..100 {
            let _ = d.draw_label(&complex_label).unwrap();
        }
        let duration = start.elapsed();
        let pixels = opts.pixel_width() * opts.pixel_height();
        println!(
            "  {} dpmm ({}x{} = {} pixels): {:?} ({:.2} µs/op)",
            dpmm,
            opts.pixel_width(),
            opts.pixel_height(),
            pixels,
            duration,
            duration.as_micros() as f64 / 100.0
        );
    }
}
