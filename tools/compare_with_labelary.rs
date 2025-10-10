//! Tool to compare our ZPL renderer with Labelary's output.
//!
//! This tool:
//! 1. Finds all .zpl files in examples/
//! 2. Renders them with our implementation
//! 3. Fetches reference images from Labelary API
//! 4. Compares pixel-by-pixel
//! 5. Generates diff images
//! 6. Reports differences

use image::{ImageBuffer, Rgba, RgbaImage};
use rust_zpl::{
    drawers::{Drawer, DrawerOptions},
    parser::Parser,
};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

struct ComparisonResult {
    zpl_file: String,
    different_pixels: u64,
    max_diff: u8,
    match_percentage: f64,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("🔍 ZPL Renderer Comparison Tool");
    println!("================================\n");

    // Create output directories
    fs::create_dir_all("comparison/labelary")?;
    fs::create_dir_all("comparison/ours")?;
    fs::create_dir_all("comparison/diff")?;

    // Find all ZPL files in data/zpl/
    let zpl_files = find_zpl_files("data/zpl")?;
    println!("Found {} ZPL files\n", zpl_files.len());

    let mut results = Vec::new();
    let mut parser = Parser::new();

    // Labelary settings: 8 dpmm (203 DPI), 4×6 inch labels = 812×1218 pixels
    let drawer_options = DrawerOptions {
        label_width_mm: 101.5,   // 812 / 8
        label_height_mm: 152.25, // 1218 / 8
        dpmm: 8,
    };

    for zpl_path in &zpl_files {
        let name = zpl_path.file_stem().unwrap().to_string_lossy().to_string();
        println!("📄 Processing: {name}");

        // Read ZPL
        let zpl_content = fs::read(zpl_path)?;

        // Parse with our implementation
        let labels = match parser.parse(&zpl_content) {
            Ok(labels) => labels,
            Err(e) => {
                println!("  ❌ Parse error: {e}");
                continue;
            }
        };

        if labels.is_empty() {
            println!("  ⚠️  No labels parsed");
            continue;
        }

        // Render with our implementation
        let drawer = Drawer::with_options(drawer_options);
        let our_img = match drawer.draw_label(&labels[0]) {
            Ok(img) => img,
            Err(e) => {
                println!("  ❌ Render error: {e}");
                continue;
            }
        };

        // Save our output
        let our_path = format!("comparison/ours/{name}.png");
        our_img.save(&our_path)?;

        // Use cached Labelary image or fetch if not exists
        let labelary_path = format!("comparison/labelary/{name}.png");
        if !Path::new(&labelary_path).exists() {
            if let Err(e) = fetch_labelary_png(&zpl_content, &labelary_path) {
                println!("  ⚠️  Labelary fetch failed: {e}");
                continue;
            }
        } else {
            println!("  📦 Using cached Labelary image");
        }

        // Load Labelary image
        let labelary_img = match image::open(&labelary_path) {
            Ok(img) => img.to_rgba8(),
            Err(e) => {
                println!("  ❌ Failed to load Labelary image: {e}");
                continue;
            }
        };

        // Compare
        let result = compare_images(&our_img, &labelary_img, &name)?;

        if result.match_percentage >= 99.9 {
            println!("  ✅ PERFECT MATCH ({:.2}%)", result.match_percentage);
        } else if result.match_percentage >= 95.0 {
            println!(
                "  ⚠️  Good match ({:.2}%), max diff: {}",
                result.match_percentage, result.max_diff
            );
        } else {
            println!(
                "  ❌ MISMATCH ({:.2}%), {} different pixels, max diff: {}",
                result.match_percentage, result.different_pixels, result.max_diff
            );
        }

        results.push(result);
        println!();
    }

    // Summary
    println!("\n📊 Summary");
    println!("==========");
    let perfect_matches = results
        .iter()
        .filter(|r| r.match_percentage >= 99.9)
        .count();
    let good_matches = results
        .iter()
        .filter(|r| r.match_percentage >= 95.0 && r.match_percentage < 99.9)
        .count();
    let mismatches = results.iter().filter(|r| r.match_percentage < 95.0).count();

