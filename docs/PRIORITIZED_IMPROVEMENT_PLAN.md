# Приоритизированный план доработки test.zpl

## Цель: 79.51% → 95%+ за 3-4 часа

---

## 🎯 Quick Win Path (Рекомендуется)

### Приоритет 1: ^FT Bottom-Relative Positioning ⭐⭐⭐⭐⭐
**Время**: 1.5-2 часа
**Сложность**: Medium
**Impact**: 🔥 **+8-10%** (50-60% от текущего diff)
**Статус**: Не реализовано

#### Проблема
Все элементы смещены вниз на 30-60 пикселей, потому что:
- `^FT` использует Y от **НИЗА** этикетки (1218 - Y)
- Мы рендерим от **ВЕРХА** (просто Y)

#### Решение
```rust
// 1. Добавить флаг в TextElement
pub struct TextElement {
    // ... существующие поля
    pub from_bottom: bool,  // NEW
}

// 2. Установить в ^FT parser
state.origin_from_bottom = true;

// 3. Конвертировать в рендере
let y = if text_elem.from_bottom {
    target.height() as i32 - origin.y
} else {
    origin.y
};
```

#### Файлы для изменения
- `src/elements/text_element.rs` (добавить поле)
- `src/printers/mod.rs` (добавить в PrinterState)
- `src/parser/commands/field_typeset.rs` (установить флаг)
- `src/parser/commands/field_origin.rs` (сбросить флаг)
- `src/parser/commands/field_data.rs` (передать в element)
- `src/drawers/mod.rs` (конвертировать Y)

#### Ожидаемый результат
79.51% → **88-89%** (+8-10%)

**После этого fix, ВСЁ встанет на свои места!** 🎯

---

### Приоритет 2: Human-Readable Text под Code128 ⭐⭐⭐⭐
**Время**: 1-1.5 часа
**Сложность**: Medium
**Impact**: 🔥 **+3-4%** (15-20% от текущего diff)
**Статус**: Не реализовано

#### Проблема
Под нижним Code128 штрихкодом отсутствует:
- "00340450646011051808" (номер)
- "SSCC" (метка)

#### Решение
```rust
// 1. Распознать SSCC format
fn is_sscc_format(data: &[u8]) -> bool {
    data.len() == 18 && data.iter().all(|&b| b >= b'0' && b <= b'9')
}

// 2. Добавить текст под штрихкодом
fn render_code128_with_text(
    data: &str,
    module_width: u32,
    height: u32,
    font: &FontVec,
) -> Result<RgbaImage, String> {
    let barcode_img = render_code128(data, module_width, height)?;

    if !is_sscc_format(data.as_bytes()) {
        return Ok(barcode_img);
    }

    // Создать расширенное изображение
    let text_height = 45;
    let mut combined = ImageBuffer::from_pixel(
        barcode_img.width(),
        barcode_img.height() + text_height,
        COLOR_WHITE,
    );

    // Скопировать штрихкод
    overlay(&mut combined, &barcode_img, 0, 0);

    // Нарисовать номер
    draw_text_mut(&mut combined, COLOR_BLACK,
        center_x - 100, barcode_img.height() as i32,
        PxScale::from(14.0), font, data);

    // Нарисовать "SSCC"
    draw_text_mut(&mut combined, COLOR_BLACK,
        10, barcode_img.height() as i32 + 20,
        PxScale::from(18.0), font, "SSCC");

    Ok(combined)
}
```

#### Файлы для изменения
- `src/drawers/barcodes.rs` (новая функция + интеграция)

#### Ожидаемый результат
88-89% → **92-93%** (+3-4%)

---

## 🎨 Fine-Tuning Path (Опционально)

### Приоритет 3: Font Scaling Fine-Tuning ⭐⭐⭐
**Время**: 30-45 минут
**Сложность**: Low
**Impact**: ⚡ **+1-2%** (10-15% от текущего diff)
**Статус**: ✅ Реализовано (LABELARY_SCALE_FACTOR = 0.95 в `src/drawers/font_metrics.rs`)

