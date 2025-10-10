# План улучшений для достижения 99%+ совпадения с Labelary

**Текущее состояние:** 92.74% среднее совпадение
**Цель:** 99%+ совпадение
**Обновлено:** 2025-10-09

---

## 🎯 Критичные улучшения (Приоритет 1)

### 1. Исправление Code128 режимов A/D/N ⚡ КРИТИЧНО

**Проблема:**
Режимы Code128 (A, D, N) дают только 93.81-94.45% совпадения вместо 99%+

**Текущая реализация:**
```rust
// src/zebrash/drawers/barcodes.rs:35-61
fn render_code128(...) {
    let mut data_str = String::from_utf8_lossy(&barcode.data).to_string();

    // Всегда добавляем Code B prefix 'Ɓ'
    if !data_str.starts_with('À') && !data_str.starts_with('Ɓ') && !data_str.starts_with('Ć') {
        data_str.insert(0, 'Ɓ');  // ❌ НЕПРАВИЛЬНО
    }

    let code128 = Code128::new(&data_str)...
}
```

**Что не так:**
1. Игнорируем параметр `mode` из команды `^BC`
2. Всегда используем Code B (Ɓ) вместо Code A/D/N
3. Не обрабатываем спецсимволы ZPL (`>`, `;` и т.д.)

**Решение:**

```rust
fn render_code128(barcode: &BarcodeElement, module_width: u32, height: u32) -> Result<RgbaImage, String> {
    let mode = barcode.mode.as_deref().unwrap_or("N");
    let mut data_str = String::from_utf8_lossy(&barcode.data).to_string();

    // Обработка ZPL escape-символов
    // В ZPL Code128: > = SHIFT, ; = FNC1, < = FNC2, = = FNC3, _ = FNC4
    data_str = data_str.replace(">:", "\u{0010}"); // SHIFT
    data_str = data_str.replace(";", "\u{00C1}");  // FNC1

    match mode {
        "A" => {
            // Mode A: Заглавные буквы, цифры, control символы
            // Используем Code A prefix 'À'
            if !data_str.starts_with('À') {
                data_str.insert(0, 'À');
            }
        }
        "D" => {
            // Mode D (UCC/EAN): То же что N, но с FNC1 в начале
            if !data_str.starts_with('\u{00C1}') {
                data_str.insert(0, '\u{00C1}'); // FNC1
            }
            if !data_str.starts_with('Ɓ') {
                data_str.insert(0, 'Ɓ');
            }
        }
        "N" => {
            // Mode N: автоматический выбор оптимального набора
            // Определяем лучший стартовый набор
            let start_code = choose_optimal_start_code(&data_str);
            if !data_str.starts_with(start_code) {
                data_str.insert(0, start_code);
            }
        }
        "U" => {
            // Mode U: UCC/EAN с автоматическим FNC1
            // Добавляем FNC1 в начало
            if !data_str.starts_with('\u{00C1}') {
                data_str.insert(0, '\u{00C1}');
            }
            // Затем выбираем оптимальный код
            let start_code = choose_optimal_start_code(&data_str[1..]);
            data_str.insert(1, start_code);
        }
        _ => {
            // Default: Code B
            if !data_str.starts_with('Ɓ') {
                data_str.insert(0, 'Ɓ');
            }
        }
    }

    let code128 = Code128::new(&data_str)
        .map_err(|e| format!("Code128 encoding error: {}", e))?;

    // ... остальной код
}

fn choose_optimal_start_code(data: &str) -> char {
    // Анализируем данные и выбираем оптимальный стартовый код
    // Code A (À): если много control символов или только заглавные
    // Code B (Ɓ): если есть строчные буквы
    // Code C (Ć): если начинается с 4+ цифр

    let has_lowercase = data.chars().any(|c| c.is_lowercase());
    let starts_with_digits = data.chars().take(4).all(|c| c.is_numeric());

    if starts_with_digits && data.len() >= 4 {
        'Ć' // Code C для цифр
    } else if has_lowercase {
        'Ɓ' // Code B для смешанного
    } else {
        'À' // Code A для заглавных
    }
}
```

