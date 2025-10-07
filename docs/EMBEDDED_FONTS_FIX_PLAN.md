# План исправления: Поддержка встроенных TrueType шрифтов

**Дата:** 2025-10-12
**Текущий RMSE:** 28762.4 (43.9% различий)
**Целевой RMSE:** <500 (>99.99% совпадение)

## Проблема

В test.zpl используются **встроенные TrueType шрифты** (R:1.FNT, R:2.FNT, R:3.FNT), загруженные через команду `~DUR`. Текущая реализация игнорирует эти шрифты и рендерит все текстом через DejaVuSans, что приводит к:

1. **Неправильным глифам**: Символы `!!"#!#$!%#%!&&!$&'!'` в шрифте R:3.FNT отображают другие символы (вероятно "SSCC")
2. **Неправильным метрикам**: Ширина, высота, интервалы отличаются от оригинальных шрифтов
3. **Большому RMSE**: 43.9% пикселей различаются

## Анализ ZPL файла

### Загрузка шрифтов в test.zpl

```zpl
~DUR:1,17364,<17KB hex-данных TrueType шрифта>
^XA^IDR:1.FNT^XZ    # Сохранить шрифт как R:1.FNT
^XA^IDR:1.TTF^XZ    # Сохранить как R:1.TTF
```

**Найдено 3 шрифта:**
- **R:1.FNT / R:1.TTF** - Arial Narrow Bold (17364 байта)
- **R:2.FNT / R:2.TTF** - Вероятно Arial Narrow Regular
- **R:3.FNT / R:3.TTF** - Вероятно специальный шрифт с кастомными глифами

### Использование шрифтов

```zpl
^FT61,997^A@N,56,0,R:1.FNT^FD!!""^FS         # Шрифт R:1, размер 56pt
^FT54,500^A@N,19,0,R:2.FNT^FD!"#$%&'$%(&^FS  # Шрифт R:2, размер 19pt
^FT284,944^A@N,22,0,R:3.FNT^FD!!"#!#$!%#%!&&!$&'!'^FS  # Шрифт R:3, размер 22pt
```

Команда `^A@` задает шрифт:
- Формат: `^A@o,h,w,font_name`
- `o` - ориентация (N=normal, R=90°, I=180°, B=270°)
- `h` - высота в точках
- `w` - ширина (0=пропорциональная)
- `font_name` - имя шрифта (например, R:1.FNT)

## План реализации

### Phase 1: Парсинг ~DUR команды ✅ (ЗАВЕРШЕНО)

