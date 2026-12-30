# Модуль Parser - Парсинг ZPL команд

Детальное описание системы парсинга ZPL команд с алгоритмами и особенностями реализации.

## Содержание

1. [Обзор архитектуры](#обзор-архитектуры)
2. [Tokenizer](#tokenizer---токенизация-zpl)
3. [Диспетчер команд](#диспетчер-команд)
4. [Обработчики команд](#обработчики-команд)
5. [Особые случаи](#особые-случаи-парсинга)

## Обзор архитектуры

### Структура модуля

```
parser/
├── mod.rs                # Главный API и dispatch
├── tokenizer.rs          # Разбивка на команды
└── commands/             # Обработчики ZPL команд
    ├── mod.rs           # Trait и регистрация
    ├── field_origin.rs  # ^FO - позиция
    ├── field_data.rs    # ^FD - текстовые данные
    ├── field_separator.rs # ^FS - конец поля
    ├── field_block.rs   # ^FB - блок текста
    ├── font.rs          # ^A - шрифт
    ├── barcode_code128.rs # ^BC - Code128
    ├── graphic_box.rs   # ^GB - прямоугольник
    ├── label_home.rs    # ^LH - начало метки
    ├── label_length.rs  # ^LL - длина метки
    ├── print_width.rs   # ^PW - ширина печати
    ├── print_mode.rs    # ^MM - режим печати
    └── change_international.rs # ^CI - кодировка
```

### Trait CommandHandler

Все обработчики реализуют единый трейт:

```rust
pub trait CommandHandler {
    fn can_parse(&self, command: &str) -> bool;
    fn parse(
        &self,
        command: &str,
        state: &mut PrinterState,
    ) -> Result<CommandOutput, ParserError>;
}
```

**Важно**:
- `can_parse` проверяет префикс команды (например, `^FO`, `^FD`)
- `parse` модифицирует `PrinterState` и может вернуть `Element`
- `CommandOutput` содержит опциональный элемент для добавления в LabelInfo

```rust
pub struct CommandOutput {
    pub element: Option<Element>,
}
```

## Tokenizer - Токенизация ZPL

### Алгоритм split_zpl_commands

**Файл**: `src/zebrash/parser/tokenizer.rs`

#### Основная логика

```rust
pub fn split_zpl_commands(zpl: &str) -> Vec<String> {
    let mut caret = '^';
    let mut tilde = '~';
    let mut commands = Vec::new();
    let mut current = String::new();

    for line in zpl.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        let mut i = 0;
        let chars: Vec<char> = line.chars().collect();

        while i < chars.len() {
            // Проверка на ^CC или ~CC (смена символа каретки)
            if is_change_caret_command(&chars[i..], caret, tilde) {
                // Сохранить текущую команду
                if !current.is_empty() {
                    commands.push(current.clone());
                    current.clear();
                }

                // Извлечь новый символ каретки
                let normalized = normalize_chars(&chars[i..], caret, tilde);
                if (normalized.starts_with("^CC") || normalized.starts_with("~CC"))
                    && normalized.len() >= 4
                {
                    if let Some(new_caret) = line.chars().nth(i + 3) {
                        caret = new_caret;
                    }
                }

                // Добавить команду ^CC
                current.push_str(&extract_command(&chars[i..], caret, tilde));
                commands.push(current.clone());
                current.clear();

                i = skip_command(&chars[i..], caret, tilde);
                continue;
            }

            // Обычная команда (начинается с ^ или ~)
            if chars[i] == caret || chars[i] == tilde {
                if !current.is_empty() {
                    commands.push(current.clone());
                    current.clear();
                }
                current.push_str(&extract_command(&chars[i..], caret, tilde));
                i = skip_command(&chars[i..], caret, tilde);
            } else {
                // Часть текущей команды
                current.push(chars[i]);
                i += 1;
            }
        }
    }

    if !current.is_empty() {
        commands.push(current);
    }

    commands
}
```

#### Ключевые вспомогательные функции

**normalize_chars** - преобразует строку, заменяя текущие caret/tilde на ^/~:

```rust
fn normalize_chars(chars: &[char], caret: char, tilde: char) -> String {
    chars.iter()
        .map(|&c| {
            if c == caret {
                '^'
            } else if c == tilde {
                '~'
            } else {
                c
            }
        })
        .collect()
}
```

**extract_command** - извлекает команду до следующего разделителя:

```rust
fn extract_command(chars: &[char], caret: char, tilde: char) -> String {
    let mut cmd = String::new();
    for &c in chars {
        cmd.push(c);
        // Останавливаемся на следующей команде
        if cmd.len() > 1 && (c == caret || c == tilde) {
            cmd.pop(); // Убираем символ следующей команды
            break;
        }
    }
    cmd
}
```

#### Особенности токенизации

1. **Динамические разделители**: caret и tilde могут меняться во время парсинга через `^CC` и `~CC`
2. **Нормализация**: Все команды нормализуются к стандартным ^ и ~ для упрощения парсинга
3. **Пробелы игнорируются**: `line.trim()` удаляет leading/trailing пробелы
4. **Пустые строки пропускаются**: для совместимости с форматированным ZPL

## Диспетчер команд

### Главная функция parse

**Файл**: `src/zebrash/parser/mod.rs`

```rust
pub fn parse(zpl: &str) -> Result<LabelInfo, ParserError> {
    let commands = split_zpl_commands(zpl);
    let mut state = PrinterState::default();
    let mut elements = Vec::new();

    // Регистрация всех обработчиков
    let handlers: Vec<Box<dyn CommandHandler>> = vec![
        Box::new(FieldOriginHandler),
        Box::new(FieldDataHandler),
        Box::new(FieldSeparatorHandler),
        Box::new(FieldBlockHandler),
        Box::new(FontHandler),
        Box::new(BarcodeCode128Handler),
        Box::new(GraphicBoxHandler),
        Box::new(LabelHomeHandler),
        Box::new(LabelLengthHandler),
        Box::new(PrintWidthHandler),
        Box::new(PrintModeHandler),
        Box::new(ChangeInternationalHandler),
    ];

    for cmd in commands {
        if cmd.starts_with('^X') || cmd.starts_with('~X') {
            // ^XA - начало, ^XZ - конец (игнорируем)
            continue;
        }

        // Диспетчеризация команды
        let output = dispatch_command(&cmd, &mut state, &handlers)?;

        if let Some(element) = output.element {
            elements.push(element);
        }
    }

    // Финализация LabelInfo
    Ok(LabelInfo {
        elements,
        print_width: state.print_width,
        label_length: state.label_length,
        label_home: state.label_home,
        print_mode: state.print_mode,
    })
}
```

### Функция dispatch_command

```rust
fn dispatch_command(
    cmd: &str,
    state: &mut PrinterState,
    handlers: &[Box<dyn CommandHandler>],
) -> Result<CommandOutput, ParserError> {
    for handler in handlers {
        if handler.can_parse(cmd) {
            return handler.parse(cmd, state);
        }
    }

    // Неизвестная команда - просто игнорируем
    Ok(CommandOutput::default())
}
```

**Философия обработки ошибок**: Неизвестные команды игнорируются для совместимости с расширяемостью ZPL.

## Обработчики команд

### 1. Field Origin (`^FO`) - Позиционирование

**Файл**: `src/zebrash/parser/commands/field_origin.rs`

**Формат команды**: `^FOx,y[,j]`
- `x` - горизонтальная позиция (dots)
- `y` - вертикальная позиция (dots)
- `j` (опционально) - justification (0-2)

**Алгоритм парсинга**:

```rust
impl CommandHandler for FieldOriginHandler {
    fn can_parse(&self, command: &str) -> bool {
        command.starts_with("^FO")
    }

    fn parse(
        &self,
        command: &str,
        state: &mut PrinterState,
    ) -> Result<CommandOutput, ParserError> {
        // Убираем префикс ^FO
        let params = &command[3..];

        // Разбиваем по запятым
        let parts: Vec<&str> = params.split(',').collect();

        if parts.len() >= 2 {
            // Парсим координаты
            let x = parts[0].parse::<i32>()
                .map_err(|_| ParserError::InvalidFieldOrigin)?;
            let y = parts[1].parse::<i32>()
                .map_err(|_| ParserError::InvalidFieldOrigin)?;

            // Сохраняем в state
            state.field_origin = Some(Point { x, y });

            // Опциональный justification
            if let Some(j_str) = parts.get(2)
                && let Ok(j) = j_str.parse::<u8>()
            {
                state.field_justification = Some(j);
            }
        }

        Ok(CommandOutput::default())
    }
}
```

**Важные моменты**:
- Координаты могут быть отрицательными (для выхода за границы метки)
- Justification влияет на выравнивание текста в полях
- State сохраняет позицию для следующих команд ^FD

### 2. Field Data (`^FD`) - Текстовые данные

**Файл**: `src/zebrash/parser/commands/field_data.rs`

**Формат**: `^FDтекст`

**Алгоритм**:

```rust
impl CommandHandler for FieldDataHandler {
    fn can_parse(&self, command: &str) -> bool {
        command.starts_with("^FD")
    }

    fn parse(
        &self,
        command: &str,
        state: &mut PrinterState,
    ) -> Result<CommandOutput, ParserError> {
        let text = command[3..].to_string();

        // Создаём TextElement из накопленного state
        let element = Element::new(
            ElementId::next(),
            ElementKind::Text(TextElement {
                text,
                origin: state.field_origin, // Из ^FO
                font: state.current_font.clone(), // Из ^A
                orientation: state.field_orientation, // Из ^FO
                reverse_print: false,
            }),
        );

        // Сбрасываем временное состояние поля
        state.field_origin = None;

        Ok(CommandOutput {
            element: Some(element),
        })
    }
}
```

**Ключевая концепция**: `^FD` **потребляет** накопленное состояние из `^FO` и `^A` и создаёт элемент.

### 3. Field Separator (`^FS`) - Конец поля

**Файл**: `src/zebrash/parser/commands/field_separator.rs`

**Формат**: `^FS`

**Назначение**: Завершает текущее поле и сбрасывает временное состояние.

```rust
impl CommandHandler for FieldSeparatorHandler {
    fn can_parse(&self, command: &str) -> bool {
        command.starts_with("^FS")
    }

    fn parse(
        &self,
        command: &str,
        state: &mut PrinterState,
    ) -> Result<CommandOutput, ParserError> {
        // Сброс временных полей
        state.field_origin = None;
        state.field_block = None;
        state.field_orientation = None;

        Ok(CommandOutput::default())
    }
}
```

### 4. Field Block (`^FB`) - Блок текста с переносом

**Файл**: `src/zebrash/parser/commands/field_block.rs`

**Формат**: `^FBw,h,l,j,i`
- `w` - ширина блока (dots)
- `h` - высота блока (dots)
- `l` - максимум строк
- `j` - выравнивание (L/R/C/J)
- `i` - межстрочный интервал

**Алгоритм**:

```rust
impl CommandHandler for FieldBlockHandler {
    fn can_parse(&self, command: &str) -> bool {
        command.starts_with("^FB")
    }

    fn parse(
        &self,
        command: &str,
        state: &mut PrinterState,
    ) -> Result<CommandOutput, ParserError> {
        let params = &command[3..];
        let parts: Vec<&str> = params.split(',').collect();

        let mut block = FieldBlock::default();

        if parts.len() >= 1 {
            block.width = parts[0].parse().unwrap_or(0);
        }
        if parts.len() >= 2 {
            block.max_lines = parts[1].parse().ok();
        }
        if parts.len() >= 3 {
            block.line_spacing = parts[2].parse().ok();
        }
        if parts.len() >= 4 {
            block.alignment = match parts[3] {
                "L" => Some(TextAlignment::Left),
                "R" => Some(TextAlignment::Right),
                "C" => Some(TextAlignment::Center),
                "J" => Some(TextAlignment::Justified),
                _ => None,
            };
        }
        if parts.len() >= 5 {
            block.hanging_indent = parts[4].parse().ok();
        }

        state.field_block = Some(block);
        Ok(CommandOutput::default())
    }
}
```

**Использование**: `^FB` устанавливает параметры блока, которые используются следующей командой `^FD` для текста с переносом.

### 5. Font (`^A`) - Выбор шрифта

**Файл**: `src/zebrash/parser/commands/font.rs`

**Формат**: `^A@n,h,w,o`
- `@n` - имя шрифта (A, B, 0, E, ...) или путь к TrueType
- `h` - высота в dots
- `w` - ширина в dots (опционально)
- `o` - ориентация (N/R/I/B)

**Алгоритм**:

```rust
impl CommandHandler for FontHandler {
    fn can_parse(&self, command: &str) -> bool {
        command.starts_with("^A")
    }

    fn parse(
        &self,
        command: &str,
        state: &mut PrinterState,
    ) -> Result<CommandOutput, ParserError> {
        let params = &command[2..];

        // Первый символ - имя шрифта
        let font_name = params.chars().next()
            .unwrap_or('0')
            .to_string();

        // Остальное - параметры через запятую
        let rest = if params.len() > 1 {
            &params[1..]
        } else {
            ""
        };

        let parts: Vec<&str> = rest.split(',').collect();

        let mut font = FontInfo {
            name: font_name,
            height: None,
            width: None,
            orientation: None,
        };

        // Ориентация может быть в начале или конце
        if let Some(first) = parts.first() {
            if first.len() == 1 {
                let c = first.chars().next().unwrap();
                if "NRIB".contains(c) {
                    font.orientation = Some(c);
                }
            }
        }

        // Высота
        if parts.len() >= 2 {
            font.height = parts[1].parse().ok();
        }

        // Ширина
        if parts.len() >= 3 {
            font.width = parts[2].parse().ok();
        }

        state.current_font = Some(font);
        Ok(CommandOutput::default())
    }
}
```

**Важно**: В нашей реализации используется только DejaVuSans.ttf, имя шрифта игнорируется, но `height` критически важна для размера.

### 6. Barcode Code128 (`^BC`) - Штрихкод Code128

**Файл**: `src/zebrash/parser/commands/barcode_code128.rs`

**Формат**: `^BCo,h,f,g,e,m`
- `o` - ориентация (N/R/I/B)
- `h` - высота штрихкода (dots)
- `f` - печатать текст под штрихкодом (Y/N)
- `g` - печатать текст над штрихкодом (Y/N)
- `e` - проверка UCC (Y/N)
- `m` - режим (N/U/A/D)

**Алгоритм**:

```rust
impl CommandHandler for BarcodeCode128Handler {
    fn can_parse(&self, command: &str) -> bool {
        command.starts_with("^BC")
    }

    fn parse(
        &self,
        command: &str,
        state: &mut PrinterState,
    ) -> Result<CommandOutput, ParserError> {
        let params = &command[3..];
        let parts: Vec<&str> = params.split(',').collect();

        let mut barcode_info = BarcodeInfo::default();
        barcode_info.barcode_type = BarcodeType::Code128;

        // Ориентация
        if let Some(o) = parts.first() {
            if o.len() == 1 {
                barcode_info.orientation = o.chars().next();
            }
        }

        // Высота
        if parts.len() >= 2 {
            barcode_info.height = parts[1].parse().ok();
        }

        // Текст над/под штрихкодом
        if parts.len() >= 3 {
            barcode_info.print_interpretation_line =
                parts[2].trim().eq_ignore_ascii_case("Y");
        }

        if parts.len() >= 4 {
            barcode_info.print_interpretation_line_above =
                parts[3].trim().eq_ignore_ascii_case("Y");
        }

        // UCC check digit
        if parts.len() >= 5 {
            barcode_info.ucc_check_digit =
                parts[4].trim().eq_ignore_ascii_case("Y");
        }

        // Режим Code128
        if parts.len() >= 6 {
            barcode_info.mode = parts[5].trim().chars().next();
        }

        // Сохраняем для следующей ^FD
        state.pending_barcode = Some(barcode_info);

        Ok(CommandOutput::default())
    }
}
```

**Важно**: `^BC` только **готовит** параметры штрихкода. Следующая команда `^FD` создаёт элемент BarcodeElement с этими параметрами.

**Модификация ^FD для штрихкодов**:

```rust
// В FieldDataHandler::parse
if let Some(barcode_info) = state.pending_barcode.take() {
    // Создать BarcodeElement вместо TextElement
    let element = Element::new(
        ElementId::next(),
        ElementKind::Barcode(BarcodeElement {
            origin: state.field_origin,
            barcode_type: barcode_info.barcode_type,
            data: text,
            height: barcode_info.height,
            module_width: barcode_info.module_width,
            orientation: barcode_info.orientation,
            // ...
        }),
    );
    return Ok(CommandOutput { element: Some(element) });
}
```

### 7. Graphic Box (`^GB`) - Графический прямоугольник

**Файл**: `src/zebrash/parser/commands/graphic_box.rs`

**Формат**: `^GBw,h,t,c,r`
- `w` - ширина (dots)
- `h` - высота (dots)
- `t` - толщина границы (dots)
- `c` - цвет линии (B=black, W=white)
- `r` - скругление углов (0-8 dots)

**Алгоритм**:

```rust
impl CommandHandler for GraphicBoxHandler {
    fn can_parse(&self, command: &str) -> bool {
        command.starts_with("^GB")
    }

    fn parse(
        &self,
        command: &str,
        state: &mut PrinterState,
    ) -> Result<CommandOutput, ParserError> {
        let params = &command[3..];
        let parts: Vec<&str> = params.split(',').collect();

        let width = parts.get(0)
            .and_then(|s| s.parse().ok())
            .unwrap_or(1);

        let height = parts.get(1)
            .and_then(|s| s.parse().ok())
            .unwrap_or(1);

        let border_thickness = parts.get(2)
            .and_then(|s| s.parse().ok())
            .unwrap_or(1);

        let line_color = parts.get(3)
            .and_then(|s| match s.trim() {
                "B" => Some(LineColor::Black),
                "W" => Some(LineColor::White),
                _ => None,
            });

        let corner_rounding = parts.get(4)
            .and_then(|s| s.parse().ok())
            .unwrap_or(0);

        let element = Element::new(
            ElementId::next(),
            ElementKind::GraphicBox(GraphicBoxElement {
                origin: state.field_origin,
                width,
                height,
                border_thickness,
                line_color,
                corner_rounding,
                reverse_print: false,
            }),
        );

        // Сбрасываем позицию
        state.field_origin = None;

        Ok(CommandOutput {
            element: Some(element),
        })
    }
}
```

**Особенность**: `^GB` сразу создаёт элемент (в отличие от `^BC`, который ждёт `^FD`).

### 8. Label Home (`^LH`) - Начальная точка метки

**Файл**: `src/zebrash/parser/commands/label_home.rs`

**Формат**: `^LHx,y`

**Назначение**: Устанавливает глобальное смещение для всех элементов.

```rust
impl CommandHandler for LabelHomeHandler {
    fn can_parse(&self, command: &str) -> bool {
        command.starts_with("^LH")
    }

    fn parse(
        &self,
        command: &str,
        state: &mut PrinterState,
    ) -> Result<CommandOutput, ParserError> {
        let params = &command[3..];
        let parts: Vec<&str> = params.split(',').collect();

        if parts.len() >= 2 {
            let x = parts[0].parse().unwrap_or(0);
            let y = parts[1].parse().unwrap_or(0);

            state.label_home = Some(Point { x, y });
        }

        Ok(CommandOutput::default())
    }
}
```

**Критически важно**: Label Home применяется в Drawer при рендеринге, добавляясь ко всем координатам элементов.

### 9-11. Глобальные команды (^PW, ^LL, ^MM)

**Print Width** (`^PW`):
```rust
// ^PWширина
let width = command[3..].parse().unwrap_or(400);
state.print_width = Some(width);
```

**Label Length** (`^LL`):
```rust
// ^LLдлина
let length = command[3..].parse().unwrap_or(600);
state.label_length = Some(length);
```

**Print Mode** (`^MM`):
```rust
// ^MMрежим
let mode = command[3..].chars().next().unwrap_or('T');
state.print_mode = Some(mode);
```

### 12. Change International (`^CI`) - Кодировка

**Файл**: `src/zebrash/parser/commands/change_international.rs`

**Формат**: `^CIкод`
- Код 0 = USA1 (по умолчанию)
- Код 13 = Code Page 1252 (Western European)
- Код 28 = UTF-8

```rust
impl CommandHandler for ChangeInternationalHandler {
    fn can_parse(&self, command: &str) -> bool {
        command.starts_with("^CI")
    }

    fn parse(
        &self,
        command: &str,
        state: &mut PrinterState,
    ) -> Result<CommandOutput, ParserError> {
        let params = &command[3..];

        if params.is_empty() {
            state.character_encoding = Some(0);
        } else if let Ok(encoding) = params.trim().parse::<u32>() {
            state.character_encoding = Some(encoding);
        }

        Ok(CommandOutput::default())
    }
}
```

**Примечание**: В текущей реализации кодировка сохраняется в state, но не используется активно при рендеринге.

## Особые случаи парсинга

### 1. Команды ^XA и ^XZ

**Игнорируются в основном цикле парсинга**:

```rust
for cmd in commands {
    if cmd.starts_with('^X') || cmd.starts_with('~X') {
        continue; // Пропускаем границы документа
    }
    // ...
}
```

**Причина**: Эти команды только маркируют начало/конец документа, не несут полезной информации для рендеринга.

### 2. Порядок команд имеет значение

**Правильный порядок**:
```zpl
^FO100,100    # Сначала позиция
^A0,30        # Затем шрифт
^FDHello^FS   # Затем данные
```

**Неправильный порядок**:
```zpl
^FDHello^FS   # Данные без позиции - будет проигнорировано
^FO100,100    # Позиция задана после данных
```

**Решение**: State accumulation - каждая команда добавляет параметры в state, а `^FD` потребляет накопленное состояние.

### 3. Штрихкоды vs Текст

**State содержит два отдельных флага**:

```rust
pub struct PrinterState {
    pub field_origin: Option<Point>,
    pub current_font: Option<FontInfo>,
    pub pending_barcode: Option<BarcodeInfo>,
    // ...
}
```

**В ^FD проверяется наличие pending_barcode**:

```rust
if let Some(barcode_info) = state.pending_barcode.take() {
    // Создать BarcodeElement
} else {
    // Создать TextElement
}
```

### 4. Неизвестные команды

**Стратегия**: Graceful degradation - неизвестные команды просто игнорируются.

```rust
fn dispatch_command(...) -> Result<CommandOutput, ParserError> {
    for handler in handlers {
        if handler.can_parse(cmd) {
            return handler.parse(cmd, state);
        }
    }

    // Не найдено - возвращаем пустой Output без ошибки
    Ok(CommandOutput::default())
}
```

**Преимущество**: Парсер работает с ZPL файлами, содержащими расширенные/специфичные команды.

## Схема потока данных

```
ZPL String
    ↓
split_zpl_commands (tokenizer.rs)
    ↓
Vec<String> команд
    ↓
┌─────────────────────┐
│  for cmd in commands │
└─────────────────────┘
    ↓
┌──────────────────────────────┐
│ dispatch_command             │
│  ↓                           │
│ Перебор CommandHandlers      │
│  ↓                           │
│ can_parse() ?                │
│  ↓ да                        │
│ parse(cmd, &mut state)       │
│  ↓                           │
│ Модификация PrinterState     │
│ Возврат CommandOutput        │
└──────────────────────────────┘
    ↓
output.element → Vec<Element>
    ↓
LabelInfo {
    elements,
    print_width: state.print_width,
    label_length: state.label_length,
    label_home: state.label_home,
    print_mode: state.print_mode,
}
```

## Добавление нового обработчика

### Шаги для добавления команды

1. **Создать новый файл** `src/zebrash/parser/commands/новая_команда.rs`:

```rust
use crate::zebrash::printers::PrinterState;
use super::{CommandHandler, CommandOutput};

pub struct НоваяКомандаHandler;

impl CommandHandler for НоваяКомандаHandler {
    fn can_parse(&self, command: &str) -> bool {
        command.starts_with("^НК")
    }

    fn parse(
        &self,
        command: &str,
        state: &mut PrinterState,
    ) -> Result<CommandOutput, ParserError> {
        // Извлечь параметры
        let params = &command[3..];

        // Парсинг...

        // Модифицировать state или создать элемент

        Ok(CommandOutput::default())
    }
}
```

2. **Добавить в `commands/mod.rs`**:

```rust
mod новая_команда;
pub use новая_команда::НоваяКомандаHandler;
```

3. **Зарегистрировать в `parser/mod.rs`**:

```rust
let handlers: Vec<Box<dyn CommandHandler>> = vec![
    // ... существующие ...
    Box::new(НоваяКомандаHandler),
];
```

4. **Добавить тесты** в `tests/parser_tests.rs`:

```rust
#[test]
fn test_parse_новая_команда() {
    let zpl = "^XA^НКпараметры^XZ";
    let label = parse(zpl).unwrap();
    // Проверки...
}
```

## Ссылки

- [Элементы данных](ELEMENTS.md) - Структуры Element, ElementKind
- [Состояние принтера](PRINTERS.md) - PrinterState
- [Рендеринг](DRAWERS.md) - Как элементы превращаются в PNG