    println!("✅ Perfect matches: {}/{}", perfect_matches, results.len());
    println!("⚠️  Good matches:    {}/{}", good_matches, results.len());
    println!("❌ Mismatches:      {}/{}", mismatches, results.len());

    if !results.is_empty() {
        let avg_match: f64 =
            results.iter().map(|r| r.match_percentage).sum::<f64>() / results.len() as f64;
        println!("\nAverage match: {avg_match:.2}%");
    }

    // List mismatches
    if mismatches > 0 {
        println!("\n🔍 Files with significant differences:");
        for result in results.iter().filter(|r| r.match_percentage < 95.0) {
            println!(
                "  - {} ({:.2}%, {} different pixels)",
                result.zpl_file, result.match_percentage, result.different_pixels
            );
        }
    }

    Ok(())
}

fn find_zpl_files<P: AsRef<Path>>(dir: P) -> Result<Vec<PathBuf>, Box<dyn std::error::Error>> {
    let mut zpl_files = Vec::new();

    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();

        if path.is_file() && path.extension().and_then(|s| s.to_str()) == Some("zpl") {
            zpl_files.push(path);
        }
    }

    zpl_files.sort();
    Ok(zpl_files)
}

fn fetch_labelary_png(zpl: &[u8], output_path: &str) -> Result<(), Box<dyn std::error::Error>> {
    // Use curl to fetch from Labelary API
    // API: http://api.labelary.com/v1/printers/{dpmm}dpmm/labels/{width}x{height}/{index}/{zpl}

    let zpl_str = String::from_utf8_lossy(zpl);

    // Try to fetch using curl
    let output = Command::new("curl")
        .arg("-X")
        .arg("POST")
        .arg("http://api.labelary.com/v1/printers/8dpmm/labels/4x6/0/")
        .arg("--data-binary")
        .arg(zpl_str.as_ref())
        .arg("-o")
        .arg(output_path)
        .arg("-s")
        .output()?;

    if !output.status.success() {
        return Err(format!("curl failed: {:?}", String::from_utf8_lossy(&output.stderr)).into());
    }

    Ok(())
}

