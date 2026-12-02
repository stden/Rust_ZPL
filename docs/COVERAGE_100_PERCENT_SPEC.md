# Спецификация: Достижение 100% Покрытия Кода

**Версия**: 1.0
**Дата**: 2025-10-21
**Статус**: В разработке
**Текущее покрытие**: 84.92% → **Цель**: 100%

---

## 📊 Текущее Состояние

### Общая Статистика
- **Всего модулей**: 61
- **Модулей < 100%**: 31 (51%)
- **Непокрытых строк**: ~356 строк
- **Покрытие веток (branch coverage)**: требует анализа

### Критические Зоны (Покрытие < 50%)

| Модуль | Покрытие | Непокрыто | Приоритет |
|--------|----------|-----------|-----------|
| `src/main.rs` | **0.00%** | 47 строк | 🔴 P0 |
| `src/parser/commands/download_graphics.rs` | **10.53%** | 34 строк | 🔴 P0 |
| `src/parser/commands/download_unbounded_font.rs` | **15.38%** | 11 строк | 🔴 P0 |
| `src/elements/mod.rs` | **33.33%** | 4 строк | 🟡 P1 |

### Зоны Средней Критичности (50-90%)

| Модуль | Покрытие | Непокрыто | Приоритет |
|--------|----------|-----------|-----------|
| `src/hex/decode.rs` | 61.64% | 56 строк | 🟡 P1 |
| `src/elements/text_alignment.rs` | 71.43% | 2 строк | 🟢 P2 |
| `src/printers/mod.rs` | 73.02% | 17 строк | 🟡 P1 |
| `src/drawers/mod.rs` | 76.45% | 65 строк | 🟡 P1 |
| `src/drawers/notdef_renderer.rs` | 81.25% | 6 строк | 🟢 P2 |
| `src/parser/mod.rs` | 84.80% | 19 строк | 🟢 P2 |
| `src/lib.rs` | 84.80% | 19 строк | 🟢 P2 |

### Модули Близкие к 100% (>90%)

14 модулей требуют покрытия 1-7 строк каждый.

---

## 🎯 Архитектурные Принципы

### 1. DRY (Don't Repeat Yourself)

#### Проблемы Текущего Кода
```rust
// ❌ ПЛОХО: Дублирование логики калибровки (2 места)
// src/drawers/mod.rs:229-245 (render_text)
// src/drawers/mod.rs:271-298 (render_text_with_fonts)
const LABELARY_HORIZONTAL_OFFSET: i32 = -8;
const LABELARY_VERTICAL_CALIBRATION: i32 = 6;
let x = (origin.x + home.x + LABELARY_HORIZONTAL_OFFSET).max(0);
```

#### Решение: Выделение Общей Логики
```rust
// ✅ ХОРОШО: Единый источник истины
pub struct CoordinateCalculator {
    horizontal_offset: i32,
    vertical_calibration: i32,
}

impl CoordinateCalculator {
    pub fn calculate_text_position(
        &self,
        origin: Point,
        home: Point,
        from_bottom: bool,
        canvas_height: u32,
    ) -> Point {
        let x = (origin.x + home.x + self.horizontal_offset).max(0);

        let origin_y = if from_bottom {
            canvas_height as i32 - origin.y
        } else {
            origin.y
        };

        Point { x, y: origin_y + home.y }
    }
}
```

**Применение**:
- ✅ Извлечь координатную логику в отдельный модуль `src/drawers/coordinates.rs`
- ✅ Использовать в `render_text()` и `render_text_with_fonts()`
- ✅ Добавить unit-тесты для `CoordinateCalculator`

---

### 2. KISS (Keep It Simple, Stupid)

#### Проблемы Текущего Кода
```rust
// ❌ ПЛОХО: Сложная вложенная логика
if let Some(font_ref) = &text_elem.font
    && let Some(font_name) = &font_ref.family
    && let Some(font_data) = stored_fonts.get(font_name)
    && let Ok(custom_font) = FontVec::try_from_vec(font_data.clone())
{
    // 50+ строк логики...
}
```

