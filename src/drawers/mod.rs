//! Drawer implementation for rendering ZPL labels to PNG.
//!
//! Renders parsed label elements to raster images using the `image` and `imageproc` crates.

pub mod barcodes;
pub mod fonts;

use ab_glyph::{FontVec, PxScale};
use image::{ImageBuffer, Rgba, RgbaImage};
use imageproc::{
    drawing::{
        draw_filled_circle_mut, draw_filled_rect_mut, draw_hollow_circle_mut, draw_hollow_rect_mut,
        draw_line_segment_mut, draw_text_mut,
    },
    rect::Rect,
};

use self::fonts::get_zebra_font;
use crate::elements::{ElementKind, LabelInfo};

/// Options controlling rasterisation behaviour.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DrawerOptions {
    pub label_width_mm: f64,
    pub label_height_mm: f64,
    pub dpmm: u32,
}

impl DrawerOptions {
    /// Apply Labelary defaults (4×6 inches at 8 dpmm / 203 DPI) when fields are unset.
    /// Labelary uses 812×1218 pixels for 4×6 inch labels at 8 dpmm.
    pub fn with_defaults(self) -> Self {
        Self {
            label_width_mm: if self.label_width_mm == 0.0 {
                101.5 // 812 pixels / 8 dpmm
            } else {
                self.label_width_mm
            },
            label_height_mm: if self.label_height_mm == 0.0 {
                152.25 // 1218 pixels / 8 dpmm
            } else {
                self.label_height_mm
            },
            dpmm: if self.dpmm == 0 { 8 } else { self.dpmm },
        }
    }

    /// Calculate pixel dimensions from mm and dpmm.
    pub fn pixel_width(&self) -> u32 {
        (self.label_width_mm * self.dpmm as f64) as u32
    }

    pub fn pixel_height(&self) -> u32 {
        (self.label_height_mm * self.dpmm as f64) as u32
    }
}

impl Default for DrawerOptions {
    fn default() -> Self {
        Self {
            label_width_mm: 0.0,
            label_height_mm: 0.0,
            dpmm: 0,
        }
    }
}

/// Primary rendering entry point.
#[derive(Debug)]
pub struct Drawer {
    pub options: DrawerOptions,
    font: FontVec,
}

impl Default for Drawer {
    fn default() -> Self {
        Self::new()
    }
}

impl Drawer {
    pub fn new() -> Self {
        let font_data = include_bytes!("../../resources/DejaVuSans.ttf");
        let font = FontVec::try_from_vec(font_data.to_vec()).expect("Failed to load embedded font");

        Self {
            options: DrawerOptions::default(),
            font,
        }
    }

    pub fn with_options(options: DrawerOptions) -> Self {
        let mut drawer = Self::new();
        drawer.options = options;
        drawer
    }