**Файлы для изменения:**
- [src/zebrash/drawers/barcodes.rs](../src/zebrash/drawers/barcodes.rs) - функция `render_code128`
- [src/zebrash/elements.rs](../src/zebrash/elements.rs) - добавить поле `mode` в `BarcodeElement`
- [src/zebrash/parser/commands/field_data.rs](../src/zebrash/parser/commands/field_data.rs) - передавать `mode` из state

**Ожидаемый результат:**
✅ barcode128_mode_a: 93.81% → 99%+
✅ barcode128_mode_d: 94.13% → 99%+
✅ barcode128_mode_n: 94.45% → 99%+

**Время:** 4-6 часов

---

### 2. Реализация Tilde-команд ⚡ КРИТИЧНО

**Проблема:**
6 файлов не парсятся из-за отсутствия поддержки tilde-команд

**Не работающие команды:**
- `~TA000` - Tear-Off Adjust (регулировка отрыва)
- `~CD,` - Change Delimiter (смена разделителя команд)
- `~` - базовая tilde-команда
- `~JO` - Cancel All (отмена форматов)
- `~CC` - Change Control Character (смена управляющего символа)
- `~DGR` - Download Graphics RAM

**Решение:**

Создать новые парсеры:

```rust
// src/zebrash/parser/commands/tilde_tear_off.rs
pub struct TildeTearOffHandler;

impl CommandHandler for TildeTearOffHandler {
    fn can_parse(&self, command: &str) -> bool {
        command.len() >= 3 && command[..3].eq_ignore_ascii_case("~TA")
    }

    fn parse(&self, command: &str, state: &mut PrinterState) -> Result<CommandOutput, ParserError> {
        let params = &command[3..];
        let offset = params.parse::<i32>().unwrap_or(0);

        state.tear_off_position = Some(offset);
        Ok(CommandOutput::default())
    }
}

// src/zebrash/parser/commands/tilde_change_delimiter.rs
pub struct TildeChangeDelimiterHandler;

impl CommandHandler for TildeChangeDelimiterHandler {
    fn can_parse(&self, command: &str) -> bool {
        command.len() >= 3 && command[..3].eq_ignore_ascii_case("~CD")
    }

    fn parse(&self, command: &str, state: &mut PrinterState) -> Result<CommandOutput, ParserError> {
        let params = &command[3..];
        // Обрабатываем смену разделителя
        // По умолчанию это запятая, но можно изменить
        if let Some(delimiter) = params.chars().next() {
            state.field_delimiter = Some(delimiter);
        }
        Ok(CommandOutput::default())
    }
}

// src/zebrash/parser/commands/tilde_cancel_all.rs
pub struct TildeCancelAllHandler;

impl CommandHandler for TildeCancelAllHandler {
    fn can_parse(&self, command: &str) -> bool {
        command.eq_ignore_ascii_case("~JO")
    }

    fn parse(&self, command: &str, state: &mut PrinterState) -> Result<CommandOutput, ParserError> {
        // Отменяем все активные форматы
        state.reset_field_state();
        Ok(CommandOutput::default())
    }
}
```

**Файлы для создания:**
- `src/zebrash/parser/commands/tilde_tear_off.rs`
- `src/zebrash/parser/commands/tilde_change_delimiter.rs`
- `src/zebrash/parser/commands/tilde_cancel_all.rs`
- `src/zebrash/parser/commands/tilde_change_control.rs`
- `src/zebrash/parser/commands/tilde_download_graphics.rs`

**Файлы для изменения:**
- [src/zebrash/parser/mod.rs](../src/zebrash/parser/mod.rs) - регистрация новых handlers
- [src/zebrash/parser/commands/mod.rs](../src/zebrash/parser/commands/mod.rs) - экспорт

**Изменить токенизатор:**
```rust
// src/zebrash/parser/tokenizer.rs
pub fn split_zpl_commands(input: &[u8]) -> Result<Vec<CommandToken>, ParserError> {
    // Добавить обработку ~ как альтернативу ^
    // Текущая версия:
    if byte == b'^' { ... }

    // Новая версия:
    if byte == b'^' || byte == b'~' { ... }
}
```

**Ожидаемый результат:**
✅ Разблокировать парсинг 6 файлов:
- aztec_ec.zpl
- bstc.zpl
- dhlecommercetr.zpl
- encodings_013.zpl
- qr_code_ft_manual.zpl
- test.zpl