#### Решение: Декомпозиция
```rust
// ✅ ХОРОШО: Разделение ответственности
fn try_load_custom_font(
    font_ref: &FontRef,
    stored_fonts: &HashMap<String, Vec<u8>>
) -> Option<FontVec> {
    let font_name = font_ref.family.as_ref()?;
    let font_data = stored_fonts.get(font_name)?;
    FontVec::try_from_vec(font_data.clone()).ok()
}

fn render_text_with_fonts(...) {
    if let Some(custom_font) = try_load_custom_font(&text_elem.font?, stored_fonts) {
        render_with_font(&custom_font, ...);
    } else {
        render_with_default_font(...);
    }
}
```

**Применение**:
- ✅ Разбить `render_text_with_fonts()` на функции <50 строк
- ✅ Извлечь логику загрузки шрифтов
- ✅ Упростить условную логику через паттерн "Early Return"

---

### 3. SOLID Principles

#### S - Single Responsibility Principle

**Проблема**: `src/drawers/mod.rs` отвечает за слишком много:
- Рендеринг текста
- Рендеринг штрихкодов
- Рендеринг графики
- Координатные преобразования
- Калибровку под Labelary
- Работу с шрифтами

**Решение**: Разделение на модули
```
src/drawers/
├── mod.rs              // Координация рендеринга
├── coordinates.rs      // Координатные преобразования
├── text_renderer.rs    // Текстовый рендеринг
├── barcode_renderer.rs // Штрихкоды
├── graphics_renderer.rs // Графические элементы
├── font_loader.rs      // Загрузка шрифтов
└── calibration.rs      // Константы калибровки
```

#### O - Open/Closed Principle

**Проблема**: Добавление нового типа штрихкода требует изменения `render_barcode()`

**Решение**: Trait-based рендеринг
```rust
pub trait BarcodeRenderer {
    fn render(&self, barcode: &BarcodeElement) -> Result<RgbaImage, String>;
    fn supports(&self, symbology: &BarcodeSymbology) -> bool;
}

pub struct Code128Renderer;
impl BarcodeRenderer for Code128Renderer { ... }

pub struct QRRenderer;
impl BarcodeRenderer for QRRenderer { ... }

// Registry pattern
pub struct BarcodeRegistry {
    renderers: Vec<Box<dyn BarcodeRenderer>>,
}

impl BarcodeRegistry {
    pub fn render(&self, barcode: &BarcodeElement) -> Result<RgbaImage, String> {
        self.renderers
            .iter()
            .find(|r| r.supports(&barcode.symbology))
            .ok_or_else(|| format!("Unsupported barcode: {:?}", barcode.symbology))?
            .render(barcode)
    }
}
```

#### L - Liskov Substitution Principle

**Применение**: Все рендереры должны быть взаимозаменяемы
```rust
// Контракт: любой рендерер должен корректно обрабатывать ошибки
pub trait ElementRenderer {
    fn render(&self, target: &mut RgbaImage, element: &Element) -> Result<(), DrawerError>;
}
```

#### I - Interface Segregation Principle

**Проблема**: `Drawer` имеет слишком широкий интерфейс

**Решение**: Разделение интерфейсов
```rust
pub trait ImageRenderer {
    fn render_to_image(&self, label: &LabelInfo) -> Result<RgbaImage, DrawerError>;
}

pub trait FileRenderer {
    fn render_to_file<P: AsRef<Path>>(&self, label: &LabelInfo, path: P) -> Result<(), DrawerError>;
}

pub trait StreamRenderer {
    fn render_to_stream<W: Write>(&self, label: &LabelInfo, writer: &mut W) -> Result<(), DrawerError>;
}

// Drawer реализует все три
impl ImageRenderer for Drawer { ... }
impl FileRenderer for Drawer { ... }
impl StreamRenderer for Drawer { ... }
```

#### D - Dependency Inversion Principle

**Проблема**: Прямая зависимость от `ab_glyph::FontVec`

**Решение**: Абстракция через trait
```rust
pub trait FontProvider {
    fn load_font(&self, name: &str) -> Result<Box<dyn Font>, FontError>;
    fn get_default_font(&self) -> Box<dyn Font>;
}

pub struct EmbeddedFontProvider {
    default_font: FontVec,
}

pub struct CustomFontProvider {
    stored_fonts: HashMap<String, Vec<u8>>,
}

// Drawer зависит от абстракции, а не от реализации
pub struct Drawer<F: FontProvider> {
    font_provider: F,
    options: DrawerOptions,
}
```

---

### 4. DSL (Domain-Specific Language)

#### Тестовый DSL для ZPL

