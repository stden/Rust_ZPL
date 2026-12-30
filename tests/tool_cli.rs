//! Exercise the tools in private directories so their relative paths cannot
//! overwrite checked-in labels, references, or reports.
use assert_fs::{TempDir, prelude::*};
use image::{Rgba, RgbaImage};
use std::fs;
use std::process::Command;

const COMPARE: &str = env!("CARGO_BIN_EXE_compare_png");
const LABELARY: &str = env!("CARGO_BIN_EXE_compare_with_labelary");
const REGRESSION: &str = env!("CARGO_BIN_EXE_visual_regression_test");
const DIMENSIONS: &str = env!("CARGO_BIN_EXE_debug_label_dims");
const DEBUG: &str = env!("CARGO_BIN_EXE_debug_simple");

fn run(dir: &TempDir, exe: &str, args: &[&str], code: i32) -> (String, String) {
    let output = Command::new(exe)
        .current_dir(dir.path())
        .args(args)
        .output()
        .unwrap();
    let stdout = String::from_utf8(output.stdout).unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert_eq!(
        output.status.code(),
        Some(code),
        "{exe} {args:?}\n{stdout}\n{stderr}"
    );
    (stdout, stderr)
}

#[test]
fn test_compare_png_status_thresholds_and_reports() {
    let dir = TempDir::new().unwrap();
    let mut image = RgbaImage::new(20, 20);
    image.save(dir.child("a.png")).unwrap();
    for (count, status) in [
        (0, "EXCELLENT"),
        (4, "GOOD"),
        (20, "ACCEPTABLE"),
        (60, "NEEDS IMPROVEMENT"),
    ] {
        for pixel in image.pixels_mut().take(count) {
            *pixel = Rgba([255; 4]);
        }
        image.save(dir.child("b.png")).unwrap();
        let (stdout, stderr) = run(&dir, COMPARE, &["a.png", "b.png"], 0);
        assert!(stderr.is_empty(), "{stderr}");
        assert!(stdout.contains(status), "{stdout}");

        let out = dir.child("comparison_output");
        let text = fs::read_to_string(out.child("comparison_report.txt")).unwrap();
        let json: serde_json::Value =
            serde_json::from_slice(&fs::read(out.child("comparison_report.json")).unwrap())
                .unwrap();
        assert_eq!(json["different_pixels"], count);
        assert_eq!(json["diff_percentage"], count as f64 / 4.0);
        assert_eq!(
            image::image_dimensions(out.child("comparison_diff.png")).unwrap(),
            image.dimensions()
        );
        if count == 0 {
            assert!(text.contains("No significant differences"));
        } else {
            assert!(text.contains("Expected improvement: 100.0%"));
            assert!(json["regions"][0]["recommended_offset"].is_array());
        }
    }
}

#[test]
fn test_compare_png_rejects_bad_inputs() {
    let dir = TempDir::new().unwrap();
    RgbaImage::new(1, 2).save(dir.child("a.png")).unwrap();
    RgbaImage::new(2, 1).save(dir.child("b.png")).unwrap();
    for (args, message) in [
        (&[][..], "Usage:"),
        (&["missing.png", "b.png"], "Failed to load missing.png"),
        (&["a.png", "missing.png"], "Failed to load missing.png"),
        (&["a.png", "b.png"], "different dimensions: 1x2 vs 2x1"),
        (
            &["a.png", "b.png", "a.png/out"],
            "Failed to create output directory",
        ),
    ] {
        let (_, stderr) = run(&dir, COMPARE, args, 1);
        assert!(stderr.contains(message), "{stderr}");
    }
}

#[test]
fn test_compare_png_warns_when_reports_cannot_be_written() {
    let dir = TempDir::new().unwrap();
    RgbaImage::new(10, 15).save(dir.child("a.png")).unwrap();
    for path in [
        "comparison_report.txt",
        "comparison_report.json",
        "comparison_diff.png",
    ] {
        dir.child("out").child(path).create_dir_all().unwrap();
    }
    let (_, stderr) = run(&dir, COMPARE, &["a.png", "a.png", "out"], 0);
    for message in [
        "Failed to write text report",
        "Failed to write JSON report",
        "Failed to save diff image",
    ] {
        assert!(stderr.contains(message), "{stderr}");
    }
}

#[test]
fn test_debug_tools_handle_no_labels() {
    let dir = TempDir::new().unwrap();
    dir.child("zpl/test.zpl").touch().unwrap();
    for tool in [DIMENSIONS, DEBUG] {
        let (stdout, _) = run(&dir, tool, &[], 0);
        assert!(stdout.contains("No labels found"));
    }
    assert!(!dir.child("debug_label6.png").exists());
}