**Статус:** ✅ Уже реализовано в [src/parser/tokenizer.rs:48-93](../src/parser/tokenizer.rs#L48-L93)

Токенизатор корректно извлекает команду ~DUR с правильной длиной hex-данных.

### Phase 2: Сохранение встроенных шрифтов (2-3 часа)

**Цель:** Парсить ~DUR и сохранять TrueType данные в состоянии принтера

#### 2.1. Обновить PrinterState

**Файл:** [src/printers/mod.rs](../src/printers/mod.rs)

```rust
use std::collections::HashMap;

pub struct PrinterState {
    // ... существующие поля ...

    /// Встроенные TrueType шрифты, загруженные через ~DUR
    /// Ключ: имя устройства (например "1", "R", "E")
    /// Значение: hex-строка TrueType данных
    pub embedded_fonts: HashMap<String, Vec<u8>>,

    /// Сопоставление имён шрифтов с устройствами
    /// Ключ: "R:1.FNT", "R:1.TTF", "E:ARIAL.TTF"
    /// Значение: имя устройства для поиска в embedded_fonts
    pub font_names: HashMap<String, String>,
}
```

**Изменения в reset():**
```rust
fn reset(&mut self) {
    // ... существующий код ...
    self.embedded_fonts.clear();  // Очищать между лейблами?
    // font_names НЕ очищать - они доступны для всех лейблов
}
```

#### 2.2. Создать обработчик ~DUR команды

**Файл:** `src/parser/commands/download_unbounded_resource.rs` (уже существует!)

```rust
use crate::parser::{CommandHandler, CommandOutput, ParserError};
use crate::PrinterState;

pub struct DownloadUnboundedResourceHandler;

impl CommandHandler for DownloadUnboundedResourceHandler {
    fn can_parse(&self, command: &str) -> bool {
        command.len() >= 4 && command[..4].eq_ignore_ascii_case("~DUR")
    }

    fn parse(&self, command: &str, state: &mut PrinterState) -> Result<CommandOutput, ParserError> {
        // Формат: ~DUR:device,length,hexdata
        // Пример: ~DUR:1,17364,00010000000D00800003...

        let data = &command[4..]; // Skip "~DUR"

        // Убрать : если есть
        let data = data.strip_prefix(':').unwrap_or(data);

        // Найти первую запятую (после device)
        let parts: Vec<&str> = data.splitn(3, ',').collect();

        if parts.len() < 3 {
            return Err(ParserError::InvalidCommand(
                "~DUR requires device,length,hexdata".to_string()
            ));
        }

        let device = parts[0].trim().to_string();
        let length: usize = parts[1].trim().parse()
            .map_err(|_| ParserError::InvalidCommand("Invalid length in ~DUR".to_string()))?;

        let hex_data = parts[2];

        // Декодировать hex-строку в байты
        let expected_hex_len = length * 2;
        let hex_to_decode = &hex_data[..expected_hex_len.min(hex_data.len())];

        let bytes = hex_string_to_bytes(hex_to_decode)?;

        // Сохранить в состоянии принтера
        state.embedded_fonts.insert(device.clone(), bytes);

        eprintln!("[~DUR] Loaded font for device '{}': {} bytes", device, length);

        Ok(CommandOutput::default())
    }
}

/// Декодирует hex-строку в байты
fn hex_string_to_bytes(hex: &str) -> Result<Vec<u8>, ParserError> {
    let mut bytes = Vec::with_capacity(hex.len() / 2);

    for chunk in hex.as_bytes().chunks(2) {
        if chunk.len() == 2 {
            let hex_str = std::str::from_utf8(chunk)
                .map_err(|_| ParserError::InvalidCommand("Invalid UTF-8 in hex data".to_string()))?;

            let byte = u8::from_str_radix(hex_str, 16)
                .map_err(|_| ParserError::InvalidCommand(format!("Invalid hex: {}", hex_str)))?;

            bytes.push(byte);
        }
    }

    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dur_simple() {
        let handler = DownloadUnboundedResourceHandler;
        let mut state = PrinterState::default();

        // Простой пример: 6 байт = "ABCDEF"
        handler.parse("~DUR:1,6,414243444546", &mut state).unwrap();

        assert_eq!(state.embedded_fonts.len(), 1);
        assert_eq!(state.embedded_fonts.get("1"), Some(&vec![0x41, 0x42, 0x43, 0x44, 0x45, 0x46]));
    }

    #[test]
    fn test_dur_without_colon() {
        let handler = DownloadUnboundedResourceHandler;
        let mut state = PrinterState::default();

        handler.parse("~DUR1,3,414243", &mut state).unwrap();

        assert_eq!(state.embedded_fonts.get("1"), Some(&vec![0x41, 0x42, 0x43]));
    }

    #[test]
    fn test_hex_decode() {
        let bytes = hex_string_to_bytes("48656C6C6F").unwrap();
        assert_eq!(bytes, b"Hello");
    }
}
```

#### 2.3. Обновить обработчик ^ID команды

**Файл:** `src/parser/commands/image_delete.rs`

```rust
// ^ID команда используется для именования загруженных ресурсов
// Формат: ^IDdevice:name
// Пример: ^IDR:1.FNT - назвать ресурс на устройстве R именем "1.FNT"

impl CommandHandler for ImageDeleteHandler {
    fn parse(&self, command: &str, state: &mut PrinterState) -> Result<CommandOutput, ParserError> {
        let data = &command[3..]; // Skip "^ID"

        // Формат: device:name
        if let Some((device, name)) = data.split_once(':') {
            let device = device.trim().to_string();
            let name = format!("{}:{}", device, name.trim());

            // Сопоставить имя с устройством
            state.font_names.insert(name, device);

            eprintln!("[^ID] Mapped font name '{}' to device '{}'", name, device);
        }

        Ok(CommandOutput::default())
    }
}
```

#### 2.4. Зарегистрировать обработчики

**Файл:** [src/parser/command_registry.rs](../src/parser/command_registry.rs)

```rust
use crate::parser::commands::download_unbounded_resource::DownloadUnboundedResourceHandler;

impl Default for CommandRegistry {
    fn default() -> Self {
        let mut registry = Self::new();

        // ... существующие обработчики ...

        registry.register(Box::new(DownloadUnboundedResourceHandler));
        // ImageDeleteHandler уже должен быть зарегистрирован

        registry
    }
}
```

### Phase 3: Рендеринг с встроенными шрифтами (4-5 часов)

**Цель:** Использовать правильные TrueType шрифты при рендеринге текста

#### 3.1. Обновить Font-структуру в элементах

**Файл:** [src/elements/font.rs](../src/elements/font.rs)

```rust
#[derive(Debug, Clone)]
pub enum FontSource {
    /// Встроенный шрифт (DejaVuSans.ttf в resources/)
    Embedded,

    /// Кастомный TrueType шрифт, загруженный через ~DUR
    /// Содержит сырые байты TTF файла
    Custom(Vec<u8>),

    /// Ссылка на шрифт по имени (для отложенной загрузки)
    Named(String),
}

pub struct Font {
    pub font_type: char,
    pub height: i32,
    pub width: i32,
    pub source: FontSource,
}
```

#### 3.2. Обновить парсер ^A@ команды

**Файл:** `src/parser/commands/scalable_font.rs`

```rust
// ^A@ команда: ^A@o,h,w,font_name
// Пример: ^A@N,56,0,R:1.FNT

impl CommandHandler for ScalableFontHandler {
    fn parse(&self, command: &str, state: &mut PrinterState) -> Result<CommandOutput, ParserError> {
        // ... парсинг ориентации, высоты, ширины ...

        // Извлечь имя шрифта (после четвертой запятой)
        let font_name = /* ... */;

        if !font_name.is_empty() {
            // Найти устройство для этого шрифта
            if let Some(device) = state.font_names.get(font_name) {
                // Получить байты шрифта
                if let Some(font_bytes) = state.embedded_fonts.get(device) {
                    state.current_font_source = Some(FontSource::Custom(font_bytes.clone()));
                    eprintln!("[^A@] Using custom font '{}' from device '{}'", font_name, device);
                } else {
                    eprintln!("[^A@] Warning: Font '{}' mapped to device '{}' but no data found",
                              font_name, device);
                }
            } else {
                eprintln!("[^A@] Warning: Font '{}' not found in font_names map", font_name);
            }
        }

        Ok(CommandOutput::default())
    }
}
```

#### 3.3. Обновить рендерер текста

**Файл:** [src/drawers/mod.rs](../src/drawers/mod.rs)

```rust
use ab_glyph::{FontRef, PxScale};

impl Drawer {
    fn render_text_with_fonts(
        &self,
        target: &mut ImageTarget,
        element: &TextElement,
        home: Point,
        stored_fonts: &StoredFonts,
    ) {
        // Определить, какой шрифт использовать
        let font_data: &[u8] = if let Some(FontSource::Custom(ref bytes)) = element.font_source {
            // Использовать кастомный шрифт
            eprintln!("[Render] Using custom font: {} bytes", bytes.len());
            bytes.as_slice()
        } else {
            // Использовать DejaVuSans по умолчанию
            include_bytes!("../../resources/DejaVuSans.ttf")
        };

        // Загрузить шрифт
        let font = match FontRef::try_from_slice(font_data) {
            Ok(f) => f,
            Err(e) => {
                eprintln!("[Render] Error loading font: {:?}, falling back to DejaVuSans", e);
                FontRef::try_from_slice(include_bytes!("../../resources/DejaVuSans.ttf"))
                    .expect("DejaVuSans should always be valid")
            }
        };

        // ... остальная логика рендеринга ...
    }
}
```

### Phase 4: Тестирование и отладка (2-3 часа)

#### 4.1. Добавить unit-тесты

**Файл:** `tests/embedded_fonts_test.rs`

```rust
#[test]
fn test_dur_command_parsing() {
    // Проверить, что ~DUR корректно парсится и сохраняется
}

#[test]
fn test_id_command_font_mapping() {
    // Проверить, что ^ID правильно связывает имена с устройствами
}

#[test]
fn test_font_selection_in_a_at_command() {
    // Проверить, что ^A@ выбирает правильный шрифт
}

#[test]
fn test_custom_font_rendering() {
    // Создать простой TTF шрифт, загрузить через ~DUR, отрендерить текст
}
```

#### 4.2. Тест на test.zpl

```bash
# 1. Пересобрать
cargo build --release --bin rust_zpl

# 2. Сгенерировать
./target/release/rust_zpl zpl/test.zpl /tmp/test_with_fonts.png --label 6 -w 812 -H 1218 -d 203

# 3. Сравнить
compare -metric RMSE /tmp/test_with_fonts.png zpl/test_labelary.png /tmp/diff_fonts.png

# 4. Анализ
python3 tools/analyze_label_diff.py /tmp/test_with_fonts.png zpl/test_labelary.png comparison/fonts_analysis
```

**Ожидаемый результат:**
- RMSE: 28762 → ~14500 (-50% ошибки)
- Текст "SSCC" должен появиться вместо `!!"#!#$...`
- Метрики шрифтов должны совпасть с Labelary

#### 4.3. Отладка через debug-логирование

```rust
// В DrawUnboundedResourceHandler::parse()
eprintln!("[~DUR] Device: {}, Length: {}, First 20 hex chars: {}",
          device, length, &hex_data[..20.min(hex_data.len())]);

// В ScalableFontHandler::parse()
eprintln!("[^A@] Font name: '{}', found device: {:?}", font_name, device);

// В render_text_with_fonts()
eprintln!("[Render] Font source: {:?}, Text: '{}'", element.font_source, element.text);
```

### Phase 5: Оптимизация и финализация (1-2 часа)

#### 5.1. Кеширование шрифтов

Избегать повторной загрузки одного и того же шрифта:

```rust
use std::sync::Arc;

pub struct PrinterState {
    // Вместо Vec<u8> использовать Arc для избежания клонирования
    pub embedded_fonts: HashMap<String, Arc<Vec<u8>>>,
}
```

#### 5.2. Валидация TrueType данных

```rust
fn validate_ttf_data(bytes: &[u8]) -> Result<(), ParserError> {
    // Проверить магическое число TTF: 0x00010000 или "OTTO"
    if bytes.len() < 4 {
        return Err(ParserError::InvalidCommand("TTF data too short".to_string()));
    }

    let magic = &bytes[0..4];
    if magic == b"\x00\x01\x00\x00" || magic == b"OTTO" || magic == b"true" {
        Ok(())
    } else {
        Err(ParserError::InvalidCommand(
            format!("Invalid TTF magic number: {:02X?}", magic)
        ))
    }
}
```

#### 5.3. Обновить документацию

- Обновить [CLAUDE.md](../CLAUDE.md) с информацией о встроенных шрифтах
- Добавить примеры использования в [docs/EXAMPLES.md](EXAMPLES.md)
- Документировать ограничения (например, поддержка только TTF, не OTF)

## Ожидаемые результаты

### Метрики улучшения

| Этап | RMSE | Δ RMSE | Совпадение |
|------|------|--------|------------|
| Текущий (без шрифтов) | 28762 | - | 56.1% |
| После Phase 3 (со шрифтами) | ~14500 | -50% | ~78% |
| После калибровки базовых линий | ~8000 | -72% | ~88% |
| После финальной настройки | <500 | -98% | >99.99% |

### Файлы, которые будут изменены

1. ✅ `src/printers/mod.rs` - добавить поля для шрифтов
2. ✅ `src/parser/commands/download_unbounded_resource.rs` - парсинг ~DUR
3. ✅ `src/parser/commands/image_delete.rs` - парсинг ^ID
4. ✅ `src/parser/commands/scalable_font.rs` - обновить ^A@
5. ✅ `src/elements/font.rs` - добавить FontSource enum
6. ✅ `src/drawers/mod.rs` - рендеринг с кастомными шрифтами
7. ✅ `tests/embedded_fonts_test.rs` - новые тесты

### Временная оценка

- **Phase 2:** 2-3 часа (парсинг и сохранение)
- **Phase 3:** 4-5 часов (рендеринг)
- **Phase 4:** 2-3 часа (тестирование)
- **Phase 5:** 1-2 часа (оптимизация)
- **Всего:** 9-13 часов работы

## Альтернативные подходы

### Вариант 1: Внешние файлы шрифтов
Вместо встраивания в ~DUR, сохранять в `fonts/` директорию. **Отклонено:** не соответствует спецификации ZPL.

### Вариант 2: Игнорировать кастомные шрифты
Всегда использовать DejaVuSans. **Отклонено:** приводит к неправильным глифам и метрикам.

### Вариант 3: Предварительный анализ маппинга символов
Определять, какие символы в кастомном шрифте соответствуют каким глифам. **Перспективно:** может улучшить совместимость, но требует дополнительной работы.

## Следующие шаги после встроенных шрифтов

1. **Калибровка базовых линий** - применить смещения из анализа
2. **Оптимизация font scale** - настроить масштабирование (сейчас 0.95)
3. **Интервалы между символами** - подогнать под Labelary
4. **Code128 специальные режимы** - режимы A/D/N/U
5. **Графика с закругленными углами** - ^GB с radius

## Риски и митигация

| Риск | Вероятность | Воздействие | Митигация |
|------|-------------|-------------|-----------|
| Невалидные TTF данные | Средняя | Высокое | Валидация + fallback на DejaVuSans |
| Большой размер шрифтов в памяти | Низкая | Среднее | Использовать Arc для sharing |
| Несовместимость ab_glyph с некоторыми TTF | Средняя | Среднее | Тестирование + альтернативные библиотеки |
| Производительность рендеринга | Низкая | Низкое | Профилирование + кеширование |

## Контрольные точки

- [ ] Phase 2.1: PrinterState обновлен и протестирован
- [ ] Phase 2.2: ~DUR парсер работает с test.zpl
- [ ] Phase 2.3: ^ID команда связывает имена с устройствами
- [ ] Phase 3.2: ^A@ команда выбирает правильный шрифт
- [ ] Phase 3.3: Рендеринг работает с кастомным шрифтом
- [ ] Phase 4.2: RMSE < 15000 на test.zpl
- [ ] Phase 5: Все тесты проходят, документация обновлена

---

**Автор:** Claude Code Agent
**Дата создания:** 2025-10-12
**Последнее обновление:** 2025-10-12
