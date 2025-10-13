use clap::Parser;
use rust_zpl::{
    drawers::{Drawer, DrawerOptions},
    parser::Parser as ZplParser,
};
use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::path::PathBuf;

/// ZPL to PNG converter - converts Zebra Printer Language to PNG images
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Input ZPL file path
    #[arg(value_name = "INPUT")]
    input: PathBuf,

    /// Output PNG file path
    #[arg(value_name = "OUTPUT")]
    output: PathBuf,

    /// Image width in pixels (default: 600)
    #[arg(short, long, default_value_t = 600)]
    width: u32,

    /// Image height in pixels (default: 400)
    #[arg(short = 'H', long, default_value_t = 400)]
    height: u32,

    /// DPI for rendering (default: 203)
    #[arg(short, long, default_value_t = 203)]
    dpi: u32,

    /// Label index to render (0-based, default: 0)
    #[arg(short, long, default_value_t = 0)]
    label: usize,
}

fn main() {
    let args = Args::parse();
    if let Err(err) = run(args) {
        eprintln!("Error: {err}");
        std::process::exit(1);
    }
}

fn run(args: Args) -> Result<(), Box<dyn std::error::Error>> {
    let zpl_bytes = std::fs::read(&args.input)?;
    let mut parser = ZplParser::new();
    let mut labels = parser.parse(&zpl_bytes)?;

    if labels.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "input did not produce any printable labels",
        )
        .into());
    }

    if labels.len() > 1 {
        eprintln!(
            "Warning: parsed {} labels; rendering label {}",
            labels.len(),
            args.label
        );
    }

    if args.label >= labels.len() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!(
                "label index {} is out of bounds (parsed {} labels)",
                args.label,
                labels.len()
            ),
        )
        .into());
    }

    let dpmm = calculate_dpmm(args.dpi);
    let options = DrawerOptions {
        label_width_mm: pixels_to_mm(args.width, dpmm),
        label_height_mm: pixels_to_mm(args.height, dpmm),
        dpmm,
    };
    let drawer = Drawer::with_options(options);

    let label = labels.remove(args.label);
    let file = File::create(&args.output)?;
    let mut writer = BufWriter::new(file);
    drawer.draw_label_as_png(&label, &mut writer)?;
    writer.flush()?;

    println!(
        "Successfully converted {} to {}",
        args.input.display(),
        args.output.display()
    );

    Ok(())
}

fn calculate_dpmm(dpi: u32) -> u32 {
    let dpmm = (dpi as f64 / 25.4).round() as u32;
    if dpmm == 0 { 1 } else { dpmm }
}

fn pixels_to_mm(pixels: u32, dpmm: u32) -> f64 {
    if dpmm == 0 {
        0.0
    } else {
        pixels as f64 / dpmm as f64
    }
}