**Проблема**: Тесты многословны и повторяются
```rust
// ❌ ПЛОХО: Повторяющийся шаблон
#[test]
fn test_barcode_code128() {
    let handler = BarcodeHandler;
    let mut state = PrinterState::default();
    state.current_origin = Some(Point { x: 100, y: 100 });

    let result = handler.parse("^BCN,100,Y,N,N,A", &mut state);
    assert!(result.is_ok());

    state.pending_field_data = Some("123456".to_string());
    let result2 = FieldSeparatorHandler.parse("^FS", &mut state);
    assert!(result2.is_ok());
}
```

**Решение**: Декларативный DSL
```rust
// ✅ ХОРОШО: Читаемый DSL
#[test]
fn test_barcode_code128() {
    zpl_test()
        .at(100, 100)
        .barcode_code128("123456")
        .mode("A")
        .height(100)
        .print_interpretation(true)
        .assert_parses_ok()
        .assert_element_count(1)
        .assert_element_type(ElementKind::Barcode);
}
```

#### Реализация DSL Builder
```rust
pub struct ZplTestBuilder {
    state: PrinterState,
    commands: Vec<String>,
}

impl ZplTestBuilder {
    pub fn new() -> Self {
        Self {
            state: PrinterState::default(),
            commands: Vec::new(),
        }
    }

    pub fn at(mut self, x: i32, y: i32) -> Self {
        self.commands.push(format!("^FO{},{}", x, y));
        self
    }

    pub fn text(mut self, content: &str) -> Self {
        self.commands.push(format!("^FD{}^FS", content));
        self
    }

    pub fn barcode_code128(mut self, data: &str) -> Self {
        self.commands.push("^BCN,100,Y,N,N,A".to_string());
        self.commands.push(format!("^FD{}^FS", data));
        self
    }

    pub fn assert_parses_ok(self) -> ParsedZplAssertion {
        let zpl = format!("^XA{}^XZ", self.commands.join(""));
        let mut parser = Parser::new();
        let labels = parser.parse(zpl.as_bytes()).expect("Parse failed");

        ParsedZplAssertion {
            labels,
            state: self.state,
        }
    }
}

pub struct ParsedZplAssertion {
    labels: Vec<LabelInfo>,
    state: PrinterState,
}

impl ParsedZplAssertion {
    pub fn assert_element_count(self, count: usize) -> Self {
        assert_eq!(self.labels[0].elements.len(), count);
        self
    }

    pub fn assert_element_type(self, expected: fn(&ElementKind) -> bool) -> Self {
        assert!(self.labels[0].elements.iter().any(|e| expected(&e.kind)));
        self
    }
}

// Хелпер для создания DSL
pub fn zpl_test() -> ZplTestBuilder {
    ZplTestBuilder::new()
}
```

#### Rendering DSL
```rust
// ✅ ХОРОШО: Декларативное тестирование рендеринга
#[test]
fn test_render_text_with_rotation() {
    render_test()
        .label_size(812, 1218)
        .dpi(203)
        .add_text("Hello", 50, 50)
            .rotate_90()
            .font_size(24)
        .add_text("World", 100, 100)
            .rotate_180()
            .font_size(32)
        .render()
        .assert_pixel_black(50, 50)
        .assert_pixel_white(0, 0)
        .assert_dimensions(812, 1218);
}
```

---

## 📋 План Достижения 100%

### Phase 0: Рефакторинг (DRY, KISS, SOLID)

**Цель**: Упростить код перед добавлением тестов

#### P0.1: Применение DRY
- [ ] Извлечь `CoordinateCalculator` в `src/drawers/coordinates.rs`
- [ ] Объединить `render_text()` и `render_text_with_fonts()`
- [ ] Создать единый `FontLoader` trait

#### P0.2: Применение KISS
- [ ] Разбить `render_text_with_fonts()` на функции <50 строк
- [ ] Упростить `src/drawers/barcodes.rs` (287 строк → модули)
- [ ] Извлечь сложную логику в helper-функции

#### P0.3: Применение SOLID
- [ ] Создать `src/drawers/text_renderer.rs` (SRP)
- [ ] Реализовать `BarcodeRenderer` trait (OCP)
- [ ] Разделить интерфейсы рендеринга (ISP)

**Оценка**: 8-12 часов
**Результат**: Чистый, тестируемый код

---

### Phase 1: Критические Зоны (0-50%)

**Цель**: Покрыть критически важный код

