# Подробные шаги реализации многострочного текста (Phase 2)

## Обзор задачи

**Проблема**: Символ `&` в ZPL должен работать как перенос строки, но наш парсер его игнорирует.

**Пример**:
```zpl
^FDTest Merchant &Sweetwater, TN &United States,37800^FS
```

**Текущий результат**:
```
Test Merchant &Sweetwater, TN &United States,37800
```

**Ожидаемый результат**:
```
Test Merchant
Sweetwater, TN
United States,37800
```

**Время**: ~1-2 часа
**Сложность**: Средняя
**Файлы для изменения**: 3 файла

---

## Шаг 1: Обновить структуру TextElement (15 минут)

### 1.1. Открыть файл `src/elements/mod.rs`

Найти структуру `TextElement`:

```rust
pub struct TextElement {
    pub origin: Option<Point>,
    pub text: String,  // ← ИЗМЕНИТЬ ЭТО
    pub font: Option<FontRef>,
    pub field_block: Option<FieldBlockParams>,
    pub reverse_print: bool,
}
```

### 1.2. Изменить поле `text` на `lines`

**Было**:
```rust
pub text: String,
```

**Стало**:
```rust
pub lines: Vec<String>,
```

### 1.3. Обновить impl Clone для TextElement

Если есть ручная реализация `Clone`, убедиться что она использует `lines` вместо `text`.

### 1.4. Обновить конструкторы

Найти все места где создаётся `TextElement::new()` или `TextElement { ... }` и обновить:

**Было**:
```rust
TextElement {
    origin: Some(Point { x: 0, y: 0 }),
    text: "Hello".to_string(),
    font: None,
    field_block: None,
    reverse_print: false,
}
```

**Стало**:
```rust
TextElement {
    origin: Some(Point { x: 0, y: 0 }),
    lines: vec!["Hello".to_string()],  // ← Теперь Vec
    font: None,
    field_block: None,
    reverse_print: false,
}
```

### 1.5. Добавить helper-метод

Добавить удобный метод для создания однострочного текста:

```rust
impl TextElement {
    /// Create a single-line text element
    pub fn single_line(text: String) -> Self {
        Self {
            origin: None,
            lines: vec![text],
            font: None,
            field_block: None,
            reverse_print: false,
        }
    }

    /// Create a multi-line text element from ZPL data (splits by &)
    pub fn from_zpl_data(text: &str) -> Self {
        let lines = text
            .split('&')
            .map(|s| s.to_string())
            .collect();

        Self {
            origin: None,
            lines,
            font: None,
            field_block: None,
            reverse_print: false,
        }
    }
}
```

---

## Шаг 2: Обновить парсер команды ^FD (30 минут)

### 2.1. Открыть файл `src/parser/commands/field_data.rs`

Найти метод `parse()` в `FieldDataHandler`.

### 2.2. Найти место где создаётся TextElement

Должен быть код похожий на:

```rust
let text_elem = TextElement {
    origin: state.current_origin,
    text: data.to_string(),  // ← ИЗМЕНИТЬ
    font: state.current_font.clone(),
    field_block: state.current_field_block.clone(),
    reverse_print: state.reverse_print,
};
```

### 2.3. Изменить на использование нового конструктора

**Было**:
```rust
text: data.to_string(),
```

**Стало**:
```rust
lines: data
    .split('&')
    .map(|s| s.to_string())
    .collect(),
```

Или использовать helper-метод:

```rust
let mut text_elem = TextElement::from_zpl_data(data);
text_elem.origin = state.current_origin;
text_elem.font = state.current_font.clone();
text_elem.field_block = state.current_field_block.clone();
text_elem.reverse_print = state.reverse_print;
```

### 2.4. Проверить другие команды

Поискать все файлы где создаётся `TextElement`:

```bash
grep -r "TextElement {" src/parser/commands/
```

Обновить каждое место аналогично.

### 2.5. Обновить команду ^FT (Field Typeset)

Если есть файл `src/parser/commands/field_typeset.rs`, обновить его аналогично.

---

## Шаг 3: Обновить рендерер текста (45 минут)

### 3.1. Открыть файл `src/drawers/mod.rs`

Найти метод `render_text()` или `render_text_with_fonts()`.

### 3.2. Найти текущий код рендеринга

Должен быть код похожий на:

```rust
fn render_text_with_fonts(
    &self,
    target: &mut RgbaImage,
    text_elem: &TextElement,
    home: Point,
    stored_fonts: &HashMap<String, Vec<u8>>,
) {
    if let Some(origin) = text_elem.origin {
        let scale = /* ... */;
        let x = (origin.x + home.x).max(0);
        let y = (origin.y + home.y).max(0);

        // Текущий код: рендерит один text
        draw_text_mut(target, COLOR_BLACK, x, y, scale, &font, &text_elem.text);
    }
}
```

### 3.3. Изменить на рендеринг нескольких строк

**Новый код**:

```rust
fn render_text_with_fonts(
    &self,
    target: &mut RgbaImage,
    text_elem: &TextElement,
    home: Point,
    stored_fonts: &HashMap<String, Vec<u8>>,
) {
    if let Some(origin) = text_elem.origin {
        let scale = text_elem.font.as_ref()
            .and_then(|font_ref| font_ref.height)
            .map(|h| PxScale::from(h as f32))
            .unwrap_or_else(|| PxScale::from(24.0));

        let base_x = (origin.x + home.x).max(0);
        let mut current_y = (origin.y + home.y).max(0);

        // Вычислить line_height на основе размера шрифта
        let line_height = text_elem.font.as_ref()
            .and_then(|font_ref| font_ref.height)
            .unwrap_or(24) as i32;

        // Получить шрифт (кастомный или по умолчанию)
        let font = self.get_font_for_text(text_elem, stored_fonts);

        // Рендерить каждую строку
        for line in &text_elem.lines {
            if !line.is_empty() {
                draw_text_mut(
                    target,
                    COLOR_BLACK,
                    base_x,
                    current_y,
                    scale,
                    &font,
                    line
                );
            }

            // Переместить Y-координату на следующую строку
            current_y += line_height;
        }
    }
}
```

### 3.4. Извлечь логику получения шрифта (рефакторинг)

Добавить helper-метод:

```rust
impl Drawer {
    /// Get font for rendering text (custom or default)
    fn get_font_for_text(
        &self,
        text_elem: &TextElement,
        stored_fonts: &HashMap<String, Vec<u8>>,
    ) -> FontVec {
        // Попытаться загрузить кастомный шрифт
        if let Some(font_ref) = &text_elem.font {
            if let Some(font_name) = &font_ref.family {
                if let Some(font_data) = stored_fonts.get(font_name) {
                    if let Ok(custom_font) = FontVec::try_from_vec(font_data.clone()) {
                        return custom_font;
                    }
                }
            }
        }

        // Fallback на DejaVu Sans
        self.font.clone()
    }
}
```

Затем использовать:

```rust
let font = self.get_font_for_text(text_elem, stored_fonts);
```

### 3.5. Обработать reverse_print

Если `text_elem.reverse_print == true`, нужно инвертировать цвета:

```rust
let text_color = if text_elem.reverse_print {
    COLOR_WHITE
} else {
    COLOR_BLACK
};

draw_text_mut(target, text_color, base_x, current_y, scale, &font, line);
```

---

## Шаг 4: Обновить тесты (30 минут)

### 4.1. Найти существующие тесты для TextElement

```bash
grep -r "TextElement" tests/
```

### 4.2. Обновить все тесты

**Было**:
```rust
let text_elem = TextElement {
    origin: Some(Point { x: 10, y: 10 }),
    text: "Hello".to_string(),
    font: None,
    field_block: None,
    reverse_print: false,
};

assert_eq!(text_elem.text, "Hello");
```

**Стало**:
```rust
let text_elem = TextElement {
    origin: Some(Point { x: 10, y: 10 }),
    lines: vec!["Hello".to_string()],
    font: None,
    field_block: None,
    reverse_print: false,
};

assert_eq!(text_elem.lines.len(), 1);
assert_eq!(text_elem.lines[0], "Hello");
```

### 4.3. Добавить новый тест для многострочного текста

Создать файл `tests/multiline_text_test.rs`:

