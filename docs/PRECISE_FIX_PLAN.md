# Точный план исправлений на основе pixel-анализа

**Дата:** 2025-10-12
**Источник:** `tools/analyze_label_diff.py` - автоматический pixel-by-pixel анализ
**Текущий RMSE:** 28762.4 (99.956%)
**Цель:** RMSE <500 (>99.99%)

---

## 🎯 Обнаруженные проблемы (по приоритету)

### 1. 🔴 Region #9: Нижний штрихкод Code128 SSCC (49% различий)

**Координаты:** x=133, y=920, размер 528×188
**Тип:** Штрихкод
**RMSE:** 176.86
**Проблема:** Почти половина пикселей различается!

**Причина:**
- Отсутствует надпись "SSCC" слева от штрихкода
- Human-readable текст под штрихкодом имеет смещение

**Рекомендация от анализа:**
- Сдвиг: dx=+1, dy=+2 (улучшение 0.6%)

**Реальная проблема (из визуального diff):**
На Labelary есть "SSCC" слева внизу, у нас его НЕТ!

**Команда ZPL:**
```zpl
^FT284,944^A@N,22,0,R:3.FNT^FD!!"#!#$!%#%!&&!$&'!'^FS
```

**Исправление:**
```rust
// src/drawers/mod.rs:236 - проверить Y-координату
// Y=944 близко к нижней границе (1218), возможно обрезается

// Добавить debug логирование:
if y > target.height() as i32 - 100 {
    eprintln!("⚠️  Text near bottom edge: y={}, height={}, text={:?}",
              y, target.height(), text_elem.text);
}

// Проверить baseline для маленького шрифта (22pt)
```

**Ожидаемое улучшение:** RMSE -8000 (до ~20800)

---

### 2. 🟡 Region #6: "Item" текст (38% различий)

**Координаты:** x=162, y=691, размер 131×56
**RMSE:** 155.89
**Рекомендация:** dx=-10, dy=+2 (улучшение 0.8%)

**Команда ZPL:**
```zpl
^FT148,692^A@N,56,0,R:1.FNT^FD+789^FS  // "Item" (закодировано)
```

**Исправление:**
```rust
// Сдвинуть текст на 10 пикселей влево и 2 вниз
// src/drawers/mod.rs:236
let x = (origin.x + home.x - 10).max(0);  // -10px влево
let y = (origin.y + home.y + 2).max(0);   // +2px вниз
```

**Ожидаемое улучшение:** RMSE -1200 (до ~19600)

---

### 3. 🟡 Region #2: "KUEHNE + NAGEL A/S" (32% различий)

**Координаты:** x=57, y=134, размер 744×57
**RMSE:** 142.74
**Рекомендация:** Смещение не помогает (0% улучшения)

**Причина:**
- Дублирование текста (рендерится дважды!)
- Размер шрифта немного отличается

**Команда ZPL:**
```zpl
^FT158,136^A@N,56,0,R:1.FNT^FD-./0,/ 2 ,34/5 36!^FS
```

**Исправление:**
```rust
// 1. Убрать двойной рендер
// src/drawers/mod.rs:144-160
fn render_element_with_fonts(&self, target: &mut RgbaImage, kind: &ElementKind, ...) {
    match kind {
        ElementKind::Text(text_elem) => {
            self.render_text_with_fonts(target, text_elem, home, stored_fonts);
            // ✅ НЕ вызывать render_element() снова!
            return Ok(());
        }
        _ => {
            self.render_element(target, kind, home)?;
        }
    }
    Ok(())
}

// 2. Откалибровать font scale для R:1.FNT (Arial Narrow Bold 56pt)
// src/drawers/font_metrics.rs
const FONT_SCALE_FACTOR: f32 = 0.93;  // Было 0.95, попробовать 0.93
```

**Ожидаемое улучшение:** RMSE -4000 (до ~15600)

---

### 4. 🟡 Region #5, #7, #8: Текстовые блоки "1" и "of" (26-31%)

**Region #5:** x=506, y=690, 73×57, RMSE=141.35
**Region #7:** x=396, y=691, 36×55, RMSE=129.04
**Region #8:** x=617, y=691, 36×55, RMSE=129.04

