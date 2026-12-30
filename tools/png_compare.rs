//! PNG comparison utility for analyzing differences between rendered labels.
//!
//! This tool compares two PNG images pixel-by-pixel and generates detailed
//! reports about differences, including region detection and recommendations.

use image::{Rgba, RgbaImage};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::path::Path;

/// Represents a rectangular region in the image
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Region {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
    pub diff_pixels: usize,
    pub total_pixels: usize,
    pub diff_percentage: f64,
    pub rmse: f64,
    pub region_type: RegionType,
    pub recommended_offset: Option<(i32, i32)>,
    pub improvement_percentage: Option<f64>,
}

/// Types of regions detected in the image
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum RegionType {
    Text,
    Barcode,
    HorizontalLine,
    VerticalLine,
    GraphicBox,
    Unknown,
}

impl std::fmt::Display for RegionType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RegionType::Text => write!(f, "TEXT"),
            RegionType::Barcode => write!(f, "BARCODE"),
            RegionType::HorizontalLine => write!(f, "HORIZONTAL_LINE"),
            RegionType::VerticalLine => write!(f, "VERTICAL_LINE"),
            RegionType::GraphicBox => write!(f, "GRAPHIC_BOX"),
            RegionType::Unknown => write!(f, "UNKNOWN"),
        }
    }
}

/// Overall comparison result
#[derive(Debug, Serialize, Deserialize)]
pub struct ComparisonResult {
    pub width: u32,
    pub height: u32,
    pub total_pixels: usize,
    pub different_pixels: usize,
    pub diff_percentage: f64,
    pub rmse: f64,
    pub regions: Vec<Region>,
    pub regions_with_issues: usize,
}

/// Calculate RMSE (Root Mean Square Error) between two images
pub fn calculate_rmse(img1: &RgbaImage, img2: &RgbaImage) -> f64 {
    if img1.dimensions() != img2.dimensions() {
        panic!("Images must have the same dimensions");
    }

    let mut sum_squared_diff: f64 = 0.0;
    let total_pixels = (img1.width() * img1.height()) as f64;

    for (p1, p2) in img1.pixels().zip(img2.pixels()) {
        // Calculate difference for each channel (RGB)
        for i in 0..3 {
            let diff = (p1[i] as f64 - p2[i] as f64).abs();
            sum_squared_diff += diff * diff;
        }
    }

    (sum_squared_diff / (total_pixels * 3.0)).sqrt()
}

/// Calculate RMSE for a specific region
pub fn calculate_region_rmse(
    img1: &RgbaImage,
    img2: &RgbaImage,
    x: u32,
    y: u32,
    width: u32,
    height: u32,
) -> f64 {
    let mut sum_squared_diff: f64 = 0.0;
    let total_pixels = (width * height) as f64;

    for dy in 0..height {
        for dx in 0..width {
            let px = x + dx;
            let py = y + dy;

            if px < img1.width() && py < img1.height() {
                let p1 = img1.get_pixel(px, py);
                let p2 = img2.get_pixel(px, py);

                for i in 0..3 {
                    let diff = (p1[i] as f64 - p2[i] as f64).abs();
                    sum_squared_diff += diff * diff;
                }
            }
        }
    }

    (sum_squared_diff / (total_pixels * 3.0)).sqrt()
}

/// Count different pixels between two images
pub fn count_different_pixels(img1: &RgbaImage, img2: &RgbaImage) -> usize {
    img1.pixels()
        .zip(img2.pixels())
        .filter(|(p1, p2)| {
            // Consider pixels different if any RGB channel differs by more than 5
            (p1[0] as i32 - p2[0] as i32).abs() > 5
                || (p1[1] as i32 - p2[1] as i32).abs() > 5
                || (p1[2] as i32 - p2[2] as i32).abs() > 5
        })
        .count()
}