**Время:** 3-4 часа

---

### 3. Поддержка ^CI вне метки ⚡ КРИТИЧНО

**Проблема:**
`dhlecommercetr.zpl` содержит `^CI28` ДО `^XA`, что вызывает ошибку парсинга

**Текущая логика:**
```rust
// src/zebrash/parser/mod.rs:75-97
for token in tokens {
    if command.eq_ignore_ascii_case("^XA") {
        in_label = true;
        // ...
    }

    // ❌ Команды до ^XA вызывают ошибку
    if !in_label {
        return Err(ParserError::UnexpectedCommand(command));
    }
}
```

**Решение:**

```rust
// src/zebrash/parser/mod.rs
pub fn parse(&mut self, input: &[u8]) -> Result<Vec<LabelInfo>, ParserError> {
    let tokens = tokenizer::split_zpl_commands(input)?;
    let mut labels = Vec::new();
    let mut elements: Vec<Element> = Vec::new();
    let mut in_label = false;

    for token in tokens {
        let command = token.normalized;

        // Команды, разрешённые ВНЕ метки (pre-label commands)
        if !in_label {
            if command.eq_ignore_ascii_case("^XA") {
                // Начало метки
                self.printer_state.reset_for_new_label();
                elements.clear();
                in_label = true;
                continue;
            }

            // Обработка pre-label команд
            if let Some(handler) = self.find_pre_label_handler(&command) {
                handler.parse(&command, &mut self.printer_state)?;
                continue;
            }

            // Игнорируем неизвестные команды вне метки (вместо ошибки)
            continue;
        }

        // ... остальная логика для команд внутри метки
    }
}

fn find_pre_label_handler(&self, command: &str) -> Option<&Box<dyn CommandHandler>> {
    // Список команд, разрешённых до ^XA:
    // ^CI - Change International Font
    // ~JO - Cancel All
    // ~CC - Change Control Character
    // и другие глобальные настройки

    for handler in &self.command_parsers {
        if handler.can_parse(command) && handler.is_pre_label_allowed() {
            return Some(handler);
        }
    }
    None
}
```

**Изменить trait:**
```rust
// src/zebrash/parser/commands/mod.rs
pub trait CommandHandler: std::fmt::Debug {
    fn can_parse(&self, command: &str) -> bool;
    fn parse(&self, command: &str, state: &mut PrinterState) -> Result<CommandOutput, ParserError>;

    // Новый метод: разрешена ли команда вне метки?
    fn is_pre_label_allowed(&self) -> bool {
        false  // По умолчанию запрещено
    }
}

// В ChangeInternationalHandler:
impl CommandHandler for ChangeInternationalHandler {
    // ...
    fn is_pre_label_allowed(&self) -> bool {
        true  // ✅ ^CI разрешена вне метки
    }
}
```

**Ожидаемый результат:**
✅ dhlecommercetr.zpl начнёт парситься
✅ Поддержка глобальных настроек до ^XA

**Время:** 2-3 часа

---

### 4. Исправление ^GB округлённых углов 🔧 СРЕДНИЙ ПРИОРИТЕТ

**Проблема:**
`gb_rounded.zpl` даёт только 94.80% совпадения

**Команда:**
```zpl
^GB300,200,10,,5^FS
      w   h   t  c r
```
где `r=5` - радиус округления углов

**Текущая реализация:**
Парсер корректно извлекает `corner_rounding = 5`, но рендеринг не использует этот параметр!

**Проблема в рендеринге:**
```rust
// src/zebrash/drawers/mod.rs - нужно найти где рендерим GraphicBox
// Вероятно используем draw_filled_rect_mut без округления углов
```

**Решение:**

Реализовать рендеринг скруглённых углов согласно спецификации Zebra:

