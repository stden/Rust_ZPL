# Анализ test.zpl - Текущее состояние и план улучшения

**Дата:** 2025-10-12
**Файл:** `zpl/test.zpl` (107 KB, 7 меток)
**Текущее совпадение:** 91.31% (RMSE: 22030.9)
**Цель:** >99.5%

> **Обновление:** автоматический отчет `comparison_output/comparison_report.txt` зафиксировал совпадение **86.66%** (131,951 отличающихся пикселей, RMSE 90.06). Ниже сохранены заметки по состоянию на 91.31%.

---

## 📋 Обзор файла

### Характеристики
- **Размер:** 107 KB (109,568 байт)
- **Формат:** ASCII text, no line terminators (одна длинная строка)
- **Структура:** Встроенный TTF шрифт через `~DUR` + 7 меток
- **Особенности:**
  - Использует tilde-команды (`~CC^`, `~CD,`, `~CT~`)
  - Встроенный шрифт Arial Narrow Bold (R:1.FNT) через `~DUR:1,17364,...`
  - Сложные метки с таблицами, штрихкодами и текстом

### Команды ZPL в test.zpl
```zpl
~CC^          # Change control character (не поддерживается)
~CD,          # Change delimiter (не поддерживается)
~CT~          # Control prefix (не поддерживается)
^XA           # Label start
^IDR:1.FNT    # Image delete (font cleanup)
^XZ           # Label end
^XA           # Label start
^IDR:1.TTF    # Image delete (TTF cleanup)
^XZ           # Label end
~DUR:1,17364,...  # Download graphics/font (ЧАСТИЧНО поддерживается)
```

---

## 🔍 Текущие проблемы

### 1. ❌ Tilde-команды не поддерживаются (P0)
**Статус:** ❌ Блокирует корректный парсинг

**Проблема:**
```
~CC^ - Change Control Character (меняет ^ на другой символ)
~CD, - Change Delimiter (меняет , на другой разделитель)
~CT~ - Control Prefix (меняет ~ на другой префикс)
```

**Влияние:**
- Парсер не распознаёт эти команды
- Текст после `~DUR` может интерпретироваться неправильно
- Встроенный шрифт загружается, но настройки разделителей игнорируются

**Решение:**
1. Добавить обработку tilde-команд в `src/parser/tokenizer.rs`
2. Реализовать `parse_tilde_command()` для `~CC`, `~CD`, `~CT`
3. Сохранять состояние control characters в парсере

**Приоритет:** 🔴 P0 - Критично

**Ожидаемый выигрыш:** +2-3% совпадения

---