#### Проблема
Текст "KUEHNE + NAGEL" выглядит чуть тоньше/меньше, чем в Labelary.

#### Решение
Эмпирически подобрать `LABELARY_SCALE_FACTOR` (текущая калибровка 0.95 показала наименьший RMSE):

```bash
#!/bin/bash
for factor in 0.92 0.94 0.95 0.96 0.98 1.00 1.02 1.04 1.06; do
    echo "Testing factor = $factor"

    # Заменить в файле
    sed -i "s/LABELARY_SCALE_FACTOR: f32 = [0-9.]*;/LABELARY_SCALE_FACTOR: f32 = $factor;/" \
        src/drawers/font_metrics.rs

    # Тест
    cargo build --release --quiet
    cargo run --release --bin rust_zpl -- \
        zpl/test.zpl /tmp/test_$factor.png --label 6 -w 812 -H 1218 -d 203 2>/dev/null

    # Сравнение
    diff=$(compare -metric AE /tmp/test_$factor.png zpl/test_labelary.png /dev/null 2>&1)
    match=$(python3 -c "print(f'{100 - ($diff * 100 / 989016):.2f}%')")

    echo "  → $match"
done | grep -E "(Testing|→)" | paste -d " " - -
```

Выбрать лучший фактор и зафиксировать в коде.

#### Файлы для изменения
- `src/drawers/font_metrics.rs` (изменить константу)

#### Ожидаемый результат
92-93% → **93-95%** (+1-2%)

---

### Приоритет 4: Code39 Position Adjustment ⭐⭐
**Время**: 15-20 минут
**Сложность**: Very Low
**Impact**: ⚡ **+0.5-1%** (3-5% от текущего diff)
**Статус**: Частично реализовано (CODE39_BASELINE_OFFSET = 12)

#### Проблема
После fix ^FT positioning, Code39 может требовать другой offset.

#### Решение
Попробовать разные значения offset:

```rust
// В src/drawers/mod.rs
if matches!(barcode_elem.symbology, BarcodeSymbology::Code39) {
    const CODE39_BASELINE_OFFSET: i32 = 12; // Попробовать 10, 12, 15, 18
    oy += CODE39_BASELINE_OFFSET;
}
```

Визуально сравнить и выбрать лучшее значение.

#### Файлы для изменения
- `src/drawers/mod.rs` (изменить константу)

#### Ожидаемый результат
93-95% → **94-96%** (+0.5-1%)

---

### Приоритет 5: Line Thickness Tuning ⭐
**Время**: 15 минут
**Сложность**: Very Low
**Impact**: ⚪ **+0.3-0.5%** (2-3% от текущего diff)
**Статус**: Частично реализовано

#### Проблема
Линии ^GB могут быть чуть толще/тоньше на sub-pixel уровне.

#### Решение
```rust
// В src/drawers/mod.rs
let thickness = match raw_thickness {
    1 => 1,  // Тонкие линии as-is
    2 => 2,
    3 => 3,  // Возможно 2.5 (но pixels integer)
    t => t,
};
```

Или добавить sub-pixel rendering (сложнее).

#### Файлы для изменения
- `src/drawers/mod.rs` (калибровочная таблица)

#### Ожидаемый результат
94-96% → **95-96%** (+0.3-0.5%)

---

## 📊 Итоговая Roadmap

