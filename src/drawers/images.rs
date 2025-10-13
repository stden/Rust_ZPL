//! Image utilities ported from the Go zebrash implementation.
//!
//! The helpers in this module cover monochrome PNG encoding, reverse-print
//! masking, zero-filling render buffers, and simple nearest-neighbour scaling.

use std::io::Write;

use image::codecs::png::PngEncoder;
use image::imageops::{FilterType, resize};
use image::{ColorType, ImageBuffer, ImageEncoder, Pixel, Rgba, RgbaImage};

/// Threshold used when converting RGBA pixels to monochrome.
const MONOCHROME_THRESHOLD: u8 = 125;
/// Alpha threshold to decide whether a pixel participates in reverse print.
const REVERSE_PRINT_ALPHA_THRESHOLD: u8 = 30;

/// Standard monochrome colours used across the drawer.
pub const COLOR_BLACK: Rgba<u8> = Rgba([0u8, 0u8, 0u8, 255u8]);
pub const COLOR_WHITE: Rgba<u8> = Rgba([255u8, 255u8, 255u8, 255u8]);
pub const COLOR_TRANSPARENT: Rgba<u8> = Rgba([0u8, 0u8, 0u8, 0u8]);

/// Errors returned by the image helpers.
#[derive(Debug, thiserror::Error)]
pub enum ImageError {
    #[error("failed to encode PNG: {0}")]
    Encode(String),
}

/// Encode an RGBA image as a monochrome PNG (single-channel L8).
///
/// Mirrors `images.EncodeMonochrome` in the Go implementation: it inspects the
/// red channel for each pixel, applies a threshold, and emits either 0 or 255.
pub fn encode_monochrome<W: Write>(writer: &mut W, image: &RgbaImage) -> Result<(), ImageError> {
    let (width, height) = image.dimensions();
    let mut monochrome = Vec::with_capacity((width * height) as usize);

    for pixel in image.pixels() {
        let red = pixel[0];
        let value = if red > MONOCHROME_THRESHOLD { 255 } else { 0 };
        monochrome.push(value);
    }

    PngEncoder::new(writer)
        .write_image(&monochrome, width, height, ColorType::L8.into())
        .map_err(|err| ImageError::Encode(err.to_string()))
}

/// Zero-fill an RGBA image buffer.
///
/// Equivalent to `images.Zerofill` in Go.
pub fn zerofill(image: &mut RgbaImage) {
    for pixel in image.pixels_mut() {
        *pixel = COLOR_TRANSPARENT;
    }
}

/// Apply reverse print from a mask image onto a mutable background.
///
/// Every pixel in `mask` with alpha >= `REVERSE_PRINT_ALPHA_THRESHOLD` will
/// invert the RGB channels of the corresponding pixel in `background`.
pub fn reverse_print(mask: &RgbaImage, background: &mut RgbaImage) {
    for (mask_pixel, background_pixel) in mask.pixels().zip(background.pixels_mut()) {
        if mask_pixel[3] < REVERSE_PRINT_ALPHA_THRESHOLD {
            continue;
        }

        let mut rgb = background_pixel.to_rgb();
        for channel in rgb.channels_mut() {
            *channel = 255u8.saturating_sub(*channel);
        }

        *background_pixel = Rgba([rgb[0], rgb[1], rgb[2], background_pixel[3]]);
    }
}

/// Scale an image using integer factors (nearest neighbour).
#[allow(dead_code)]
pub fn new_scaled(source: &RgbaImage, scale_x: u32, scale_y: u32) -> RgbaImage {
    if scale_x == 1 && scale_y == 1 {
        return source.clone();
    }

    let (width, height) = source.dimensions();
    let target_width = width.saturating_mul(scale_x);
    let target_height = height.saturating_mul(scale_y);

    resize(source, target_width, target_height, FilterType::Nearest)
}

/// Scale an image using floating point factors (nearest neighbour).
#[allow(dead_code)]
pub fn new_scaled_float(source: &RgbaImage, scale_x: f32, scale_y: f32) -> RgbaImage {
    if (scale_x - 1.0).abs() < f32::EPSILON && (scale_y - 1.0).abs() < f32::EPSILON {
        return source.clone();
    }

    let (width, height) = source.dimensions();
    let target_width = ((width as f32) * scale_x).ceil().max(1.0) as u32;
    let target_height = ((height as f32) * scale_y).ceil().max(1.0) as u32;

    resize(source, target_width, target_height, FilterType::Nearest)
}

/// Helper to construct an empty RGBA image matching the source size.
pub fn blank_like(source: &RgbaImage) -> RgbaImage {
    ImageBuffer::from_pixel(source.width(), source.height(), COLOR_TRANSPARENT)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zerofill_clears_pixels() {
        let mut img = ImageBuffer::from_pixel(2, 2, Rgba([10, 20, 30, 255]));
        zerofill(&mut img);
        for pixel in img.pixels() {
            assert_eq!(pixel.0, [0, 0, 0, 0]);
        }
    }

    #[test]
    fn reverse_print_inverts_background() {
        let mask = ImageBuffer::from_pixel(1, 1, Rgba([0, 0, 0, 255]));
        let mut background = ImageBuffer::from_pixel(1, 1, Rgba([255, 255, 255, 255]));

        reverse_print(&mask, &mut background);

        assert_eq!(background.get_pixel(0, 0).0, [0, 0, 0, 255]);
    }

    #[test]
    fn encode_monochrome_thresholds_red_channel() {
        let mut img = RgbaImage::new(2, 1);
        img.put_pixel(0, 0, Rgba([200, 50, 50, 255]));
        img.put_pixel(1, 0, Rgba([50, 200, 200, 255]));

        let mut buf = Vec::new();
        encode_monochrome(&mut buf, &img).expect("encode monochrome");

        let decoded = image::load_from_memory(&buf)
            .expect("decode png")
            .to_luma8();

        assert_eq!(decoded.get_pixel(0, 0).0[0], 255);
        assert_eq!(decoded.get_pixel(1, 0).0[0], 0);
    }

    #[test]
    fn new_scaled_applies_integer_factors() {
        let img = RgbaImage::new(2, 3);
        let scaled = new_scaled(&img, 3, 2);
        assert_eq!(scaled.dimensions(), (6, 6));
    }

    #[test]
    fn new_scaled_float_applies_fractional_factors() {
        let img = RgbaImage::new(4, 4);
        let scaled = new_scaled_float(&img, 0.5, 1.5);
        assert_eq!(scaled.dimensions(), (2, 6));
    }
}
