//! Barcode rendering utilities using rxing library.

use image::{ImageBuffer, Rgba, RgbaImage};
use rxing::oned::{CodaBarWriter, Code39Writer, Code128Writer, EAN13Writer, ITFWriter, UPCAWriter};
use rxing::qrcode::QRCodeWriter;
use rxing::{BarcodeFormat, Writer};

use crate::zebrash::elements::{BarcodeElement, BarcodeSymbology};

/// Renders a barcode element to an image using rxing library.
pub fn render_barcode(barcode: &BarcodeElement) -> Result<RgbaImage, String> {
    let module_width = barcode.module_width.unwrap_or(2);

    let default_height = match &barcode.symbology {
        BarcodeSymbology::Code128 => 200,
        BarcodeSymbology::QR => 100,
        _ => 100,
    };

    let height = barcode.height.unwrap_or(default_height);

    eprintln!("DEBUG barcode rendering:");
    eprintln!("  symbology: {:?}", barcode.symbology);
    eprintln!("  barcode.height field: {:?}", barcode.height);
    eprintln!("  using height: {}", height);
    eprintln!("  module_width: {}", module_width);
    eprintln!("  mode: {:?}", barcode.mode);
    eprintln!("  data length: {}", barcode.data.len());

    // Преобразуем данные в строку
    let data_str = String::from_utf8_lossy(&barcode.data);

    // Рендеринг с использованием rxing
    match &barcode.symbology {
        BarcodeSymbology::Code128 => render_code128(&data_str, module_width, height),
        BarcodeSymbology::Code39 => render_code39(&data_str, module_width, height),
        BarcodeSymbology::QR => render_qr(&data_str, module_width, height),
        BarcodeSymbology::Ean13 => render_ean13(&data_str, module_width, height),
        BarcodeSymbology::UpcA => render_upca(&data_str, module_width, height),
        BarcodeSymbology::Interleaved2of5 => render_itf(&data_str, module_width, height),
        BarcodeSymbology::Codabar => render_codabar(&data_str, module_width, height),
        _ => {
            // Fallback для неподдерживаемых типов
            eprintln!(
                "  ⚠️  Barcode type {:?} not yet implemented, using stub",
                barcode.symbology
            );
            render_stub_barcode(barcode, module_width, height)
        }
    }
}

/// Рендеринг Code128 через rxing с калибровкой под Zebra/Labelary
fn render_code128(data: &str, module_width: u32, height: u32) -> Result<RgbaImage, String> {
    let writer = Code128Writer;

    // Вычисляем ширину с калибровкой под Zebra/Labelary
    // Code128: ~11 модулей на символ, но Zebra использует коэффициент ~0.9
    // Эмпирическая калибровка: 792px (rxing default) → 712px (Labelary) = 0.899
    const ZEBRA_WIDTH_CALIBRATION: f32 = 0.9;
    let raw_width = data.len() as f32 * 11.0 * module_width as f32;
    let estimated_width = (raw_width * ZEBRA_WIDTH_CALIBRATION) as u32;
    let estimated_width = estimated_width.max(100);

    eprintln!("  [Code128] Encoding data: {}", data);
    eprintln!(
        "  [Code128] Raw width: {:.0}, calibrated: {}, height: {}",
        raw_width, estimated_width, height
    );

    // Кодируем штрихкод (rxing использует i32 для размеров)
    let matrix = writer
        .encode(
            data,
            &BarcodeFormat::CODE_128,
            estimated_width as i32,
            height as i32,
        )
        .map_err(|e| format!("Failed to encode Code128: {:?}", e))?;

    let actual_width = matrix.getWidth();
    let actual_height = matrix.getHeight();

    eprintln!(
        "  [Code128] Actual size from rxing: {} × {}",
        actual_width, actual_height
    );

    // Преобразуем BitMatrix в RgbaImage
    let mut img: RgbaImage = ImageBuffer::from_pixel(
        actual_width,
        actual_height,
        Rgba([255u8, 255u8, 255u8, 255u8]),
    );

    let black = Rgba([0u8, 0u8, 0u8, 255u8]);

    for y in 0..actual_height {
        for x in 0..actual_width {
            if matrix.get(x, y) {
                img.put_pixel(x, y, black);
            }
        }
    }

    Ok(img)
}

