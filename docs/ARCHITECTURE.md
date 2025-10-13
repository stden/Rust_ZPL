# Архитектура Rust ZPL Parser

Детальная техническая документация для воссоздания полного функционала ZPL парсера и рендерера на Rust.

## Содержание

1. [Общая архитектура](#общая-архитектура)
2. [Модуль Parser](PARSER.md) - Парсинг ZPL команд
3. [Модуль Elements](ELEMENTS.md) - Типы данных
4. [Модуль Drawers](DRAWERS.md) - Рендеринг в PNG
5. [Модуль Printers](PRINTERS.md) - Состояние виртуального принтера
6. [Штрихкоды](BARCODES.md) - Реализация 7 типов штрихкодов
7. [Технические решения](TECHNICAL_DECISIONS.md) - Алгоритмы и оптимизации

## Общая архитектура

### Структура проекта

```
src/
├── lib.rs                    # Библиотечный API (простой парсер)
├── main.rs                   # CLI приложение
├── zebrash/                  # Основная реализация
│   ├── mod.rs               # Публичный API модуля
│   ├── parser/              # Парсеры ZPL команд
│   │   ├── mod.rs           # Диспетчер парсеров
│   │   ├── tokenizer.rs     # Токенизация ZPL
│   │   └── commands/        # Обработчики команд (11 файлов)
│   ├── elements/            # Типы данных элементов
│   │   ├── mod.rs
│   │   ├── text.rs
│   │   ├── graphics.rs
│   │   ├── barcodes.rs
│   │   └── label_info.rs
│   ├── drawers/             # Рендеринг элементов
│   │   └── mod.rs
│   └── printers/            # Состояние принтера
│       └── mod.rs
```

### Поток данных

```
ZPL String
    ↓
Tokenizer (splitZplCommands)
    ↓
Parser (dispatch_command)
    ↓
PrinterState + Elements
    ↓
LabelInfo
    ↓
Drawer (draw_label)
    ↓
PNG Image
```

## Ключевые концепции

### 1. Разделение ответственности

**lib.rs** - Простой парсер для библиотечного использования:
- Минимальный набор команд (^XA, ^XZ, ^FO, ^A, ^FD, ^FS)
- Фокус на корректность парсинга и round-trip
- Enum `ZplCommand` для структурного представления

**src/zebrash/** - Полная реализация для рендеринга:
- Поддержка 12+ команд ZPL
- Рендеринг в PNG через `image` crate
- Сложная логика штрихкодов и графики
- Состояние виртуального принтера

### 2. Состояние vs Элементы

**PrinterState** (`src/zebrash/printers/mod.rs`):
- Глобальные настройки принтера
- Текущий шрифт, ориентация, обоснование
- Размеры носителя (print_width, label_length)
- Label home offset (^LH)
- Кодировка символов (^CI)

**Elements** (`src/zebrash/elements/`):
- Независимые графические/текстовые объекты
- Каждый элемент хранит свои параметры
- Собираются в `Vec<Element>` внутри `LabelInfo`

### 3. Двухфазная обработка

**Фаза 1: Парсинг** (`parser/mod.rs`):
```rust
pub fn parse(zpl: &str) -> Result<LabelInfo, ParserError>
```
- Токенизация строки ZPL
- Обработка команд через CommandHandler trait
- Накопление элементов и состояния
- Финализация LabelInfo с итоговыми размерами

**Фаза 2: Рендеринг** (`drawers/mod.rs`):
```rust
impl Drawer {
    pub fn draw_label(&self, label: &LabelInfo) -> Result<RgbaImage, DrawerError>
}
```
- Создание белого холста нужного размера
- Рендеринг элементов по очереди
- Применение Label Home offset
- Возврат готового изображения

## Технологический стек

### Основные зависимости

```toml
[dependencies]
image = "0.25"              # Работа с изображениями
imageproc = "0.25"          # Рисование примитивов
ab_glyph = "0.2"           # Рендеринг TrueType шрифтов

# Штрихкоды
barcode = "0.14"           # Code39, Codabar, EAN13
rxing = "0.6"              # QR, DataMatrix, PDF417, Aztec

# Утилиты
thiserror = "2.0"          # Макросы для ошибок
```

### Ключевые типы

```rust
// Главная структура метки
pub struct LabelInfo {
    pub elements: Vec<Element>,
    pub print_width: Option<u32>,
    pub label_length: Option<u32>,
    pub label_home: Option<Point>,
    pub print_mode: Option<char>,
}

// Универсальный элемент
pub struct Element {
    pub id: ElementId,
    pub kind: ElementKind,
}

pub enum ElementKind {
    Text(TextElement),
    GraphicBox(GraphicBoxElement),
    GraphicCircle(GraphicCircleElement),
    GraphicDiagonalLine(GraphicDiagonalLineElement),
    Barcode(BarcodeElement),
}
```

## Особенности реализации

### 1. Токенизация с поддержкой tilde-команд

ZPL поддерживает изменение символа каретки через `^CC` и тильды (`~CC`):

```rust
fn split_zpl_commands(zpl: &str) -> Vec<String> {
    let mut caret = '^';
    let mut tilde = '~';
    // Динамическое изменение разделителей при парсинге
}
```

### 2. Label Home Offset

Команда `^LH` задаёт начальную точку всех координат:

```rust
// В Drawer::draw_label
let home = label.label_home.unwrap_or(Point { x: 0, y: 0 });

// При рисовании элементов
let x = (origin.x + home.x).max(0);
let y = (origin.y + home.y).max(0);
```

**Критически важно**: offset применяется ко ВСЕМ элементам (тексту, графике, штрихкодам).

### 3. Размеры метки из команд

Приоритет размеров (от высшего к низшему):
1. Размеры из `^PW` и `^LL` в ZPL-файле
2. Размеры из `DrawerOptions`
3. Дефолтные значения (400x600)

```rust
let width = label_info.print_width
    .or(options.width)
    .unwrap_or(400);
```

### 4. Графические примитивы с особенностями

**Прямоугольники `^GB`**:
- width=0 → вертикальная линия толщиной border_thickness
- height=0 → горизонтальная линия толщиной border_thickness
- corner_rounding > 0 → скруглённые углы (алгоритм через круги)

**Скруглённые углы** (`gb_rounded.zpl`):
```rust
// Рисуем 2 перекрывающихся прямоугольника
let rect1 = Rect::at(x, y + r_i32).of_size(width, height - radius * 2);
let rect2 = Rect::at(x + r_i32, y).of_size(width - radius * 2, height);

// + 4 круга в углах
draw_filled_circle_mut(&mut img, (x + r_i32, y + r_i32), r_i32, black);
// ... остальные 3 угла
```

### 5. Штрихкоды - разные библиотеки

**barcode crate** (простые 1D):
- Code39 (`^B3`)
- Codabar (`^B2`)
- EAN13 (`^BE`)

```rust
use barcode::generators::{code39, codabar, ean13};
let barcode = code39::Code39::new(&data)?;
let encoded = barcode.encode();
```

**rxing crate** (сложные 2D):
- QR Code (`^BQ`) - 4 уровня коррекции (L/M/Q/H)
- DataMatrix (`^BX`)
- PDF417 (`^B7`)
- Aztec Code

```rust
use rxing::{BarcodeFormat, MultiFormatWriter};
let matrix = MultiFormatWriter::default()
    .encode(&data, &BarcodeFormat::QR_CODE, width, height)?;
```

**Code128 - специальная обработка** (`^BC`):
- 4 режима: N (numeric), A (ASCII), D (dynamic), U (UCC/EAN128)
- Режим N: 2 цифры → 1 символ (оптимизация)
- Режим D: автоматический выбор codeset
- Поддержка всех codesets (A, B, C)

### 6. Шрифты - DejaVuSans.ttf

```rust
const FONT_DATA: &[u8] = include_bytes!("../../resources/DejaVuSans.ttf");

// Размер шрифта из ^A команды (height, width)
let font_size = font_info.as_ref()
    .and_then(|f| f.height)
    .unwrap_or(30) as f32;

let scale = Scale::uniform(font_size);
```

**Ограничение**: DejaVuSans метрики отличаются от Zebra растровых шрифтов → <100% совпадение с Labelary.

## Тестирование

### Unit тесты (129 тестов)

```bash
cargo test
# 65 тестов lib.rs
# 23 теста drawer_tests
# 18 интеграционных
# 23 теста parser
```

### Сравнение с Labelary

```bash
cargo run --bin compare_with_labelary
```

Генерирует:
- `comparison/ours/` - наши PNG
- `comparison/labelary/` - PNG от Labelary API
- `comparison/diff/` - визуализация различий (красные пиксели)

## Следующие шаги для полной совместимости

1. **Недостающие команды**:
   - `~JO` - Job Options
   - `~CC` - Change Caret
   - `~DGR` - Download Graphics
   - `^MT` - Media Type
   - `^MN` - Media Tracking
   - `^PO` - Print Orientation

2. **Растровые шрифты Zebra**:
   - Портировать bitmap fonts A, B, C, D, E, F, G, H
   - Точные метрики для каждого размера

3. **Округление углов**:
   - Текущий алгоритм через круги близок, но не идентичен
   - Изучить оригинальный алгоритм Zebra

4. **Калибровка штрихкодов**:
   - Размеры модулей
   - Позиционирование
   - Quiet zones

## Ссылки на детальную документацию

- [Парсеры команд](PARSER.md) - 11 обработчиков ZPL
- [Элементы](ELEMENTS.md) - Структуры данных
- [Рендеринг](DRAWERS.md) - Алгоритмы отрисовки
- [Штрихкоды](BARCODES.md) - 7 типов, особенности
- [Технические решения](TECHNICAL_DECISIONS.md) - Производительность, оптимизации