```rust
use rust_zpl::{
    elements::{Element, TextElement, Point},
    parser::Parser,
};

#[test]
fn test_multiline_text_with_ampersand() {
    let zpl = "^XA
^FO50,50
^FDLine 1&Line 2&Line 3^FS
^XZ";

    let mut parser = Parser::new();
    let labels = parser.parse(zpl.as_bytes()).expect("Parse failed");

    assert_eq!(labels.len(), 1);

    let text_elem = labels[0]
        .elements
        .iter()
        .find_map(|e| {
            if let Element::Text(t) = e {
                Some(t)
            } else {
                None
            }
        })
        .expect("No text element found");

    assert_eq!(text_elem.lines.len(), 3);
    assert_eq!(text_elem.lines[0], "Line 1");
    assert_eq!(text_elem.lines[1], "Line 2");
    assert_eq!(text_elem.lines[2], "Line 3");
}

#[test]
fn test_single_line_text_without_ampersand() {
    let zpl = "^XA
^FO50,50
^FDSingle Line^FS
^XZ";

    let mut parser = Parser::new();
    let labels = parser.parse(zpl.as_bytes()).expect("Parse failed");

    assert_eq!(labels.len(), 1);

    let text_elem = labels[0]
        .elements
        .iter()
        .find_map(|e| {
            if let Element::Text(t) = e {
                Some(t)
            } else {
                None
            }
        })
        .expect("No text element found");

    assert_eq!(text_elem.lines.len(), 1);
    assert_eq!(text_elem.lines[0], "Single Line");
}

#[test]
fn test_empty_lines_from_consecutive_ampersands() {
    let zpl = "^XA
^FO50,50
^FDLine 1&&Line 3^FS
^XZ";

    let mut parser = Parser::new();
    let labels = parser.parse(zpl.as_bytes()).expect("Parse failed");

    let text_elem = labels[0]
        .elements
        .iter()
        .find_map(|e| {
            if let Element::Text(t) = e {
                Some(t)
            } else {
                None
            }
        })
        .expect("No text element found");

    assert_eq!(text_elem.lines.len(), 3);
    assert_eq!(text_elem.lines[0], "Line 1");
    assert_eq!(text_elem.lines[1], ""); // Пустая строка
    assert_eq!(text_elem.lines[2], "Line 3");
}
```

### 4.4. Запустить все тесты

```bash
cargo test
```

Убедиться что все тесты проходят.

---

## Шаг 5: Тестирование на реальных файлах (20 минут)

### 5.1. Тест на amazon.zpl

```bash
cargo build --release
./target/release/rust_zpl zpl/amazon.zpl /tmp/amazon_multiline.png -w 812 -H 1218
```

### 5.2. Сравнить с эталоном

```bash
compare -metric RMSE /tmp/amazon_multiline.png zpl/amazon_labelary.png /tmp/amazon_diff.png
```

**Ожидаемый результат**: Совпадение должно улучшиться с **68.2%** до **~85-90%**.

### 5.3. Визуальная проверка

Открыть изображения и убедиться что:
- Адреса разбиты на строки
- Символ `&` не отображается
- Позиционирование текста правильное

### 5.4. Проверить на других файлах

```bash
./target/release/rust_zpl zpl/fedex.zpl /tmp/fedex_test.png -w 812 -H 1218
./target/release/rust_zpl zpl/ups.zpl /tmp/ups_test.png -w 812 -H 1218
./target/release/rust_zpl zpl/usps.zpl /tmp/usps_test.png -w 812 -H 1218
```

---

## Шаг 6: Обработка edge cases (15 минут)

### 6.1. Пустые строки

Убедиться что пустые строки (два `&&` подряд) обрабатываются:

```rust
for line in &text_elem.lines {
    if !line.is_empty() {
        // Рендерить только непустые строки
        draw_text_mut(...);
    }
    current_y += line_height; // Но Y двигается всегда
}
```

### 6.2. Trailing ampersands

ZPL код `^FDHello&^FS` должен создать:
```
lines = ["Hello", ""]
```

Убедиться что парсер это обрабатывает (split создаёт пустую строку в конце).

### 6.3. Экранирование

Проверить: нужно ли экранирование `&`? В ZPL нет стандартного способа экранирования, но если есть `\&`, нужно его обработать.

---

## Шаг 7: Документация (10 минут)

### 7.1. Обновить CLAUDE.md

Добавить в секцию "Текущие достижения":

```markdown
- ✅ Поддержка многострочного текста с символом `&` как разделителем строк
```

### 7.2. Обновить комментарии в коде

В `src/elements/mod.rs`:

```rust
/// Text element that can contain multiple lines.
/// In ZPL, the ampersand (&) character is used as a line break.
/// Example: "Line 1&Line 2" renders as two lines.
pub struct TextElement {
    pub origin: Option<Point>,
    pub lines: Vec<String>,  // Split by & in ZPL
    pub font: Option<FontRef>,
    pub field_block: Option<FieldBlockParams>,
    pub reverse_print: bool,
}
```