    /// Render a label to an RGBA image.
    pub fn draw_label(&self, label: &LabelInfo) -> Result<RgbaImage, DrawerError> {
        let opts = self.options.with_defaults();
        let width = label
            .print_width
            .filter(|w| *w > 0)
            .unwrap_or_else(|| opts.pixel_width());
        let height = label
            .label_length
            .filter(|h| *h > 0)
            .unwrap_or_else(|| opts.pixel_height());

        // Create white background
        let mut img: RgbaImage =
            ImageBuffer::from_pixel(width, height, Rgba([255u8, 255u8, 255u8, 255u8]));

        let black = Rgba([0u8, 0u8, 0u8, 255u8]);
        let home = label.label_home.unwrap_or_default();

        // Render each element
        for element in &label.elements {
            match &element.kind {
                ElementKind::Text(text_elem) => {
                    if let Some(origin) = text_elem.origin {
                        let x = (origin.x + home.x).max(0);
                        let y = (origin.y + home.y).max(0);

                        // Try to use Zebra bitmap font first
                        if let Some(ref font_ref) = text_elem.font {
                            let font_name = font_ref.family.as_deref().unwrap_or("0");

                            // Try to get Zebra bitmap font
                            if let Some(zebra_font) = get_zebra_font(font_name) {
                                // Calculate scaling factors based on requested size
                                let base_height = zebra_font.char_height as f64;
                                let base_width = zebra_font.char_width as f64;

                                let requested_height =
                                    font_ref.height.map(|h| h as f64).unwrap_or(base_height);
                                let requested_width =
                                    font_ref.width.map(|w| w as f64).unwrap_or(base_width);

                                // Calculate integer scaling factors
                                let scale_y =
                                    (requested_height / base_height).round().max(1.0) as u32;
                                let scale_x =
                                    (requested_width / base_width).round().max(1.0) as u32;

                                // Render using bitmap font
                                draw_bitmap_text(
                                    &mut img,
                                    &text_elem.text,
                                    &zebra_font,
                                    x,
                                    y,
                                    scale_x,
                                    scale_y,
                                    black,
                                );
                            } else {
                                // Fallback to TrueType font
                                let height = font_ref.height.unwrap_or(24) as f32;
                                let scale = PxScale::from(height);
                                draw_text_mut(
                                    &mut img,
                                    black,
                                    x,
                                    y,
                                    scale,
                                    &self.font,
                                    &text_elem.text,
                                );
                            }
                        } else {
                            // No font specified, use default TrueType
                            let scale = PxScale::from(24.0);
                            draw_text_mut(
                                &mut img,
                                black,
                                x,
                                y,
                                scale,
                                &self.font,
                                &text_elem.text,
                            );
                        }
                    }
                }
                ElementKind::GraphicBox(box_elem) => {
                    if let Some(origin) = box_elem.origin {
                        let x = (origin.x + home.x).max(0);
                        let y = (origin.y + home.y).max(0);
                        let width = box_elem.width;
                        let height = box_elem.height;
                        let thickness = box_elem.border_thickness.max(1);
                        let rounding = box_elem.corner_rounding;

                        // ZPL ^GB with width=0 is a vertical line, height=0 is a horizontal line.
                        // The imageproc crate panics if width or height is zero for a rectangle.
                        // This check must come BEFORE the rounded corner check.
                        if width == 0 && height > 0 {
                            // Vertical line
                            let rect = Rect::at(x, y).of_size(thickness, height);
                            draw_filled_rect_mut(&mut img, rect, black);
                        } else if height == 0 && width > 0 {
                            // Horizontal line
                            let rect = Rect::at(x, y).of_size(width, thickness);
                            draw_filled_rect_mut(&mut img, rect, black);
                        } else if width > 0 && height > 0 {
                            // It's a box.
                            if rounding == 0 {
                                // --- Standard square-corner box ---
                                if thickness * 2 >= width.min(height) {
                                    // Border is thick enough to fill the entire box.
                                    let rect = Rect::at(x, y).of_size(width, height);
                                    draw_filled_rect_mut(&mut img, rect, black);
                                } else {
                                    // Draw a hollow box by iterating thickness.
                                    for t in 0..thickness {
                                        let w = width.saturating_sub(t * 2);
                                        let h = height.saturating_sub(t * 2);
                                        if w > 0 && h > 0 {
                                            let inset_rect =
                                                Rect::at(x + t as i32, y + t as i32).of_size(w, h);
                                            draw_hollow_rect_mut(&mut img, inset_rect, black);
                                        }
                                    }
                                }
                            } else {
                                // --- Rounded-corner box ---
                                // A simple interpretation: rounding is a radius in pixels.
                                // ZPL uses a 0-8 scale, but we'll treat it as a radius for now.
                                let radius = (rounding as u32).min(width.min(height) / 2);

                                if radius == 0 {
                                    // Fallback to filled rect if rounding is specified but results in 0 radius.
                                    let rect = Rect::at(x, y).of_size(width, height);
                                    draw_filled_rect_mut(&mut img, rect, black);
                                } else {
                                    let r_i32 = radius as i32;

                                    // Draw two overlapping rectangles to form the main body
                                    let rect1 = Rect::at(x, y + r_i32)
                                        .of_size(width, height.saturating_sub(radius * 2));
                                    let rect2 = Rect::at(x + r_i32, y)
                                        .of_size(width.saturating_sub(radius * 2), height);
                                    draw_filled_rect_mut(&mut img, rect1, black);
                                    draw_filled_rect_mut(&mut img, rect2, black);

                                    // Draw four circles at the corners
                                    draw_filled_circle_mut(
                                        &mut img,
                                        (x + r_i32, y + r_i32),
                                        r_i32,
                                        black,
                                    ); // Top-left
                                    draw_filled_circle_mut(
                                        &mut img,
                                        (x + (width as i32) - r_i32 - 1, y + r_i32),
                                        r_i32,
                                        black,
                                    ); // Top-right
                                    draw_filled_circle_mut(
                                        &mut img,
                                        (x + r_i32, y + (height as i32) - r_i32 - 1),
                                        r_i32,
                                        black,
                                    ); // Bottom-left
                                    draw_filled_circle_mut(
                                        &mut img,
                                        (
                                            x + (width as i32) - r_i32 - 1,
                                            y + (height as i32) - r_i32 - 1,
                                        ),
                                        r_i32,
                                        black,
                                    ); // Bottom-right
                                }
                            }
                        }
                    }
                }
                ElementKind::GraphicCircle(circle_elem) => {
                    if let Some(origin) = circle_elem.origin {
                        let x = (origin.x + home.x).max(0);
                        let y = (origin.y + home.y).max(0);
                        let diameter = circle_elem.diameter.max(1);
                        let radius = (diameter as i32) / 2;
                        let centre_x = x + radius;
                        let centre_y = y + radius;
                        let colour = circle_elem
                            .line_color
                            .map(|c| {
                                let (r, g, b) = c.to_rgb();
                                Rgba([r, g, b, 255u8])
                            })
                            .unwrap_or(black);

                        if radius > 0 {
                            let thickness = circle_elem.border_thickness.max(1) as i32;
                            for offset in 0..thickness {
                                let current_radius = radius - offset;
                                if current_radius > 0 {
                                    draw_hollow_circle_mut(
                                        &mut img,
                                        (centre_x, centre_y),
                                        current_radius,
                                        colour,
                                    );
                                }
                            }
                        } else {
                            draw_filled_circle_mut(&mut img, (centre_x, centre_y), 1, colour);
                        }
                    }
                }
                ElementKind::GraphicDiagonalLine(line_elem) => {
                    if let Some(origin) = line_elem.origin {
                        let x = (origin.x + home.x).max(0);
                        let y = (origin.y + home.y).max(0);
                        let width = line_elem.width as i32;
                        let height = line_elem.height as i32;
                        let thickness = line_elem.border_thickness.max(1) as i32;
                        let colour = line_elem
                            .line_color
                            .map(|c| {
                                let (r, g, b) = c.to_rgb();
                                Rgba([r, g, b, 255u8])
                            })
                            .unwrap_or(black);

                        if width == 0 && height == 0 {
                            continue;
                        }

                        let (start_x, start_y, end_x, end_y) = if line_elem.top_to_bottom {
                            (x as f32, y as f32, (x + width) as f32, (y + height) as f32)
                        } else {
                            (x as f32, (y + height) as f32, (x + width) as f32, y as f32)
                        };

                        let dx = end_x - start_x;
                        let dy = end_y - start_y;
                        let length = (dx * dx + dy * dy).sqrt().max(1.0);
                        let nx = dy / length;
                        let ny = -dx / length;
                        let half = (thickness as f32 - 1.0) / 2.0;

                        for i in 0..thickness {
                            let offset = i as f32 - half;
                            let ox = nx * offset;
                            let oy = ny * offset;

                            draw_line_segment_mut(
                                &mut img,
                                (start_x + ox, start_y + oy),
                                (end_x + ox, end_y + oy),
                                colour,
                            );
                        }
                    }
                }
                ElementKind::Barcode(barcode_elem) => {
                    // Render barcode using barcodes module
                    match barcodes::render_barcode(barcode_elem) {
                        Ok(barcode_img) => {
                            if let Some(origin) = barcode_elem.origin {
                                let ox = (origin.x + home.x) as u32;
                                let oy = (origin.y + home.y) as u32;

                                // Composite barcode onto main image
                                image::imageops::overlay(
                                    &mut img,
                                    &barcode_img,
                                    ox as i64,
                                    oy as i64,
                                );
                            }
                        }
                        Err(e) => {
                            eprintln!("Warning: Failed to render barcode: {}", e);
                        }
                    }
                }
                ElementKind::Maxicode(_) => {
                    // TODO: Implement maxicode rendering
                }
                ElementKind::Image(_) => {
                    // TODO: Implement image rendering
                }
                ElementKind::RawCommand(_) => {
                    // Skip raw commands (not rendered)
                }
            }
        }

        Ok(img)
    }