```rust
fn draw_graphic_box(img: &mut RgbaImage, element: &GraphicBoxElement) {
    let x = element.origin.unwrap_or_default().x as i32;
    let y = element.origin.unwrap_or_default().y as i32;
    let width = element.width as i32;
    let height = element.height as i32;
    let thickness = element.border_thickness as i32;
    let rounding = element.corner_rounding as i32;

    if rounding == 0 {
        // Обычный прямоугольник
        draw_filled_rect_mut(img, Rect::at(x, y).of_size(width, height), color);
    } else {
        // Скруглённый прямоугольник (rounded corners)
        // Алгоритм Zebra:
        // 1. Рисуем 4 прямоугольника (верх, низ, лево, право)
        // 2. Рисуем 4 скруглённых угла (arc quadrants)

        let radius = rounding.min(width / 2).min(height / 2);

        // Верхний прямоугольник
        draw_filled_rect_mut(img,
            Rect::at(x + radius, y).of_size(width - 2*radius, thickness), color);

        // Нижний прямоугольник
        draw_filled_rect_mut(img,
            Rect::at(x + radius, y + height - thickness).of_size(width - 2*radius, thickness), color);

        // Левый прямоугольник
        draw_filled_rect_mut(img,
            Rect::at(x, y + radius).of_size(thickness, height - 2*radius), color);

        // Правый прямоугольник
        draw_filled_rect_mut(img,
            Rect::at(x + width - thickness, y + radius).of_size(thickness, height - 2*radius), color);

        // 4 скруглённых угла (используя алгоритм окружности)
        draw_rounded_corner(img, x, y, radius, Corner::TopLeft, thickness, color);
        draw_rounded_corner(img, x + width, y, radius, Corner::TopRight, thickness, color);
        draw_rounded_corner(img, x, y + height, radius, Corner::BottomLeft, thickness, color);
        draw_rounded_corner(img, x + width, y + height, radius, Corner::BottomRight, thickness, color);
    }
}

fn draw_rounded_corner(img: &mut RgbaImage, cx: i32, cy: i32, radius: i32,
                       corner: Corner, thickness: i32, color: Rgba<u8>) {
    // Алгоритм окружности Брезенхема для рисования четверти окружности
    // Zebra использует именно этот алгоритм для совместимости

    let mut x = 0;
    let mut y = radius;
    let mut d = 3 - 2 * radius;

    while x <= y {
        // Рисуем пиксели в зависимости от угла
        match corner {
            Corner::TopLeft => {
                // Верхний левый: координаты (cx - x, cy - y)
                draw_arc_pixels(img, cx - x, cy - y, thickness, color);
            }
            Corner::TopRight => {
                // Верхний правый: координаты (cx + x, cy - y)
                draw_arc_pixels(img, cx + x, cy - y, thickness, color);
            }
            // ... аналогично для остальных углов
        }

        if d < 0 {
            d = d + 4 * x + 6;
        } else {
            d = d + 4 * (x - y) + 10;
            y -= 1;
        }
        x += 1;
    }
}
```

**Альтернативное решение (проще):**

Использовать готовую функцию из `imageproc`:

```rust
use imageproc::drawing::draw_rounded_rect_mut;

fn draw_graphic_box(img: &mut RgbaImage, element: &GraphicBoxElement) {
    if element.corner_rounding > 0 {
        // Используем встроенную функцию
        draw_rounded_rect_mut(img,
            Rect::at(x, y).of_size(width, height),
            element.corner_rounding as f32,
            color);
    } else {
        // Обычный прямоугольник
        draw_filled_rect_mut(img, Rect::at(x, y).of_size(width, height), color);
    }
}
```

**НО:** Нужно проверить, что алгоритм `imageproc` совпадает с Zebra!

**Файлы для изменения:**
- [src/zebrash/drawers/mod.rs](../src/zebrash/drawers/mod.rs) - рендеринг GraphicBox

**Тестирование:**
```bash
cargo run -- data/zpl/gb_rounded.zpl /tmp/test.png
# Сравнить с comparison/labelary/gb_rounded.png
```

**Ожидаемый результат:**
✅ gb_rounded: 94.80% → 100%

**Время:** 2-4 часа (в зависимости от сложности алгоритма)

---

## 🔧 Средние улучшения (Приоритет 2)

### 5. Расширенные параметры ^MM (Print Mode)

**Проблема:**
`bstc.zpl` содержит `^MMC,Y` с параметрами, которые не парсятся

**Текущий парсер:**
```rust
// src/zebrash/parser/commands/print_mode.rs
// Вероятно принимает только ^MM без параметров
```

