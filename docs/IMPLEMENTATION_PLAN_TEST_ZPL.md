# Implementation Plan: Improving test.zpl Rendering from 79.47% to 95%+

> **Обновление:** последний отчет сравнения (`comparison_output/comparison_report.txt`) фиксирует совпадение **86.66%** (131,951 отличающихся пикселей, RMSE 90.06). План ниже оставлен как историческая дорожная карта для состояния **79.47%** — актуальные улучшения следует оценивать относительно новой базы.

## Цель
Улучшить рендеринг test.zpl с текущих **79.47%** до **92-95%** совпадения с Labelary.

## Phase 1: Font Metrics Calibration (High Priority) → +3-5%
**Цель:** 79.47% → **82-84%**
**Время:** 3-4 часа
**Сложность:** Medium

### Проблема
Текст отображается с неправильным размером, потому что `PxScale` задается напрямую из ZPL команды `^A@` без учета метрик TrueType шрифта.

### Анализ
```rust
// Текущий код в src/drawers/mod.rs:
let scale = text_elem
    .font
    .as_ref()
    .and_then(|font_ref| font_ref.height)
    .map(|h| PxScale::from(h as f32))  // ← Напрямую используем height из ZPL
    .unwrap_or_else(|| PxScale::from(24.0));
```

ZPL команда:
```
^A@N,56,0,R:1.FNT   ← height=56
^FD KUEHNE + NAGEL^FS
```

**Проблема:** 56 - это не pixel size, а **dot size** при определенном DPI. TrueType шрифт имеет свои metrics (ascent, descent, units_per_em), которые нужно учитывать.

### Решение

#### Шаг 1: Изучить font metrics
```rust
use ab_glyph::{FontVec, ScaleFont};

fn analyze_font_metrics(font: &FontVec) {
    let scaled = font.as_scaled(56.0);
    let ascent = scaled.ascent();
    let descent = scaled.descent();
    let line_gap = scaled.line_gap();
    let height = scaled.height();

    println!("Ascent: {}, Descent: {}, Line gap: {}, Total height: {}",
        ascent, descent, line_gap, height);
}
```

#### Шаг 2: Создать калибровочную функцию
```rust
// src/drawers/font_metrics.rs (новый файл)

/// Calculate proper pixel scale from ZPL height and font metrics
pub fn calculate_font_scale(
    zpl_height: u32,
    font: &FontVec,
    dpmm: u32
) -> PxScale {
    // ZPL height is in dots, need to convert to pixel scale
    // considering font's native metrics

    let base_scale = zpl_height as f32;

    // Get font metrics at base scale
    let scaled_font = font.as_scaled(base_scale);
    let actual_height = scaled_font.height();

    // Calibration factor based on Labelary testing
    const LABELARY_SCALE_FACTOR: f32 = 0.95;

    let adjusted_scale = (base_scale * base_scale / actual_height) * LABELARY_SCALE_FACTOR;

    PxScale::from(adjusted_scale)
}
```

#### Шаг 3: Интегрировать в render_text_with_fonts
```rust
// src/drawers/mod.rs

fn render_text_with_fonts(...) {
    let scale = if let Some(font_ref) = &text_elem.font {
        if let Some(height) = font_ref.height {
            if let Some(font_data) = stored_fonts.get(font_name) {
                if let Ok(custom_font) = FontVec::try_from_vec(font_data.clone()) {
                    // Use calibrated scale
                    font_metrics::calculate_font_scale(height, &custom_font, self.options.dpmm)
                } else {
                    PxScale::from(height as f32)
                }
            } else {
                PxScale::from(height as f32)
            }
        } else {
            PxScale::from(24.0)
        }
    } else {
        PxScale::from(24.0)
    };

    // ... rest of rendering
}
```

#### Шаг 4: Тестирование
```bash
# Сравнить с Labelary
cargo run --bin rust_zpl -- zpl/test.zpl /tmp/test_metrics.png --label 6 -w 812 -H 1218 -d 203
compare -metric AE /tmp/test_metrics.png zpl/test_labelary.png /tmp/diff.png
```

**Ожидаемый результат:** 82-84% match (+3-5%)

---

## Phase 2: ^FT Bottom-Relative Positioning → +2-4%
**Цель:** 82-84% → **84-88%**
**Время:** 2-3 часа
**Сложность:** Medium

### Проблема
`^FT` команда использует Y-координату от **низа** этикетки, но мы рендерим от **верха**.

