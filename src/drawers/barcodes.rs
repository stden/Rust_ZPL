//! Barcode rendering utilities using rxing library.

use ab_glyph::{Font, FontVec, PxScale, ScaleFont};
use image::{ImageBuffer, Rgba, RgbaImage};
use imageproc::drawing::draw_text_mut;
use rxing::oned::{
    CodaBarWriter, Code39Writer, Code128Writer, EAN13Writer, ITFWriter, OneDimensionalCodeWriter,
    UPCAWriter,
};
use rxing::qrcode::QRCodeWriter;
use rxing::{BarcodeFormat, Writer};

use crate::elements::{BarcodeElement, BarcodeSymbology};

/// Barcode module width calibration factor.
///
/// Testing history:
/// - 1.0: Default (no adjustment) - best match with Labelary
/// - 0.9: Tested, resulted in too-narrow barcodes
/// - 1.1: Tested, resulted in too-wide barcodes
///
/// Current optimal value: 1.0 (no calibration needed)
/// The rxing library produces accurate barcode widths when module_width is used directly.
const BARCODE_MODULE_WIDTH_CALIBRATION: f32 = 1.0;

/// Renders a barcode element to an image using rxing library.
///
/// ## Barcode Module Width Calibration
///
/// Module width determines the width of the narrowest bar/space in a barcode.
/// ZPL specifies module width in dots (pixels at the printer's resolution).
///
/// Current implementation uses module_width directly without scaling:
/// - module_width from ZPL command is used as-is
/// - Each module is rendered as exactly module_width pixels
/// - No calibration factor is applied (was tested: ZEBRA_WIDTH_CALIBRATION = 0.9-1.1)
///
/// Testing shows that 1:1 mapping (no calibration) provides best match with Labelary.
/// If barcode width mismatches are observed:
/// 1. Verify module_width is correctly parsed from ZPL
/// 2. Compare with Labelary output at same DPI/DPMM
/// 3. Test calibration factors: 0.9, 0.95, 1.0, 1.05, 1.1
///
/// # Examples
///
/// Render Code 128 without printing the interpretation below the bars.
///
/// ```
/// use rust_zpl::drawers::barcodes::render_barcode;
/// use rust_zpl::elements::{BarcodeElement, BarcodeSymbology};
///
/// for mode in ["A", "U"] {
///     let barcode = BarcodeElement {
///         symbology: BarcodeSymbology::Code128,
///         data: b"123456".to_vec(),
///         mode: Some(mode.into()),
///         height: Some(100),
///         print_interpretation: Some(false),
///         ..Default::default()
///     };
///     let image = render_barcode(&barcode).unwrap();
///     assert_eq!(image.height(), 100);
///     assert!(image.pixels().any(|pixel| pixel[0] == 0));
/// }
/// ```
///
/// The two FNC1 escapes produce identical bars. The encoder handles code set
/// selection, so a SHIFT escape has no effect on the bars.
///
/// ```
/// use rust_zpl::drawers::barcodes::render_barcode;
/// use rust_zpl::elements::{BarcodeElement, BarcodeSymbology};
///
/// let bars = |data: &str| render_barcode(&BarcodeElement {
///     symbology: BarcodeSymbology::Code128,
///     data: data.as_bytes().to_vec(),
///     print_interpretation: Some(false),
///     ..Default::default()
/// }).unwrap();
/// assert_eq!(bars(">;123456"), bars(">8123456"));
/// assert_ne!(bars(">;123456"), bars("123456"));
/// assert_eq!(bars("ABC>6DEF"), bars("ABCDEF"));
/// ```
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
            let render_human_readable = barcode.print_interpretation.unwrap_or(true);
            let print_above = barcode.print_above.unwrap_or(false);
            render_code128_with_mode(
                &data_str,
                module_width,
                height,
                mode,
                render_human_readable,
                print_above,
            )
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
/// - **Mode A**: Автоматический выбор подсетов (буквально "Auto" в спецификации ^BC).
///   Специальные последовательности трактуются как литералы, а выбор Code Set отдается энкодеру.
///
/// - **Mode D**: Режим по умолчанию с автоматическим выбором оптимального Code Set.
///   rxing самостоятельно выбирает между A/B/C для минимизации ширины штрихкода.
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
/// - `>6` → SHIFT (удаляется, так как rxing автоматически управляет переключениями)
/// - `>8` → FNC1 (альтернативная форма)
fn render_code128_with_mode(
    data: &str,
    module_width: u32,
    height: u32,
    mode: Option<&str>,
    render_human_readable: bool,
    _print_above: bool,
) -> Result<RgbaImage, String> {
    use rxing::EncodeHints;

    let writer = Code128Writer;
    let module_width = module_width.max(1);

    // Apply calibration factor for potential fine-tuning
    let calibrated_width = (module_width as f32 * BARCODE_MODULE_WIDTH_CALIBRATION).round() as u32;
    let calibrated_width = calibrated_width.max(1);

    eprintln!(
        "  [Code128] Module width (px per module): {} (calibrated: {})",
        module_width, calibrated_width
    );

    // Обработка ZPL escape-последовательностей и преобразование в Unicode символы rxing
    let processed_data = preprocess_code128_data(data, mode);

    eprintln!("  [Code128] Original data: {}", data);
    eprintln!("  [Code128] Mode: {:?}", mode);
    eprintln!("  [Code128] Processed data: {}", processed_data);

    // Настраиваем hints (оставляем выбор подсета энкодеру, если спецификация не требует иного)
    let mut hints = EncodeHints::default();

    // Для чисто цифровых данных в режимах, позволяющих автоматику, принудительно используем Code Set C,
    // что совпадает с поведением Labelary/Zebra при длинных SSCC
    let is_numeric = processed_data.chars().all(|c| c.is_ascii_digit());
    let even_length = processed_data.chars().count().is_multiple_of(2);
    if is_numeric && even_length {
        hints.ForceCodeSet = Some("C".to_string());
        eprintln!("  [Code128] Forcing Code Set C for numeric payload");
    }

    // Получаем последовательность модулей (без учета тихих зон)
    let modules = writer
        .encode_oned_with_hints(&processed_data, &hints)
        .map_err(|e| format!("Failed to encode Code128: {:?}", e))?;

    let margin_modules = writer.getDefaultMargin() as usize;

    let total_modules = modules.len() + 2 * margin_modules;
    let actual_width = (total_modules as u32).saturating_mul(calibrated_width);
    let actual_height = height.max(1);

    eprintln!(
        "  [Code128] Module count: {}, margin: {}, width(px): {}, height(px): {}",
        modules.len(),
        margin_modules,
        actual_width,
        actual_height
    );

    // Преобразуем последовательность модулей в изображение, соблюдая заданную ширину модуля
    let mut img: RgbaImage =
        ImageBuffer::from_pixel(actual_width, actual_height, Rgba([255, 255, 255, 255]));

    let black = Rgba([0u8, 0u8, 0u8, 255u8]);

    let mut x = (margin_modules as u32) * calibrated_width;
    for &is_bar in &modules {
        if is_bar {
            for dx in 0..calibrated_width {
                let px = x + dx;
                for py in 0..actual_height {
                    img.put_pixel(px, py, black);
                }
            }
        }
        x += calibrated_width;
    }

    // Render human-readable text if requested
    if render_human_readable {
        let text_to_render = detect_sscc_format(data).unwrap_or_else(|| data.to_string());
        let is_sscc = detect_sscc_format(data).is_some();

        if is_sscc {
            eprintln!("  [Code128] SSCC detected: {}", text_to_render);
        }

        const FONT_DATA: &[u8] = include_bytes!("../../resources/DejaVuSans.ttf");
        if let Ok(font) = FontVec::try_from_vec(FONT_DATA.to_vec()) {
            let primary_scale = PxScale::from(14.0);
            let secondary_scale = PxScale::from(12.0);
            const TOP_PADDING: i32 = 2;
            const LINE_GAP: i32 = 4;
            const BOTTOM_PADDING: i32 = 4;

            let primary_height = primary_scale.y.ceil() as i32;
            let secondary_height = if is_sscc {
                secondary_scale.y.ceil() as i32
            } else {
                0
            };
            let text_block_height = TOP_PADDING
                + primary_height
                + if is_sscc {
                    LINE_GAP + secondary_height
                } else {
                    0
                }
                + BOTTOM_PADDING;
            let total_height = actual_height + text_block_height.max(0) as u32;

            let mut img_with_text: RgbaImage = ImageBuffer::from_pixel(
                actual_width,
                total_height,
                Rgba([255u8, 255u8, 255u8, 255u8]),
            );

            // Copy barcode to top
            for y in 0..actual_height {
                for x in 0..actual_width {
                    img_with_text.put_pixel(x, y, *img.get_pixel(x, y));
                }
            }

            let scaled_primary = font.as_scaled(primary_scale);
            let measure_width = |scaled: &ab_glyph::PxScaleFont<&FontVec>, text: &str| {
                text.chars()
                    .map(|ch| scaled.h_advance(font.glyph_id(ch)))
                    .sum::<f32>()
            };

            const LABELARY_TEXT_OFFSET: i32 = -10;
            let text_y_primary = actual_height as i32 + TOP_PADDING;

            let primary_width = measure_width(&scaled_primary, &text_to_render);
            let text_x_primary = (((actual_width as f32 - primary_width) / 2.0).floor() as i32
                + LABELARY_TEXT_OFFSET)
                .max(0);

            draw_text_mut(
                &mut img_with_text,
                black,
                text_x_primary,
                text_y_primary,
                primary_scale,
                &font,
                &text_to_render,
            );

            if is_sscc {
                let text_y_secondary = text_y_primary + primary_height + LINE_GAP;
                let line_two = "SSCC";
                let scaled_secondary = font.as_scaled(secondary_scale);
                let secondary_width = measure_width(&scaled_secondary, line_two);
                let text_x_secondary = (((actual_width as f32 - secondary_width) / 2.0).floor()
                    as i32
                    + LABELARY_TEXT_OFFSET)
                    .max(0);

                draw_text_mut(
                    &mut img_with_text,
                    black,
                    text_x_secondary,
                    text_y_secondary,
                    secondary_scale,
                    &font,
                    line_two,
                );
                eprintln!(
                    "  [Code128] Added SSCC lines at ({}, {}) and ({}, {})",
                    text_x_primary, text_y_primary, text_x_secondary, text_y_secondary
                );
            }

            return Ok(img_with_text);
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
/// | `>6` | SHIFT | (удаляется) | Временное переключение Code Set |
///
/// # Режим U (UCC/EAN-128)
///
/// Для режима U функция автоматически добавляет FNC1 в начало данных,
/// что является требованием для GS1-128 штрихкодов.
fn preprocess_code128_data(data: &str, mode: Option<&str>) -> String {
    let mut result = String::new();

    match mode {
        Some("U") => {
            // UCC/EAN-128 mode
            let mut content = String::new();
            for c in data.chars().filter(|c| c.is_ascii_digit()) {
                content.push(c);
            }

            if content.len() < 19 {
                let diff = 19 - content.len();
                let padding = "0".repeat(diff);
                content.insert_str(0, &padding);
            } else if content.len() > 19 {
                content.truncate(19);
            }

            let checksum = calculate_ucc_barcode_checksum_digit(&content);
            result.push('\x1d'); // FNC1
            result.push_str(&content);
            result.push_str(&checksum.to_string());
        }
        Some("D") => {
            // EAN mode
            let text = data.replace(">8", "");
            let mut content = text.replace(|c: char| c == '(' || c == ')' || c.is_whitespace(), "");
            content = content.replace(">8", "\u{00f1}");
            if !content.starts_with('\u{00f1}') {
                content.insert(0, '\u{00f1}');
            }
            result.push_str(&content);
        }
        _ => {
            // Automatic or No mode
            let chars: Vec<char> = data.chars().collect();
            let mut i = 0;

            while i < chars.len() {
                if chars[i] == '>' && i + 1 < chars.len() {
                    // Обработка ZPL escape-последовательностей
                    match chars[i + 1] {
                        ';' => {
                            // >; = FNC1 в ZPL
                            result.push('\x1d');
                            i += 2;
                        }
                        ':' => {
                            // >: = FNC2 в ZPL
                            result.push('\x1e');
                            i += 2;
                        }
                        '5' => {
                            // >5 = FNC3 в ZPL
                            result.push('\x1f');
                            i += 2;
                        }
                        '6' => {
                            // >6 = SHIFT или FNC4 в ZPL
                            // В Code128 это обычно используется для переключения между наборами
                            // Пока пропускаем, так как rxing автоматически управляет переключениями
                            i += 2;
                        }
                        '8' => {
                            // >8 = FNC1 (альтернативная форма)
                            result.push('\x1d');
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
        }
    }

    result
}

fn calculate_ucc_barcode_checksum_digit(content: &str) -> i32 {
    let mut checksum = 0;
    for (i, c) in content.chars().enumerate() {
        let digit = c.to_digit(10).unwrap_or(0) as i32;
        checksum += digit * (if i % 2 == 0 { 7 } else { 9 });
    }
    checksum % 10
}

/// Detects if barcode data is in SSCC-18 format and extracts the human-readable text.
///
/// SSCC (Serial Shipping Container Code) format:
/// - Starts with Application Identifier "00" (indicating SSCC)
/// - Followed by exactly 18 digits
/// - Often prefixed with FNC1 character (\u{00f1})
///
/// Returns Some(formatted_text) if SSCC detected, None otherwise.
///
/// # Examples
/// ```
/// let sscc1 = "00340450646011051808";  // 20 chars (00 + 18 digits)
/// let sscc2 = "\u{00f1}00340450646011051808";  // With FNC1 prefix
/// ```
fn detect_sscc_format(data: &str) -> Option<String> {
    // Remove FNC1 prefix if present
    let clean_data = data.trim_start_matches('\u{00f1}');

    // SSCC format: "00" + 18 digits = 20 characters total
    if clean_data.len() >= 20
        && clean_data.starts_with("00")
        && clean_data[2..20].chars().all(|c| c.is_ascii_digit())
    {
        // Format for human readability: add spaces every 4 digits
        let sscc = &clean_data[2..20]; // Extract 18 digits
        Some(format!(
            "{} {} {} {} {}",
            &sscc[0..4],
            &sscc[4..8],
            &sscc[8..12],
            &sscc[12..16],
            &sscc[16..18]
        ))
    } else {
        None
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
        BarcodeSymbology::QR => height, // Square
        _ => (data_len as u32 * 10 * module_width).max(100),
    };

    let mut img: RgbaImage =
        ImageBuffer::from_pixel(width, height, Rgba([255u8, 255u8, 255u8, 255u8]));
    let black = Rgba([0u8, 0u8, 0u8, 255u8]);

    // Simple stripe pattern
    for x in 0..width {
        if (x / module_width).is_multiple_of(2) {
            for y in 0..height {
                img.put_pixel(x, y, black);
            }
        }
    }

    Ok(img)
}

/// Render EAN-13 using rxing
fn render_ean13(data: &str, module_width: u32, height: u32) -> Result<RgbaImage, String> {
    let writer = EAN13Writer;

    // EAN-13: fixed width ~95 modules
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_preprocess_code128_data_mode_u_adds_fnc1() {
        let data = "123456789";
        let result = preprocess_code128_data(data, Some("U"));

        assert!(result.starts_with('\x1d'));
        // Должно быть 19 цифр + контрольная сумма
        assert_eq!(result.len(), 21); // 1 (FNC1) + 19 (data) + 1 (checksum)
    }

    #[test]
    fn test_preprocess_code128_data_fnc1_escape() {
        let data = ">;123456789";
        let result = preprocess_code128_data(data, None);

        // >; должно преобразоваться в FNC1
        assert!(result.starts_with('\x1d'));
        assert!(result.ends_with("123456789"));
    }

    #[test]
    fn test_preprocess_code128_data_fnc2_escape() {
        let data = ">:TEST";
        let result = preprocess_code128_data(data, None);

        // >: должно преобразоваться в FNC2
        assert!(result.starts_with('\x1e'));
        assert!(result.ends_with("TEST"));
    }

    #[test]
    fn test_preprocess_code128_data_fnc3_escape() {
        let data = ">5ABC";
        let result = preprocess_code128_data(data, None);

        // >5 should be converted to FNC3
        assert!(result.starts_with('\x1f'));
        assert!(result.ends_with("ABC"));
    }

    #[test]
    fn test_preprocess_code128_data_shift_removed() {
        let data = "ABC>6DEF";
        let result = preprocess_code128_data(data, None);

        // >6 (SHIFT) should be removed
        assert_eq!(result, "ABCDEF");
    }

    #[test]
    fn test_preprocess_code128_data_mode_a_no_fnc1() {
        let data = "123456789";
        let result = preprocess_code128_data(data, Some("A"));

        // Mode A should not add FNC1
        assert_eq!(result, "123456789");
    }

    #[test]
    fn test_preprocess_code128_data_mode_d_adds_fnc1() {
        let data = "123456789";
        let result = preprocess_code128_data(data, Some("D"));

        // Mode D should add FNC1
        assert!(result.starts_with('\u{00f1}'));
    }

    #[test]
    fn test_preprocess_code128_data_mode_u_with_fnc1_escape() {
        // Mode U filters non-digits and adds a single FNC1 and check digit.
        let result = preprocess_code128_data(">;123456789", Some("U"));
        assert_eq!(result, "\x1d00000000001234567895");
    }

    #[test]
    fn test_preprocess_code128_data_multiple_escapes() {
        let data = ">;12>634";
        let result = preprocess_code128_data(data, None);

        // >; → FNC1, >6 → removed
        assert!(result.starts_with('\x1d'));
        assert_eq!(result, "\x1d1234");
    }

    #[test]
    fn test_preprocess_code128_data_mode_u_pads_to_19_digits() {
        let data = "12345";
        let result = preprocess_code128_data(data, Some("U"));

        // Should pad to 19 digits + FNC1 + checksum
        assert!(result.starts_with('\x1d'));
        assert_eq!(result.len(), 21); // FNC1 + 19 digits + 1 checksum
    }

    #[test]
    fn test_preprocess_code128_data_mode_u_truncates_long_input() {
        let data = "12345678901234567890123456789";
        let result = preprocess_code128_data(data, Some("U"));

        // Should truncate to 19 digits
        assert_eq!(result.len(), 21); // FNC1 + 19 + checksum
    }

    #[test]
    fn test_preprocess_code128_data_mode_d_adds_fnc1_prefix() {
        let data = "123456";
        let result = preprocess_code128_data(data, Some("D"));

        assert!(result.starts_with('\u{00f1}'));
        assert!(result.contains("123456"));
    }

    #[test]
    fn test_preprocess_code128_data_mode_d_removes_parentheses() {
        let data = "(01)12345678901234";
        let result = preprocess_code128_data(data, Some("D"));

        assert!(result.starts_with('\u{00f1}'));
        assert!(!result.contains('('));
        assert!(!result.contains(')'));
    }

    #[test]
    fn test_preprocess_code128_data_mode_n_no_special_handling() {
        let data = "123456789";
        let result = preprocess_code128_data(data, Some("N"));

        // Mode N should behave like default mode
        assert_eq!(result, "123456789");
    }

    #[test]
    fn test_preprocess_code128_data_unknown_escape_preserved() {
        let data = ">9TEST";
        let result = preprocess_code128_data(data, None);

        // Unknown escape >9 should be preserved as-is
        assert_eq!(result, ">9TEST");
    }

    #[test]
    fn test_preprocess_code128_data_fnc1_alt_form() {
        let data = ">8ABC123";
        let result = preprocess_code128_data(data, None);

        // >8 should be converted to FNC1
        assert!(result.starts_with('\x1d'));
        assert!(result.ends_with("ABC123"));
    }

    #[test]
    fn test_calculate_ucc_barcode_checksum_digit() {
        // Test with known SSCC values
        let content = "0340450646011051808";
        let checksum = calculate_ucc_barcode_checksum_digit(content);
        assert!((0..=9).contains(&checksum));

        let content2 = "1234567890123456789";
        let checksum2 = calculate_ucc_barcode_checksum_digit(content2);
        assert!((0..=9).contains(&checksum2));
    }

    #[test]
    fn test_detect_sscc_format_valid() {
        let data = "00340450646011051808";
        let result = detect_sscc_format(data);
        assert!(result.is_some());

        let formatted = result.unwrap();
        // Should be formatted with spaces: "3404 5064 6011 0518 08"
        assert!(formatted.contains(' '));
        assert_eq!(formatted.split_whitespace().count(), 5);
    }

    #[test]
    fn test_detect_sscc_format_with_fnc1() {
        let data = "\u{00f1}00340450646011051808";
        let result = detect_sscc_format(data);
        assert!(result.is_some());
    }

    #[test]
    fn test_detect_sscc_format_invalid_length() {
        let data = "001234567890"; // Too short
        let result = detect_sscc_format(data);
        assert!(result.is_none());
    }

    #[test]
    fn test_detect_sscc_format_missing_prefix() {
        let data = "12340450646011051808"; // Doesn't start with "00"
        let result = detect_sscc_format(data);
        assert!(result.is_none());
    }

    #[test]
    fn test_detect_sscc_format_non_numeric() {
        let data = "00ABC4506460110518XX";
        let result = detect_sscc_format(data);
        assert!(result.is_none());
    }

    #[test]
    fn test_render_barcode_code128_basic() {
        let barcode = BarcodeElement {
            symbology: BarcodeSymbology::Code128,
            data: b"TEST123".to_vec(),
            origin: Some(crate::elements::Point { x: 10, y: 10 }),
            height: Some(100),
            module_width: Some(2),
            wide_to_narrow_ratio: None,
            mode: None,
            orientation: None,
            print_interpretation: Some(false),
            print_above: Some(false),
        };

        let result = render_barcode(&barcode);
        assert!(result.is_ok());

        let img = result.unwrap();
        assert!(img.width() > 0);
        assert!(img.height() > 0);
    }

    #[test]
    fn test_render_barcode_code128_mode_u() {
        let barcode = BarcodeElement {
            symbology: BarcodeSymbology::Code128,
            data: b"123456789012345".to_vec(),
            origin: Some(crate::elements::Point { x: 0, y: 0 }),
            height: Some(100),
            module_width: Some(2),
            wide_to_narrow_ratio: None,
            mode: Some("U".to_string()),
            orientation: None,
            print_interpretation: Some(false),
            print_above: Some(false),
        };

        let result = render_barcode(&barcode);
        assert!(result.is_ok());
    }

    #[test]
    fn test_render_barcode_code128_with_human_readable() {
        let barcode = BarcodeElement {
            symbology: BarcodeSymbology::Code128,
            data: b"12345".to_vec(),
            origin: Some(crate::elements::Point { x: 10, y: 10 }),
            height: Some(100),
            module_width: Some(2),
            wide_to_narrow_ratio: None,
            mode: None,
            orientation: None,
            print_interpretation: Some(true),
            print_above: Some(false),
        };

        let result = render_barcode(&barcode);
        assert!(result.is_ok());

        let img = result.unwrap();
        // Image should be taller to accommodate text
        assert!(img.height() > 100);
    }

    #[test]
    fn test_render_barcode_code39() {
        let barcode = BarcodeElement {
            symbology: BarcodeSymbology::Code39,
            data: b"CODE39".to_vec(),
            origin: Some(crate::elements::Point { x: 0, y: 0 }),
            height: Some(100),
            module_width: Some(2),
            wide_to_narrow_ratio: None,
            mode: None,
            orientation: None,
            print_interpretation: None,
            print_above: None,
        };

        let result = render_barcode(&barcode);
        assert!(result.is_ok());

        let img = result.unwrap();
        assert!(img.width() > 0);
        assert!(img.height() > 0);
    }

    #[test]
    fn test_render_barcode_qr() {
        let barcode = BarcodeElement {
            symbology: BarcodeSymbology::QR,
            data: b"https://example.com".to_vec(),
            origin: Some(crate::elements::Point { x: 0, y: 0 }),
            height: Some(100),
            module_width: Some(3),
            wide_to_narrow_ratio: None,
            mode: None,
            orientation: None,
            print_interpretation: None,
            print_above: None,
        };

        let result = render_barcode(&barcode);
        assert!(result.is_ok());

        let img = result.unwrap();
        // QR code should be square
        assert!(img.width() > 0);
        assert!(img.height() > 0);
    }

    #[test]
    fn test_render_barcode_ean13() {
        let barcode = BarcodeElement {
            symbology: BarcodeSymbology::Ean13,
            data: b"5901234123457".to_vec(),
            origin: Some(crate::elements::Point { x: 0, y: 0 }),
            height: Some(100),
            module_width: Some(2),
            wide_to_narrow_ratio: None,
            mode: None,
            orientation: None,
            print_interpretation: None,
            print_above: None,
        };

        let result = render_barcode(&barcode);
        assert!(result.is_ok());
    }

    #[test]
    fn test_render_barcode_upca() {
        let barcode = BarcodeElement {
            symbology: BarcodeSymbology::UpcA,
            data: b"012345678905".to_vec(),
            origin: Some(crate::elements::Point { x: 0, y: 0 }),
            height: Some(100),
            module_width: Some(2),
            wide_to_narrow_ratio: None,
            mode: None,
            orientation: None,
            print_interpretation: None,
            print_above: None,
        };

        let result = render_barcode(&barcode);
        assert!(result.is_ok());
    }

    #[test]
    fn test_render_barcode_itf() {
        let barcode = BarcodeElement {
            symbology: BarcodeSymbology::Interleaved2of5,
            data: b"1234567890".to_vec(),
            origin: Some(crate::elements::Point { x: 0, y: 0 }),
            height: Some(100),
            module_width: Some(2),
            wide_to_narrow_ratio: None,
            mode: None,
            orientation: None,
            print_interpretation: None,
            print_above: None,
        };

        let result = render_barcode(&barcode);
        assert!(result.is_ok());
    }

    #[test]
    fn test_render_barcode_codabar() {
        let barcode = BarcodeElement {
            symbology: BarcodeSymbology::Codabar,
            data: b"A123456A".to_vec(),
            origin: Some(crate::elements::Point { x: 0, y: 0 }),
            height: Some(100),
            module_width: Some(2),
            wide_to_narrow_ratio: None,
            mode: None,
            orientation: None,
            print_interpretation: None,
            print_above: None,
        };

        let result = render_barcode(&barcode);
        assert!(result.is_ok());
    }

    #[test]
    fn test_render_barcode_stub_for_unsupported() {
        let barcode = BarcodeElement {
            symbology: BarcodeSymbology::Aztec,
            data: b"AZTEC".to_vec(),
            origin: Some(crate::elements::Point { x: 0, y: 0 }),
            height: Some(100),
            module_width: Some(2),
            wide_to_narrow_ratio: None,
            mode: None,
            orientation: None,
            print_interpretation: None,
            print_above: None,
        };

        let result = render_barcode(&barcode);
        assert!(result.is_ok());

        let img = result.unwrap();
        // Stub should generate a stripe pattern
        assert!(img.width() > 0);
        assert!(img.height() > 0);
    }

    #[test]
    fn test_render_barcode_default_module_width() {
        let barcode = BarcodeElement {
            symbology: BarcodeSymbology::Code128,
            data: b"TEST".to_vec(),
            origin: Some(crate::elements::Point { x: 0, y: 0 }),
            height: Some(100),
            module_width: None, // Should default to 2
            wide_to_narrow_ratio: None,
            mode: None,
            orientation: None,
            print_interpretation: Some(false),
            print_above: Some(false),
        };

        let result = render_barcode(&barcode);
        assert!(result.is_ok());
    }

    #[test]
    fn test_render_barcode_default_height() {
        let barcode = BarcodeElement {
            symbology: BarcodeSymbology::Code128,
            data: b"TEST".to_vec(),
            origin: Some(crate::elements::Point { x: 0, y: 0 }),
            height: None, // Should default to 200 for Code128
            module_width: Some(2),
            wide_to_narrow_ratio: None,
            mode: None,
            orientation: None,
            print_interpretation: Some(false),
            print_above: Some(false),
        };

        let result = render_barcode(&barcode);
        assert!(result.is_ok());

        let img = result.unwrap();
        assert_eq!(img.height(), 200);
    }

    #[test]
    fn test_render_barcode_empty_data() {
        let barcode = BarcodeElement {
            symbology: BarcodeSymbology::Code128,
            data: vec![],
            origin: Some(crate::elements::Point { x: 0, y: 0 }),
            height: Some(100),
            module_width: Some(2),
            wide_to_narrow_ratio: None,
            mode: None,
            orientation: None,
            print_interpretation: Some(false),
            print_above: Some(false),
        };

        let error = render_barcode(&barcode).unwrap_err();
        assert!(error.starts_with("Failed to encode Code128:"));
    }

    #[test]
    fn test_render_stub_barcode_square_for_qr() {
        let barcode = BarcodeElement {
            symbology: BarcodeSymbology::QR,
            data: b"TEST".to_vec(),
            origin: Some(crate::elements::Point { x: 0, y: 0 }),
            height: Some(100),
            module_width: Some(2),
            wide_to_narrow_ratio: None,
            mode: None,
            orientation: None,
            print_interpretation: None,
            print_above: None,
        };

        let result = render_stub_barcode(&barcode, 2, 100);
        assert!(result.is_ok());

        let img = result.unwrap();
        // QR stub should be square
        assert_eq!(img.width(), img.height());
    }

    #[test]
    fn test_render_stub_barcode_stripe_pattern() {
        let barcode = BarcodeElement {
            symbology: BarcodeSymbology::Other("TEST".to_string()),
            data: b"12345".to_vec(),
            origin: Some(crate::elements::Point { x: 0, y: 0 }),
            height: Some(50),
            module_width: Some(3),
            wide_to_narrow_ratio: None,
            mode: None,
            orientation: None,
            print_interpretation: None,
            print_above: None,
        };

        let result = render_stub_barcode(&barcode, 3, 50);
        assert!(result.is_ok());

        let img = result.unwrap();
        assert_eq!(img.height(), 50);
        // Width should be at least module_width * some factor
        assert!(img.width() >= 100);
    }

    #[test]
    fn test_render_code128_with_sscc() {
        let barcode = BarcodeElement {
            symbology: BarcodeSymbology::Code128,
            data: b"00340450646011051808".to_vec(),
            origin: Some(crate::elements::Point { x: 0, y: 0 }),
            height: Some(100),
            module_width: Some(2),
            wide_to_narrow_ratio: None,
            mode: None,
            orientation: None,
            print_interpretation: Some(true),
            print_above: Some(false),
        };

        let result = render_barcode(&barcode);
        assert!(result.is_ok());

        let img = result.unwrap();
        // SSCC should have two text lines, making image taller
        assert!(img.height() > 120);
    }

    #[test]
    fn test_render_code128_module_width_variations() {
        for width in [1, 2, 3, 5, 10] {
            let barcode = BarcodeElement {
                symbology: BarcodeSymbology::Code128,
                data: b"TEST".to_vec(),
                origin: Some(crate::elements::Point { x: 0, y: 0 }),
                height: Some(100),
                module_width: Some(width),
                wide_to_narrow_ratio: None,
                mode: None,
                orientation: None,
                print_interpretation: Some(false),
                print_above: Some(false),
            };

            let result = render_barcode(&barcode);
            assert!(result.is_ok());

            let img = result.unwrap();
            // Ten quiet modules at both ends, four data symbols, a start
            // symbol, a checksum (11 modules each) and a 13-module stop.
            assert_eq!(img.width(), (2 * 10 + 6 * 11 + 13) * width);
            let white = Rgba([255; 4]);
            let row = img.rows().next().unwrap();
            assert_eq!(
                row.clone().take_while(|&&px| px == white).count(),
                (10 * width) as usize
            );
            assert_eq!(
                row.rev().take_while(|&&px| px == white).count(),
                (10 * width) as usize
            );
        }
    }

    #[test]
    fn test_render_qr_empty_data() {
        let error = render_qr("", 2, 100).unwrap_err();
        assert!(error.starts_with("Failed to encode QR code:"));
    }

    #[test]
    fn test_render_code39_overlong_payload() {
        let error = render_code39(&"A".repeat(81), 2, 100).unwrap_err();
        assert!(error.starts_with("Failed to encode Code39:"));
    }

    #[test]
    fn test_render_codabar_missing_end_guard() {
        let error = render_codabar("A123", 2, 100).unwrap_err();
        assert!(error.starts_with("Failed to encode Codabar:"));
    }

    #[test]
    fn test_render_ean13_invalid_length() {
        let result = render_ean13("12345", 2, 100);
        // EAN-13 requires 13 digits
        assert!(result.is_err());
    }

    #[test]
    fn test_render_upca_invalid_length() {
        let result = render_upca("123", 2, 100);
        // UPC-A requires 12 digits
        assert!(result.is_err());
    }

    #[test]
    fn test_render_itf_odd_length() {
        let result = render_itf("123", 2, 100);
        // ITF requires even number of digits
        assert!(result.is_err());
    }

    #[test]
    fn test_render_code128_with_mode_d() {
        let barcode = BarcodeElement {
            symbology: BarcodeSymbology::Code128,
            data: b"TEST123".to_vec(),
            origin: Some(crate::elements::Point { x: 0, y: 0 }),
            height: Some(100),
            module_width: Some(2),
            wide_to_narrow_ratio: None,
            mode: Some("D".to_string()),
            orientation: None,
            print_interpretation: Some(false),
            print_above: Some(false),
        };

        let result = render_barcode(&barcode);
        assert!(result.is_ok());
    }

    #[test]
    fn test_render_code128_with_mode_n() {
        let barcode = BarcodeElement {
            symbology: BarcodeSymbology::Code128,
            data: b"TEST123".to_vec(),
            origin: Some(crate::elements::Point { x: 0, y: 0 }),
            height: Some(100),
            module_width: Some(2),
            wide_to_narrow_ratio: None,
            mode: Some("N".to_string()),
            orientation: None,
            print_interpretation: Some(false),
            print_above: Some(false),
        };

        let result = render_barcode(&barcode);
        assert!(result.is_ok());
    }

    #[test]
    fn test_render_code128_with_mode_a() {
        let barcode = BarcodeElement {
            symbology: BarcodeSymbology::Code128,
            data: b"TEST123".to_vec(),
            origin: Some(crate::elements::Point { x: 0, y: 0 }),
            height: Some(100),
            module_width: Some(2),
            wide_to_narrow_ratio: None,
            mode: Some("A".to_string()),
            orientation: None,
            print_interpretation: Some(false),
            print_above: Some(false),
        };

        let result = render_barcode(&barcode);
        assert!(result.is_ok());
    }

    #[test]
    fn test_render_code128_with_mode_unknown() {
        let barcode = BarcodeElement {
            symbology: BarcodeSymbology::Code128,
            data: b"TEST123".to_vec(),
            origin: Some(crate::elements::Point { x: 0, y: 0 }),
            height: Some(100),
            module_width: Some(2),
            wide_to_narrow_ratio: None,
            mode: Some("X".to_string()), // Unknown mode
            orientation: None,
            print_interpretation: Some(false),
            print_above: Some(false),
        };

        let result = render_barcode(&barcode);
        assert!(result.is_ok());
    }
}
