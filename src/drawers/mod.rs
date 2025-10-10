//! Drawer implementation for rendering ZPL labels to PNG.
//!
//! Renders parsed label elements to raster images using the `image` and `imageproc` crates.

pub mod barcodes;
mod images;

use ab_glyph::{FontVec, PxScale};
use image::{ImageBuffer, Rgba, RgbaImage};
use imageproc::{
    drawing::{
        draw_filled_circle_mut, draw_filled_rect_mut, draw_hollow_circle_mut, draw_hollow_rect_mut,
        draw_polygon_mut, draw_text_mut,
    },
    point::Point as ImagePoint,
    rect::Rect,
};

use crate::elements::LineColor;
use crate::elements::{BarcodeElement, ElementKind, ImageElement, LabelInfo};
use crate::elements::{
    GraphicBoxElement, GraphicCircleElement, GraphicDiagonalLineElement, Point, TextElement,
};
use crate::fonts;
use images::{
    COLOR_BLACK, COLOR_TRANSPARENT, COLOR_WHITE, blank_like, encode_monochrome, new_scaled,
    reverse_print, zerofill,
};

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

        let mut canvas: RgbaImage = ImageBuffer::from_pixel(width, height, COLOR_WHITE);
        let mut reverse_mask: Option<RgbaImage> = None;
        let home = label.label_home.unwrap_or_default();

        for element in &label.elements {
            let requires_reverse = requires_reverse_print(&element.kind);

            if requires_reverse {
                let mask = reverse_mask.get_or_insert_with(|| blank_like(&canvas));
                zerofill(mask);
                self.render_element(mask, &element.kind, home)?;
                reverse_print(mask, &mut canvas);
            } else {
                self.render_element(&mut canvas, &element.kind, home)?;
            }
        }

        Ok(canvas)
    }

    fn render_element(
        &self,
        target: &mut RgbaImage,
        kind: &ElementKind,
        home: Point,
    ) -> Result<(), DrawerError> {
        match kind {
            ElementKind::Text(text_elem) => {
                self.render_text(target, text_elem, home);
            }
            ElementKind::GraphicBox(box_elem) => {
                self.render_graphic_box(target, box_elem, home);
            }
            ElementKind::GraphicCircle(circle_elem) => {
                self.render_graphic_circle(target, circle_elem, home);
            }
            ElementKind::GraphicDiagonalLine(line_elem) => {
                self.render_graphic_diagonal_line(target, line_elem, home);
            }
            ElementKind::Barcode(barcode_elem) => {
                self.render_barcode(target, barcode_elem, home)?;
            }
            ElementKind::Maxicode(_) => {
                // TODO: Implement maxicode rendering
            }
            ElementKind::Image(image_elem) => {
                self.render_image(target, image_elem, home)?;
            }
            ElementKind::RawCommand(_) => {
                // Skip raw commands (not rendered)
            }
        }

        Ok(())
    }

    fn render_text(&self, target: &mut RgbaImage, text_elem: &TextElement, home: Point) {
        if let Some(origin) = text_elem.origin {
            let x = (origin.x + home.x).max(0);
            let y = (origin.y + home.y).max(0);

            // Try to use bitmap font if available
            let font_family = text_elem.font.as_ref().and_then(|f| f.family.as_deref());
            let use_bitmap = font_family
                .map(|family| fonts::get_bitmap_font(family).is_some())
                .unwrap_or(false);

            if use_bitmap {
                // Use bitmap rendering
                if let Some(family) = font_family {
                    if let Some(bitmap_font) = fonts::get_bitmap_font(family) {
                        let scale_x = text_elem
                            .font
                            .as_ref()
                            .and_then(|f| f.width)
                            .map(|w| (w as usize / bitmap_font.char_width).max(1))
                            .unwrap_or(1);
                        let scale_y = text_elem
                            .font
                            .as_ref()
                            .and_then(|f| f.height)
                            .map(|h| (h as usize / bitmap_font.char_height).max(1))
                            .unwrap_or(1);

                        fonts::render_text_bitmap(
                            target,
                            &text_elem.text,
                            bitmap_font,
                            fonts::RenderParams {
                                x,
                                y,
                                color: COLOR_BLACK,
                                scale_x,
                                scale_y,
                            },
                        );
                    }
                }
            } else {
                // Fallback to TrueType rendering
                let scale = text_elem
                    .font
                    .as_ref()
                    .and_then(|font_ref| font_ref.height)
                    .map(|h| PxScale::from(h as f32))
                    .unwrap_or_else(|| PxScale::from(24.0));

                draw_text_mut(
                    target,
                    COLOR_BLACK,
                    x,
                    y,
                    scale,
                    &self.font,
                    &text_elem.text,
                );
            }
        }
    }

    fn render_graphic_box(
        &self,
        target: &mut RgbaImage,
        box_elem: &GraphicBoxElement,
        home: Point,
    ) {
        if let Some(origin) = box_elem.origin {
            let x = (origin.x + home.x).max(0);
            let y = (origin.y + home.y).max(0);
            let width = box_elem.width;
            let height = box_elem.height;
            let thickness = box_elem.border_thickness.max(1);
            let rounding = box_elem.corner_rounding;
            let colour = line_color_to_rgba(box_elem.line_color);

            if width == 0 && height > 0 {
                let rect = Rect::at(x, y).of_size(thickness, height);
                draw_filled_rect_mut(target, rect, colour);
            } else if height == 0 && width > 0 {
                let rect = Rect::at(x, y).of_size(width, thickness);
                draw_filled_rect_mut(target, rect, colour);
            } else if width > 0 && height > 0 {
                if rounding == 0 {
                    if thickness * 2 >= width.min(height) {
                        let rect = Rect::at(x, y).of_size(width, height);
                        draw_filled_rect_mut(target, rect, colour);
                    } else {
                        for t in 0..thickness {
                            let w = width.saturating_sub(t * 2);
                            let h = height.saturating_sub(t * 2);
                            if w > 0 && h > 0 {
                                let inset_rect = Rect::at(x + t as i32, y + t as i32).of_size(w, h);
                                draw_hollow_rect_mut(target, inset_rect, colour);
                            }
                        }
                    }
                } else {
                    let radius = (rounding as u32).min(width.min(height) / 2);

                    if radius == 0 {
                        let rect = Rect::at(x, y).of_size(width, height);
                        draw_filled_rect_mut(target, rect, colour);
                    } else {
                        let r_i32 = radius as i32;

                        let rect1 = Rect::at(x, y + r_i32)
                            .of_size(width, height.saturating_sub(radius * 2));
                        let rect2 = Rect::at(x + r_i32, y)
                            .of_size(width.saturating_sub(radius * 2), height);
                        draw_filled_rect_mut(target, rect1, colour);
                        draw_filled_rect_mut(target, rect2, colour);

                        draw_filled_circle_mut(target, (x + r_i32, y + r_i32), r_i32, colour);
                        draw_filled_circle_mut(
                            target,
                            (x + (width as i32) - r_i32 - 1, y + r_i32),
                            r_i32,
                            colour,
                        );
                        draw_filled_circle_mut(
                            target,
                            (x + r_i32, y + (height as i32) - r_i32 - 1),
                            r_i32,
                            colour,
                        );
                        draw_filled_circle_mut(
                            target,
                            (
                                x + (width as i32) - r_i32 - 1,
                                y + (height as i32) - r_i32 - 1,
                            ),
                            r_i32,
                            colour,
                        );
                    }
                }
            }
        }
    }

    fn render_graphic_circle(
        &self,
        target: &mut RgbaImage,
        circle_elem: &GraphicCircleElement,
        home: Point,
    ) {
        if let Some(origin) = circle_elem.origin {
            let x = (origin.x + home.x).max(0);
            let y = (origin.y + home.y).max(0);
            let diameter = circle_elem.diameter.max(1);
            let radius = (diameter as i32) / 2;
            let centre_x = x + radius;
            let centre_y = y + radius;
            let colour = line_color_to_rgba(circle_elem.line_color);

            if radius > 0 {
                let thickness = circle_elem.border_thickness.max(1) as i32;

                if thickness >= radius {
                    draw_filled_circle_mut(target, (centre_x, centre_y), radius, colour);
                } else {
                    for offset in 0..thickness {
                        let current_radius = radius - offset;
                        if current_radius > 0 {
                            draw_hollow_circle_mut(
                                target,
                                (centre_x, centre_y),
                                current_radius,
                                colour,
                            );
                        }
                    }
                }
            } else {
                draw_filled_circle_mut(target, (centre_x, centre_y), 1, colour);
            }
        }
    }

    fn render_graphic_diagonal_line(
        &self,
        target: &mut RgbaImage,
        line_elem: &GraphicDiagonalLineElement,
        home: Point,
    ) {
        if let Some(origin) = line_elem.origin {
            let x = (origin.x + home.x).max(0);
            let y = (origin.y + home.y).max(0);
            let width = line_elem.width as i32;
            let height = line_elem.height as i32;
            let thickness = line_elem.border_thickness.max(1) as i32;
            let colour = line_color_to_rgba(line_elem.line_color);

            if width == 0 && height == 0 {
                return;
            }

            let polygon = if line_elem.top_to_bottom {
                vec![
                    ImagePoint::new(x, y),
                    ImagePoint::new(x + thickness, y),
                    ImagePoint::new(x + width + thickness, y + height),
                    ImagePoint::new(x + width, y + height),
                ]
            } else {
                vec![
                    ImagePoint::new(x, y + height),
                    ImagePoint::new(x + thickness, y + height),
                    ImagePoint::new(x + width + thickness, y),
                    ImagePoint::new(x + width, y),
                ]
            };

            draw_polygon_mut(target, &polygon, colour);
        }
    }

    fn render_image(
        &self,
        target: &mut RgbaImage,
        image_elem: &ImageElement,
        home: Point,
    ) -> Result<(), DrawerError> {
        if image_elem.width == 0 || image_elem.height == 0 {
            return Ok(());
        }

        if image_elem.payload.is_empty() {
            return Ok(());
        }

        let width = image_elem.width as usize;
        let height = image_elem.height as usize;
        let row_bytes = width.div_ceil(8).max(1);

        let mut bitmap =
            RgbaImage::from_pixel(image_elem.width, image_elem.height, COLOR_TRANSPARENT);

        for y in 0..height {
            for x in 0..width {
                let byte_index = y * row_bytes + (x / 8);
                if byte_index >= image_elem.payload.len() {
                    continue;
                }

                let byte = image_elem.payload[byte_index];
                let bit = 0x80 >> (x % 8);

                if byte & bit != 0 {
                    bitmap.put_pixel(x as u32, y as u32, COLOR_BLACK);
                }
            }
        }

        let mag_x = image_elem.magnification_x.max(1);
        let mag_y = image_elem.magnification_y.max(1);
        let bitmap = if mag_x == 1 && mag_y == 1 {
            bitmap
        } else {
            new_scaled(&bitmap, mag_x, mag_y)
        };

        let origin = image_elem.origin.unwrap_or_default();
        let ox = (origin.x + home.x).max(0) as u32;
        let oy = (origin.y + home.y).max(0) as u32;

        image::imageops::overlay(target, &bitmap, ox as i64, oy as i64);

        Ok(())
    }

    fn render_barcode(
        &self,
        target: &mut RgbaImage,
        barcode_elem: &BarcodeElement,
        home: Point,
    ) -> Result<(), DrawerError> {
        if let Some(origin) = barcode_elem.origin {
            match barcodes::render_barcode(barcode_elem) {
                Ok(barcode_img) => {
                    let ox = (origin.x + home.x).max(0) as u32;
                    let oy = (origin.y + home.y).max(0) as u32;
                    image::imageops::overlay(target, &barcode_img, ox as i64, oy as i64);
                }
                Err(err) => {
                    return Err(DrawerError::Barcode(err));
                }
            }
        }

        Ok(())
    }
    /// Render a label and write PNG to output.
    pub fn draw_label_as_png<W: std::io::Write + std::io::Seek>(
        &self,
        label: &LabelInfo,
        output: &mut W,
    ) -> Result<(), DrawerError> {
        let img = self.draw_label(label)?;

        encode_monochrome(output, &img)?;

        Ok(())
    }
}