    /// Render a label and write PNG to output.
    pub fn draw_label_as_png<W: std::io::Write + std::io::Seek>(
        &self,
        label: &LabelInfo,
        output: &mut W,
    ) -> Result<(), DrawerError> {
        let img = self.draw_label(label)?;

        img.write_to(output, image::ImageFormat::Png)
            .map_err(|e| DrawerError::IoError(e.to_string()))?;

        Ok(())
    }
}

/// Render bitmap text to an image
#[allow(clippy::too_many_arguments)]
fn draw_bitmap_text(
    img: &mut RgbaImage,
    text: &str,
    font: &fonts::ZebraFont,
    x: i32,
    y: i32,
    scale_x: u32,
    scale_y: u32,
    color: Rgba<u8>,
) {
    let mut cursor_x = x;

    for ch in text.chars() {
        if let Some(glyph_data) = font.get_glyph(ch) {
            // Render each pixel of the glyph
            for row in 0..font.char_height {
                let byte_idx = row as usize;
                if byte_idx >= glyph_data.len() {
                    break;
                }
                let byte = glyph_data[byte_idx];

                for col in 0..font.char_width {
                    // Check if this pixel is set (read from left to right, MSB first)
                    let bit_pos = 7 - col;
                    let is_set = (byte >> bit_pos) & 1 == 1;

                    if is_set {
                        // Draw scaled pixel
                        for sy in 0..scale_y {
                            for sx in 0..scale_x {
                                let px = cursor_x + (col * scale_x + sx) as i32;
                                let py = y + (row * scale_y + sy) as i32;

                                // Check bounds
                                if px >= 0
                                    && py >= 0
                                    && px < img.width() as i32
                                    && py < img.height() as i32
                                {
                                    img.put_pixel(px as u32, py as u32, color);
                                }
                            }
                        }
                    }
                }
            }

            // Move cursor to next character position
            cursor_x += (font.char_width * scale_x) as i32;
        }
    }
}

/// Drawer-level errors.
#[derive(Debug, Clone)]
pub enum DrawerError {
    IoError(String),
}

impl std::fmt::Display for DrawerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DrawerError::IoError(msg) => write!(f, "I/O error: {msg}"),
        }
    }
}

impl std::error::Error for DrawerError {}