#[test]
fn test_debug_tools_inspect_fields_and_render_seventh_label() {
    let dir = TempDir::new().unwrap();
    let font = include_bytes!("../resources/HelveticaBoldCondensedCustom.ttf");
    let zpl = format!(
        "^XA^PW400^LL600^A@N,24,0,R:2.FNT^FD12^FS^XZ{}~DUR:1,{},{}^XA^FO5,5^FDVisible^FS^XZ",
        "^XA^XZ".repeat(5),
        font.len(),
        hex::encode(font)
    );
    dir.child("zpl/test.zpl").write_str(&zpl).unwrap();
    let (stdout, _) = run(&dir, DIMENSIONS, &[], 0);
    for expected in [
        "Print Width: Some(400)",
        "Label Length: Some(600)",
        "Number of elements: 1",
        "Element 0: Text",
    ] {
        assert!(stdout.contains(expected), "{stdout}");
    }
    let (stdout, _) = run(&dir, DEBUG, &[], 0);
    for expected in [
        "Parsed 7 labels",
        "decoded: KN",
        "Glyph IDs for R:1.FNT:",
        "Font R:1.FNT len=",
    ] {
        assert!(stdout.contains(expected), "{stdout}");
    }
    let image = image::open(dir.child("debug_label6.png"))
        .unwrap()
        .to_luma8();
    assert_eq!(image.dimensions(), (812, 1218));
    assert!(image.pixels().any(|pixel| pixel[0] == 0));
}

fn blank_reference(dir: &TempDir, path: &str) {
    image::GrayImage::from_pixel(812, 1218, image::Luma([255]))
        .save(dir.child(path))
        .unwrap();
}

#[test]
fn test_visual_regression_passes_and_skips_missing_references() {
    let dir = TempDir::new().unwrap();
    dir.child("zpl/blank.zpl").write_str("^XA^XZ").unwrap();
    dir.child("zpl/skip.zpl").write_str("^XA^XZ").unwrap();
    blank_reference(&dir, "zpl/blank_labelary.png");
    let (stdout, _) = run(&dir, REGRESSION, &[], 0);
    assert!(stdout.contains("PASS 100.00% - blank.zpl"), "{stdout}");
    assert!(stdout.contains("SKIP   - skip.zpl"));
    assert!(stdout.contains("Average Match: 100.00%"));
    let image = image::open(dir.child("comparison/regression/blank.png")).unwrap();
    assert_eq!(image.color(), image::ColorType::L8);
}

#[test]
fn test_visual_regression_fails_on_mismatch_and_reports_file_errors() {
    let dir = TempDir::new().unwrap();
    for name in ["wrong_size", "corrupt", "blocked", "empty"] {
        dir.child(format!("zpl/{name}.zpl"))
            .write_str(if name == "empty" { "" } else { "^XA^XZ" })
            .unwrap();
        dir.child(format!("zpl/{name}_labelary.png"))
            .touch()
            .unwrap();
    }
    RgbaImage::new(1, 1)
        .save(dir.child("zpl/wrong_size_labelary.png"))
        .unwrap();
    dir.child("comparison/regression/blocked.png")
        .create_dir_all()
        .unwrap();
    let (stdout, _) = run(&dir, REGRESSION, &[], 1);
    for expected in [
        "4 test(s) failed!",
        "0.00% - wrong_size.zpl",
        "Failed to load golden",
        "Failed to save rendered",
        "No labels parsed",
    ] {
        assert!(stdout.contains(expected), "{stdout}");
    }
    let diff = image::open(dir.child("comparison/regression/diff/wrong_size.png"))
        .unwrap()
        .to_rgba8();
    assert_eq!(diff.dimensions(), (812, 1218));
    assert!(diff.pixels().all(|pixel| *pixel == Rgba([255, 0, 0, 255])));
}

#[test]
fn test_labelary_reports_results_for_all_reference_locations() {
    let dir = TempDir::new().unwrap();
    for name in ["exact", "tiny", "corrupt", "missing", "blocked", "empty"] {
        dir.child(format!("zpl/{name}.zpl"))
            .write_str(if name == "empty" { "" } else { "^XA^XZ" })
            .unwrap();
    }
    blank_reference(&dir, "zpl/exact_labelary.png");
    dir.child("comparison/labelary/corrupt_labelary.png")
        .touch()
        .unwrap();
    RgbaImage::new(1, 1)
        .save(dir.child("comparison/labelary/tiny.png"))
        .unwrap();
    dir.child("comparison/ours/blocked.png")
        .create_dir_all()
        .unwrap();
    dir.child("comparison/diff/exact_diff.png")
        .create_dir_all()
        .unwrap();
    let (stdout, stderr) = run(&dir, LABELARY, &[], 0);
    for expected in [
        "Successful: 3",
        "Failed:    3",
        "No labels parsed",
        "Failed to save rendered",
        "Failed to load labelary",
        "100.00% - exact.zpl",
        "0.00% - tiny.zpl",
        "Average match: 50.00%",
    ] {
        assert!(stdout.contains(expected), "{stdout}");
    }
    assert!(stderr.contains("Failed to save diff image"));
    assert!(dir.child("comparison/ours/missing.png").is_file());
    assert!(dir.child("comparison/diff/tiny_diff.png").is_file());
}
