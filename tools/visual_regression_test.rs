use image::{Rgba, RgbaImage};
use rust_zpl::{
    drawers::{Drawer, DrawerOptions, images::encode_monochrome},
    parser::Parser as ZplParser,
};
use std::collections::HashMap;
use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};

/// Visual regression test tool - compares rendered ZPL with golden images
/// Usage: cargo run --bin visual_regression_test
const GOLDEN_DIRS: &[&str] = &["zpl", "comparison/labelary"];
const ZPL_DIR: &str = "zpl";
const OUTPUT_DIR: &str = "comparison/regression";
const DIFF_DIR: &str = "comparison/regression/diff";

// Threshold for considering pixels different (0-255)
const PIXEL_DIFF_THRESHOLD: u8 = 10;

// Minimum match percentage to pass
const PASS_THRESHOLD: f64 = 95.0;

#[derive(Debug)]
struct TestResult {
    zpl_file: String,
    golden_file: Option<PathBuf>,
    match_percent: Option<f64>,
    error: Option<String>,
    passed: bool,
}

fn main() {
    println!("🧪 Visual Regression Test Suite");
    println!("================================\n");

    // Create output directories
    fs::create_dir_all(OUTPUT_DIR).expect("Failed to create output dir");
    fs::create_dir_all(DIFF_DIR).expect("Failed to create diff dir");

    // Build golden image index
    let golden_index = build_golden_index(GOLDEN_DIRS);
    println!("📁 Found {} golden images\n", golden_index.len());

    // Find all ZPL files
    let zpl_files = find_zpl_files();
    println!("📄 Found {} ZPL test files\n", zpl_files.len());

    // Run tests
    let mut results = Vec::new();
    let mut passed = 0;
    let mut failed = 0;
    let mut skipped = 0;

    for zpl_path in &zpl_files {
        let result = test_zpl_file(zpl_path, &golden_index);

        match result.passed {
            true => {
                passed += 1;
                print!("✅");
            }
            false => {
                if result.golden_file.is_none() {
                    skipped += 1;
                    print!("⊘ ");
                } else {
                    failed += 1;
                    print!("❌");
                }
            }
        }

        results.push(result);
    }

    println!("\n\n📊 Test Results Summary");
    println!("=======================");
    println!("Total:   {}", results.len());
    println!("Passed:  {} ✅", passed);
    println!("Failed:  {} ❌", failed);
    println!("Skipped: {} ⊘  (no golden image)", skipped);
    println!();

    // Detailed results
    let mut matched_sum = 0.0;
    let mut matched_count = 0;

    println!("📋 Detailed Results:");
    println!("-------------------");
    for result in &results {
        if let Some(match_pct) = result.match_percent {
            matched_sum += match_pct;
            matched_count += 1;
            let status = if result.passed {
                "✅ PASS"
            } else {
                "❌ FAIL"
            };
            println!("{} {:6.2}% - {}", status, match_pct, result.zpl_file);
        } else if result.golden_file.is_none() {
            println!("⊘  SKIP   - {} (no golden)", result.zpl_file);
        } else if let Some(err) = &result.error {
            println!("❌ ERROR  - {} ({})", result.zpl_file, err);
        }
    }

    if matched_count > 0 {
        let avg_match = matched_sum / matched_count as f64;
        println!("\n📈 Average Match: {:.2}%", avg_match);
    }

    println!("\n💾 Output files:");
    println!("  Rendered:   {}/", OUTPUT_DIR);
    println!("  Diff:       {}/", DIFF_DIR);

    // Exit with error code if tests failed
    if failed > 0 {
        println!("\n❌ {} test(s) failed!", failed);
        std::process::exit(1);
    } else {
        println!("\n✅ All tests passed!");
    }
}

fn build_golden_index(golden_dirs: &[&str]) -> HashMap<String, PathBuf> {
    let mut index = HashMap::new();

    for dir in golden_dirs {
        let dir_path = Path::new(dir);
        if !dir_path.exists() {
            continue;
        }

        if let Ok(entries) = fs::read_dir(dir_path) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().and_then(|s| s.to_str()) == Some("png")
                    && let Some(stem) = path.file_stem().and_then(|s| s.to_str())
                {
                    // Other PNGs in zpl/ are generated output, not reference images.
                    let is_labelary = stem.ends_with("_labelary");
                    if dir_path.file_name().and_then(|name| name.to_str()) == Some("zpl")
                        && !is_labelary
                    {
                        continue;
                    }
                    let key = stem.strip_suffix("_labelary").unwrap_or(stem).to_string();

                    // Prefer _labelary versions over non-labelary versions
                    // Also prefer zpl directory over comparison/labelary directory
                    let should_insert = !index.contains_key(&key) || is_labelary;

                    if should_insert {
                        index.insert(key, path);
                    }
                }
            }
        }
    }

    index
}

