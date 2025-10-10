//! Barcode rendering utilities using rxing library.

use image::{ImageBuffer, Rgba, RgbaImage};
use rxing::oned::{CodaBarWriter, Code39Writer, Code128Writer, EAN13Writer, ITFWriter, UPCAWriter};
use rxing::qrcode::QRCodeWriter;
use rxing::{BarcodeFormat, Writer};

use crate::elements::{BarcodeElement, BarcodeSymbology};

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
        BarcodeSymbology::Code128 => {
            let mode = barcode.mode.as_deref();
            render_code128_with_mode(&data_str, module_width, height, mode)
        }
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

/// Рендеринг Code128 с поддержкой режимов A/D/N/U
///
/// # Режимы Code128
///
/// - **Mode A**: Принудительно использует Code Set A (uppercase, digits, control chars).
///   Устанавливает `ForceCodeSet = "A"` в hints для rxing.
///
/// - **Mode D**: Режим по умолчанию с автоматическим выбором оптимального Code Set.
///   rxing автоматически выбирает между A/B/C для минимизации ширины штрихкода.
///
/// - **Mode N**: Normal mode - аналогично D, с автоматическим выбором Code Set.
///   rxing использует те же эвристики, что и для режима D.
///
/// - **Mode U**: UCC/EAN-128 mode - добавляет FNC1 в начало данных.
///   FNC1 (символ `\u{00f1}`) указывает на использование GS1 Application Identifiers.
///
/// # ZPL Escape-последовательности
///
/// Функция обрабатывает следующие ZPL escape-коды:
/// - `>;` → FNC1 (`\u{00f1}`) - используется в GS1 штрихкодах
/// - `>:` → FNC2 (`\u{00f2}`)
/// - `>5` → FNC3 (`\u{00f3}`)
/// - `>7` → FNC4 (`\u{00f4}`)
/// - `>6` → SHIFT (удаляется, так как rxing автоматически управляет переключениями)
/// - `>8` → FNC1 (альтернативная форма)
/// - `>9` → CodeB (удаляется, так как rxing автоматически управляет переключениями)
///
/// # Примеры
///
/// ```ignore
/// // Mode A с FNC1
/// render_code128_with_mode(">;123456", 2, 100, Some("A"))
///
/// // Mode U автоматически добавляет FNC1
/// render_code128_with_mode("123456", 2, 100, Some("U"))
/// ```
fn render_code128_with_mode(
    data: &str,
    module_width: u32,
    height: u32,
    mode: Option<&str>,
) -> Result<RgbaImage, String> {
    use rxing::EncodeHints;

    let writer = Code128Writer;

    // Обработка ZPL escape-последовательностей и преобразование в Unicode символы rxing
    let processed_data = preprocess_code128_data(data, mode);

    eprintln!("  [Code128] Original data: {}", data);
    eprintln!("  [Code128] Mode: {:?}", mode);
    eprintln!("  [Code128] Processed data: {}", processed_data);

    // Вычисляем ширину с калибровкой под Zebra/Labelary
    // Code128: ~11 модулей на символ, но Zebra использует коэффициент ~0.9
    // Эмпирическая калибровка: 792px (rxing default) → 712px (Labelary) = 0.899
    const ZEBRA_WIDTH_CALIBRATION: f32 = 0.9;
    let raw_width = processed_data.len() as f32 * 11.0 * module_width as f32;
    let estimated_width = (raw_width * ZEBRA_WIDTH_CALIBRATION) as u32;
    let estimated_width = estimated_width.max(100);

    eprintln!(
        "  [Code128] Raw width: {:.0}, calibrated: {}, height: {}",
        raw_width, estimated_width, height
    );

    // Настраиваем hints для принудительного использования определенного Code Set
    let mut hints = EncodeHints::default();

    // Устанавливаем принудительный Code Set для режима A
    if let Some("A") = mode {
        hints.ForceCodeSet = Some("A".to_string());
        eprintln!("  [Code128] Forcing Code Set A");
    }

    // Кодируем штрихкод (rxing использует i32 для размеров)
    let matrix = writer
        .encode_with_hints(
            &processed_data,
            &BarcodeFormat::CODE_128,
            estimated_width as i32,
            height as i32,
            &hints,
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

/// Обработка ZPL escape-последовательностей для Code128
///
/// Преобразует ZPL escape-коды (например, `>;`) в Unicode символы, которые понимает rxing.
/// Также добавляет FNC1 для режима U (UCC/EAN-128).
///
/// # ZPL Escape-последовательности
///
/// | ZPL Code | Значение | rxing Unicode | Описание |
/// |----------|----------|---------------|-----------|
/// | `>;` | FNC1 | `\u{00f1}` | GS1 Application Identifier separator |
/// | `>8` | FNC1 | `\u{00f1}` | Альтернативная форма FNC1 |
/// | `>:` | FNC2 | `\u{00f2}` | Message Append |
/// | `>5` | FNC3 | `\u{00f3}` | Initialize/Reset |
/// | `>7` | FNC4 | `\u{00f4}` | Extended ASCII |
/// | `>6` | SHIFT | (удаляется) | Временное переключение Code Set |
/// | `>9` | CodeB | (удаляется) | Переключение на Code Set B |
///
/// # Режим U (UCC/EAN-128)
///
/// Для режима U функция автоматически добавляет FNC1 в начало данных,
/// что является требованием для GS1-128 штрихкодов.
///
/// # Примеры
///
/// ```ignore
/// // Escape-последовательность FNC1
/// preprocess_code128_data(">;123456", None)  // → "\u{00f1}123456"
///
/// // Режим U добавляет FNC1
/// preprocess_code128_data("123456", Some("U"))  // → "\u{00f1}123456"
///
/// // SHIFT удаляется
/// preprocess_code128_data("ABC>6DEF", None)  // → "ABCDEF"
///
/// // FNC4 преобразуется
/// preprocess_code128_data(">7DATA", None)  // → "\u{00f4}DATA"
/// ```
fn preprocess_code128_data(data: &str, mode: Option<&str>) -> String {
    let mut result = String::new();

    // Для режима A (Automatic) escape-последовательности обрабатываются как литеральные символы
    // В field_separator.rs они уже не были обработаны, поэтому здесь тоже не обрабатываем
    if matches!(mode, Some("A")) {
        return data.to_string();
    }

    // Для режима U (UCC/EAN-128) добавляем FNC1 в начало
    if let Some("U") = mode {
        result.push('\u{00f1}'); // FNC1
    }

    let chars: Vec<char> = data.chars().collect();
    let mut i = 0;

    while i < chars.len() {
        if chars[i] == '>' && i + 1 < chars.len() {
            // Обработка ZPL escape-последовательностей
            match chars[i + 1] {
                ';' => {
                    // >; = FNC1 в ZPL
                    result.push('\u{00f1}');
                    i += 2;
                }
                ':' => {
                    // >: = FNC2 в ZPL
                    result.push('\u{00f2}');
                    i += 2;
                }
                '5' => {
                    // >5 = FNC3 в ZPL
                    result.push('\u{00f3}');
                    i += 2;
                }
                '6' => {
                    // >6 = SHIFT или FNC4 в ZPL
                    // В Code128 это обычно используется для переключения между наборами
                    // Пока пропускаем, так как rxing автоматически управляет переключениями
                    i += 2;
                }
                '7' => {
                    // >7 = FNC4 в ZPL
                    result.push('\u{00f4}');
                    i += 2;
                }
                '8' => {
                    // >8 = FNC1 (альтернативная форма)
                    result.push('\u{00f1}');
                    i += 2;
                }
                '9' => {
                    // >9 = Code Set B переключение в ZPL
                    // rxing автоматически управляет переключениями между Code Sets,
                    // поэтому пропускаем эту команду
                    i += 2;
                }
                _ => {
                    // Неизвестная escape-последовательность, копируем как есть
                    result.push(chars[i]);
                    i += 1;
                }
            }
        } else {
            result.push(chars[i]);
            i += 1;
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_preprocess_code128_data_mode_u_adds_fnc1() {
        let data = "123456789";
        let result = preprocess_code128_data(data, Some("U"));

        // Должно начинаться с FNC1 (U+00F1)
        assert!(result.starts_with('\u{00f1}'));
        assert!(result.ends_with("123456789"));
    }

    #[test]
    fn test_preprocess_code128_data_fnc1_escape() {
        let data = ">;123456789";
        let result = preprocess_code128_data(data, None);

        // >; должно преобразоваться в FNC1
        assert!(result.starts_with('\u{00f1}'));
        assert!(result.ends_with("123456789"));
    }

    #[test]
    fn test_preprocess_code128_data_fnc2_escape() {
        let data = ">:TEST";
        let result = preprocess_code128_data(data, None);

        // >: должно преобразоваться в FNC2
        assert!(result.starts_with('\u{00f2}'));
        assert!(result.ends_with("TEST"));
    }

    #[test]
    fn test_preprocess_code128_data_fnc3_escape() {
        let data = ">5ABC";
        let result = preprocess_code128_data(data, None);

        // >5 должно преобразоваться в FNC3
        assert!(result.starts_with('\u{00f3}'));
        assert!(result.ends_with("ABC"));
    }

    #[test]
    fn test_preprocess_code128_data_shift_removed() {
        let data = "ABC>6DEF";
        let result = preprocess_code128_data(data, None);

        // >6 (SHIFT) должно быть удалено
        assert_eq!(result, "ABCDEF");
    }

    #[test]
    fn test_preprocess_code128_data_mode_a_no_fnc1() {
        let data = "123456789";
        let result = preprocess_code128_data(data, Some("A"));

        // Mode A не должен добавлять FNC1
        assert_eq!(result, "123456789");
    }

    #[test]
    fn test_preprocess_code128_data_mode_d_no_fnc1() {
        let data = "123456789";
        let result = preprocess_code128_data(data, Some("D"));

        // Mode D не должен добавлять FNC1 (это делается автоматически через другой механизм)
        assert_eq!(result, "123456789");
    }

    #[test]
    fn test_preprocess_code128_data_multiple_escapes() {
        let data = ">;12>634";
        let result = preprocess_code128_data(data, None);

        // >; → FNC1, >6 → удалено
        assert!(result.starts_with('\u{00f1}'));
        assert_eq!(result, "\u{00f1}1234");
    }

    #[test]
    fn test_preprocess_code128_data_mode_u_with_fnc1_escape() {
        let data = ">;123456789";
        let result = preprocess_code128_data(data, Some("U"));

        // Mode U добавляет FNC1 в начало, и >; также преобразуется в FNC1
        assert!(result.starts_with('\u{00f1}'));
        // Должно быть два FNC1: один от режима U, один от >;
        let fnc1_count = result.chars().filter(|&c| c == '\u{00f1}').count();
        assert_eq!(fnc1_count, 2);
    }

    #[test]
    fn test_preprocess_code128_data_fnc4_escape() {
        let data = ">7DATA";
        let result = preprocess_code128_data(data, None);

        // >7 должно преобразоваться в FNC4
        assert!(result.starts_with('\u{00f4}'));
        assert!(result.ends_with("DATA"));
    }

    #[test]
    fn test_preprocess_code128_data_codeb_removed() {
        let data = "ABC>9DEF";
        let result = preprocess_code128_data(data, None);

        // >9 (Code Set B) должно быть удалено, так как rxing управляет переключениями
        assert_eq!(result, "ABCDEF");
    }

    #[test]
    fn test_preprocess_code128_data_all_escapes() {
        let data = ">;>:>5>6>7>8>9TEST";
        let result = preprocess_code128_data(data, None);

        // Проверяем что все escape-последовательности обработаны
        // >; → FNC1, >: → FNC2, >5 → FNC3, >6 → удалено, >7 → FNC4, >8 → FNC1, >9 → удалено
        assert!(result.starts_with('\u{00f1}')); // FNC1
        assert!(result.contains('\u{00f2}')); // FNC2
        assert!(result.contains('\u{00f3}')); // FNC3
        assert!(result.contains('\u{00f4}')); // FNC4
        assert!(result.ends_with("TEST"));
        
        // Должно быть два FNC1 (от >; и от >8)
        let fnc1_count = result.chars().filter(|&c| c == '\u{00f1}').count();
        assert_eq!(fnc1_count, 2);
    }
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