/// Рендеринг Code39 через rxing
fn render_code39(data: &str, module_width: u32, height: u32) -> Result<RgbaImage, String> {
    let writer = Code39Writer;

    // Code39: ~13 модулей на символ
    let estimated_width = (data.len() as u32 * 13 * module_width).max(100);

    eprintln!("  [Code39] Encoding data: {}", data);

    let matrix = writer
        .encode(
            data,
            &BarcodeFormat::CODE_39,
            estimated_width as i32,
            height as i32,
        )
        .map_err(|e| format!("Failed to encode Code39: {:?}", e))?;

    let actual_width = matrix.getWidth();
    let actual_height = matrix.getHeight();

    eprintln!(
        "  [Code39] Actual size: {} × {}",
        actual_width, actual_height
    );

    let mut img: RgbaImage = ImageBuffer::from_pixel(
        actual_width,
        actual_height,
        Rgba([255u8, 255u8, 255u8, 255u8]),
    );

    let black = Rgba([0u8, 0u8, 0u8, 255u8]);

    for y in 0..actual_height {
        for x in 0..actual_width {
            if matrix.get(x, y) {
                img.put_pixel(x, y, black);
            }
        }
    }

    Ok(img)
}

/// Рендеринг QR кода через rxing
fn render_qr(data: &str, module_width: u32, _height: u32) -> Result<RgbaImage, String> {
    let writer = QRCodeWriter;

    // QR код всегда квадратный, размер зависит от количества данных
    // Минимум: 21×21 модулей (Version 1)
    // Эмпирика: ~25 модулей на сторону для коротких данных
    let estimated_size = (25 * module_width).max(100);

    eprintln!("  [QR] Encoding data: {} ({} bytes)", data, data.len());
    eprintln!(
        "  [QR] Estimated size: {} × {} (module_width={})",
        estimated_size, estimated_size, module_width
    );

    // Кодируем QR код
    let matrix = writer
        .encode(
            data,
            &BarcodeFormat::QR_CODE,
            estimated_size as i32,
            estimated_size as i32,
        )
        .map_err(|e| format!("Failed to encode QR code: {:?}", e))?;

    let actual_width = matrix.getWidth();
    let actual_height = matrix.getHeight();

    eprintln!(
        "  [QR] Actual size from rxing: {} × {}",
        actual_width, actual_height
    );

    let mut img: RgbaImage = ImageBuffer::from_pixel(
        actual_width,
        actual_height,
        Rgba([255u8, 255u8, 255u8, 255u8]),
    );

    let black = Rgba([0u8, 0u8, 0u8, 255u8]);

    for y in 0..actual_height {
        for x in 0..actual_width {
            if matrix.get(x, y) {
                img.put_pixel(x, y, black);
            }
        }
    }

    Ok(img)
}

/// Fallback stub для неподдерживаемых типов штрихкодов
fn render_stub_barcode(
    barcode: &BarcodeElement,
    module_width: u32,
    height: u32,
) -> Result<RgbaImage, String> {
    let data_len = barcode.data.len().max(10);

    let width = match &barcode.symbology {
        BarcodeSymbology::QR => height, // Квадратный
        _ => (data_len as u32 * 10 * module_width).max(100),
    };

    let mut img: RgbaImage =
        ImageBuffer::from_pixel(width, height, Rgba([255u8, 255u8, 255u8, 255u8]));
    let black = Rgba([0u8, 0u8, 0u8, 255u8]);

    // Простой паттерн полос
    for x in 0..width {
        if (x / module_width).is_multiple_of(2) {
            for y in 0..height {
                img.put_pixel(x, y, black);
            }
        }
    }

    Ok(img)
}

/// Рендеринг EAN-13 через rxing
fn render_ean13(data: &str, module_width: u32, height: u32) -> Result<RgbaImage, String> {
    let writer = EAN13Writer;

    // EAN-13: фиксированная ширина ~95 модулей
    let estimated_width = (95 * module_width).max(100);

    eprintln!("  [EAN-13] Encoding data: {}", data);
    eprintln!(
        "  [EAN-13] Estimated width: {}, height: {}",
        estimated_width, height
    );

    let matrix = writer
        .encode(
            data,
            &BarcodeFormat::EAN_13,
            estimated_width as i32,
            height as i32,
        )
        .map_err(|e| format!("Failed to encode EAN-13: {:?}", e))?;

    let actual_width = matrix.getWidth();
    let actual_height = matrix.getHeight();

    eprintln!(
        "  [EAN-13] Actual size: {} × {}",
        actual_width, actual_height
    );

    let mut img: RgbaImage = ImageBuffer::from_pixel(
        actual_width,
        actual_height,
        Rgba([255u8, 255u8, 255u8, 255u8]),
    );

    let black = Rgba([0u8, 0u8, 0u8, 255u8]);

    for y in 0..actual_height {
        for x in 0..actual_width {
            if matrix.get(x, y) {
                img.put_pixel(x, y, black);
            }
        }
    }

    Ok(img)
}

