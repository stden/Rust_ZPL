//! Barcode rendering utilities using barcoders and qrcode libraries.

use barcoders::sym::code128::Code128;
use barcoders::sym::code39::Code39;
use barcoders::sym::codabar::Codabar;
use barcoders::sym::ean13::EAN13;
use barcoders::sym::ean8::EAN8;
use barcoders::generators::image::Image;
use image::{RgbaImage, Rgba, ImageBuffer};
use qrcode::QrCode;

use crate::zebrash::elements::{BarcodeElement, BarcodeSymbology, Orientation};

/// Renders a barcode element to an image.
///
/// Возвращает RGBA изображение штрихкода с учётом параметров:
/// - module_width: ширина узкого модуля (по умолчанию 2)
/// - height: высота штрихкода в пикселях (по умолчанию 100)
pub fn render_barcode(barcode: &BarcodeElement) -> Result<RgbaImage, String> {
    let module_width = barcode.module_width.unwrap_or(2);
    let height = barcode.height.unwrap_or(100);

    match &barcode.symbology {
        BarcodeSymbology::Code128 => render_code128(barcode, module_width, height),
        BarcodeSymbology::Code39 => render_code39(barcode, module_width, height),
        BarcodeSymbology::Codabar => render_codabar(barcode, module_width, height),
        BarcodeSymbology::Ean13 => render_ean13(barcode, module_width, height),
        BarcodeSymbology::Ean8 => render_ean8(barcode, module_width, height),
        BarcodeSymbology::QR => render_qr_code(barcode, module_width),
        _ => Err(format!("Unsupported barcode symbology: {:?}", barcode.symbology)),
    }
}

/// Рендеринг Code128 штрихкода
fn render_code128(barcode: &BarcodeElement, module_width: u32, height: u32) -> Result<RgbaImage, String> {
    let mut data_str = String::from_utf8_lossy(&barcode.data).to_string();

    // Code128 требует спецсимвола начала: À (Code A), Ɓ (Code B), или Ć (Code C)
    // По умолчанию используем Code B (Ɓ) для алфавитно-цифровых данных
    if !data_str.starts_with('À') && !data_str.starts_with('Ɓ') && !data_str.starts_with('Ć') {
        data_str.insert(0, 'Ɓ');
    }

    let code128 = Code128::new(&data_str)
        .map_err(|e| format!("Code128 encoding error: {}", e))?;

    // Генерируем PNG через barcoders
    let png_bytes = Image::png(module_width)
        .generate(&code128.encode())
        .map_err(|e| format!("Code128 image generation error: {}", e))?;

    // Загружаем PNG и конвертируем в RgbaImage
    let img = image::load_from_memory(&png_bytes)
        .map_err(|e| format!("Failed to load barcode PNG: {}", e))?
        .to_rgba8();

    // Масштабируем высоту если нужно
    let scaled = scale_barcode_height(&img, height);

    Ok(scaled)
}

/// Рендеринг Code39 штрихкода
fn render_code39(barcode: &BarcodeElement, module_width: u32, height: u32) -> Result<RgbaImage, String> {
    let data_str = String::from_utf8_lossy(&barcode.data).to_string();

    let code39 = Code39::new(&data_str)
        .map_err(|e| format!("Code39 encoding error: {}", e))?;

    let png_bytes = Image::png(module_width)
        .generate(&code39.encode())
        .map_err(|e| format!("Code39 image generation error: {}", e))?;

    let img = image::load_from_memory(&png_bytes)
        .map_err(|e| format!("Failed to load barcode PNG: {}", e))?
        .to_rgba8();

    let scaled = scale_barcode_height(&img, height);

    Ok(scaled)
}

/// Рендеринг Codabar штрихкода
fn render_codabar(barcode: &BarcodeElement, module_width: u32, height: u32) -> Result<RgbaImage, String> {
    let data_str = String::from_utf8_lossy(&barcode.data).to_string();

    let codabar = Codabar::new(&data_str)
        .map_err(|e| format!("Codabar encoding error: {}", e))?;

    let png_bytes = Image::png(module_width)
        .generate(&codabar.encode())
        .map_err(|e| format!("Codabar image generation error: {}", e))?;

    let img = image::load_from_memory(&png_bytes)
        .map_err(|e| format!("Failed to load barcode PNG: {}", e))?
        .to_rgba8();

    let scaled = scale_barcode_height(&img, height);

    Ok(scaled)
}