#### P1.1: `src/main.rs` (0% → 100%)
**Непокрыто**: 47 строк
**Стратегия**: Integration tests

```rust
// tests/cli_integration_tests.rs
mod cli_e2e {
    use assert_cmd::Command;
    use predicates::prelude::*;

    #[test]
    fn test_main_help_output() {
        Command::cargo_bin("rust_zpl")
            .unwrap()
            .arg("--help")
            .assert()
            .success()
            .stdout(predicate::str::contains("Usage"));
    }

    #[test]
    fn test_main_with_valid_input() {
        Command::cargo_bin("rust_zpl")
            .unwrap()
            .arg("zpl/examples_hello_world.zpl")
            .arg("/tmp/output.png")
            .assert()
            .success();
    }

    // +15 тестов для полного покрытия main.rs
}
```

**Тесты**: 20 integration tests
**Оценка**: 4-6 часов

#### P1.2: `src/parser/commands/download_graphics.rs` (10.53% → 100%)
**Непокрыто**: 34 строки
**Стратегия**: Тестирование с DSL

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_utils::zpl_test;

    #[test]
    fn test_download_graphics_complete_workflow() {
        zpl_test()
            .download_graphics("LOGO", 10, 5, "FFFFFFFFFF")
            .at(50, 50)
            .recall_graphics("LOGO")
            .assert_graphics_stored("LOGO")
            .assert_graphics_data_length(5);
    }

    // +25 тестов
}
```

**Тесты**: 25 unit tests
**Оценка**: 3-4 часа

#### P1.3: `src/parser/commands/download_unbounded_font.rs` (15.38% → 100%)
**Непокрыто**: 11 строк

```rust
#[test]
fn test_font_download_error_cases() {
    zpl_test()
        .download_font("", "INVALID_HEX")
        .assert_parse_error();

    zpl_test()
        .download_font("FONT.TTF", "")
        .assert_parse_error();
}
```

**Тесты**: 10 unit tests
**Оценка**: 2-3 часа

---

### Phase 2: Средняя Критичность (50-90%)

#### P2.1: `src/hex/decode.rs` (61.64% → 100%)
**Непокрыто**: 56 строк
**Стратегия**: Property-based testing

```rust
use proptest::prelude::*;

proptest! {
    #[test]
    fn test_hex_decode_roundtrip(data in "\\PC{1,1000}") {
        let encoded = encode_hex(&data.as_bytes());
        let decoded = decode_hex(&encoded).unwrap();
        prop_assert_eq!(data.as_bytes(), decoded.as_slice());
    }

    #[test]
    fn test_hex_decode_invalid_input(invalid in "[^0-9A-Fa-f]{1,100}") {
        prop_assert!(decode_hex(&invalid).is_err());
    }
}
```

**Тесты**: 30 tests (20 unit + 10 property-based)
**Оценка**: 5-7 часов

#### P2.2: `src/printers/mod.rs` (73.02% → 100%)
**Непокрыто**: 17 строк

```rust
#[test]
fn test_printer_state_edge_cases() {
    let mut state = PrinterState::default();

    // Тест всех методов reset
    state.reset_field_state();
    state.reset_preserving_graphics();

    // Тест concurrent operations
    state.add_font("F1", vec![1, 2, 3]);
    state.add_graphic("G1", vec![4, 5, 6]);
    state.reset_preserving_graphics();

    assert!(state.stored_fonts.contains_key("F1"));
    assert!(state.stored_graphics.contains_key("G1"));
}
```

**Тесты**: 15 unit tests
**Оценка**: 3-4 часа

#### P2.3: `src/drawers/mod.rs` (76.45% → 100%)
**Непокрыто**: 65 строк
**Стратегия**: Визуальные тесты + edge cases

```rust
#[test]
fn test_drawer_edge_cases() {
    render_test()
        .label_size(1, 1) // Минимальный размер
        .add_text("X", 0, 0)
        .render()
        .assert_no_panic();

    render_test()
        .label_size(10000, 10000) // Большой размер
        .add_text("Large", 5000, 5000)
        .render()
        .assert_dimensions(10000, 10000);
}
```

**Тесты**: 40 tests
**Оценка**: 6-8 часов

---

### Phase 3: Финальные Модули (90-100%)

14 модулей требуют покрытия 1-7 строк каждый.

**Стратегия**: Быстрое покрытие оставшихся веток

```rust
// Пример для src/parser/commands/media_type.rs (90.91% → 100%)
#[test]
fn test_media_type_all_variants() {
    for media_type in &["^MTT", "^MTD", "^MTR", "^MTP"] {
        zpl_test()
            .raw_command(media_type)
            .assert_parses_ok();
    }
}
```

**Тесты**: ~50 tests (3-5 на модуль)
**Оценка**: 8-10 часов

---

## 🛠️ Инструментарий

### 1. Test Utilities Module

```rust
// src/test_utils/mod.rs
pub mod builders;
pub mod assertions;
pub mod fixtures;