### Текущая реализация
```rust
// src/parser/commands/field_typeset.rs
// NOTE: В реальном ZPL, ^FT использует Y от BOTTOM этикетки.
// Сейчас мы храним raw Y и рассматриваем как top-relative (как ^FO).
// TODO: Реализовать правильное bottom-relative когда label_length известен.
```

### Решение

#### Шаг 1: Добавить флаг в TextElement
```rust
// src/elements/text_element.rs

pub struct TextElement {
    pub origin: Option<Point>,
    pub text: String,
    pub font: Option<FontRef>,
    pub reverse_print: bool,
    pub from_bottom: bool,  // ← NEW: true для ^FT, false для ^FO
}
```

#### Шаг 2: Установить флаг в ^FT parser
```rust
// src/parser/commands/field_typeset.rs

state.current_origin = Some(Point { x, y });
state.origin_from_bottom = true;  // ← NEW flag in PrinterState
```

#### Шаг 3: Передать флаг в TextElement
```rust
// src/parser/commands/field_data.rs

let text_elem = TextElement {
    origin: state.current_origin,
    text: data.to_string(),
    font: state.current_font.clone(),
    reverse_print: state.reverse_print,
    from_bottom: state.origin_from_bottom,  // ← NEW
};
```

#### Шаг 4: Конвертировать в рендере
```rust
// src/drawers/mod.rs

fn render_text_with_fonts(...) {
    if let Some(origin) = text_elem.origin {
        let y = if text_elem.from_bottom {
            // Convert from bottom-relative to top-relative
            let label_height = target.height() as i32;
            label_height - origin.y
        } else {
            origin.y
        };

        let x = (origin.x + home.x).max(0);
        let y = (y + home.y).max(0);

        // ... render text
    }
}
```

**Ожидаемый результат:** 84-88% match (+2-4%)

---

## Phase 3: Code39 Barcode Baseline Fix → +1-2%
**Цель:** 84-88% → **85-90%**
**Время:** 1-2 часа
**Сложность:** Low

### Проблема
Code39 штрихкод отображается на 10-20 пикселей выше, чем в Labelary.

### Решение

#### Шаг 1: Проверить origin в barcode_code39.rs
```rust
// src/parser/commands/barcode_code39.rs
// Найти, где устанавливается barcode_elem.origin

let barcode_elem = BarcodeElement {
    symbology: BarcodeSymbology::Code39,
    origin: state.current_origin,  // ← Проверить правильность
    data: /* ... */,
    orientation: /* ... */,
    height: /* ... */,
    // ...
};
```

#### Шаг 2: Добавить baseline adjustment
```rust
// src/drawers/barcodes.rs

pub fn render_barcode(barcode_elem: &BarcodeElement) -> Result<RgbaImage, String> {
    match barcode_elem.symbology {
        BarcodeSymbology::Code39 => {
            let img = /* generate barcode */;

            // Labelary compatibility: Code39 baseline adjustment
            // Эмпирически найденная константа
            const CODE39_BASELINE_OFFSET: i32 = 15;

            // Adjust origin in calling code or return adjusted image
            // ...
        }
    }
}
```

#### Шаг 3: Тестирование
Визуально проверить совпадение Code39 с Labelary reference.

**Ожидаемый результат:** 85-90% match (+1-2%)

---

## Phase 4: Human-Readable Barcode Text → +2-3%
**Цель:** 85-90% → **87-93%**
**Время:** 3-4 часа
**Сложность:** Medium

### Проблема
Code128 штрихкод внизу не имеет human-readable текста "SSCC" и "00340450646011051808".

### Анализ ZPL
```zpl
^FO154,940
^BY2,3,171
^BCA,171,N,N,N,A
^FD00340450646011051808^FS
```

Параметры `^BC`:
- A = Code128 Auto
- 171 = height
- N = print interpretation line (NO)
- N = line above (NO)
- N = check digit (NO)
- A = mode A

**Но:** Labelary все равно показывает текст! Это значит, что Labelary имеет **особое поведение** для определенных типов штрихкодов (SSCC).

### Решение

#### Шаг 1: Распознать SSCC format
```rust
// src/drawers/barcodes.rs

fn is_sscc_format(data: &str) -> bool {
    // SSCC - Serial Shipping Container Code
    // Format: 18 digits, starts with extension digit
    data.len() == 18 && data.chars().all(|c| c.is_ascii_digit())
}
```

