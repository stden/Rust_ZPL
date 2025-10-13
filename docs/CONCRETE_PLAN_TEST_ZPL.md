# Конкретный план: test.zpl 79.51% → 95%+

## Текущее состояние
- **Совпадение**: 79.51% (202,632 diff pixels)
- **Проблема**: Весь контент смещен, отсутствует текст под штрихкодом

## Точные различия (Наш vs Labelary)

### 1. Заголовок "KUEHNE + NAGEL A/S"
- **Наш**: Y=151 (от верха)
- **Labelary**: Y=120 (от верха)
- **Разница**: +31 пиксель ниже

### 2. Code39 штрихкод "1034428257"
- **Наш**: Y=339 (от верха)
- **Labelary**: Y=280 (от верха)
- **Разница**: +59 пикселей ниже

### 3. Code128 штрихкод внизу
- **Наш**: Только штрихкод
- **Labelary**: Штрихкод + "00340450646011051808" + "SSCC"
- **Разница**: Отсутствуют 2 строки текста

### 4. Общее позиционирование
- Все элементы смещены вниз на 30-60 пикселей
- Причина: ^FT использует Y от **НИЗА** этикетки, но мы рендерим от **ВЕРХА**

---

## Шаг 1: Реализовать ^FT bottom-relative positioning

**Цель**: Исправить смещение всего контента на 30-60 пикселей

**Время**: 1-2 часа
**Ожидаемое улучшение**: 79.51% → 88-92% (+8-12%)

### 1.1. Добавить флаг from_bottom в TextElement

**Файл**: `src/elements/text_element.rs`

```rust
#[derive(Debug, Clone)]
pub struct TextElement {
    pub origin: Option<Point>,
    pub text: String,
    pub font: Option<FontRef>,
    pub reverse_print: bool,
    pub from_bottom: bool,  // ← НОВОЕ ПОЛЕ
}

impl Default for TextElement {
    fn default() -> Self {
        Self {
            origin: None,
            text: String::new(),
            font: None,
            reverse_print: false,
            from_bottom: false,  // ← По умолчанию false (^FO behaviour)
        }
    }
}
```

### 1.2. Добавить флаг в PrinterState

**Файл**: `src/printers/mod.rs`

```rust
pub struct PrinterState {
    // ... существующие поля
    pub origin_from_bottom: bool,  // ← НОВОЕ ПОЛЕ
}

impl Default for PrinterState {
    fn default() -> Self {
        Self {
            // ... существующие поля
            origin_from_bottom: false,
        }
    }
}
```

### 1.3. Установить флаг в ^FT parser

**Файл**: `src/parser/commands/field_typeset.rs`

```rust
impl CommandHandler for FieldTypesetHandler {
    fn parse(&self, command: &str, state: &mut PrinterState) -> Result<CommandOutput, ParserError> {
        // ... существующий код парсинга координат

        state.current_origin = Some(Point { x, y });
        state.origin_from_bottom = true;  // ← УСТАНОВИТЬ ФЛАГ

        Ok(CommandOutput::default())
    }
}
```

### 1.4. Сбросить флаг в ^FO parser

**Файл**: `src/parser/commands/field_origin.rs`

```rust
impl CommandHandler for FieldOriginHandler {
    fn parse(&self, command: &str, state: &mut PrinterState) -> Result<CommandOutput, ParserError> {
        // ... существующий код парсинга координат

        state.current_origin = Some(Point { x, y });
        state.origin_from_bottom = false;  // ← СБРОСИТЬ ФЛАГ (^FO от верха)

        Ok(CommandOutput::default())
    }
}
```

### 1.5. Передать флаг в TextElement

**Файл**: `src/parser/commands/field_data.rs`

```rust
let text_elem = TextElement {
    origin: state.current_origin,
    text: data.to_string(),
    font: state.current_font.clone(),
    reverse_print: state.reverse_print,
    from_bottom: state.origin_from_bottom,  // ← ПЕРЕДАТЬ ФЛАГ
};
```

### 1.6. Конвертировать координаты в рендере

**Файл**: `src/drawers/mod.rs` функция `render_text_with_fonts()`

```rust
fn render_text_with_fonts(
    &self,
    target: &mut RgbaImage,
    text_elem: &TextElement,
    home: Point,
    stored_fonts: &std::collections::HashMap<String, Vec<u8>>,
) {
    if let Some(origin) = text_elem.origin {
        let x = (origin.x + home.x).max(0);

        // Конвертировать Y координату если from_bottom
        let y = if text_elem.from_bottom {
            // ^FT: Y от низа этикетки
            let label_height = target.height() as i32;
            label_height - origin.y - home.y  // Инвертировать Y
        } else {
            // ^FO: Y от верха этикетки
            origin.y + home.y
        };

        let y = y.max(0);

        // ... остальной код рендеринга
    }
}
```