fn find_zpl_files() -> Vec<PathBuf> {
    let mut files = Vec::new();
    let zpl_path = Path::new(ZPL_DIR);

    if let Ok(entries) = fs::read_dir(zpl_path) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) == Some("zpl") {
                files.push(path);
            }
        }
    }

    files.sort();
    files
}

fn test_zpl_file(zpl_path: &Path, golden_index: &HashMap<String, PathBuf>) -> TestResult {
    let stem = zpl_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("unknown");

    let zpl_file = zpl_path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("unknown")
        .to_string();

    // Check if golden image exists
    let golden_file = golden_index.get(stem).cloned();
    if golden_file.is_none() {
        return TestResult {
            zpl_file,
            golden_file: None,
            match_percent: None,
            error: None,
            passed: false,
        };
    }

    // Render ZPL
    let rendered = match render_zpl(zpl_path) {
        Ok(img) => img,
        Err(e) => {
            return TestResult {
                zpl_file,
                golden_file,
                match_percent: None,
                error: Some(e.to_string()),
                passed: false,
            };
        }
    };

    // Save rendered image as grayscale PNG (matching Labelary format)
    let output_path = Path::new(OUTPUT_DIR).join(format!("{}.png", stem));
    if let Err(e) = fs::File::create(&output_path)
        .and_then(|mut file| encode_monochrome(&mut file, &rendered).map_err(std::io::Error::other))
    {
        return TestResult {
            zpl_file,
            golden_file,
            match_percent: None,
            error: Some(format!("Failed to save rendered: {}", e)),
            passed: false,
        };
    }

    let golden_path = golden_file.as_ref().unwrap();
    let (match_percent, diff_img) = match compare_saved_images(&output_path, golden_path) {
        Ok(comparison) => comparison,
        Err(error) => {
            return TestResult {
                zpl_file,
                golden_file,
                match_percent: None,
                error: Some(error),
                passed: false,
            };
        }
    };

    // Save diff image
    let diff_path = Path::new(DIFF_DIR).join(format!("{}.png", stem));
    let _ = diff_img.save(&diff_path);

    let passed = match_percent >= PASS_THRESHOLD;

    TestResult {
        zpl_file,
        golden_file,
        match_percent: Some(match_percent),
        error: None,
        passed,
    }
}

// Compare the saved grayscale output so a corrupt file also fails the test.
fn compare_saved_images(rendered: &Path, golden: &Path) -> Result<(f64, RgbaImage), String> {
    let rendered = image::open(rendered).map_err(|e| format!("Failed to reload rendered: {e}"))?;
    let golden = image::open(golden).map_err(|e| format!("Failed to load golden: {e}"))?;
    Ok(compare_images(&rendered.into_rgba8(), &golden.into_rgba8()))
}

fn render_zpl(zpl_path: &Path) -> Result<RgbaImage, Box<dyn std::error::Error>> {
    let zpl_bytes = fs::read(zpl_path)?;
    let mut parser = ZplParser::new();
    let mut labels = parser.parse(&zpl_bytes)?;

    if labels.is_empty() {
        return Err("No labels parsed".into());
    }

    // Use first label
    let label = labels.remove(0);

    // Standard label size matching Labelary (4x6 inches at 203 DPI = 812x1218 pixels)
    // 812 pixels / 8 dpmm = 101.5 mm width
    // 1218 pixels / 8 dpmm = 152.25 mm height
    let dpmm = 8; // 203 DPI ≈ 8 dots per mm
    let options = DrawerOptions {
        label_width_mm: 101.5,   // 812 pixels / 8 dpmm
        label_height_mm: 152.25, // 1218 pixels / 8 dpmm
        dpmm,
    };

    let drawer = Drawer::with_options(options);

    // Render to memory (use Cursor for Seek trait)
    let mut buffer = Cursor::new(Vec::new());
    drawer.draw_label_as_png(&label, &mut buffer)?;

    // Load image from buffer
    let img = image::load_from_memory(buffer.get_ref())?.to_rgba8();
    Ok(img)
}