/// Рендеринг EAN-13 штрихкода
fn render_ean13(barcode: &BarcodeElement, module_width: u32, height: u32) -> Result<RgbaImage, String> {
    let data_str = String::from_utf8_lossy(&barcode.data).to_string();

    let ean13 = EAN13::new(&data_str)
        .map_err(|e| format!("EAN13 encoding error: {}", e))?;

    let png_bytes = Image::png(module_width)
        .generate(&ean13.encode())
        .map_err(|e| format!("EAN13 image generation error: {}", e))?;

    let img = image::load_from_memory(&png_bytes)
        .map_err(|e| format!("Failed to load barcode PNG: {}", e))?
        .to_rgba8();

    let scaled = scale_barcode_height(&img, height);

    Ok(scaled)
}

/// Рендеринг EAN-8 штрихкода
fn render_ean8(barcode: &BarcodeElement, module_width: u32, height: u32) -> Result<RgbaImage, String> {
    let data_str = String::from_utf8_lossy(&barcode.data).to_string();

    let ean8 = EAN8::new(&data_str)
        .map_err(|e| format!("EAN8 encoding error: {}", e))?;

    let png_bytes = Image::png(module_width)
        .generate(&ean8.encode())
        .map_err(|e| format!("EAN8 image generation error: {}", e))?;

    let img = image::load_from_memory(&png_bytes)
        .map_err(|e| format!("Failed to load barcode PNG: {}", e))?
        .to_rgba8();

    let scaled = scale_barcode_height(&img, height);

    Ok(scaled)
}

/// Рендеринг QR-кода
fn render_qr_code(barcode: &BarcodeElement, module_size: u32) -> Result<RgbaImage, String> {
    let data = &barcode.data;

    let qr = QrCode::new(data)
        .map_err(|e| format!("QR code generation error: {}", e))?;

    // Рендерим QR-код в бинарное изображение
    let size = qr.width() as u32 * module_size;
    let mut img: RgbaImage = ImageBuffer::new(size, size);

    // Заливаем белым фоном
    for pixel in img.pixels_mut() {
        *pixel = Rgba([255, 255, 255, 255]);
    }

    // Рисуем чёрные модули
    for y in 0..qr.width() {
        for x in 0..qr.width() {
            if qr[(x, y)] == qrcode::Color::Dark {
                // Рисуем квадрат module_size x module_size
                for dy in 0..module_size {
                    for dx in 0..module_size {
                        let px = x as u32 * module_size + dx;
                        let py = y as u32 * module_size + dy;
                        if px < size && py < size {
                            img.put_pixel(px, py, Rgba([0, 0, 0, 255]));
                        }
                    }
                }
            }
        }
    }

    Ok(img)
}

/// Масштабирует высоту штрихкода, сохраняя ширину
fn scale_barcode_height(img: &RgbaImage, target_height: u32) -> RgbaImage {
    let (width, current_height) = img.dimensions();

    if current_height == target_height {
        return img.clone();
    }

    // Создаём новое изображение с нужной высотой
    let mut scaled = ImageBuffer::new(width, target_height);

    // Заполняем белым фоном
    for pixel in scaled.pixels_mut() {
        *pixel = Rgba([255, 255, 255, 255]);
    }

    // Простое nearest-neighbor масштабирование по вертикали
    for x in 0..width {
        for y in 0..target_height {
            let src_y = (y * current_height) / target_height;
            let pixel = img.get_pixel(x, src_y);
            scaled.put_pixel(x, y, *pixel);
        }
    }

    scaled
}

/// Поворачивает изображение штрихкода согласно ориентации
pub fn rotate_barcode(img: &RgbaImage, orientation: Option<Orientation>) -> RgbaImage {
    match orientation {
        Some(Orientation::Rotated90) => image::imageops::rotate90(img),
        Some(Orientation::Rotated180) => image::imageops::rotate180(img),
        Some(Orientation::Rotated270) => image::imageops::rotate270(img),
        _ => img.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_code128_rendering() {
        let barcode = BarcodeElement {
            symbology: BarcodeSymbology::Code128,
            data: b"TEST123".to_vec(),
            module_width: Some(2),
            height: Some(100),
            ..Default::default()
        };

        let result = render_barcode(&barcode);
        if let Err(ref e) = result {
            eprintln!("Code128 error: {}", e);
        }
        assert!(result.is_ok());

        let img = result.unwrap();
        assert!(img.width() > 0);
        assert_eq!(img.height(), 100);
    }

    #[test]
    fn test_qr_code_rendering() {
        let barcode = BarcodeElement {
            symbology: BarcodeSymbology::QR,
            data: b"https://example.com".to_vec(),
            module_width: Some(4),
            ..Default::default()
        };

        let result = render_barcode(&barcode);
        assert!(result.is_ok());

        let img = result.unwrap();
        assert!(img.width() > 0);
        assert!(img.height() > 0);
        assert_eq!(img.width(), img.height()); // QR-коды квадратные
    }
}