/// Рендеринг UPC-A через rxing
fn render_upca(data: &str, module_width: u32, height: u32) -> Result<RgbaImage, String> {
    let writer = UPCAWriter::default();

    // UPC-A: фиксированная ширина ~95 модулей (как EAN-13)
    let estimated_width = (95 * module_width).max(100);

    eprintln!("  [UPC-A] Encoding data: {}", data);
    eprintln!(
        "  [UPC-A] Estimated width: {}, height: {}",
        estimated_width, height
    );

    let matrix = writer
        .encode(
            data,
            &BarcodeFormat::UPC_A,
            estimated_width as i32,
            height as i32,
        )
        .map_err(|e| format!("Failed to encode UPC-A: {:?}", e))?;

    let actual_width = matrix.getWidth();
    let actual_height = matrix.getHeight();

    eprintln!(
        "  [UPC-A] Actual size: {} × {}",
        actual_width, actual_height
    );

    let mut img: RgbaImage = ImageBuffer::from_pixel(
        actual_width,
        actual_height,
        Rgba([255u8, 255u8, 255u8, 255u8]),
    );

    let black = Rgba([0u8, 0u8, 0u8, 255u8]);

    for y in 0..actual_height {
        for x in 0..actual_width {
            if matrix.get(x, y) {
                img.put_pixel(x, y, black);
            }
        }
    }

    Ok(img)
}

/// Рендеринг Interleaved 2 of 5 через rxing
fn render_itf(data: &str, module_width: u32, height: u32) -> Result<RgbaImage, String> {
    let writer = ITFWriter;

    // ITF: ~14 модулей на пару символов
    let estimated_width = ((data.len() / 2).max(1) as u32 * 14 * module_width).max(100);

    eprintln!("  [ITF] Encoding data: {}", data);
    eprintln!(
        "  [ITF] Estimated width: {}, height: {}",
        estimated_width, height
    );

    let matrix = writer
        .encode(
            data,
            &BarcodeFormat::ITF,
            estimated_width as i32,
            height as i32,
        )
        .map_err(|e| format!("Failed to encode ITF: {:?}", e))?;

    let actual_width = matrix.getWidth();
    let actual_height = matrix.getHeight();

    eprintln!("  [ITF] Actual size: {} × {}", actual_width, actual_height);

    let mut img: RgbaImage = ImageBuffer::from_pixel(
        actual_width,
        actual_height,
        Rgba([255u8, 255u8, 255u8, 255u8]),
    );

    let black = Rgba([0u8, 0u8, 0u8, 255u8]);

    for y in 0..actual_height {
        for x in 0..actual_width {
            if matrix.get(x, y) {
                img.put_pixel(x, y, black);
            }
        }
    }

    Ok(img)
}

/// Рендеринг Codabar через rxing
fn render_codabar(data: &str, module_width: u32, height: u32) -> Result<RgbaImage, String> {
    let writer = CodaBarWriter;

    // Codabar: ~12 модулей на символ
    let estimated_width = (data.len() as u32 * 12 * module_width).max(100);

    eprintln!("  [Codabar] Encoding data: {}", data);
    eprintln!(
        "  [Codabar] Estimated width: {}, height: {}",
        estimated_width, height
    );

    let matrix = writer
        .encode(
            data,
            &BarcodeFormat::CODABAR,
            estimated_width as i32,
            height as i32,
        )
        .map_err(|e| format!("Failed to encode Codabar: {:?}", e))?;

    let actual_width = matrix.getWidth();
    let actual_height = matrix.getHeight();

    eprintln!(
        "  [Codabar] Actual size: {} × {}",
        actual_width, actual_height
    );

    let mut img: RgbaImage = ImageBuffer::from_pixel(
        actual_width,
        actual_height,
        Rgba([255u8, 255u8, 255u8, 255u8]),
    );

    let black = Rgba([0u8, 0u8, 0u8, 255u8]);

    for y in 0..actual_height {
        for x in 0..actual_width {
            if matrix.get(x, y) {
                img.put_pixel(x, y, black);
            }
        }
    }

    Ok(img)
}