fn compare_images(img1: &RgbaImage, img2: &RgbaImage) -> (f64, RgbaImage) {
    let (w1, h1) = img1.dimensions();
    let (w2, h2) = img2.dimensions();

    // If dimensions don't match exactly, return 0% match
    if w1 != w2 || h1 != h2 {
        let mut diff = RgbaImage::new(w1.max(w2), h1.max(h2));
        for y in 0..diff.height() {
            for x in 0..diff.width() {
                diff.put_pixel(x, y, Rgba([255, 0, 0, 255])); // Red for size mismatch
            }
        }
        return (0.0, diff);
    }

    let total_pixels = (w1 as u64) * (h1 as u64);
    let mut different_pixels = 0u64;
    let mut diff = RgbaImage::new(w1, h1);

    for y in 0..h1 {
        for x in 0..w1 {
            let p1 = img1.get_pixel(x, y);
            let p2 = img2.get_pixel(x, y);

            let diff_r = (p1[0] as i16 - p2[0] as i16).unsigned_abs() as u8;
            let diff_g = (p1[1] as i16 - p2[1] as i16).unsigned_abs() as u8;
            let diff_b = (p1[2] as i16 - p2[2] as i16).unsigned_abs() as u8;

            let max_channel_diff = diff_r.max(diff_g).max(diff_b);

            if max_channel_diff > PIXEL_DIFF_THRESHOLD {
                different_pixels = different_pixels.saturating_add(1);
                // Red for differing pixels
                diff.put_pixel(x, y, Rgba([255, 0, 0, 255]));
            } else {
                // Copy grayscale value for matching pixels
                let gray = (p1[0] as u16 + p1[1] as u16 + p1[2] as u16) / 3;
                diff.put_pixel(x, y, Rgba([gray as u8, gray as u8, gray as u8, 255]));
            }
        }
    }

    let match_percent = 100.0 * (1.0 - (different_pixels as f64 / total_pixels as f64));
    (match_percent, diff)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rejects_unreadable_saved_render_before_loading_reference() {
        let directory = assert_fs::TempDir::new().unwrap();
        let rendered = directory.path().join("rendered.png");
        fs::write(&rendered, b"incomplete png").unwrap();
        let err =
            compare_saved_images(&rendered, &directory.path().join("golden.png")).unwrap_err();
        assert!(err.starts_with("Failed to reload rendered:"), "{err}");
    }

    #[test]
    fn test_comparison_marks_only_pixels_above_the_channel_threshold() {
        let image = RgbaImage::from_pixel(2, 1, Rgba([30, 60, 90, 255]));
        let mut golden = image.clone();
        golden.get_pixel_mut(0, 0)[1] += PIXEL_DIFF_THRESHOLD;
        golden.get_pixel_mut(1, 0)[2] -= PIXEL_DIFF_THRESHOLD + 1;
        let (score, diff) = compare_images(&image, &golden);
        assert_eq!(score, 50.0);
        assert_eq!(diff[(0, 0)], Rgba([60, 60, 60, 255]));
        assert_eq!(diff[(1, 0)], Rgba([255, 0, 0, 255]));
    }

    #[test]
    fn golden_index_uses_references_instead_of_generated_images() {
        let directory = assert_fs::TempDir::new().unwrap();
        let zpl = directory.path().join("zpl");
        let labelary = directory.path().join("comparison/labelary");
        fs::create_dir_all(&zpl).unwrap();
        fs::create_dir_all(&labelary).unwrap();
        fs::write(zpl.join("example.png"), b"generated output").unwrap();
        fs::write(labelary.join("example.png"), b"Labelary reference").unwrap();
        fs::write(zpl.join("preferred_labelary.png"), b"preferred reference").unwrap();
        fs::write(labelary.join("preferred.png"), b"fallback reference").unwrap();

        let index = build_golden_index(&[zpl.to_str().unwrap(), labelary.to_str().unwrap()]);

        assert_eq!(index["example"], labelary.join("example.png"));
        assert_eq!(index["preferred"], zpl.join("preferred_labelary.png"));
    }
}