fn compare_images(
    our_img: &RgbaImage,
    labelary_img: &RgbaImage,
    name: &str,
) -> Result<ComparisonResult, Box<dyn std::error::Error>> {
    let (width, height) = our_img.dimensions();
    let (lw, lh) = labelary_img.dimensions();

    if width != lw || height != lh {
        return Ok(ComparisonResult {
            zpl_file: name.to_string(),
            different_pixels: u64::MAX,
            max_diff: 255,
            match_percentage: 0.0,
        });
    }

    let total_pixels = (width as u64) * (height as u64);
    let mut different_pixels = 0u64;
    let mut max_diff = 0u8;

    // Create diff image (red = different pixels)
    let mut diff_img: RgbaImage = ImageBuffer::new(width, height);

    for y in 0..height {
        for x in 0..width {
            let our_pixel = our_img.get_pixel(x, y);
            let lab_pixel = labelary_img.get_pixel(x, y);

            // Calculate difference
            let diff_r = (our_pixel[0] as i16 - lab_pixel[0] as i16).unsigned_abs() as u8;
            let diff_g = (our_pixel[1] as i16 - lab_pixel[1] as i16).unsigned_abs() as u8;
            let diff_b = (our_pixel[2] as i16 - lab_pixel[2] as i16).unsigned_abs() as u8;

            let max_channel_diff = diff_r.max(diff_g).max(diff_b);
            max_diff = max_diff.max(max_channel_diff);

            if max_channel_diff > 10 {
                // Threshold for "different"
                different_pixels = different_pixels.saturating_add(1);
                // Mark as red in diff image
                diff_img.put_pixel(x, y, Rgba([255, 0, 0, 255]));
            } else {
                // Copy from our image (grayscale)
                let gray = (our_pixel[0] as u16 + our_pixel[1] as u16 + our_pixel[2] as u16) / 3;
                diff_img.put_pixel(x, y, Rgba([gray as u8, gray as u8, gray as u8, 255]));
            }
        }
    }

    // Save diff image
    let diff_path = format!("comparison/diff/{name}_diff.png");
    diff_img.save(&diff_path)?;

    let match_percentage = 100.0 * (1.0 - (different_pixels as f64 / total_pixels as f64));

    // Check for overflow conditions
    if different_pixels == u64::MAX || match_percentage < 0.0 {
        eprintln!("⚠️  WARNING: Possible integer overflow detected in {name}!");
        eprintln!("    Different pixels: {different_pixels}");
        eprintln!("    Total pixels: {total_pixels}");
        eprintln!("    Match percentage: {match_percentage:.2}%");
    }

    Ok(ComparisonResult {
        zpl_file: name.to_string(),
        different_pixels,
        max_diff,
        match_percentage,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgba;

    #[test]
    fn test_compare_identical_images() {
        let img = RgbaImage::from_pixel(100, 100, Rgba([255, 255, 255, 255]));
        let result = compare_images(&img, &img, "test").unwrap();

        assert_eq!(result.different_pixels, 0);
        assert_eq!(result.max_diff, 0);
        assert_eq!(result.match_percentage, 100.0);
    }

    #[test]
    fn test_compare_completely_different_images() {
        let img1 = RgbaImage::from_pixel(100, 100, Rgba([0, 0, 0, 255]));
        let img2 = RgbaImage::from_pixel(100, 100, Rgba([255, 255, 255, 255]));
        let result = compare_images(&img1, &img2, "test").unwrap();

        assert_eq!(result.different_pixels, 10000); // 100 * 100
        assert_eq!(result.max_diff, 255);
        assert_eq!(result.match_percentage, 0.0);
    }

    #[test]
    fn test_compare_large_images_no_overflow() {
        // Create large images with many differences
        // 8000 x 8000 = 64,000,000 pixels (well within u64::MAX)
        let img1 = RgbaImage::from_pixel(8000, 8000, Rgba([0, 0, 0, 255]));
        let img2 = RgbaImage::from_pixel(8000, 8000, Rgba([255, 255, 255, 255]));
        let result = compare_images(&img1, &img2, "test").unwrap();

        // All pixels are different
        assert_eq!(result.different_pixels, 64_000_000);
        assert_eq!(result.max_diff, 255);
        assert_eq!(result.match_percentage, 0.0);

        // Verify no overflow occurred
        assert!(result.different_pixels < u64::MAX);
        assert!(result.match_percentage >= 0.0);
        assert!(result.match_percentage <= 100.0);
    }

    #[test]
    fn test_compare_different_sizes() {
        let img1 = RgbaImage::from_pixel(100, 100, Rgba([255, 255, 255, 255]));
        let img2 = RgbaImage::from_pixel(50, 50, Rgba([255, 255, 255, 255]));
        let result = compare_images(&img1, &img2, "test").unwrap();

        // Different sizes should return 0% match
        assert_eq!(result.different_pixels, u64::MAX);
        assert_eq!(result.max_diff, 255);
        assert_eq!(result.match_percentage, 0.0);
    }

    #[test]
    fn test_compare_with_threshold() {
        // Create images with small differences (within threshold of 10)
        let img1 = RgbaImage::from_pixel(10, 10, Rgba([100, 100, 100, 255]));
        let mut img2 = RgbaImage::from_pixel(10, 10, Rgba([100, 100, 100, 255]));

        // Make one pixel slightly different (diff = 5, within threshold)
        img2.put_pixel(0, 0, Rgba([105, 105, 105, 255]));

        let result = compare_images(&img1, &img2, "test").unwrap();

        // Should be considered identical (within threshold)
        assert_eq!(result.different_pixels, 0);
        assert_eq!(result.match_percentage, 100.0);

        // Make one pixel significantly different (diff = 20, exceeds threshold)
        img2.put_pixel(1, 1, Rgba([120, 120, 120, 255]));

        let result = compare_images(&img1, &img2, "test").unwrap();

        // Should count as 1 different pixel
        assert_eq!(result.different_pixels, 1);
        assert_eq!(result.max_diff, 20);
    }
}