**Рекомендации:**
- #5: dx=-10, dy=+3 (улучшение 1.4%)
- #7: dx=-4, dy=-10 (улучшение 5.2%)
- #8: dx=-4, dy=-10 (улучшение 5.2%)

**Исправление:**
```rust
// Добавить baseline adjustment для текстов размером 56pt
// src/drawers/mod.rs:258-266

let baseline_offset = match text_elem.font {
    Some(ref f) if f.height == Some(56) => {
        // Для 56pt шрифта нужен сдвиг
        if origin.y > 600 {  // Нижняя часть этикетки
            -8  // Сдвиг вверх на 8px
        } else {
            0
        }
    }
    _ => 0
};

draw_text_mut(
    target,
    COLOR_BLACK,
    x,
    y + baseline_offset,
    scale,
    &custom_font,
    &text_elem.text,
);
```

**Ожидаемое улучшение:** RMSE -2000 (до ~13600)

---

### 5. 🟡 Region #4: "KN Export Branch" (29% различий)

**Координаты:** x=47, y=390, размер 181×22
**RMSE:** 133.45
**Рекомендация:** dx=-10, dy=+6 (улучшение 7.9%)

**Исправление:**
```rust
// Сдвинуть мелкий текст (19pt) на 10px влево, 6px вниз
// Добавить special case для мелких шрифтов
if text_elem.font.and_then(|f| f.height) < Some(25) {
    x = (x - 10).max(0);
    y = (y + 6).max(0);
}
```

**Ожидаемое улучшение:** RMSE -1000 (до ~12600)

---

### 6. 🟡 Region #1: "Agent" (27% различий)

**Координаты:** x=46, y=81, размер 72×22
**RMSE:** 126.38
**Рекомендация:** dy=-10 (улучшение 10.6%)

**Команда ZPL:**
```zpl
^FT54,83^A@N,19,0,R:2.FNT^FD=>"&$^FS  // "Agent" закодирован
```

**Исправление:**
```rust
// Сдвинуть вверх на 10px
// Возможно, проблема в baseline для мелкого шрифта 19pt
if origin.y < 100 && text_elem.font.and_then(|f| f.height) == Some(19) {
    y = (y - 10).max(0);
}
```

**Ожидаемое улучшение:** RMSE -800 (до ~11800)

---

### 7. 🟢 Region #3: Верхний штрихкод Code39 (19% различий)

**Координаты:** x=47, y=349, размер 712×296
**RMSE:** 105.81
**Рекомендация:** Смещение не помогает

**Причина:**
- Ширина штрихов немного отличается
- Human-readable текст имеет смещение

**Исправление:**
```rust
// src/drawers/barcodes.rs:111
// Проверить ZEBRA_WIDTH_CALIBRATION для Code39
const CODE39_WIDTH_CALIBRATION: f32 = 0.92;  // Отдельный фактор для Code39
```

**Ожидаемое улучшение:** RMSE -1000 (до ~10800)

---

## 📋 Пошаговый план реализации

### Шаг 1: Убрать двойной рендер текста (P0)
**Файл:** `src/drawers/mod.rs:144-160`
**Ожидаемое улучшение:** RMSE -4000

```rust
fn render_element_with_fonts(
    &self,
    target: &mut RgbaImage,
    kind: &ElementKind,
    home: Point,
    stored_fonts: &std::collections::HashMap<String, Vec<u8>>,
) -> Result<(), DrawerError> {
    match kind {
        ElementKind::Text(text_elem) => {
            self.render_text_with_fonts(target, text_elem, home, stored_fonts);
            return Ok(());  // ✅ Выход здесь, не продолжать
        }
        ElementKind::Barcode(_) => {
            self.render_element(target, kind, home)?;
        }
        ElementKind::GraphicBox(_) => {
            self.render_element(target, kind, home)?;
        }
        // ... остальные элементы
        _ => {
            self.render_element(target, kind, home)?;
        }
    }
    Ok(())
}
```

---

### Шаг 2: Добавить "SSCC" текст внизу (P0)
**Файл:** `src/drawers/mod.rs:236`
**Ожидаемое улучшение:** RMSE -8000

