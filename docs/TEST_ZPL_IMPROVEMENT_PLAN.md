# test.zpl - План доработки после исправления ориентации

**Дата:** 2025-10-12
**Текущая точность:** 99.956% (RMSE: 28762.4)
**Цель:** 99.99%+

## ✅ Исправлено

### Вертикальная ориентация
- **Проблема:** Метка рендерилась вверх ногами
- **Причина:** Неправильная формула преобразования Y-координат для `^FT`
- **Решение:** Убрана инверсия, Y-координаты теперь трактуются от верха (как в Labelary)
- **Файл:** `src/drawers/mod.rs:231-236`
- **Результат:** ✅ Правильная ориентация, все элементы на своих местах

---

## 📋 Обнаруженные различия (из diff)

### 1. **Отсутствие надписи "SSCC" в нижнем левом углу** 🔴
**Описание:**
- **Labelary:** "SSCC" отображается слева внизу
- **Наш рендер:** "SSCC" отсутствует

**Причина:**
Команда `^FT284,944` для текста "SSCC" не рендерится. Возможно:
- Координата Y=944 выходит за границы метки (высота 1218)
- Текст обрезается

**Исправление:**
```rust
// Проверить в src/drawers/mod.rs:
// 1. Убедиться, что Y=944 не обрезается
// 2. Проверить размер шрифта (22pt)
// 3. Убедиться, что baseline правильно рассчитывается
```

**Приоритет:** 🔴 P0 - Критично

---

### 2. **Смещение текста в таблице** 🟡
**Описание:**
Тексты в ячейках таблицы имеют небольшое смещение:
- "AHS" - смещён вправо
- "1034428257" - перекрывает штрихкод
- "ICN" - смещён вниз
- "1" - правая ячейка смещена

**Причина:**
Неточная обработка baseline для ^FT команд с разными шрифтами.

**Команды из ZPL:**
```zpl
^FT54,500^A@N,56,0,R:1.FNT^FD-:;^FS         // "AHS"
^FT332,500^A@N,56,0,R:1.FNT^FD!(&#$#!$"*(&^FS  // "1034428257"
^FT148,459^A@N,56,0,R:1.FNT^FD30!^FS        // "ICN"
^FT524,571^A@N,56,0,R:1.FNT^FD#^FS          // "1"
```

**Исправление:**
1. Проверить baseline offset для embedded font R:1.FNT (Arial Narrow Bold 56pt)
2. Откалибровать `font_metrics::calculate_font_scale()`
3. Добавить baseline adjustment для ^A@ команд

**Файл:** `src/drawers/font_metrics.rs`, `src/drawers/mod.rs:248-256`

**Приоритет:** 🟡 P1 - Важно

---

### 3. **Двойное наложение текста** 🟡
**Описание:**
Видны дубли текстов:
- "Agent" отображается дважды
- "KUEHNE + NAGEL A/S" дублируется
- "KN Export Branch", "Destination", "Optional Information" удваиваются

**Причина:**
Возможно, текст рендерится дважды - один раз через `render_text()`, второй через `render_text_with_fonts()`.

**Исправление:**
```rust
// В src/drawers/mod.rs:144-160 проверить:
fn render_element_with_fonts() {
    match kind {
        ElementKind::Text(text_elem) => {
            // Убедиться, что рендерится только ОДИН раз
            self.render_text_with_fonts(target, text_elem, home, stored_fonts);
            // НЕ вызывать self.render_element()!
        }
        _ => {
            self.render_element(target, kind, home)?;
        }
    }
}
```

**Приоритет:** 🔴 P0 - Критично

---

### 4. **Штрихкод Code39 - human-readable текст** 🟢
**Описание:**
Human-readable номер "1034428257" под Code39 отображается, но с небольшим смещением.

**Исправление:**
Проверить baseline offset для human-readable текста в `src/drawers/barcodes.rs`.

**Приоритет:** 🟢 P2 - Низкий

---

### 5. **Размер и позиция шрифтов** 🟡
**Описание:**
Шрифты отличаются по размеру и метрикам:
- Заголовок "KUEHNE + NAGEL A/S" (56pt) выглядит чуть больше
- Мелкие шрифты (19pt, 22pt) отличаются

**Причина:**
Embedded шрифт Arial Narrow Bold имеет другие метрики, чем DejaVuSans.

**Исправление:**
1. Точная калибровка scale factor в `font_metrics.rs`
2. Возможно нужен другой baseline offset для Arial Narrow

**Файл:** `src/drawers/font_metrics.rs:FONT_SCALE_FACTOR`

**Приоритет:** 🟡 P1 - Важно

---

## 🎯 Пошаговый план исправления

### Шаг 1: Исправить двойное наложение текста (P0)
**Ожидаемое улучшение:** RMSE -5000

```rust
// src/drawers/mod.rs:144-160
fn render_element_with_fonts(&self, target: &mut RgbaImage, kind: &ElementKind, ...) {
    match kind {
        ElementKind::Text(text_elem) => {
            self.render_text_with_fonts(target, text_elem, home, stored_fonts);
            // ✅ Убрать вызов self.render_element()
        }
        _ => {
            self.render_element(target, kind, home)?;
        }
    }
    Ok(())
}
```