### 2. ❌ ~DUR встроенный шрифт (P0)
**Статус:** ⚠️ Частично поддерживается (PR #19)

**Проблема:**
- `~DUR:1,17364,0001000...` загружает Arial Narrow Bold 17KB
- Команда парсится, но шрифт используется некорректно
- Метрики шрифта (baseline, scale) отличаются от DejaVuSans

**Текущая реализация:**
```rust
// src/parser/commands/download_graphics.rs - PR #19
"DUR" => {
    // Парсим формат, размер, данные
    // Сохраняем в stored_fonts
}
```

**Что не работает:**
1. **Baseline offset** - Arial Narrow Bold имеет другие метрики
2. **Font scaling** - текущий `FONT_SCALE_FACTOR = 0.95` не подходит
3. **Character spacing** - межсимвольные интервалы отличаются

**Решение:**
```rust
// src/drawers/font_metrics.rs
pub fn get_font_baseline_offset(font_family: &str, font_size: f32) -> i32 {
    match font_family {
        "R:1.FNT" => (font_size * 0.2) as i32,  // Arial Narrow Bold
        _ => 0,
    }
}

// src/drawers/mod.rs:248-270
let baseline_offset = get_font_baseline_offset(&font_ref.family, scale.y);
draw_text_mut(target, COLOR_BLACK, x, y + baseline_offset, scale, &custom_font, &text);
```

**Приоритет:** 🔴 P0 - Критично

**Ожидаемый выигрыш:** +3-4% совпадения

---

### 3. 🟡 Двойное наложение текста (P0)
**Статус:** ❌ Баг в рендере

**Описание:**
Некоторые тексты отображаются дважды:
- "Agent" - дублируется
- "KUEHNE + NAGEL A/S" - два раза
- "Destination", "Optional Information" - двойные

**Причина:**
Текст рендерится и через `render_text()` и через `render_text_with_fonts()`.

**Код:**
```rust
// src/drawers/mod.rs:144-160
fn render_element_with_fonts(&self, target: &mut RgbaImage, kind: &ElementKind, ...) {
    match kind {
        ElementKind::Text(text_elem) => {
            self.render_text_with_fonts(target, text_elem, home, stored_fonts);
            // ❌ BUG: НЕ нужно вызывать self.render_element() снова!
        }
        _ => {
            self.render_element(target, kind, home)?;
        }
    }
}
```

**Решение:**
Убрать второй вызов рендера текста.

**Файл:** [src/drawers/mod.rs:144-160](src/drawers/mod.rs#L144-L160)

**Приоритет:** 🔴 P0 - Критично

**Ожидаемый выигрыш:** +2-3% совпадения

---

### 4. 🟡 Отсутствие надписи "SSCC" (P0)
**Статус:** ❌ Текст не рендерится

**Описание:**
В нижнем левом углу должна быть надпись "SSCC" (или её ZPL эквивалент `!!`), но она отсутствует.

**Команда ZPL:**
```zpl
^FT284,944^A0N,22,0^FD!!^FS    # "!!" = "SSCC" в Labelary encoding
```

**Возможные причины:**
1. Координата Y=944 обрезается (высота метки 1218)
2. Шрифт размером 22pt выходит за границы
3. Текст `!!` не декодируется правильно

**Отладка:**
```rust
// src/drawers/mod.rs:229-236
let y = (origin.y + home.y).max(0);
if text_elem.text.contains("!!") || text_elem.text.contains("SSCC") {
    eprintln!("🔍 DEBUG SSCC: x={}, y={}, text={:?}, font_size={:?}",
              x, y, text_elem.text, text_elem.font_size);
}
```

**Приоритет:** 🔴 P0 - Критично

**Ожидаемый выигрыш:** +1-2% совпадения

---

### 5. 🟡 Смещение текста в таблице (P1)
**Статус:** ⚠️ Неточная baseline

**Описание:**
Тексты в ячейках таблицы имеют смещение:
- "AHS" - смещён вправо
- "1034428257" - перекрывает штрихкод
- "ICN" - смещён вниз
- "1" - правая ячейка смещена

**Команды ZPL:**
```zpl
^FT54,500^A@N,56,0,R:1.FNT^FD-:;^FS           # "AHS"
^FT332,500^A@N,56,0,R:1.FNT^FD!(&#$#!$"*(&^FS # "1034428257"
^FT148,459^A@N,56,0,R:1.FNT^FD30!^FS          # "ICN"
^FT524,571^A@N,56,0,R:1.FNT^FD#^FS            # "1"
```

**Причина:**
Embedded font R:1.FNT (Arial Narrow Bold 56pt) имеет другую baseline, чем DejaVuSans.

**Решение:**
См. пункт 2 - добавить baseline offset для R:1.FNT.

**Приоритет:** 🟡 P1 - Важно

**Ожидаемый выигрыш:** +1-2% совпадения

---

### 6. 🟢 Штрихкоды и графика
**Статус:** ✅ Работают хорошо

**Описание:**
- Code128 штрихкоды рендерятся корректно
- Code39 с human-readable текстом - ОК
- QR коды - ОК
- Aztec коды - stub (не реализованы, но не критично для test.zpl)

**Замечания:**
- SSCC human-readable текст под Code128 отображается правильно
- Калибровка ширины штрихов (`ZEBRA_WIDTH_CALIBRATION = 0.9`) работает

---

## 🎯 Пошаговый план улучшения

### Phase 1: Критичные исправления (P0) → 97%
**Время:** 3-4 часа

**Шаг 1.1: Tilde-команды**
```rust
// src/parser/tokenizer.rs
fn parse_tilde_command(&mut self, cmd: &str) -> Result<Command> {
    match cmd {
        "CC" => {
            // ~CC<char> - change control character
            let new_char = self.read_char()?;
            self.control_char = new_char;
            Ok(Command::ChangeControlChar(new_char))
        }
        "CD" => {
            // ~CD<char> - change delimiter
            let new_delim = self.read_char()?;
            self.delimiter = new_delim;
            Ok(Command::ChangeDelimiter(new_delim))
        }
        "CT" => {
            // ~CT<char> - change tilde
            let new_tilde = self.read_char()?;
            self.tilde_char = new_tilde;
            Ok(Command::ChangeTilde(new_tilde))
        }
        _ => Err(ParseError::UnsupportedCommand(format!("~{}", cmd)))
    }
}
```

**Файл:** [src/parser/tokenizer.rs](src/parser/tokenizer.rs)

**Тест:**
```bash
cargo test test_tilde_commands -- --nocapture
```

**Ожидаемый выигрыш:** +2% (парсер корректно читает метку)

---

**Шаг 1.2: Baseline offset для embedded fonts**
```rust
// src/drawers/font_metrics.rs
pub const ARIAL_NARROW_BASELINE_OFFSET: f32 = 0.2;  // 20% от высоты

pub fn get_font_baseline_offset(font_family: Option<&String>, font_size: f32) -> i32 {
    match font_family {
        Some(family) if family.contains("R:1.FNT") => {
            (font_size * ARIAL_NARROW_BASELINE_OFFSET) as i32
        }
        _ => 0,
    }
}

// src/drawers/mod.rs:258-270
let baseline_offset = get_font_baseline_offset(
    text_elem.font_ref.as_ref().map(|f| &f.family),
    scale.y
);

draw_text_mut(
    target,
    COLOR_BLACK,
    x,
    y + baseline_offset,  // ✅ Добавили offset
    scale,
    &custom_font,
    &text_elem.text,
);
```

**Файлы:**
- [src/drawers/font_metrics.rs](src/drawers/font_metrics.rs)
- [src/drawers/mod.rs:258-270](src/drawers/mod.rs#L258-L270)

**Тест:**
```bash
cargo run --release --bin rust_zpl -- zpl/test.zpl /tmp/test_baseline.png --label 6 -w 812 -H 1218 -d 203
compare -metric RMSE /tmp/test_baseline.png zpl/test_labelary.png /tmp/diff.png
```

**Ожидаемый выигрыш:** +3% (тексты выровнены)

---

**Шаг 1.3: Убрать двойное наложение**
```rust
// src/drawers/mod.rs:144-160
fn render_element_with_fonts(
    &self,
    target: &mut RgbaImage,
    kind: &ElementKind,
    home: Point,
    stored_fonts: &HashMap<String, Font>,
) -> Result<()> {
    match kind {
        ElementKind::Text(text_elem) => {
            self.render_text_with_fonts(target, text_elem, home, stored_fonts);
            // ✅ УБРАЛИ второй вызов рендера
        }
        _ => {
            self.render_element(target, kind, home)?;
        }
    }
    Ok(())
}
```

**Файл:** [src/drawers/mod.rs:144-160](src/drawers/mod.rs#L144-L160)

**Тест:**
```bash
cargo run --release --bin rust_zpl -- zpl/test.zpl /tmp/test_nodupe.png --label 6 -w 812 -H 1218 -d 203
# Проверить, что "Agent" и "KUEHNE + NAGEL" отображаются один раз
```

**Ожидаемый выигрыш:** +2% (убрали дубли)

---

**Шаг 1.4: Исправить "SSCC" текст**
```rust
// src/drawers/mod.rs:229-236
let y = (origin.y + home.y).max(0);

// DEBUG для SSCC
if text_elem.text.contains("!!") {
    eprintln!("🔍 SSCC render: x={}, y={}, text={:?}, font_size={:?}, height={}",
              x, y, text_elem.text, text_elem.font_size, target.height());
}

// Убедиться, что Y не выходит за границы
if y < target.height() as i32 {
    draw_text_mut(target, COLOR_BLACK, x, y, scale, font, &text_elem.text);
} else {
    eprintln!("⚠️  Text clipped: y={} >= height={}", y, target.height());
}
```

**Файл:** [src/drawers/mod.rs:229-236](src/drawers/mod.rs#L229-L236)

**Тест:**
```bash
cargo run --release --bin rust_zpl -- zpl/test.zpl /tmp/test_sscc.png --label 6 -w 812 -H 1218 -d 203 2>&1 | grep SSCC
```

**Ожидаемый выигрыш:** +1% ("SSCC" отображается)

---

### Phase 2: Точная калибровка (P1) → 99%
**Время:** 2-3 часа

**Шаг 2.1: Font scale калибровка**
```rust
// src/drawers/font_metrics.rs
pub const FONT_SCALE_FACTOR: f32 = 0.95;  // Текущее значение

// Проверить для разных размеров:
// - 19pt, 22pt, 56pt
// Возможно нужен динамический scale:
pub fn get_font_scale_factor(font_size: f32) -> f32 {
    match font_size {
        s if s < 30.0 => 0.96,  // Мелкие шрифты
        s if s < 60.0 => 0.95,  // Средние
        _ => 0.94,              // Крупные
    }
}
```

**Файл:** [src/drawers/font_metrics.rs](src/drawers/font_metrics.rs)

**Ожидаемый выигрыш:** +1% (точный размер шрифтов)

---

**Шаг 2.2: Character spacing**
```rust
// src/drawers/mod.rs - добавить letter-spacing
let letter_spacing = match font_family {
    Some(family) if family.contains("R:1.FNT") => 1.05,  // Arial Narrow шире
    _ => 1.0,
};

// Применить при рендере текста
```

**Ожидаемый выигрыш:** +0.5% (межсимвольные интервалы)

---

## 📊 Ожидаемые результаты

| Этап | RMSE | Match % | Улучшение | Описание |
|------|------|---------|-----------|----------|
| **Текущий** | 22030.9 | 91.31% | - | Базовый рендер |
| После 1.1 | ~20500 | 92.5% | +1.2% | Tilde-команды |
| После 1.2 | ~17500 | 94.5% | +2.0% | Baseline offset |
| После 1.3 | ~15000 | 96.0% | +1.5% | Убрали дубли |
| После 1.4 | ~14000 | 96.8% | +0.8% | SSCC текст |
| **После P0** | ~14000 | **97.0%** | +5.7% | Все P0 исправления |
| После 2.1 | ~12000 | 98.0% | +1.0% | Font scale |
| После 2.2 | ~11000 | 98.5% | +0.5% | Letter spacing |
| **Цель** | **<5000** | **>99.5%** | - | Идеальное совпадение |

---

## 🔧 Места для изменений в коде

### Файлы для правки

1. **src/parser/tokenizer.rs**
   - Добавить `parse_tilde_command()`
   - Сохранять состояние control characters

2. **src/drawers/font_metrics.rs**
   - Добавить `get_font_baseline_offset()`
   - Добавить `get_font_scale_factor()`
   - Константы для Arial Narrow Bold

3. **src/drawers/mod.rs**
   - Строки 144-160: убрать двойной рендер
   - Строки 229-236: отладка SSCC
   - Строки 258-270: применить baseline offset

4. **src/parser/commands/download_graphics.rs** (PR #19)
   - Убедиться, что ~DUR корректно сохраняет шрифт

---

## ✅ Чек-лист после всех исправлений

**Phase 1 (P0):**
- [ ] Tilde-команды `~CC`, `~CD`, `~CT` парсятся
- [ ] Embedded font R:1.FNT используется с baseline offset
- [ ] "Agent", "KUEHNE + NAGEL" отображаются один раз (нет дублей)
- [ ] "SSCC" присутствует в нижнем левом углу
- [ ] Тексты в таблице не перекрываются

**Phase 2 (P1):**
- [ ] Font scale точно откалиброван для 19pt, 22pt, 56pt
- [ ] Letter spacing для Arial Narrow Bold корректен
- [ ] Human-readable текст под Code39 правильно расположен

**Метрики:**
- [ ] RMSE < 14000 (после P0)
- [ ] Match > 97% (после P0)
- [ ] RMSE < 5000 (после P1+P2)
- [ ] Match > 99.5% (финальная цель)

---

## 🐛 Debug команды

```bash
# Текущий рендер
cargo run --release --bin rust_zpl -- zpl/test.zpl zpl/test.png --label 6 -w 812 -H 1218 -d 203

# Сравнение с Labelary
compare -metric RMSE zpl/test.png zpl/test_labelary.png /tmp/diff.png 2>&1

# Расчёт процента совпадения
python3 -c "
import sys
rmse = float(input('Enter RMSE: '))
total_pixels = 812 * 1218
max_diff = 255
normalized = rmse / (max_diff * (total_pixels ** 0.5))
match = (1 - normalized) * 100
print(f'Match: {match:.2f}%')
"

# Визуальное сравнение
display -resize 50% zpl/test.png zpl/test_labelary.png /tmp/diff.png
```

---

## 📝 Заметки

### Встроенный шрифт TTF
- **Формат:** `~DUR:drive,name,size,data`
- **Пример:** `~DUR:1,17364,0001000...` (Arial Narrow Bold, 17KB)
- **Загрузка:** Через PR #19 в `parse_download_graphics()`
- **Использование:** `^A@N,56,0,R:1.FNT` - ссылка на "R:1.FNT"

### Структура test.zpl
```
~CC^                  # Change control to ^
~CD,                  # Change delimiter to ,
~CT~                  # Change tilde to ~
^XA^IDR:1.FNT^XZ      # Delete old font
^XA^IDR:1.TTF^XZ      # Delete old TTF
~DUR:1,17364,...      # Download Arial Narrow Bold
^XA                   # Label 0 (не используется)
^XZ
...
^XA                   # Label 6 (ОСНОВНАЯ метка для теста)
  ^FT54,500^A@N,56,0,R:1.FNT^FD-:;^FS
  ... (много команд)
^XZ
```

**Label для тестирования:** `--label 6`

---

**Следующий шаг:** Начать с Phase 1, Шаг 1.1 (Tilde-команды)