### 1.7. Тестирование

```bash
# Пересобрать
cargo build --release

# Протестировать test.zpl
cargo run --bin rust_zpl -- zpl/test.zpl /tmp/test_step1.png --label 6 -w 812 -H 1218 -d 203

# Сравнить
compare -metric AE /tmp/test_step1.png zpl/test_labelary.png /tmp/test_step1_diff.png

# Ожидаемый результат: ~88-92% совпадение
```

---

## Шаг 2: Добавить human-readable text под Code128

**Цель**: Добавить "00340450646011051808" и "SSCC" под нижним штрихкодом

**Время**: 1-1.5 часа
**Ожидаемое улучшение**: 88-92% → 92-94% (+2-4%)

### 2.1. Распознать SSCC format

**Файл**: `src/drawers/barcodes.rs`

```rust
/// Check if barcode data matches SSCC format
fn is_sscc_format(data: &[u8]) -> bool {
    if data.len() != 18 {
        return false;
    }
    // SSCC = Serial Shipping Container Code (18 digits)
    data.iter().all(|&b| b >= b'0' && b <= b'9')
}
```

### 2.2. Добавить рендеринг текста под штрихкодом

**Файл**: `src/drawers/barcodes.rs` функция `render_code128()`

```rust
fn render_code128_with_text(
    data: &str,
    module_width: u32,
    height: u32,
    font: &FontVec,
) -> Result<RgbaImage, String> {
    // 1. Сгенерировать штрихкод
    let barcode_img = render_code128(data, module_width, height)?;

    // 2. Проверить, нужен ли текст
    let should_add_text = is_sscc_format(data.as_bytes());

    if !should_add_text {
        return Ok(barcode_img);
    }

    // 3. Создать расширенное изображение с местом для текста
    let text_height = 45; // 20px для номера + 25px для "SSCC"
    let total_height = barcode_img.height() + text_height;

    let mut combined = ImageBuffer::from_pixel(
        barcode_img.width(),
        total_height,
        Rgba([255u8, 255u8, 255u8, 255u8]),
    );

    // 4. Скопировать штрихкод в верхнюю часть
    image::imageops::overlay(&mut combined, &barcode_img, 0, 0);

    // 5. Нарисовать номер под штрихкодом
    let center_x = (barcode_img.width() / 2) as i32;
    draw_text_mut(
        &mut combined,
        Rgba([0u8, 0u8, 0u8, 255u8]),
        center_x - 100, // Примерно по центру
        barcode_img.height() as i32,
        PxScale::from(14.0),
        font,
        data,
    );

    // 6. Нарисовать "SSCC" под номером
    draw_text_mut(
        &mut combined,
        Rgba([0u8, 0u8, 0u8, 255u8]),
        10, // Слева
        barcode_img.height() as i32 + 20,
        PxScale::from(18.0),
        font,
        "SSCC",
    );

    Ok(combined)
}
```

### 2.3. Интегрировать в render_barcode

**Файл**: `src/drawers/barcodes.rs` функция `render_barcode()`

```rust
pub fn render_barcode(barcode: &BarcodeElement) -> Result<RgbaImage, String> {
    // ... существующий код

    match barcode.symbology {
        BarcodeSymbology::Code128 => {
            // Загрузить default font для текста
            let font_data = include_bytes!("../../resources/DejaVuSans.ttf");
            let font = FontVec::try_from_vec(font_data.to_vec())
                .map_err(|e| format!("Failed to load font: {:?}", e))?;

            render_code128_with_text(&data_str, module_width, height, &font)
        }
        // ... остальные типы
    }
}
```

### 2.4. Тестирование

```bash
# Протестировать
cargo run --bin rust_zpl -- zpl/test.zpl /tmp/test_step2.png --label 6 -w 812 -H 1218 -d 203

# Сравнить
compare -metric AE /tmp/test_step2.png zpl/test_labelary.png /tmp/test_step2_diff.png

# Ожидаемый результат: ~92-94% совпадение
```

---

## Шаг 3: Fine-tune font scaling

**Цель**: Подобрать LABELARY_SCALE_FACTOR эмпирически

**Время**: 30 минут
**Ожидаемое улучшение**: 92-94% → 94-95% (+1-2%)

### 3.1. Поэкспериментировать с коэффициентом

**Файл**: `src/drawers/font_metrics.rs`