pub use builders::{zpl_test, render_test, parser_test};
pub use assertions::{assert_element, assert_rendering};
pub use fixtures::{sample_zpl, sample_label};
```

### 2. DSL Builders

```rust
// src/test_utils/builders.rs
pub struct ZplTestBuilder { ... }
pub struct RenderTestBuilder { ... }
pub struct ParserTestBuilder { ... }

impl ZplTestBuilder {
    pub fn label(self) -> LabelBuilder { ... }
    pub fn text(self, content: &str) -> TextBuilder { ... }
    pub fn barcode(self, symbology: &str) -> BarcodeBuilder { ... }
}
```

### 3. Assertion Helpers

```rust
// src/test_utils/assertions.rs
pub fn assert_pixel_color(img: &RgbaImage, x: u32, y: u32, expected: Rgba<u8>) { ... }
pub fn assert_region_matches(img1: &RgbaImage, img2: &RgbaImage, region: Rect) { ... }
pub fn assert_rmse_below(img1: &RgbaImage, img2: &RgbaImage, threshold: f64) { ... }
```

### 4. Test Fixtures

```rust
// src/test_utils/fixtures.rs
pub fn sample_zpl_hello_world() -> &'static str { "^XA^FO50,50^FDHello^FS^XZ" }
pub fn sample_label_with_barcode() -> LabelInfo { ... }
pub fn sample_font_dejavu() -> FontVec { ... }
```

---

## 📊 Метрики Качества

### Целевые Показатели

| Метрика | Текущее | Цель |
|---------|---------|------|
| Line Coverage | 84.92% | **100%** |
| Branch Coverage | ~75% | **95%+** |
| Function Coverage | ~90% | **100%** |
| Cyclomatic Complexity | ~8 avg | **<10 max** |
| Lines per Function | ~30 avg | **<50 max** |
| Test/Code Ratio | ~0.8 | **>1.2** |

### Качественные Показатели

- ✅ Все public API покрыты тестами
- ✅ Все error paths протестированы
- ✅ Edge cases (границы, null, empty) покрыты
- ✅ Integration tests для CLI
- ✅ Property-based tests для парсинга
- ✅ Visual regression tests для рендеринга

---

## 🗓️ Timeline

| Phase | Задачи | Оценка | Результат |
|-------|--------|--------|-----------|
| **P0** | Рефакторинг (DRY, KISS, SOLID) | 8-12h | Чистый код |
| **P1** | Критические зоны (0-50%) | 9-13h | 70%+ coverage |
| **P2** | Средняя критичность (50-90%) | 14-19h | 90%+ coverage |
| **P3** | Финальные модули (90-100%) | 8-10h | **100% coverage** |
| **Total** | | **39-54h** | ✅ **100%** |

---

## 🎯 Acceptance Criteria

### Код считается готовым, когда:

1. **Coverage**: 100% line coverage, 95%+ branch coverage
2. **DRY**: Нет дублирования логики (max 3 строки)
3. **KISS**: Все функции <50 строк, cyclomatic complexity <10
4. **SOLID**: Каждый модуль имеет одну ответственность
5. **DSL**: Тесты читаются как спецификация
6. **CI**: Все тесты проходят на GitHub Actions
7. **Performance**: Тесты выполняются <2 минут
8. **Documentation**: Все public API документированы

---

## 📚 Ссылки

- [Rust Coverage Guide](https://doc.rust-lang.org/rustc/instrument-coverage.html)
- [SOLID Principles in Rust](https://thefuntastic.com/blog/solid-principles-rust)
- [Property-based Testing](https://github.com/proptest-rs/proptest)
- [Builder Pattern in Rust](https://rust-unofficial.github.io/patterns/patterns/creational/builder.html)

---

**Автор**: Claude Code
**Версия документа**: 1.0
**Последнее обновление**: 2025-10-21
