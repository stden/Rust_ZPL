use ab_glyph::{FontVec, PxScale};
use clap::Parser;
use image::{ImageBuffer, Rgba, RgbaImage};
use imageproc::drawing::{draw_filled_rect_mut, draw_text_mut};
use imageproc::rect::Rect;
use std::fs;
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
}

#[derive(Debug, Clone)]
enum ZplCommand {
    FieldOrigin {
        x: i32,
        y: i32,
    },
    FieldData {
        text: String,
    },
    GraphicBox {
        width: u32,
        height: u32,
        thickness: u32,
    },
    FieldSeparator,
}

fn parse_zpl(content: &str) -> Vec<ZplCommand> {
    let mut commands = Vec::new();

    for line in content.lines() {
        let line = line.trim();

        // Field Origin: ^FO x,y
        if let Some(coords) = line.strip_prefix("^FO") {
            let parts: Vec<&str> = coords.split(',').collect();
            if parts.len() >= 2
                && let (Ok(x), Ok(y)) = (parts[0].parse::<i32>(), parts[1].parse::<i32>())
            {
                commands.push(ZplCommand::FieldOrigin { x, y });
            }
        }
        // Field Data: ^FD text
        else if let Some(text) = line.strip_prefix("^FD") {
            let text = text.to_string();
            commands.push(ZplCommand::FieldData { text });
        }
        // Graphic Box: ^GB width,height,thickness
        else if let Some(params) = line.strip_prefix("^GB") {
            let parts: Vec<&str> = params.split(',').collect();
            if parts.len() >= 2 {
                let width = parts[0].parse::<u32>().unwrap_or(100);
                let height = parts[1].parse::<u32>().unwrap_or(100);
                let thickness = if parts.len() >= 3 {
                    parts[2].parse::<u32>().unwrap_or(1)
                } else {
                    1
                };
                commands.push(ZplCommand::GraphicBox {
                    width,
                    height,
                    thickness,
                });
            }
        }
        // Field Separator: ^FS
        else if line.starts_with("^FS") {
            commands.push(ZplCommand::FieldSeparator);
        }
    }

    commands
}

fn render_to_png(commands: &[ZplCommand], width: u32, height: u32) -> RgbaImage {
    // Create a white background image
    let mut img: RgbaImage =
        ImageBuffer::from_pixel(width, height, Rgba([255u8, 255u8, 255u8, 255u8]));

    // Load font
    let font_data = include_bytes!("../resources/DejaVuSans.ttf");
    let font = FontVec::try_from_vec(font_data.to_vec()).expect("Failed to load font");

    let mut current_x = 0;
    let mut current_y = 0;
    let black = Rgba([0u8, 0u8, 0u8, 255u8]);

    for command in commands {
        match command {
            ZplCommand::FieldOrigin { x, y } => {
                current_x = *x;
                current_y = *y;
            }
            ZplCommand::FieldData { text } => {
                let scale = PxScale::from(24.0);
                draw_text_mut(&mut img, black, current_x, current_y, scale, &font, text);
            }
            ZplCommand::GraphicBox {
                width: w,
                height: h,
                thickness,
            } => {
                // Draw a filled rectangle for the box
                if *thickness > 0 && current_x >= 0 && current_y >= 0 {
                    let rect = Rect::at(current_x, current_y).of_size(*w, *h);
                    draw_filled_rect_mut(&mut img, rect, black);
                }
            }
            ZplCommand::FieldSeparator => {
                // Field separator just marks the end of a field
            }
        }
    }

    img
}

fn main() {
    let args = Args::parse();

    // Read the ZPL file
    let zpl_content = fs::read_to_string(&args.input).expect("Failed to read input file");

    // Parse ZPL commands
    let commands = parse_zpl(&zpl_content);

    // Render to PNG
    let img = render_to_png(&commands, args.width, args.height);

    // Save the PNG
    img.save(&args.output).expect("Failed to save output PNG");

    println!(
        "Successfully converted {} to {}",
        args.input.display(),
        args.output.display()
    );
}