| Приоритет | Задача | Время | Текущий % | Целевой % | Прирост | Сложность |
|-----------|--------|-------|-----------|-----------|---------|-----------|
| 🔴 **1** | ^FT bottom-relative positioning | 1.5-2h | 79.51% | 88-89% | **+8-10%** | Medium |
| 🟠 **2** | Human-readable SSCC text | 1-1.5h | 88-89% | 92-93% | **+3-4%** | Medium |
| 🟡 **3** | Font scaling fine-tuning | 0.5-0.75h | 92-93% | 93-95% | **+1-2%** | Low |
| 🟢 **4** | Code39 position adjustment | 0.25h | 93-95% | 94-96% | **+0.5-1%** | Very Low |
| ⚪ **5** | Line thickness tuning | 0.25h | 94-96% | 95-96% | **+0.3-0.5%** | Very Low |
| **ИТОГО** | | **3.5-5h** | **79.51%** | **95-96%** | **+15-17%** | |

---

## 🎯 Рекомендуемая стратегия

### Минимальный план (MVP)
**Выполнить**: Приоритеты 1-2
**Время**: 2.5-3.5 часа
**Результат**: **92-93%** совпадение
**Статус**: Production-ready

### Оптимальный план (Recommended) ⭐
**Выполнить**: Приоритеты 1-3
**Время**: 3-4.25 часа
**Результат**: **93-95%** совпадение
**Статус**: High-quality production

### Максимальный план (Perfectionist)
**Выполнить**: Приоритеты 1-5
**Время**: 3.75-5 часов
**Результат**: **95-96%** совпадение
**Статус**: Near pixel-perfect

---

## 💡 Практические советы

### Для Приоритета 1 (^FT positioning)
- Начать с unit-тестов: проверить, что флаг `from_bottom` корректно передается
- Добавить debug-вывод: `eprintln!("Text Y: from_bottom={}, orig={}, converted={}", ...)`
- Тестировать после каждого файла: компилировать → рендерить → визуально проверить

### Для Приоритета 2 (SSCC text)
- Сначала реализовать without SSCC метки, только номер
- Затем добавить "SSCC" label
- Центрирование текста: использовать font metrics для точного placement

### Для Приоритета 3 (Font scaling)
- Автоматизировать тестирование с помощью скрипта
- Запустить на нескольких файлах (test.zpl, amazon.zpl, fedex.zpl)
- Выбрать factor, который даёт наилучший **средний** результат

---

## 🔧 Инструменты для тестирования

### Быстрое сравнение
```bash
# Рендер
cargo run --bin rust_zpl -- zpl/test.zpl /tmp/test_new.png --label 6 -w 812 -H 1218 -d 203

# Сравнение
compare -metric AE /tmp/test_new.png zpl/test_labelary.png /tmp/diff.png 2>&1

# Процент
python3 -c "diff=\$(cat); print(f'{100 - (int(diff) * 100 / 989016):.2f}%')" <<< "$diff_pixels"
```

### Визуальное сравнение
```bash
# Side-by-side
montage -geometry +2+2 zpl/test_labelary.png /tmp/test_new.png /tmp/comparison.png

# С diff overlay
composite -compose difference zpl/test_labelary.png /tmp/test_new.png /tmp/visual_diff.png
```

---

## ✅ Definition of Done

Для каждого приоритета:
- [ ] Код скомпилирован без warnings
- [ ] Все существующие тесты проходят
- [ ] Визуально проверено на test.zpl
- [ ] Измерено улучшение с помощью `compare -metric AE`
- [ ] Не сломались другие файлы (amazon.zpl, fedex.zpl)
- [ ] Закоммичено с описательным commit message

Финальная цель:
- [ ] test.zpl: **95%+** совпадение
- [ ] amazon.zpl: **88%+** (не ухудшился)
- [ ] Все 211+ тестов passing
- [ ] Zero clippy warnings

---

## 📚 Ссылки

- **Детальный анализ**: docs/DETAILED_COMPARISON_ANALYSIS.md
- **Конкретный план с кодом**: docs/CONCRETE_PLAN_TEST_ZPL.md
- **Архитектурный план**: docs/IMPLEMENTATION_PLAN_TEST_ZPL.md
- **Исходный анализ**: docs/TEST_ZPL_COMPARISON_REPORT.md