fn requires_reverse_print(kind: &ElementKind) -> bool {
    match kind {
        ElementKind::Text(text) => text.reverse_print,
        ElementKind::GraphicBox(box_elem) => box_elem.reverse_print,
        ElementKind::GraphicCircle(circle_elem) => circle_elem.reverse_print,
        ElementKind::GraphicDiagonalLine(line_elem) => line_elem.reverse_print,
        ElementKind::Barcode(_) => false,
        ElementKind::Maxicode(_) => false,
        ElementKind::Image(_) => false,
        ElementKind::RawCommand(_) => false,
    }
}

fn line_color_to_rgba(color: Option<LineColor>) -> Rgba<u8> {
    color
        .map(|c| {
            let (r, g, b) = c.to_rgb();
            Rgba([r, g, b, 255u8])
        })
        .unwrap_or(COLOR_BLACK)
}

/// Drawer-level errors.
#[derive(Debug, Clone)]
pub enum DrawerError {
    IoError(String),
    Barcode(String),
    Image(String),
}

impl std::fmt::Display for DrawerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DrawerError::IoError(msg) => write!(f, "I/O error: {msg}"),
            DrawerError::Barcode(msg) => write!(f, "Barcode rendering failed: {msg}"),
            DrawerError::Image(msg) => write!(f, "Image processing failed: {msg}"),
        }
    }
}

impl std::error::Error for DrawerError {}

impl From<images::ImageError> for DrawerError {
    fn from(err: images::ImageError) -> Self {
        DrawerError::Image(err.to_string())
    }
}