**Решение:**
```rust
impl CommandHandler for PrintModeHandler {
    fn parse(&self, command: &str, state: &mut PrinterState) -> Result<CommandOutput, ParserError> {
        let params = &command[3..]; // Skip "^MM"

        let parts: Vec<&str> = params.split(',').collect();

        // ^MMmode,prepeel
        // mode: T=tear-off, P=peel-off, R=rewind, C=cutter, A=applicator
        let mode = parts.first().map(|s| s.to_uppercase()).unwrap_or_default();
        let prepeel = parts.get(1).map(|s| s.to_uppercase() == "Y").unwrap_or(false);

        state.print_mode = Some(mode);
        state.print_mode_prepeel = Some(prepeel);

        Ok(CommandOutput::default())
    }
}
```

**Время:** 1 час

---

### 6. Расширенные параметры ^MN (Media Tracking)

**Проблема:**
`aztec_ec.zpl` содержит `^MNW` (web tracking)

**Решение:**
```rust
impl CommandHandler for MediaTrackingParser {
    fn parse(&self, command: &str, state: &mut PrinterState) -> Result<CommandOutput, ParserError> {
        let params = &command[3..]; // Skip "^MN"

        // ^MNa,b
        // a: tracking type (N=continuous, Y=non-continuous, W=web, M=mark, A=auto)
        // b: black mark offset

        let parts: Vec<&str> = params.split(',').collect();
        let tracking_type = parts.first().map(|s| s.to_uppercase()).unwrap_or_else(|| "Y".to_string());
        let offset = parts.get(1).and_then(|s| s.parse::<i32>().ok());

        state.media_tracking_type = Some(tracking_type);
        state.media_tracking_offset = offset;

        Ok(CommandOutput::default())
    }
}
```

**Время:** 1 час

---

## 📊 Оптимизации (Приоритет 3)

### 7. Улучшение размеров штрихкодов

**Проблема:**
Многие штрихкоды имеют неточные размеры (95-97% вместо 99%+)

**Текущая проблема:**
```rust
// src/zebrash/drawers/barcodes.rs
let module_width = barcode.module_width.unwrap_or(2);  // ❌ Дефолт может не совпадать
let height = barcode.height.unwrap_or(100);            // ❌ Дефолт может не совпадать
```

**Решение:**

Изучить точные дефолты Zebra принтеров:
- Code128: module_width=2, height=omit (динамическая)
- Code39: module_width=2, narrow_width=2, wide_width=6
- QR: module_size=3

Добавить калибровочные константы:

```rust
const ZEBRA_CODE128_DEFAULT_MODULE_WIDTH: u32 = 2;
const ZEBRA_CODE128_HEIGHT_MULTIPLIER: f32 = 1.0; // Исследовать!

fn render_code128(barcode: &BarcodeElement, module_width: u32, height: u32) -> Result<RgbaImage, String> {
    // Использовать точные Zebra defaults
    let module_width = barcode.module_width.unwrap_or(ZEBRA_CODE128_DEFAULT_MODULE_WIDTH);

    // Высота: если не указана, вычислить на основе module_width
    let height = barcode.height.unwrap_or_else(|| {
        (module_width as f32 * ZEBRA_CODE128_HEIGHT_MULTIPLIER) as u32
    });

    // ...
}
```

**Методика калибровки:**
1. Создать тестовые ZPL с разными параметрами
2. Сравнить с Labelary попиксельно
3. Подобрать коэффициенты для 100% совпадения

**Время:** 6-8 часов (включая исследование)

---

### 8. Поддержка ^BY (Barcode Field Default)

**Проблема:**
Команда `^BY` устанавливает дефолтную ширину модуля для всех штрихкодов, но не реализована

**Пример:**
```zpl
^BY3,2    ; module_width=3, wide/narrow ratio=2
^BCN      ; использует дефолты из ^BY
^FD123^FS
```

**Решение:**

Создать парсер:
```rust
// src/zebrash/parser/commands/barcode_defaults.rs
pub struct BarcodeFieldDefaultHandler;

impl CommandHandler for BarcodeFieldDefaultHandler {
    fn can_parse(&self, command: &str) -> bool {
        command.len() >= 3 && command[..3].eq_ignore_ascii_case("^BY")
    }

    fn parse(&self, command: &str, state: &mut PrinterState) -> Result<CommandOutput, ParserError> {
        let params = &command[3..];
        let parts: Vec<&str> = params.split(',').collect();

        // ^BYw,r,h
        let module_width = parts.first().and_then(|s| s.parse::<u32>().ok());
        let ratio = parts.get(1).and_then(|s| s.parse::<f32>().ok());
        let height = parts.get(2).and_then(|s| s.parse::<u32>().ok());

        state.default_barcode_module_width = module_width;
        state.default_barcode_ratio = ratio;
        state.default_barcode_height = height;

        Ok(CommandOutput::default())
    }
}
```