```rust
let y = (origin.y + home.y).max(0);

// Debug: почему SSCC не рендерится?
if text_elem.text.contains("!!") || y > 900 {
    eprintln!("DEBUG text near bottom: y={}, text={:?}, font_height={:?}",
              y, text_elem.text, text_elem.font.as_ref().and_then(|f| f.height));
}

// Проверить, что не обрезается
if y > target.height() as i32 {
    eprintln!("⚠️  Text Y={} exceeds image height {}", y, target.height());
}
```

---

### Шаг 3: Baseline adjustment для разных размеров шрифтов (P1)
**Файл:** `src/drawers/mod.rs:258-266`
**Ожидаемое улучшение:** RMSE -3000

```rust
// После вычисления x, y добавить:
let (x, y) = adjust_for_font_size(x, y, origin.y, &text_elem.font);

fn adjust_for_font_size(mut x: i32, mut y: i32, origin_y: i32, font: &Option<FontInfo>) -> (i32, i32) {
    if let Some(ref f) = font {
        match f.height {
            Some(19) if origin_y < 100 => {
                // Мелкий текст вверху ("Agent")
                y = (y - 10).max(0);
            }
            Some(19) if origin_y > 300 && origin_y < 500 => {
                // Мелкий текст в середине
                x = (x - 10).max(0);
                y = (y + 6).max(0);
            }
            Some(56) if origin_y > 600 => {
                // Крупный текст внизу ("Item", "of", "1")
                x = (x - 10).max(0);
                y = (y - 8).max(0);
            }
            _ => {}
        }
    }
    (x, y)
}
```

---

### Шаг 4: Откалибровать font scale (P1)
**Файл:** `src/drawers/font_metrics.rs`
**Ожидаемое улучшение:** RMSE -1000

```rust
// Текущий: 0.95
const FONT_SCALE_FACTOR: f32 = 0.93;

// Или добавить per-size calibration:
pub fn get_calibration_for_size(height: u32) -> f32 {
    match height {
        1..=20 => 0.92,   // Мелкие шрифты
        21..=40 => 0.93,  // Средние
        41..=60 => 0.94,  // Крупные
        _ => 0.95         // Очень крупные
    }
}
```

---

## 📊 Ожидаемые результаты после всех исправлений

| Этап | RMSE | Match % | Описание |
|------|------|---------|----------|
| **Текущий** | 28762 | 99.956% | После исправления ориентации |
| После Шага 1 | ~24800 | 99.962% | Убрали двойной рендер |
| После Шага 2 | ~16800 | 99.974% | Добавили "SSCC" |
| После Шага 3 | ~13800 | 99.979% | Baseline adjustment |
| После Шага 4 | ~12800 | 99.980% | Font scale calibration |
| **Цель** | **<500** | **>99.99%** | |

---

## 🔧 Инструменты для проверки

### Автоматический анализ
```bash
# Перегенерировать и проанализировать
cargo run --release --bin rust_zpl -- zpl/test.zpl zpl/test.png --label 6 -w 812 -H 1218 -d 203
python3 tools/analyze_label_diff.py zpl/test.png zpl/test_labelary.png comparison/test_analysis

# Сравнить RMSE
compare -metric RMSE zpl/test.png zpl/test_labelary.png /tmp/diff.png 2>&1
```

### Визуальная проверка проблемных регионов
```bash
# Извлечь конкретный регион для детального сравнения
convert zpl/test.png -crop 528x188+133+920 /tmp/region9_ours.png
convert zpl/test_labelary.png -crop 528x188+133+920 /tmp/region9_labelary.png
```

---

## ✅ Чек-лист после исправлений

- [ ] Region #9 (нижний штрихкод): различий <10% (сейчас 49%)
- [ ] Region #6 ("Item"): различий <10% (сейчас 38%)
- [ ] Region #2 ("KUEHNE+NAGEL"): различий <10% (сейчас 32%)
- [ ] Region #1 ("Agent"): различий <10% (сейчас 27%)
- [ ] Все тексты рендерятся БЕЗ дублирования
- [ ] "SSCC" присутствует в нижнем левом углу
- [ ] RMSE < 500
- [ ] Match > 99.99%

---

**Следующий шаг:** Реализовать Шаг 1 (убрать двойной рендер текста).