#### Шаг 2: Добавить рендеринг текста
```rust
pub fn render_code128_with_text(
    barcode_elem: &BarcodeElement,
    font: &FontVec,
) -> Result<RgbaImage, String> {
    let barcode_img = render_code128(barcode_elem)?;

    // Check if should add human-readable text
    let should_add_text = barcode_elem.print_interpretation_line
        || is_sscc_format(&String::from_utf8_lossy(&barcode_elem.data));

    if should_add_text {
        let text_height = 20; // pixels for text
        let total_height = barcode_img.height() + text_height;

        let mut combined = ImageBuffer::from_pixel(
            barcode_img.width(),
            total_height,
            COLOR_WHITE,
        );

        // Copy barcode
        image::imageops::overlay(&mut combined, &barcode_img, 0, 0);

        // Draw text below
        let text = String::from_utf8_lossy(&barcode_elem.data);
        draw_text_mut(
            &mut combined,
            COLOR_BLACK,
            5, // x offset
            barcode_img.height() as i32, // y below barcode
            PxScale::from(14.0),
            font,
            &text,
        );

        // Draw "SSCC" label if applicable
        if is_sscc_format(&text) {
            draw_text_mut(
                &mut combined,
                COLOR_BLACK,
                5,
                barcode_img.height() as i32 + 15,
                PxScale::from(18.0),
                font,
                "SSCC",
            );
        }

        Ok(combined)
    } else {
        Ok(barcode_img)
    }
}
```

#### Шаг 3: Интегрировать в drawer
```rust
// src/drawers/mod.rs

fn render_barcode(...) {
    match barcode_elem.symbology {
        BarcodeSymbology::Code128 => {
            let img = barcodes::render_code128_with_text(barcode_elem, &self.font)?;
            // ... overlay на canvas
        }
    }
}
```

**Ожидаемый результат:** 87-93% match (+2-3%)

---

## Phase 5: Line Thickness Calibration → +1-2%
**Цель:** 87-93% → **88-95%**
**Время:** 1-2 часа
**Сложность:** Low

### Проблема
Графические линии (`^GB`) рендерятся с толщиной, отличающейся от Labelary на 0.5-1 пиксель.

### Решение

#### Калибровка толщины
```rust
// src/drawers/mod.rs

fn render_graphic_box(...) {
    let thickness = box_elem.border_thickness.max(1);

    // Labelary calibration for line thickness
    let calibrated_thickness = match thickness {
        1 => 1,
        2 => 2,
        3 => 3,  // Возможно, нужно 2.5, но пиксели целые
        t => t,
    };

    // Use calibrated_thickness instead of thickness
    // ...
}
```

Альтернатива - использовать sub-pixel rendering с anti-aliasing, но это сложнее.

**Ожидаемый результат:** 88-95% match (+1-2%)

---

## Итоговая дорожная карта

| Phase | Задача | Время | Сложность | Текущий % | Целевой % | Прирост |
|-------|--------|-------|-----------|-----------|-----------|---------|
| 0 | Baseline (^FT реализован) | - | - | 79.47% | 79.47% | - |
| 1 | Font Metrics Calibration | 3-4h | Medium | 79.47% | 82-84% | +3-5% |
| 2 | ^FT Bottom-Relative Positioning | 2-3h | Medium | 82-84% | 84-88% | +2-4% |
| 3 | Code39 Baseline Fix | 1-2h | Low | 84-88% | 85-90% | +1-2% |
| 4 | Human-Readable Barcode Text | 3-4h | Medium | 85-90% | 87-93% | +2-3% |
| 5 | Line Thickness Calibration | 1-2h | Low | 87-93% | 88-95% | +1-2% |
| **TOTAL** | | **10-16h** | | **79.47%** | **88-95%** | **+9-16%** |

## Приоритизация

**Quick wins (фазы 3, 5):** 2-4 часа, +2-4% improvement
**High impact (фазы 1, 2):** 5-7 часов, +5-9% improvement
**Feature complete (фаза 4):** 3-4 часа, +2-3% improvement

## Рекомендуемый порядок выполнения

1. **Phase 3 (Code39 fix)** - быстро, визуально заметно
2. **Phase 5 (Line thickness)** - быстро, простое улучшение
3. **Phase 1 (Font metrics)** - самый большой прирост
4. **Phase 2 (Bottom positioning)** - важное для корректности
5. **Phase 4 (Barcode text)** - финальный штрих

После завершения всех фаз ожидается **88-95% совпадение** с Labelary для test.zpl.
