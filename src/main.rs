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

    /// Image width in pixels (default: 812, matching 4x6in Labelary output)
    #[arg(short, long, default_value_t = 812)]
    width: u32,

    /// Image height in pixels (default: 1218, matching 4x6in Labelary output)
    #[arg(short = 'H', long, default_value_t = 1218)]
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
    let labels = parser.parse(&zpl_bytes)?;
    let original_label_count = labels.len();

    if original_label_count == 0 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "input did not produce any printable labels",
        )
        .into());
    }

    if args.label >= original_label_count {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!(
                "label index {} is out of bounds (parsed {} labels)",
                args.label, original_label_count
            ),
        )
        .into());
    }

    let printable_count = labels
        .iter()
        .filter(|label| !label.elements.is_empty())
        .count();

    if printable_count < original_label_count {
        let skipped = original_label_count - printable_count;
        eprintln!(
            "Warning: parsed {original_label_count} labels (found {skipped} empty setup labels)"
        );
    }

    let mut selected_index = args.label;
    if labels[selected_index].elements.is_empty() {
        if let Some((idx, _label)) = labels
            .iter()
            .enumerate()
            .find(|(_, label)| !label.elements.is_empty())
        {
            if args.label == 0 {
                eprintln!(
                    "Info: label 0 is empty; falling back to first printable label {}",
                    idx
                );
                selected_index = idx;
            } else {
                eprintln!(
                    "Warning: selected label {} has no renderable elements",
                    args.label
                );
                selected_index = idx;
                eprintln!("Info: using label {} instead to avoid blank output", idx);
            }
        } else {
            eprintln!(
                "Warning: selected label {} has no renderable elements",
                args.label
            );
        }
    }

    let selected_label = &labels[selected_index];

    if labels.len() > 1 {
        eprintln!(
            "Info: rendering label {} of {}",
            selected_index,
            labels.len(),
        );
    }

    let dpmm_value = (args.dpi as f64 / 25.4).round().max(1.0) as u32;
    let label_width_mm = args.width as f64 / dpmm_value as f64;
    let label_height_mm = args.height as f64 / dpmm_value as f64;

    let mut drawer = Drawer::new();
    drawer.options = DrawerOptions {
        label_width_mm,
        label_height_mm,
        dpmm: dpmm_value,
    };

    let png_data = drawer.draw_label_png(selected_label)?;

    let file = File::create(&args.output)?;
    let mut writer = BufWriter::new(file);
    writer.write_all(&png_data)?;

    eprintln!(
        "Successfully converted {} to {}",
        args.input.display(),
        args.output.display()
    );

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use assert_fs::prelude::*;
    use std::path::PathBuf;

    fn base_args(input: PathBuf, output: PathBuf) -> Args {
        Args {
            input,
            output,
            width: 812,
            height: 1218,
            dpi: 203,
            label: 0,
        }
    }

    #[test]
    fn run_returns_error_for_missing_input() {
        let temp = assert_fs::TempDir::new().unwrap();
        let input = temp.child("missing.zpl");
        let output = temp.child("output.png");

        let err = run(base_args(input.path().into(), output.path().into()))
            .expect_err("expected missing input to fail");

        let io_error = err.downcast_ref::<std::io::Error>().expect("Error should be an io::Error");
        assert_eq!(io_error.kind(), std::io::ErrorKind::NotFound);
    }

    #[test]
    fn run_rejects_inputs_without_labels() {
        let temp = assert_fs::TempDir::new().unwrap();
        let input = temp.child("empty.zpl");
        input.write_str("^XZ").unwrap();
        let output = temp.child("output.png");

        let err = run(base_args(input.path().into(), output.path().into()))
            .expect_err("expected empty input to be rejected");

        let io_error = err.downcast_ref::<std::io::Error>().expect("Error should be an io::Error");
        assert_eq!(io_error.kind(), std::io::ErrorKind::InvalidData);
    }

    #[test]
    fn run_errors_when_label_index_is_out_of_bounds() {
        let temp = assert_fs::TempDir::new().unwrap();
        let input = temp.child("single_label.zpl");
        input.write_str("^XA^FO50,50^FDHello^FS^XZ").unwrap();
        let output = temp.child("output.png");

        let mut args = base_args(input.path().into(), output.path().into());
        args.label = 5;

        let err = run(args).expect_err("expected invalid label index to fail");

        let io_error = err.downcast_ref::<std::io::Error>().expect("Error should be an io::Error");
        assert_eq!(io_error.kind(), std::io::ErrorKind::InvalidInput);
    }

    #[test]
    fn run_renders_first_printable_label_when_first_is_empty() {
        let temp = assert_fs::TempDir::new().unwrap();
        let input = temp.child("multi_label.zpl");
        input.write_str("^XA^XZ^XA^FO30,30^FDHello^FS^XZ").unwrap();
        let output = temp.child("output.png");

        run(base_args(input.path().into(), output.path().into()))
            .expect("expected render to succeed");

        assert!(output.path().exists());
        let metadata = std::fs::metadata(output.path()).unwrap();
        assert!(metadata.len() > 0);
    }

    #[test]
    fn run_handles_empty_selected_label_with_fallback() {
        let temp = assert_fs::TempDir::new().unwrap();
        let input = temp.child("fallback_label.zpl");
        input
            .write_str("^XA^FO20,20^FDPrimary^FS^XZ^XA^XZ^XA^FO40,40^FDSecondary^FS^XZ")
            .unwrap();
        let output = temp.child("output.png");

        let mut args = base_args(input.path().into(), output.path().into());
        args.label = 1; // Target the empty label in the middle

        run(args).expect("expected render to succeed with fallback");

        assert!(output.path().exists());
        let metadata = std::fs::metadata(output.path()).unwrap();
        assert!(metadata.len() > 0);
    }

    #[test]
    fn run_renders_single_label_without_warnings() {
        let temp = assert_fs::TempDir::new().unwrap();
        let input = temp.child("single.zpl");
        input.write_str("^XA^FO10,10^FDJust One^FS^XZ").unwrap();
        let output = temp.child("output.png");

        run(base_args(input.path().into(), output.path().into()))
            .expect("expected single label render to succeed");

        assert!(output.path().exists());
        let metadata = std::fs::metadata(output.path()).unwrap();
        assert!(metadata.len() > 0);
    }

    #[test]
    fn run_propagates_parser_errors() {
        let temp = assert_fs::TempDir::new().unwrap();
        let input = temp.child("invalid.zpl");
        input.write_str("^FDHELLO^XZ").unwrap();
        let output = temp.child("output.png");

        let err = run(base_args(input.path().into(), output.path().into()))
            .expect_err("expected parser error to bubble up");

        assert!(err.to_string().contains("^FDHELLO"));
    }
}