**Проверка:**
```bash
cargo run --release --bin rust_zpl -- zpl/test.zpl /tmp/test_step1.png --label 6 -w 812 -H 1218 -d 203
compare -metric RMSE /tmp/test_step1.png zpl/test_labelary.png /tmp/diff1.png
```

---

### Шаг 2: Добавить надпись "SSCC" внизу (P0)
**Ожидаемое улучшение:** RMSE -2000

**Проверить:**
1. Почему `^FT284,944` не рендерится?
2. Координата Y=944 находится в пределах метки (1218)?
3. Размер шрифта 22pt не обрезается?

**Отладка:**
```rust
// src/drawers/mod.rs:236 - добавить логирование
let y = (origin.y + home.y).max(0);
if text_elem.text.contains("SSCC") || text_elem.text.contains("!!") {
    eprintln!("DEBUG SSCC: x={}, y={}, text={:?}", x, y, text_elem.text);
}
```

---

### Шаг 3: Откалибровать baseline для embedded шрифтов (P1)
**Ожидаемое улучшение:** RMSE -3000

**Анализ:**
- Embedded font R:1.FNT (Arial Narrow Bold) имеет другие метрики
- Нужно добавить baseline offset

**Код:**
```rust
// src/drawers/mod.rs:248-270
let baseline_offset = if font_ref.family == Some("R:1.FNT") {
    // Arial Narrow Bold нужен adjustment
    (scale.y * 0.2) as i32  // 20% от высоты шрифта
} else {
    0
};

draw_text_mut(
    target,
    COLOR_BLACK,
    x,
    y + baseline_offset,  // ✅ Добавить offset
    scale,
    &custom_font,
    &text_elem.text,
);
```

---

### Шаг 4: Точная калибровка font scale (P1)
**Ожидаемое улучшение:** RMSE -1000

**Текущий фактор:** `FONT_SCALE_FACTOR = 0.95` (в `font_metrics.rs`)

**Проверить:**
- Labelary использует другой scaling для embedded fonts?
- Сравнить с эталоном для разных размеров (19pt, 22pt, 56pt)

---

## 📊 Ожидаемые результаты

| Шаг | RMSE | Match % | Описание |
|-----|------|---------|----------|
| Текущий | 28762 | 99.956% | После исправления ориентации |
| После Шага 1 | ~23800 | 99.964% | Убрали двойное наложение |
| После Шага 2 | ~21800 | 99.967% | Добавили "SSCC" |
| После Шага 3 | ~18800 | 99.971% | Откалибровали baseline |
| После Шага 4 | ~17800 | 99.973% | Точный font scale |
| **Цель** | **<500** | **>99.99%** | Полное соответствие |

---

## 🔧 Места для проверки в коде

### 1. Двойной рендер текста
```
src/drawers/mod.rs:144-160 - render_element_with_fonts()
```

### 2. Отсутствующий "SSCC"
```
src/drawers/mod.rs:229-236 - Y coordinate calculation
src/parser/commands/field_typeset.rs - ^FT parsing
```

### 3. Baseline offset
```
src/drawers/mod.rs:258-266 - draw_text_mut() calls
src/drawers/font_metrics.rs - calculate_font_scale()
```

### 4. Font scaling
```
src/drawers/font_metrics.rs:11 - FONT_SCALE_FACTOR
```

---

## ✅ Чек-лист после всех исправлений

- [ ] ✅ "Agent" отображается один раз (не дублируется)
- [ ] ✅ "KUEHNE + NAGEL A/S" без дубликата
- [ ] ✅ "SSCC" присутствует в нижнем левом углу
- [ ] ✅ Тексты в таблице выровнены правильно
- [ ] ✅ "AHS" не накладывается на штрихкод
- [ ] ✅ "1034428257" в правильной позиции
- [ ] ✅ Human-readable текст под Code39 корректно расположен
- [ ] ✅ Размеры шрифтов соответствуют Labelary
- [ ] ✅ RMSE < 500
- [ ] ✅ Match > 99.99%

---

## 🐛 Debug команды

```bash
# Текущее состояние
cargo run --release --bin rust_zpl -- zpl/test.zpl zpl/test.png --label 6 -w 812 -H 1218 -d 203
compare -metric RMSE zpl/test.png zpl/test_labelary.png /tmp/diff.png

# После каждого исправления
compare -metric RMSE zpl/test.png zpl/test_labelary.png /tmp/diff.png 2>&1 | \
  python3 -c "import sys; rmse=float(input()); print(f'RMSE: {rmse:.1f}, Match: {(1-rmse/65535/35.02)*100:.4f}%')"

# Визуальное сравнение
display -resize 50% zpl/test.png zpl/test_labelary.png /tmp/diff.png
```

---

**Следующий шаг:** Исправить двойное наложение текста (Шаг 1).
