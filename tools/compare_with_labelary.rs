use image::{Rgba, RgbaImage};
use rust_zpl::{
    drawers::{Drawer, DrawerOptions},
    parser::Parser as ZplParser,
};
use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};

/// Tool to compare rendered ZPL with Labelary reference images
/// Usage: cargo run --bin compare_with_labelary
const ZPL_DIR: &str = "zpl";
const OUTPUT_DIR: &str = "comparison/ours";
const LABELARY_DIR: &str = "comparison/labelary";
const DIFF_DIR: &str = "comparison/diff";

// Threshold for considering pixels different (0-255)
const PIXEL_DIFF_THRESHOLD: u8 = 10;

#[derive(Debug)]
struct ComparisonResult {
    zpl_file: String,
    match_percent: Option<f64>,
    error: Option<String>,
}

fn main() {
    println!("🔍 ZPL to Labelary Comparison Tool");
    println!("==================================\n");

    // Create output directories
    fs::create_dir_all(OUTPUT_DIR).expect("Failed to create output dir");
    fs::create_dir_all(LABELARY_DIR).expect("Failed to create labelary dir");
    fs::create_dir_all(DIFF_DIR).expect("Failed to create diff dir");

    // Find all ZPL files
    let zpl_files = find_zpl_files();
    println!("📄 Found {} ZPL files to compare\n", zpl_files.len());

    // Process each ZPL file
    let mut results = Vec::new();
    let mut successful = 0;
    let mut failed = 0;

    for zpl_path in &zpl_files {
        let result = compare_zpl_file(zpl_path);

        if result.error.is_none() {
            successful += 1;
            print!("✅");
        } else {
            failed += 1;
            print!("❌");
        }

        results.push(result);
    }

    println!("\n\n📊 Comparison Results Summary");
    println!("===========================");
    println!("Total:     {}", results.len());
    println!("Successful: {}", successful);
    println!("Failed:    {}", failed);
    println!();

    // Calculate statistics
    let mut total_match = 0.0;
    let mut match_count = 0;
    let mut perfect_matches = 0;
    let mut good_matches = 0; // >= 95% match

    println!("📋 Detailed Results:");
    println!("-------------------");
    for result in &results {
        if let Some(match_pct) = result.match_percent {
            total_match += match_pct;
            match_count += 1;

            if match_pct > 99.9 {
                perfect_matches += 1;
            }
            if match_pct >= 95.0 {
                good_matches += 1;
            }

            println!("{:6.2}% - {}", match_pct, result.zpl_file);
        } else if let Some(err) = &result.error {
            println!("ERROR  - {} ({})", result.zpl_file, err);
        }
    }

    if match_count > 0 {
        let avg_match = total_match / match_count as f64;
        println!("\n📈 Statistics:");
        println!("  Average match: {:.2}%", avg_match);
        println!("  Perfect matches (>99.9%): {}", perfect_matches);
        println!("  Good matches (≥95%): {}", good_matches);
        println!("  Total processed: {}", match_count);
    }

    println!("\n💾 Files generated:");
    println!("  Our renderings: {}/", OUTPUT_DIR);
    println!("  Diff images: {}/", DIFF_DIR);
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

fn compare_zpl_file(zpl_path: &Path) -> ComparisonResult {
    let zpl_file = zpl_path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("unknown")
        .to_string();

    // Extract stem for naming
    let stem = zpl_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("unknown");

    // Render ZPL to our PNG
    let our_render = match render_zpl(zpl_path) {
        Ok(img) => img,
        Err(e) => {
            return ComparisonResult {
                zpl_file,
                match_percent: None,
                error: Some(e.to_string()),
            };
        }
    };

    // Save our rendered image
    let our_path = Path::new(OUTPUT_DIR).join(format!("{}.png", stem));
    if let Err(e) = our_render.save(&our_path) {
        return ComparisonResult {
            zpl_file,
            match_percent: None,
            error: Some(format!("Failed to save rendered: {}", e)),
        };
    }

    // Find corresponding Labelary PNG (could be in zpl dir with _labelary suffix or in comparison/labelary)
    let labelary_path = find_labelary_path(stem);

    if let Some(labelary_path) = labelary_path {
        // Load Labelary image
        let labelary_img = match image::open(&labelary_path) {
            Ok(img) => img.to_rgba8(),
            Err(e) => {
                return ComparisonResult {
                    zpl_file,
                    match_percent: None,
                    error: Some(format!("Failed to load labelary: {}", e)),
                };
            }
        };

        // Compare images
        let (match_percent, diff_img) = compare_images(&our_render, &labelary_img);

        // Save diff image
        let diff_path = Path::new(DIFF_DIR).join(format!("{}_diff.png", stem));
        if let Err(e) = diff_img.save(&diff_path) {
            eprintln!("Warning: Failed to save diff image: {}", e);
        }

        ComparisonResult {
            zpl_file,
            match_percent: Some(match_percent),
            error: None,
        }
    } else {
        // No labelary file to compare with, just note that rendering was successful
        ComparisonResult {
            zpl_file,
            match_percent: None, // No comparison possible
            error: None,
        }
    }
}

fn find_labelary_path(stem: &str) -> Option<PathBuf> {
    // First check zpl directory for _labelary.png files
    let zpl_labelary_path = Path::new(ZPL_DIR).join(format!("{}_labelary.png", stem));
    if zpl_labelary_path.exists() {
        return Some(zpl_labelary_path);
    }

    // Then check comparison/labelary directory
    let comp_labelary_path = Path::new(LABELARY_DIR).join(format!("{}.png", stem));
    if comp_labelary_path.exists() {
        return Some(comp_labelary_path);
    }

    // Try just the stem name in comparison/labelary
    let comp_stem_path = Path::new(LABELARY_DIR).join(format!("{}_labelary.png", stem));
    if comp_stem_path.exists() {
        return Some(comp_stem_path);
    }

    // Try alternative naming pattern in zpl directory
    let alt_path = Path::new(ZPL_DIR).join(format!("{}_labelary.png", stem));
    if alt_path.exists() {
        return Some(alt_path);
    }

    None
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

    // If dimensions don't match, pad smaller image or create comparison area
    let max_w = w1.max(w2);
    let max_h = h1.max(h2);

    // Create images of the same size by padding with transparent pixels
    let padded_img1 = pad_image(img1, max_w, max_h);
    let padded_img2 = pad_image(img2, max_w, max_h);

    let total_pixels = (max_w as u64) * (max_h as u64);
    let mut different_pixels = 0u64;
    let mut diff = RgbaImage::new(max_w, max_h);

    for y in 0..max_h {
        for x in 0..max_w {
            let p1 = padded_img1.get_pixel(x, y);
            let p2 = padded_img2.get_pixel(x, y);

            // Calculate difference between pixels (simple RGB distance)
            let diff_r = (p1[0] as i16 - p2[0] as i16).unsigned_abs() as u8;
            let diff_g = (p1[1] as i16 - p2[1] as i16).unsigned_abs() as u8;
            let diff_b = (p1[2] as i16 - p2[2] as i16).unsigned_abs() as u8;

            let max_channel_diff = diff_r.max(diff_g).max(diff_b);

            if max_channel_diff > PIXEL_DIFF_THRESHOLD {
                different_pixels = different_pixels.saturating_add(1);
                // Red for differing pixels
                diff.put_pixel(x, y, Rgba([255, 0, 0, 255]));
            } else {
                // Gray for matching pixels (use grayscale for visualization)
                let gray = (p1[0] as u16 + p1[1] as u16 + p1[2] as u16) / 3;
                diff.put_pixel(x, y, Rgba([gray as u8, gray as u8, gray as u8, 255]));
            }
        }
    }

    // Calculate match percentage
    let match_percent = if total_pixels == 0 {
        100.0
    } else {
        100.0 * (1.0 - (different_pixels as f64 / total_pixels as f64))
    };

    if !match_percent.is_finite() {
        eprintln!(
            "Warning: match_percent is not finite ({}). This might be due to an overflow.",
            match_percent
        );
        return (0.0, diff);
    }

    (match_percent, diff)
}

fn pad_image(img: &RgbaImage, target_width: u32, target_height: u32) -> RgbaImage {
    if img.width() == target_width && img.height() == target_height {
        return img.clone();
    }

    let mut padded = RgbaImage::new(target_width, target_height);

    // Copy original image to top-left corner
    for y in 0..img.height().min(target_height) {
        for x in 0..img.width().min(target_width) {
            let pixel = img.get_pixel(x, y);
            padded.put_pixel(x, y, *pixel);
        }
    }

    padded
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::RgbaImage;

    #[test]
    fn test_compare_large_images_no_overflow() {
        let img1 = RgbaImage::new(4000, 4000);
        let img2 = RgbaImage::new(4000, 4000);

        let (match_percent, _) = compare_images(&img1, &img2);
        assert!(match_percent.is_finite());
        assert_eq!(match_percent, 100.0);
    }

    #[test]
    fn test_compare_zero_sized_images() {
        let img1 = RgbaImage::new(0, 0);
        let img2 = RgbaImage::new(0, 0);

        let (match_percent, _) = compare_images(&img1, &img2);
        assert_eq!(match_percent, 100.0);
    }
}