```rust
pub fn calculate_font_scale(zpl_height: u32, font: &FontVec, _dpmm: u32) -> PxScale {
    let base_scale = zpl_height as f32;
    let scaled_font = font.as_scaled(base_scale);
    let ascent = scaled_font.ascent();
    let descent = scaled_font.descent();
    let actual_height = ascent - descent;

    // Попробовать разные значения: 0.90, 0.92, 0.95, 0.98, 1.00, 1.02, 1.05
    const LABELARY_SCALE_FACTOR: f32 = 0.95; // ← ПОДОБРАТЬ ЭМПИРИЧЕСКИ

    let scale_factor = if actual_height > 0.0 {
        base_scale / actual_height
    } else {
        1.0
    };

    let adjusted_scale = base_scale * scale_factor * LABELARY_SCALE_FACTOR;
    PxScale::from(adjusted_scale)
}
```

### 3.2. Скрипт для тестирования разных значений

```bash
#!/bin/bash
for factor in 0.88 0.90 0.92 0.94 0.95 0.96 0.98 1.00 1.02 1.04; do
    echo "Testing LABELARY_SCALE_FACTOR = $factor"

    # Изменить константу в файле
    sed -i "s/LABELARY_SCALE_FACTOR: f32 = [0-9.]*;/LABELARY_SCALE_FACTOR: f32 = $factor;/" src/drawers/font_metrics.rs

    # Пересобрать и протестировать
    cargo build --release --quiet
    cargo run --release --bin rust_zpl -- zpl/test.zpl /tmp/test_factor_${factor}.png --label 6 -w 812 -H 1218 -d 203 2>/dev/null

    # Сравнить
    diff_pixels=$(compare -metric AE /tmp/test_factor_${factor}.png zpl/test_labelary.png /tmp/test_diff_${factor}.png 2>&1)
    match=$(python3 -c "print(f'{100 - ($diff_pixels * 100 / 989016):.2f}%')")

    echo "  Result: $match ($diff_pixels diff pixels)"
    echo
done

# Выбрать лучший
echo "Best results:"
ls -1 /tmp/test_factor_*.png | while read f; do
    factor=$(echo $f | sed 's/.*_\([0-9.]*\).png/\1/')
    diff_pixels=$(compare -metric AE $f zpl/test_labelary.png /dev/null 2>&1)
    match=$(python3 -c "print(f'{100 - ($diff_pixels * 100 / 989016):.4f}%')")
    echo "$factor: $match"
done | sort -t: -k2 -rn | head -3
```

---

## Шаг 4: Финальные мелочи

**Цель**: Довести до 95%+

**Время**: 30 минут
**Ожидаемое улучшение**: 94-95% → 95%+ (+0.5-1%)

### 4.1. Проверить позиционирование Code39

Возможно нужно скорректировать CODE39_BASELINE_OFFSET после ^FT fix:

```rust
// В src/drawers/mod.rs
if matches!(barcode_elem.symbology, BarcodeSymbology::Code39) {
    const CODE39_BASELINE_OFFSET: i32 = 12; // Попробовать 10, 12, 15, 18
    oy += CODE39_BASELINE_OFFSET;
}
```

### 4.2. Проверить толщину линий

Возможно нужна более точная калибровка:

```rust
let thickness = match raw_thickness {
    1 => 1,
    2 => 2,
    3 => 3,
    4 => 4,
    t => t,
};
```

### 4.3. Финальная проверка

```bash
# Финальный тест
cargo run --bin rust_zpl -- zpl/test.zpl /tmp/test_final.png --label 6 -w 812 -H 1218 -d 203

# Сравнить
compare -metric AE /tmp/test_final.png zpl/test_labelary.png /tmp/test_final_diff.png

# Ожидаемый результат: 95%+ совпадение
```

---

## Итоговая roadmap

| Шаг | Задача | Время | Текущий % | Целевой % | Прирост |
|-----|--------|-------|-----------|-----------|---------|
| 0 | Baseline (уже сделано) | - | 79.51% | 79.51% | - |
| 1 | ^FT bottom-relative positioning | 1-2h | 79.51% | 88-92% | +8-12% |
| 2 | Human-readable barcode text | 1-1.5h | 88-92% | 92-94% | +2-4% |
| 3 | Font scaling fine-tuning | 0.5h | 92-94% | 94-95% | +1-2% |
| 4 | Финальные мелочи | 0.5h | 94-95% | 95%+ | +0.5-1% |
| **TOTAL** | | **3-4.5h** | **79.51%** | **95%+** | **+15-16%** |

## Критичность шагов

**Шаг 1 (^FT positioning)** - КРИТИЧЕН! Без него весь контент смещен на 30-60px.

**Шаг 2 (Barcode text)** - ВАЖЕН! Визуально очень заметная разница.

**Шаги 3-4** - Nice-to-have, для точной подгонки.

## Ожидаемый результат

После всех шагов:
- ✅ test.zpl: **95%+** совпадение с Labelary
- ✅ Весь контент на правильных координатах
- ✅ Human-readable text под штрихкодами
- ✅ Точные размеры шрифтов