### 7.3. Обновить CHANGELOG (если есть)

Добавить:

```markdown
## [Unreleased]

### Added
- Support for multi-line text using `&` as line separator in ZPL `^FD` commands

### Changed
- `TextElement.text: String` → `TextElement.lines: Vec<String>`

### Fixed
- Text with `&` symbols now renders correctly as multiple lines
```

---

## Шаг 8: Коммит изменений

### 8.1. Проверить что всё работает

```bash
cargo fmt
cargo clippy -- -D warnings
cargo test
```

### 8.2. Создать коммит

```bash
git add src/elements/mod.rs src/parser/commands/field_data.rs src/drawers/mod.rs tests/multiline_text_test.rs
git commit -m "Implement multi-line text support with & as line separator

- Change TextElement.text to lines: Vec<String>
- Update field_data parser to split by &
- Update text renderer to draw multiple lines with proper line spacing
- Add tests for multi-line text handling
- Improves accuracy on address labels from ~68% to ~85-90%"
```

---

## Возможные проблемы и решения

### Проблема 1: Line spacing слишком большой/маленький

**Симптом**: Строки слишком далеко/близко друг к другу

**Решение**: Настроить коэффициент `line_height`:

```rust
let line_height = (text_elem.font.as_ref()
    .and_then(|font_ref| font_ref.height)
    .unwrap_or(24) as f32 * 1.2) as i32;  // +20% spacing
```

### Проблема 2: Компиляция не проходит из-за использования text

**Симптом**: Ошибки типа "field `text` not found"

**Решение**: Поиск всех использований:

```bash
grep -r "\.text" src/ | grep TextElement
```

Заменить все `elem.text` на `elem.lines.join(" ")` или `elem.lines[0]` в зависимости от контекста.

### Проблема 3: Тесты падают

**Симптом**: Старые тесты не компилируются

**Решение**: Обновить все тесты, заменив:
- `text: "..."` → `lines: vec!["..."]`
- `elem.text` → `elem.lines[0]` или `elem.lines.join("\n")`

### Проблема 4: Field Block не работает с многострочным текстом

**Симптом**: `^FB` (Field Block) работает некорректно с `&`

**Решение**: Это более сложная задача. Field Block должен:
1. Сначала объединить все lines в одну строку
2. Затем применить word wrap
3. Затем снова разбить на lines

Это можно отложить на Phase 3 или 4.

---

## Проверочный список (Checklist)

- [ ] Изменён `TextElement.text` на `TextElement.lines` в `src/elements/mod.rs`
- [ ] Добавлены helper-методы `single_line()` и `from_zpl_data()`
- [ ] Обновлён парсер `^FD` в `src/parser/commands/field_data.rs`
- [ ] Обновлён рендерер в `src/drawers/mod.rs` для рисования нескольких строк
- [ ] Извлечена логика получения шрифта в `get_font_for_text()`
- [ ] Все существующие тесты обновлены
- [ ] Добавлены новые тесты для многострочного текста
- [ ] `cargo test` проходит успешно
- [ ] `cargo clippy -- -D warnings` проходит без ошибок
- [ ] `cargo fmt` применён
- [ ] Протестировано на amazon.zpl - совпадение улучшилось
- [ ] Протестировано на других файлах (fedex, ups, usps)
- [ ] Обновлена документация
- [ ] Создан git commit

---

## Следующие шаги после завершения

После успешной реализации Phase 2:

1. **Измерить улучшение**: Запустить сравнение на всех 96 ZPL файлах
2. **Обновить метрики**: Обновить COMPARISON_REPORT.md
3. **Решить**: Нужна ли Phase 3 (встроенные шрифты Zebra)?

Если качество устраивает (~85-90% на большинстве файлов), можно:
- Перейти к другим задачам
- Опубликовать версию
- Запросить feedback от пользователей

Если нужно ещё лучше (>95%), переходить к Phase 3.

---

## Контакты и помощь

Если что-то не работает:
1. Запусти `cargo test --lib` чтобы найти конкретный провалившийся тест
2. Запусти `cargo clippy` для подсказок по коду
3. Проверь логи: добавь `println!()` для отладки
4. Проверь что все изменения применены правильно

**Удачи! 🚀**