/// Detect regions with differences
pub fn detect_regions(img1: &RgbaImage, img2: &RgbaImage, threshold: f64) -> Vec<Region> {
    let width = img1.width();
    let height = img1.height();

    // Grid-based region detection (divide into 10x15 grid for performance)
    let grid_width = 10;
    let grid_height = 15;
    let cell_width = width / grid_width;
    let cell_height = height / grid_height;

    let mut regions = Vec::new();

    for gy in 0..grid_height {
        for gx in 0..grid_width {
            let x = gx * cell_width;
            let y = gy * cell_height;
            let w = if gx == grid_width - 1 {
                width - x
            } else {
                cell_width
            };
            let h = if gy == grid_height - 1 {
                height - y
            } else {
                cell_height
            };

            let rmse = calculate_region_rmse(img1, img2, x, y, w, h);
            let mut diff_count = 0;

            // Count different pixels in this region
            for dy in 0..h {
                for dx in 0..w {
                    let px = x + dx;
                    let py = y + dy;
                    if px < width && py < height {
                        let p1 = img1.get_pixel(px, py);
                        let p2 = img2.get_pixel(px, py);
                        if (p1[0] as i32 - p2[0] as i32).abs() > 5
                            || (p1[1] as i32 - p2[1] as i32).abs() > 5
                            || (p1[2] as i32 - p2[2] as i32).abs() > 5
                        {
                            diff_count += 1;
                        }
                    }
                }
            }

            let total_pixels = (w * h) as usize;
            let diff_percentage = (diff_count as f64 / total_pixels as f64) * 100.0;

            // Only include regions with significant differences
            if diff_percentage > threshold {
                let region_type = classify_region(img1, x, y, w, h);
                let recommended_offset =
                    calculate_best_offset(img1, img2, x, y, w, h, diff_percentage);
                let improvement_percentage = recommended_offset.as_ref().and_then(|(dx, dy)| {
                    calculate_improvement_with_offset(img1, img2, x, y, w, h, *dx, *dy)
                });

                regions.push(Region {
                    x,
                    y,
                    width: w,
                    height: h,
                    diff_pixels: diff_count,
                    total_pixels,
                    diff_percentage,
                    rmse,
                    region_type,
                    recommended_offset,
                    improvement_percentage,
                });
            }
        }
    }

    // Sort by difference percentage (descending)
    regions.sort_by(|a, b| {
        b.diff_percentage
            .partial_cmp(&a.diff_percentage)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    regions
}

/// Classify the type of region based on pixel patterns
fn classify_region(img: &RgbaImage, x: u32, y: u32, width: u32, height: u32) -> RegionType {
    // Aspect ratio analysis
    let aspect_ratio = width as f64 / height as f64;

    // Horizontal line: very wide and short
    if height < 10 && width > 100 {
        return RegionType::HorizontalLine;
    }

    // Vertical line: very tall and narrow
    if width < 10 && height > 100 {
        return RegionType::VerticalLine;
    }

    // Barcode: wide region with vertical patterns
    if width > 100 && aspect_ratio > 2.0 {
        let has_vertical_patterns = detect_vertical_patterns(img, x, y, width, height);
        if has_vertical_patterns {
            return RegionType::Barcode;
        }
    }

    // Text: medium size with mixed patterns
    if width > 20 && width < 300 && height > 10 && height < 100 {
        return RegionType::Text;
    }

    RegionType::Unknown
}

/// Detect vertical patterns typical of barcodes
fn detect_vertical_patterns(img: &RgbaImage, x: u32, y: u32, width: u32, height: u32) -> bool {
    // Sample vertical lines across the region
    let samples = 10;
    let mut transitions = 0;

    for i in 0..samples {
        let sx = x + (width * i) / samples;
        if sx >= img.width() {
            continue;
        }

        let mut prev_is_black = false;
        for dy in 0..height {
            let py = y + dy;
            if py >= img.height() {
                break;
            }

            let pixel = img.get_pixel(sx, py);
            let is_black = pixel[0] < 128;

            if dy > 0 && is_black != prev_is_black {
                transitions += 1;
            }
            prev_is_black = is_black;
        }
    }

    // Barcodes have many vertical transitions
    transitions > 20
}

/// Calculate the best offset to minimize differences
fn calculate_best_offset(
    img1: &RgbaImage,
    img2: &RgbaImage,
    x: u32,
    y: u32,
    width: u32,
    height: u32,
    _base_diff: f64,
) -> Option<(i32, i32)> {
    let mut best_offset = None;
    let mut best_improvement = 0.0;

    // Try offsets in a small range (reduced for performance)
    for dy in -5..=5 {
        for dx in -5..=5 {
            if dx == 0 && dy == 0 {
                continue;
            }

            let improvement =
                calculate_improvement_with_offset(img1, img2, x, y, width, height, dx, dy);
            if let Some(imp) = improvement
                && imp > best_improvement
                && imp > 1.0
            {
                // Only consider if improvement > 1%
                best_improvement = imp;
                best_offset = Some((dx, dy));
            }
        }
    }

    best_offset
}

/// Calculate improvement percentage if region is shifted by offset
#[allow(clippy::too_many_arguments)]
fn calculate_improvement_with_offset(
    img1: &RgbaImage,
    img2: &RgbaImage,
    x: u32,
    y: u32,
    width: u32,
    height: u32,
    dx: i32,
    dy: i32,
) -> Option<f64> {
    let mut base_diff = 0;
    let mut shifted_diff = 0;
    let mut valid_pixels = 0;

    for py in 0..height {
        for px in 0..width {
            let x1 = x + px;
            let y1 = y + py;

            // Shifted position in img2
            let x2 = (x1 as i32 + dx) as u32;
            let y2 = (y1 as i32 + dy) as u32;

            if x1 < img1.width() && y1 < img1.height() && x2 < img2.width() && y2 < img2.height() {
                let p1 = img1.get_pixel(x1, y1);
                let p2_base = img2.get_pixel(x1, y1);
                let p2_shifted = img2.get_pixel(x2, y2);

                // Base difference
                if (p1[0] as i32 - p2_base[0] as i32).abs() > 5
                    || (p1[1] as i32 - p2_base[1] as i32).abs() > 5
                    || (p1[2] as i32 - p2_base[2] as i32).abs() > 5
                {
                    base_diff += 1;
                }

                // Shifted difference
                if (p1[0] as i32 - p2_shifted[0] as i32).abs() > 5
                    || (p1[1] as i32 - p2_shifted[1] as i32).abs() > 5
                    || (p1[2] as i32 - p2_shifted[2] as i32).abs() > 5
                {
                    shifted_diff += 1;
                }

                valid_pixels += 1;
            }
        }
    }

    if valid_pixels == 0 || base_diff == 0 {
        return None;
    }

    let base_pct = (base_diff as f64 / valid_pixels as f64) * 100.0;
    let shifted_pct = (shifted_diff as f64 / valid_pixels as f64) * 100.0;
    let improvement = ((base_pct - shifted_pct) / base_pct) * 100.0;

    Some(improvement)
}

/// Generate metrics and a visual diff from the same decoded PNGs.
pub fn compare_images(path1: &Path, path2: &Path) -> Result<(ComparisonResult, RgbaImage), String> {
    // Load images
    let img1 = image::open(path1)
        .map_err(|e| format!("Failed to load {}: {}", path1.display(), e))?
        .to_rgba8();

    let img2 = image::open(path2)
        .map_err(|e| format!("Failed to load {}: {}", path2.display(), e))?
        .to_rgba8();

    if img1.dimensions() != img2.dimensions() {
        return Err(format!(
            "Images have different dimensions: {}x{} vs {}x{}",
            img1.width(),
            img1.height(),
            img2.width(),
            img2.height()
        ));
    }

    let width = img1.width();
    let height = img1.height();
    let total_pixels = (width * height) as usize;

    // Calculate metrics
    let different_pixels = count_different_pixels(&img1, &img2);
    let diff_percentage = (different_pixels as f64 / total_pixels as f64) * 100.0;
    let rmse = calculate_rmse(&img1, &img2);

    // Detect regions with differences
    let regions = detect_regions(&img1, &img2, 5.0); // 5% threshold
    let regions_with_issues = regions.len();

    let diff = create_diff_image(&img1, &img2, &regions);
    let result = ComparisonResult {
        width,
        height,
        total_pixels,
        different_pixels,
        diff_percentage,
        rmse,
        regions,
        regions_with_issues,
    };
    Ok((result, diff))
}

/// Generate a text report from comparison results
pub fn generate_text_report(result: &ComparisonResult) -> String {
    let mut report = String::new();

    report.push_str(
        "================================================================================\n",
    );
    report.push_str("PNG COMPARISON REPORT\n");
    report.push_str(
        "================================================================================\n\n",
    );

    report.push_str(&format!(
        "Image size: {}x{} pixels\n",
        result.width, result.height
    ));
    report.push_str(&format!("Total pixels: {}\n", result.total_pixels));
    report.push_str(&format!(
        "Different pixels: {} ({:.2}%)\n",
        result.different_pixels, result.diff_percentage
    ));
    report.push_str(&format!("RMSE: {:.2}\n", result.rmse));
    report.push_str(&format!(
        "Regions with issues: {}\n\n",
        result.regions_with_issues
    ));

    if result.regions.is_empty() {
        report.push_str("✅ No significant differences detected!\n");
        return report;
    }

    report.push_str(
        "================================================================================\n",
    );
    report.push_str(&format!(
        "TOP {} REGIONS WITH DIFFERENCES\n",
        result.regions.len().min(20)
    ));
    report.push_str(
        "================================================================================\n\n",
    );

    for (i, region) in result.regions.iter().take(20).enumerate() {
        report.push_str(&format!("Region #{} - {}\n", i + 1, region.region_type));
        report.push_str(&format!(
            "  Coordinates: x={}, y={}, w={}, h={}\n",
            region.x, region.y, region.width, region.height
        ));
        report.push_str(&format!(
            "  Differences: {:.2}% ({}/{} pixels)\n",
            region.diff_percentage, region.diff_pixels, region.total_pixels
        ));
        report.push_str(&format!("  RMSE: {:.2}\n", region.rmse));

        if let Some((dx, dy)) = region.recommended_offset {
            report.push_str(&format!(
                "  ⚠️  RECOMMENDATION: Shift by dx={}, dy={}\n",
                dx, dy
            ));
            if let Some(improvement) = region.improvement_percentage {
                report.push_str(&format!(
                    "      Expected improvement: {:.1}%\n",
                    improvement
                ));
            }
        }

        report.push('\n');
    }

    report.push_str(
        "================================================================================\n",
    );
    report.push_str("SUMMARY BY REGION TYPE\n");
    report.push_str(
        "================================================================================\n\n",
    );

    // Group by region type
    let mut by_type: HashMap<RegionType, Vec<&Region>> = HashMap::new();
    for region in &result.regions {
        by_type.entry(region.region_type).or_default().push(region);
    }

    for (region_type, regions) in by_type.iter() {
        report.push_str(&format!("{} ({} regions):\n", region_type, regions.len()));
        for region in regions.iter().take(5) {
            report.push_str(&format!(
                "  • Region at y={}: {:.1}% differences",
                region.y, region.diff_percentage
            ));
            if let Some((dx, dy)) = region.recommended_offset {
                report.push_str(&format!(" → shift ({}, {})", dx, dy));
            }
            report.push('\n');
        }
        if regions.len() > 5 {
            report.push_str(&format!("  ... and {} more\n", regions.len() - 5));
        }
        report.push('\n');
    }

    report
}

/// Write the comparison report as formatted JSON.
pub fn write_json_report(path: &Path, result: &ComparisonResult) -> io::Result<()> {
    let mut writer = BufWriter::new(File::create(path)?);
    serde_json::to_writer_pretty(&mut writer, result)?;
    writer.flush()
}

/// Create a visual diff image highlighting differences
pub fn create_diff_image(img1: &RgbaImage, img2: &RgbaImage, regions: &[Region]) -> RgbaImage {
    let mut diff = img1.clone();

    // Highlight different pixels in red
    for (x, y, pixel) in diff.enumerate_pixels_mut() {
        let p1 = img1.get_pixel(x, y);
        let p2 = img2.get_pixel(x, y);

        if (p1[0] as i32 - p2[0] as i32).abs() > 5
            || (p1[1] as i32 - p2[1] as i32).abs() > 5
            || (p1[2] as i32 - p2[2] as i32).abs() > 5
        {
            // Make different pixels red
            *pixel = Rgba([255, 0, 0, 255]);
        }
    }

    // Draw region boundaries
    for region in regions {
        draw_region_box(&mut diff, region);
    }

    diff
}

/// Draw a colored box around a region
fn draw_region_box(img: &mut RgbaImage, region: &Region) {
    let color = match region.region_type {
        RegionType::Barcode => Rgba([255, 165, 0, 255]), // Orange
        RegionType::Text => Rgba([255, 255, 0, 255]),    // Yellow
        RegionType::HorizontalLine => Rgba([0, 255, 0, 255]), // Green
        RegionType::VerticalLine => Rgba([0, 255, 0, 255]),
        RegionType::GraphicBox => Rgba([0, 255, 255, 255]), // Cyan
        RegionType::Unknown => Rgba([128, 128, 128, 255]),  // Gray
    };

    // Draw border
    let thickness = 2;
    for t in 0..thickness {
        // Top and bottom edges
        for x in region.x..region.x + region.width {
            if x < img.width() {
                if region.y + t < img.height() {
                    img.put_pixel(x, region.y + t, color);
                }
                if region.y + region.height > t && region.y + region.height - t - 1 < img.height() {
                    img.put_pixel(x, region.y + region.height - t - 1, color);
                }
            }
        }

        // Left and right edges
        for y in region.y..region.y + region.height {
            if y < img.height() {
                if region.x + t < img.width() {
                    img.put_pixel(region.x + t, y, color);
                }
                if region.x + region.width > t && region.x + region.width - t - 1 < img.width() {
                    img.put_pixel(region.x + region.width - t - 1, y, color);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use assert_fs::{TempDir, prelude::*};

    const BLACK: Rgba<u8> = Rgba([0, 0, 0, 255]);
    const WHITE: Rgba<u8> = Rgba([255; 4]);

    #[test]
    fn test_calculate_rmse_identical() {
        let img = RgbaImage::new(100, 100);
        let rmse = calculate_rmse(&img, &img);
        assert_eq!(rmse, 0.0);
    }

    #[test]
    #[should_panic(expected = "Images must have the same dimensions")]
    fn test_calculate_rmse_rejects_mismatched_dimensions() {
        calculate_rmse(&RgbaImage::new(1, 2), &RgbaImage::new(2, 1));
    }

    #[test]
    fn test_count_different_pixels() {
        let original = RgbaImage::from_pixel(4, 1, BLACK);
        let mut changed = original.clone();
        changed.put_pixel(0, 0, Rgba([5, 5, 5, 0]));
        for channel in 0..3 {
            changed.get_pixel_mut(channel + 1, 0)[channel as usize] = 6;
        }

        assert_eq!(count_different_pixels(&original, &changed), 3);
        let diff = create_diff_image(&original, &changed, &[]);
        assert_eq!(diff[(0, 0)], BLACK);
        for x in 1..4 {
            assert_eq!(diff[(x, 0)], Rgba([255, 0, 0, 255]));
        }
    }

    #[test]
    fn test_classify_region_by_size_and_transitions() {
        use RegionType::*;
        let blank = RgbaImage::from_pixel(120, 120, WHITE);
        for (width, height, expected) in [
            (101, 9, HorizontalLine),
            (9, 101, VerticalLine),
            (120, 20, Text),
            (20, 20, Unknown),
        ] {
            assert_eq!(classify_region(&blank, 0, 0, width, height), expected);
        }

        let stripes = RgbaImage::from_fn(120, 20, |_, y| if y % 2 == 0 { BLACK } else { WHITE });
        assert_eq!(classify_region(&stripes, 0, 0, 120, 20), Barcode);
        // Samples extending beyond the image must stop at its edge.
        assert!(!detect_vertical_patterns(&stripes, 119, 18, 120, 20));
    }

    #[test]
    fn test_region_names_and_two_pixel_borders() {
        use RegionType::*;
        let original = RgbaImage::from_pixel(60, 90, WHITE);
        let mut changed = original.clone();
        changed.put_pixel(2, 2, BLACK);
        let mut region = detect_regions(&original, &changed, 0.0).pop().unwrap();

        for (kind, name, rgb) in [
            (Text, "TEXT", [255, 255, 0]),
            (Barcode, "BARCODE", [255, 165, 0]),
            (HorizontalLine, "HORIZONTAL_LINE", [0, 255, 0]),
            (VerticalLine, "VERTICAL_LINE", [0, 255, 0]),
            (GraphicBox, "GRAPHIC_BOX", [0, 255, 255]),
            (Unknown, "UNKNOWN", [128, 128, 128]),
        ] {
            assert_eq!(kind.to_string(), name);
            region.region_type = kind;
            let mut image = original.clone();
            draw_region_box(&mut image, &region);
            let [r, g, b] = rgb;
            for point in [(0, 2), (1, 2), (5, 2), (2, 1), (2, 4)] {
                assert_eq!(image[point], Rgba([r, g, b, 255]));
            }
            assert_eq!(image[(2, 2)], WHITE);
            assert_eq!(image[(6, 2)], WHITE);
        }
    }

    #[test]
    fn test_comparison_ranks_regions_and_finds_exact_shift() {
        let dir = TempDir::new().unwrap();
        let a = dir.child("original.png");
        let b = dir.child("shifted.png");
        // The last grid cell absorbs the extra row and column (7x7 vs 6x6).
        let mut original = RgbaImage::from_pixel(61, 91, WHITE);
        let mut shifted = original.clone();
        original.put_pixel(26, 38, BLACK);
        shifted.put_pixel(27, 38, BLACK);
        for x in 58..61 {
            shifted.put_pixel(x, 90, BLACK);
        }
        original.save(&a).unwrap();
        shifted.save(&b).unwrap();
        let (result, diff) = compare_images(a.path(), b.path()).unwrap();

        assert_eq!(result.different_pixels, 5);
        assert_eq!(result.regions_with_issues, 2);
        let edge = &result.regions[0];
        assert_eq!((edge.x, edge.y, edge.width, edge.height), (54, 84, 7, 7));
        assert_eq!((edge.diff_pixels, edge.total_pixels), (3, 49));
        let center = &result.regions[1];
        assert_eq!((center.x, center.y), (24, 36));
        assert_eq!((center.diff_pixels, center.total_pixels), (2, 36));
        assert_eq!(center.recommended_offset, Some((1, 0)));
        assert_eq!(center.improvement_percentage, Some(100.0));
        assert_eq!(diff[(26, 38)], Rgba([255, 0, 0, 255]));
        assert_eq!(diff[(27, 38)], Rgba([255, 0, 0, 255]));
        assert_eq!(diff[(0, 0)], WHITE);

        let report = generate_text_report(&result);
        assert!(report.contains("Shift by dx=1, dy=0"));
        assert!(report.contains("Expected improvement: 100.0%"));
        assert!(report.contains("UNKNOWN (2 regions)"));
    }
}