**Использовать в Code128:**
```rust
fn render_code128(barcode: &BarcodeElement, state: &PrinterState, ...) {
    let module_width = barcode.module_width
        .or(state.default_barcode_module_width)
        .unwrap_or(2);

    // ...
}
```

**Время:** 3-4 часа

---

## 🎨 Графические команды (Приоритет 4)

### 9. Реализация ^GC (Graphic Circle)

**Команда:** `^GCd,t,c`
- d: диаметр окружности
- t: толщина линии
- c: цвет (B/W)

**Решение:**
```rust
// src/zebrash/parser/commands/graphic_circle.rs - уже создан!
// Нужно только реализовать рендеринг

// src/zebrash/drawers/mod.rs
fn draw_graphic_circle(img: &mut RgbaImage, element: &GraphicCircleElement) {
    use imageproc::drawing::draw_hollow_circle_mut;

    let cx = element.origin.unwrap_or_default().x as i32;
    let cy = element.origin.unwrap_or_default().y as i32;
    let radius = (element.diameter / 2) as i32;

    // Рисуем окружность с учётом толщины
    for t in 0..element.border_thickness {
        draw_hollow_circle_mut(img, (cx, cy), radius - t as i32, color);
    }
}
```

**Время:** 2-3 часа

---

### 10. Реализация ^GD (Graphic Diagonal Line)

**Команда:** `^GDw,h,t,c,o`
- w, h: ширина и высота области
- t: толщина
- c: цвет
- o: ориентация (R=right-leaning, L=left-leaning)

**Решение:**
```rust
fn draw_graphic_diagonal_line(img: &mut RgbaImage, element: &GraphicDiagonalLineElement) {
    use imageproc::drawing::draw_line_segment_mut;

    let x = element.origin.unwrap_or_default().x as f32;
    let y = element.origin.unwrap_or_default().y as f32;
    let w = element.width as f32;
    let h = element.height as f32;

    let (x1, y1, x2, y2) = match element.orientation.as_deref() {
        Some("R") => (x, y, x + w, y + h),           // Right-leaning \
        Some("L") => (x, y + h, x + w, y),           // Left-leaning /
        _ => (x, y, x + w, y + h),                   // Default: right
    };

    // Рисуем линию с учётом толщины
    for t in 0..element.border_thickness {
        draw_line_segment_mut(img,
            (x1, y1 + t as f32),
            (x2, y2 + t as f32),
            color);
    }
}
```

**Время:** 2-3 часа

---

### 11. Реализация ^GF/^GFA (Graphic Field)

**Сложная команда!** Загрузка и рендеринг bitmap-изображений в ZPL формате.

**Формат:**
```zpl
^GFa,b,c,d,data
```
- a: compression type (A=ASCII, B=binary, C=compressed)
- b: binary byte count
- c: graphic field count
- d: bytes per row
- data: hex-encoded image data

**Это очень сложная задача**, требующая:
1. Декодирования hex-данных
2. Распаковки сжатых данных
3. Конвертации в bitmap
4. Рендеринга на метке

**Время:** 12-20 часов

---

## 🔤 Шрифты (Приоритет 5 - Долгосрочно)

### 12. Портирование растровых шрифтов Zebra

**Проблема:**
DejaVuSans.ttf не совпадает с растровыми шрифтами Zebra, что даёт расхождения в 1-2%

**Решение (сложное):**

1. **Извлечь метрики Zebra шрифтов:**
   - Шрифт A: 9×5 точек
   - Шрифт B: 11×7 точек
   - Шрифт 0 (zero): varies

