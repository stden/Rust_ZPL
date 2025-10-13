//! CLI tool for comparing PNG images and generating reports.
//!
//! Usage:
//!   cargo run --bin compare_png -- <image1.png> <image2.png> [output_dir]

mod png_compare;

use png_compare::*;
use std::env;
use std::fs;
use std::path::Path;
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 3 {
        eprintln!("Usage: {} <image1.png> <image2.png> [output_dir]", args[0]);
        eprintln!();
        eprintln!("Examples:");
        eprintln!("  {} our.png labelary.png", args[0]);
        eprintln!("  {} our.png labelary.png ./comparison_output", args[0]);
        process::exit(1);
    }

    let img1_path = Path::new(&args[1]);
    let img2_path = Path::new(&args[2]);
    let output_dir = if args.len() > 3 {
        Path::new(&args[3])
    } else {
        Path::new("./comparison_output")
    };

    println!("🔍 Comparing PNG images...");
    println!("   Image 1: {}", img1_path.display());
    println!("   Image 2: {}", img2_path.display());
    println!();

    // Create output directory
    if !output_dir.exists()
        && let Err(e) = fs::create_dir_all(output_dir)
    {
        eprintln!("❌ Failed to create output directory: {}", e);
        process::exit(1);
    }

    // Compare images
    let result = match compare_images(img1_path, img2_path) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("❌ Comparison failed: {}", e);
            process::exit(1);
        }
    };

    // Print summary
    println!("📊 COMPARISON SUMMARY");
    println!("   Image size: {}x{} pixels", result.width, result.height);
    println!("   Total pixels: {}", result.total_pixels);
    println!(
        "   Different pixels: {} ({:.2}%)",
        result.different_pixels, result.diff_percentage
    );
    println!("   RMSE: {:.2}", result.rmse);
    println!("   Regions with issues: {}", result.regions_with_issues);
    println!();

    // Determine status
    let status = if result.diff_percentage < 1.0 {
        "✅ EXCELLENT"
    } else if result.diff_percentage < 5.0 {
        "✅ GOOD"
    } else if result.diff_percentage < 15.0 {
        "⚠️  ACCEPTABLE"
    } else {
        "❌ NEEDS IMPROVEMENT"
    };

    println!(
        "   Status: {} ({:.1}% match)",
        status,
        100.0 - result.diff_percentage
    );
    println!();

    // Generate text report
    let text_report = generate_text_report(&result);
    let text_path = output_dir.join("comparison_report.txt");
    if let Err(e) = fs::write(&text_path, &text_report) {
        eprintln!("⚠️  Warning: Failed to write text report: {}", e);
    } else {
        println!("📄 Text report saved: {}", text_path.display());
    }

    // Generate JSON report
    match generate_json_report(&result) {
        Ok(json) => {
            let json_path = output_dir.join("comparison_report.json");
            if let Err(e) = fs::write(&json_path, &json) {
                eprintln!("⚠️  Warning: Failed to write JSON report: {}", e);
            } else {
                println!("📄 JSON report saved: {}", json_path.display());
            }
        }
        Err(e) => {
            eprintln!("⚠️  Warning: Failed to generate JSON: {}", e);
        }
    }

    // Load images for diff
    let img1 = match image::open(img1_path) {
        Ok(img) => img.to_rgba8(),
        Err(e) => {
            eprintln!("⚠️  Warning: Failed to load image for diff: {}", e);
            return;
        }
    };

    let img2 = match image::open(img2_path) {
        Ok(img) => img.to_rgba8(),
        Err(e) => {
            eprintln!("⚠️  Warning: Failed to load image for diff: {}", e);
            return;
        }
    };

    // Generate diff image
    let diff_img = create_diff_image(&img1, &img2, &result.regions);
    let diff_path = output_dir.join("comparison_diff.png");
    if let Err(e) = diff_img.save(&diff_path) {
        eprintln!("⚠️  Warning: Failed to save diff image: {}", e);
    } else {
        println!("🖼️  Diff image saved: {}", diff_path.display());
    }

    println!();
    println!("✅ Comparison complete!");
    println!();
    println!("Output files:");
    println!("  • {}", output_dir.join("comparison_report.txt").display());
    println!(
        "  • {}",
        output_dir.join("comparison_report.json").display()
    );
    println!("  • {}", output_dir.join("comparison_diff.png").display());
}