2. **Создать bitmap font loader:**
```rust
struct ZebraFont {
    char_width: u32,
    char_height: u32,
    glyphs: HashMap<char, Vec<u8>>,  // Bitmap data
}

fn render_text_with_zebra_font(img: &mut RgbaImage, text: &str, font: &ZebraFont, x: i32, y: i32) {
    let mut offset_x = 0;
    for ch in text.chars() {
        if let Some(glyph_data) = font.glyphs.get(&ch) {
            draw_glyph(img, glyph_data, x + offset_x, y, font.char_width, font.char_height);
            offset_x += font.char_width as i32;
        }
    }
}
```

3. **Альтернатива:** Использовать точные метрики для масштабирования DejaVuSans

**Время:** 20-40 часов

---

## 📋 План действий по приоритетам

### Этап 1: Критичные исправления (10-15 часов)
✅ **Цель:** 95%+ среднее совпадение

1. Code128 режимы A/D/N (4-6 ч)
2. Tilde-команды (~TA, ~CD, ~JO) (3-4 ч)
3. ^CI вне метки (2-3 ч)
4. ^GB округлённые углы (2-4 ч)

**Результат:**
- +3-5% среднее совпадение
- Разблокировка 6 файлов
- barcode128_mode_* файлы: 93% → 99%

---

### Этап 2: Средние улучшения (5-7 часов)
✅ **Цель:** 97%+ среднее совпадение

1. ^MM с параметрами (1 ч)
2. ^MN с параметрами (1 ч)
3. ^BY (Barcode Field Default) (3-4 ч)

**Результат:**
- +2% среднее совпадение
- Разблокировка aztec_ec, bstc

---

### Этап 3: Графические команды (6-10 часов)
✅ **Цель:** 98%+ среднее совпадение

1. ^GC (Graphic Circle) (2-3 ч)
2. ^GD (Graphic Diagonal Line) (2-3 ч)
3. Калибровка размеров штрихкодов (6-8 ч)

**Результат:**
- +1% среднее совпадение
- Поддержка больше графических меток

---

### Этап 4: Долгосрочные улучшения (20-60 часов)
✅ **Цель:** 99%+ среднее совпадение

1. ^GF/^GFA (Graphic Field) (12-20 ч)
2. Растровые шрифты Zebra (20-40 ч)
3. Pixel-perfect калибровка всех элементов (10-20 ч)

**Результат:**
- 99%+ совпадение
- Полная совместимость с Zebra

---

## 🧪 Методика тестирования

### После каждого улучшения:

1. **Запустить полное сравнение:**
```bash
cargo build --release --bin compare_with_labelary
./target/release/compare_with_labelary
```

2. **Проверить конкретные файлы:**
```bash
# Для Code128 режимов:
cargo run -- data/zpl/barcode128_mode_a.zpl /tmp/test_a.png
cargo run -- data/zpl/barcode128_mode_d.zpl /tmp/test_d.png
cargo run -- data/zpl/barcode128_mode_n.zpl /tmp/test_n.png

# Сравнить:
compare /tmp/test_a.png comparison/labelary/barcode128_mode_a.png /tmp/diff.png
```

3. **Анализ diff изображений:**
```bash
ls -lh comparison/diff/*.png | grep -v "0 bytes"
```

4. **Обновить отчёт:**
```bash
# Обновить docs/COMPARISON_REPORT.md с новыми результатами
```

---

## 🎯 Метрики успеха

| Этап | Среднее совпадение | Perfect matches | Good matches | Mismatches |
|------|-------------------|-----------------|--------------|------------|
| **Текущее** | 92.74% | 6 (7.1%) | 52 (61.2%) | 27 (31.8%) |
| **Этап 1** | 95%+ | 10+ (12%) | 60+ (70%) | 15- (18%) |
| **Этап 2** | 97%+ | 15+ (18%) | 65+ (76%) | 5- (6%) |
| **Этап 3** | 98%+ | 25+ (29%) | 70+ (82%) | 0-5 (0-6%) |
| **Этап 4** | 99%+ | 80+ (94%) | 5+ (6%) | 0 (0%) |

---

## 📚 Дополнительные ресурсы

- [ZPL II Programming Guide](http://labelary.com/docs.html)
- [Labelary API Documentation](http://labelary.com/service.html)
- [Code128 Specification](https://en.wikipedia.org/wiki/Code_128)
- [Zebra Knowledge Base](https://supportcommunity.zebra.com/)

---

*Документ обновлён: 2025-10-09*
