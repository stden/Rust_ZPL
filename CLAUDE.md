# Claude Agent Guide

## 🎯 Правила работы

При выполнении любых команд (промптов, просьб) пользователя:
- ✅ Использовуй готовые Rust функции из существующих модулей
- ✅ Создавай новые функции, если нужных нет
- ✅ Документируй всё на русском языке, обновляй CLAUDE.md
- ✅ В конце каждого изменения делай git commit с кратким комментарием на русском языке + git push
- ✅ Ensure 100% unit-tests code coverage! Create more BDD tests!

После каждого изменения делай git commit + pull + push,
 проверяй последний GitHub pipeline и исправляй ошибки!

## 🚀 Быстрый старт

```bash
# Разработка
cargo check                          # Быстрая проверка
cargo build                          # Debug сборка
cargo test                          # Запуск тестов
cargo clippy -- -D warnings         # Линтер

# Рендеринг ZPL (позиционные аргументы)
cargo run -- examples/hello_world.zpl /tmp/out.png

# С опциями размера
cargo run -- examples/hello_world.zpl /tmp/out.png -w 800 -H 600

# Сравнение с Labelary
cargo build --release --bin compare_with_labelary
./target/release/compare_with_labelary

# Git workflow
git add . && git commit -m "..." && git push
```

## Repository Snapshot
- `src/lib.rs` exposes the reusable ZPL parser (`ZplDocument`, `ZplCommand`) plus unit tests.
- `src/main.rs` implements the `rust_zpl` CLI: argument parsing, lightweight parsing, and PNG rendering via `image`/`imageproc`.
- `src/zebrash/` - модульная архитектура:
  - `parser/` - парсеры ZPL команд (11 обработчиков)
  - `drawers/` - рендеринг PNG из элементов
  - `elements/` - типы данных (текст, графика, штрихкоды)
  - `printers/` - состояние виртуального принтера
- `resources/DejaVuSans.ttf` provides the embedded font; update the include path if you swap the asset.
- `data/zpl/` - 148 тестовых ZPL файлов для проверки совместимости
- `tools/compare_with_labelary.rs` - инструмент сравнения с Labelary API
- `docs/COMPARISON_REPORT.md` - отчёт о совпадении с Labelary (требует обновления)
- `zebrash/` mirrors the functionality in Go (parser, drawers, fixtures). Keep both implementations in sync when behaviour should match.

## Rust Build, Test, and Lint Commands
```bash
cargo check                     # Fast validation loop
cargo build                     # Debug build
cargo build --release           # Optimised binary (target/release/)
cargo fmt                       # Format Rust sources
cargo clippy -- -D warnings     # Lint; treat warnings as errors
cargo test                      # Run unit tests
cargo test -- --show-output     # Emit captured stdout/stderr
```

## Running the CLI Locally
```bash
# Простой синтаксис (позиционные аргументы)
cargo run -- examples/hello_world.zpl /tmp/hello.png

# С параметрами размера
cargo run -- examples/shipping_label.zpl /tmp/label.png -w 800 -H 600

# Справка по всем опциям
cargo run -- --help
```

## Сравнение с Labelary
```bash
# Сборка инструмента сравнения
cargo build --release --bin compare_with_labelary

# Запуск сравнения всех ZPL файлов из data/zpl/
./target/release/compare_with_labelary

# Результаты:
# - comparison/ours/      - наши PNG
# - comparison/labelary/  - PNG от Labelary
# - comparison/diff/      - визуализация различий (красным)
```

**Текущее состояние (2025-10-07):**
- 📁 **148 ZPL файлов** в тестовой базе
- 🔧 Сравнение с Labelary требует перезапуска
- 📊 Предыдущие результаты: 95.02% среднее совпадение на 81 файле
- 🎯 Цель: 99%+ совпадение на всех файлах

### ✅ Статус реализации ZPL команд

| Категория | Команда | Парсинг | Рендеринг | Примечания |
|-----------|---------|---------|-----------|-----------|
| **Метка** | ^XA / ^XZ | ✅ | ✅ | Границы метки |
| | ^PW | ✅ | ✅ | Ширина печати |
| | ^LL | ✅ | ✅ | Длина метки |
| | ^LH | ✅ | ✅ | Label home (смещение) |
| | ^MM | ✅ | ✅ | Режим печати |
| | ^PO | ✅ | ❌ | Print Orientation |
| | ^MT | ✅ | ❌ | Media Type |
| | ^MN | ✅ | ❌ | Media Tracking |
| **Поля** | ^FO | ✅ | ✅ | Field origin |
| | ^FD / ^FS | ✅ | ✅ | Field data |
| | ^FB | ⚠️ | ⚠️ | Field block (частично) |
| | ^FW | ⚠️ | ⚠️ | Field rotation (частично) |
| | ^FR | ⚠️ | ⚠️ | Field reverse (частично) |
| **Шрифты** | ^A | ✅ | ✅ | Выбор шрифта |
| | ^CF | ✅ | ✅ | Change default font |
| | ^CI | ✅ | ✅ | Change encoding |
| | ^A@ | ❌ | ❌ | TrueType font |
| **Графика** | ^GB | ✅ | ⚠️ | Box (округл. углы не точны) |
| | ^GC | ❌ | ❌ | Circle |
| | ^GD | ❌ | ❌ | Diagonal line |
| | ^GF / ^GFA | ❌ | ❌ | Graphic field |
| **Штрихкоды** | ^BC | ✅ | ✅ | Code128 |
| | ^B3 | ✅ | ✅ | Code39 |
| | ^BQ | ✅ | ✅ | QR Code |
| | ^BE | ✅ | ✅ | EAN-13 |
| | ^BU | ✅ | ✅ | UPC-A |
| | ^BK | ✅ | ✅ | Codabar |
| | ^BI | ✅ | ✅ | Interleaved 2of5 |
| | ^B7 | ✅ | ✅ | PDF417 |
| | ^BX | ✅ | ✅ | DataMatrix |
| | ^BZ | ✅ | ✅ | Aztec |
| | ^BY | ❌ | ❌ | Barcode module width |
| **Tilde** | ~JO | ❌ | ❌ | Отмена форматов |
| | ~CC | ❌ | ❌ | Смена управ. символа |
| | ~DG / ~DGR | ❌ | ❌ | Download graphics |

**Легенда:**
- ✅ Полная поддержка
- ⚠️ Частичная поддержка / есть ограничения
- ❌ Не реализовано

### ❌ Что нужно доработать для 100% совпадения:

**Критичные проблемы:**

1. **Tilde-команды** (парсинговые ошибки):
   - `~JO` - отмена активных форматов
   - `~CC` - смена управляющего символа
   - `~DGR` - загрузка графики

2. **Команды ориентации/медиа:**
   - `^MT` - Media Type
   - `^MN` - Media Tracking
   - `^PO` - Print Orientation

3. **Рендеринг штрихкодов**:
   - Размеры не совпадают с Labelary
   - Позиционирование требует калибровки
   - Режимы Code128 (A, D, N, U) работают неточно

4. **Графика:**
   - `^GB` с округлёнными углами (corner_rounding) рисуется некорректно
   - Нужна точная эмуляция Zebra алгоритма

5. **Шрифты:**
   - DejaVuSans.ttf вместо растровых шрифтов Zebra
   - Размеры символов отличаются
   - Межсимвольные интервалы требуют коррекции

**Дополнительные команды:**
- `^FR` - Field Reverse
- `^FW` - Field Orientation/Rotation
- `^BY` - Bar Code Field Default
- `^GC` - Graphic Circle
- `^GD` - Graphic Diagonal Line
- `^GF` / `^GFA` - Graphic Field (загрузка изображений)

Подробный отчёт: [docs/COMPARISON_REPORT.md](docs/COMPARISON_REPORT.md)

### 📋 Приоритеты разработки:

**Этап 1: Базовый рендеринг (95%+ совпадения)**
1. ✅ Парсинг основных команд (^XA, ^FO, ^FD, ^GB, ^A, ^CI)
2. ✅ Рендеринг текста с DejaVuSans.ttf
3. ✅ Графические примитивы (box, линии)
4. ✅ Базовые штрихкоды (Code128, Code39, QR, EAN13)
5. ⬜ **TODO:** Запустить полное сравнение на 148 файлах
6. ⬜ **TODO:** Анализ новых файлов и отладка

**Этап 2: Расширенные команды (97%+ совпадения)**
1. ⬜ Tilde-команды (~JO, ~CC, ~DGR)
2. ⬜ Команды медиа (^MT, ^MN, ^PO)
3. ⬜ Графические команды (^GC, ^GD)
4. ⬜ Команды полей (^FR, ^FW, ^BY)
5. ⬜ Загрузка графики (^GF, ^GFA)

**Этап 3: Pixel-perfect (99%+ совпадения)**
1. ⬜ Портирование растровых шрифтов Zebra
2. ⬜ Точная калибровка размеров штрихкодов
3. ⬜ Все режимы Code128 (A, D, N, U)
4. ⬜ Округлённые углы ^GB (Zebra-совместимые)
5. ⬜ Межсимвольные интервалы и метрики

**Метрики качества:**
- 🎯 **Текущая цель:** 95%+ среднее совпадение
- 🏆 **Финальная цель:** 99%+ среднее совпадение
- 📊 **Метод измерения:** Pixel-by-pixel сравнение с Labelary API
- 🧪 **Тестовая база:** 148 ZPL файлов из реальной практики

### 🔧 Технические детали:

**Архитектура:**
- Модульный дизайн `src/zebrash/` (parser, drawers, elements, printers)
- Парсеры реализованы как trait `CommandHandler`
- Рендеринг через `image` + `imageproc` + `ab_glyph`
- Штрихкоды через библиотеку `barcode`

**Сборка:**
- Edition 2024 для поддержки let chains
- Локальный `.cargo/config.toml` с `rustflags = []` для обхода LTO проблем
- GitHub Actions CI/CD для Linux и Windows

**Тестирование:**
- 96 ZPL файлов в `data/zpl/`
- Автоматическое сравнение с Labelary API
- Юнит-тесты для каждого парсера
- Интеграционные тесты для рендеринга

**История изменений:**
- Вся история Git сжата в один коммит
- Предыдущие достижения: 95.02% точность на 81 тесте
- Тестовая база расширена до 148 ZPL файлов
- Текущая версия: требует повторного тестирования

## Go Module (`zebrash/`)
- Format with `gofmt`.
- Run `go test ./...` when touching Go sources.
- Fixtures live in `zebrash/testdata/`; reuse them for regression coverage.

## Architectural Notes
- Library and CLI maintain separate `ZplCommand` enums on purpose: the library focuses on round-trip parsing (`^XA`, `^XZ`, `^FO`, `^A`, `^FD`, `^FS`), while the CLI targets rendering (`^FO`, `^FD`, `^GB`, `^FS`).
- Parsing logic tokenises on `^`. The library enforces document guards (must start `^XA`/end `^XZ`); mirror this when adding commands.
- Rendering draws onto a white `RgbaImage`, using `draw_text_mut` for text and `draw_filled_rect_mut` for boxes.
- Парсер фиксирует параметры носителя: `^PW`, `^LL`, `^LH`, `^MM` сохраняются в `PrinterState`, итоговый `LabelInfo` содержит `print_width`, `label_length`, `label_home`, `print_mode`.
- Drawer учитывает параметры метки: размеры из `LabelInfo` переопределяют `DrawerOptions`, а `label_home` автоматически добавляется к координатам текстов и графических элементов.
- Тесты `test_drawer_uses_label_dimensions`, `test_label_home_offsets_text`, `test_label_home_offsets_box` подтверждают корректность новых вычислений.

## Adding or Modifying ZPL Support
1. Extend the relevant `ZplCommand` enum (library, CLI, or both).
2. Update parsers and validation rules.
3. Add unit tests in `src/lib.rs` (use `#[test]` functions named `test_*`).
4. If rendering changes, add integration coverage or document manual steps using the examples directory.
5. Mirror behaviour in `zebrash/` when parity matters and update `parser_test.go`.

## Continuous Integration
GitHub Actions workflow (`.github/workflows/build.yml`) builds release binaries for Linux and Windows on each push and publishes tagged releases (`v*`). Ensure `cargo fmt`, `cargo clippy -- -D warnings`, `cargo test`, and (if relevant) `go test ./...` pass before opening a PR.

## Final Checklist for Claude
- Edit files in place; preserve user changes.
- Reference sample commands or PNG outputs in PR descriptions when behaviour shifts.
- Flag risky assumptions to maintainers before landing parser or renderer alterations.

## 🚧 Известные ограничения

**Парсинг:**
- ❌ Tilde-команды (~JO, ~CC, ~DGR) не обрабатываются
- ⚠️ Некоторые параметры команд игнорируются (например, corner_rounding в ^GB)
- ⚠️ Бинарные данные в ZPL требуют доработки

**Рендеринг:**
- ❌ Растровые шрифты Zebra не реализованы (используется DejaVuSans.ttf)
- ⚠️ Размеры штрихкодов могут отличаться от оригинала
- ❌ Графические команды ^GC, ^GD не реализованы
- ❌ Загрузка/хранение графики (^GF, ^GFA, ~DG) не реализована
- ⚠️ Поворот полей (^FW) и инверсия (^FR) частично реализованы

**Производительность:**
- ✅ Рендеринг: ~10-50ms на метку (зависит от сложности)
- ✅ Парсинг: <5ms на документ
- ⚠️ Labelary API запросы: ~500-1000ms (сетевая задержка)

**Совместимость:**
- ✅ Linux (x86_64) - полная поддержка
- ✅ Windows (x86_64) - полная поддержка
- ⚠️ macOS - не тестировалось
- ❌ ARM архитектура - не тестировалось

## 📚 Go → Rust Migration Roadmap

**Статус:** В разработке (Phase 1 завершена)

### High-Level Strategy
- **Scope Definition**: catalogue public Go APIs (`parser.go`, `drawer.go`, options) and identify external deps (gg, freetype, barcode libs, maxicode, x/image, x/text) with Rust equivalents or reimplementation plans.
- **Foundations**: sketch Rust module tree mirroring Go packages inside `src/zebrash/`; define shared types (label info, element enums, drawer state) and decide rendering backend (`imageproc` vs alternatives). Establish adapters if Go path remains during transition.
- **Parser Layer**: port tokenizer (`splitZplCommands`) including caret/tilde remaps; migrate structural parsers (`^XA/^XZ`, field origin/block/data, defaults) with Rust tests cloned from Go fixtures; maintain feature parity checklist.
- **Elements & Drawers**: re-create element structs/enums, drawer state machine, and rendering dispatch in idiomatic Rust; expose incremental rendering hooks for the CLI to exercise new drawers as they land.
- **Barcode Engines**: for each symbology (Code128, Code39, 2of5, QR, DataMatrix, PDF417, Aztec, Maxicode) evaluate Rust crates vs. porting Go implementations; translate shared utilities (bit arrays, Reed–Solomon) first, then encoders; validate using existing Go testdata.
- **Image Utilities**: implement monochrome, reverse print, scaling, and zero-fill helpers atop `image` crate; profile performance as parity work progresses.
- **Assets & Fonts**: port asset loader (`internal/assets`) and ensure glyph rendering matches Go outputs via pixel comparisons.
- **Testing Strategy**: mirror Go unit tests in Rust; build integration suite that renders example labels and compares PNGs (tolerant diff). Run both Go and Rust pipelines until parity is confirmed.
- **Gradual Cutover**: provide flag to select Go vs. Rust renderer; retire Go code once critical paths pass; update docs/CI to Rust-only workflow.
- **Project Management**: maintain migration tracker, document new architecture in `AGENTS.md`/`CLAUDE.md`, and communicate dependency changes.
- **Risks**: barcode complexity, rendering drift, contributor ramp-up—mitigate via small PRs, extensive comments, and automated comparisons.

### Detailed Translation Plan: Option 3 (Full Translation)

**Total Scope:** 142 Go files, ~20,000 lines
**Estimated Time:** 8-12 hours
**Complexity:** High (complex barcode encoders, error correction algorithms, image processing)

#### Codebase Analysis Summary
- **Barcodes** (56 files, ~8,183 lines): Utils (bit arrays, Reed-Solomon, Galois Field), Code128, Code39, 2of5, PDF417, Aztec, DataMatrix, QRCode
- **Parsers** (33 files, ~1,629 lines): All ZPL command parsers including field, graphic, barcode, font, charset, image parsers
- **Drawers** (15 files, ~1,039 lines): Element rendering system for graphics, text, all barcode types
- **Elements** (24 files, ~711 lines): Core data types (TextField, GraphicBox, all barcode types, font info, positioning)
- **Images** (5 files, ~129 lines): Monochrome encoding, reverse print, scaling, color utilities
- **Support** (9 files, ~325 lines): VirtualPrinter state, hex decoding, drawer options, assets

#### Phase-by-Phase Breakdown

**Phase 1: Foundation Types (1-1.5 hrs, ~35 files, ~1,100 lines)**
- Create `src/zebrash/` module structure
- Translate element foundation types: `LabelPosition`, `ReversePrint`, `FieldOrientation`, `FieldAlignment`, `TextAlignment`, `LineColor`, `FieldBlock`
- Translate `FontInfo` with complex bitmap font sizing calculations
- Translate hex decoder (`internal/hex/decode.go`, 202 lines - handles binary ZPL data)
- Key challenge: Font sizing logic with bitmap adjustments

**Phase 2: Barcode Utilities (1.5-2 hrs, 8 files, ~1,300 lines)**
- `BitArray` (~254 lines): Dynamic bit storage
- `BitMatrix` (~407 lines): 2D bit matrices for barcodes
- `Bitlist` (~119 lines): List-based bit operations
- `GaloisField` (~85 lines): Finite field arithmetic
- `GFPoly` (~110 lines): Galois polynomial operations
- `ReedSolomon` (~145 lines): Error correction encoding
- Key challenge: Galois Field mathematics, efficient bit manipulation

**Phase 3: Barcode Encoders (3-4 hrs, 48 files, ~6,883 lines)**
- Code39 (1 file, ~141 lines) - simplest, start here
- 2of5 (1 file, ~60 lines)
- Code128 (2 files, ~697 lines - complex state machine)
- PDF417 (6 files, ~1,394 lines - codeword generation, high-level encoding)
- Aztec (6 files, ~1,203 lines - encoding state machine)
- DataMatrix (16 files, ~2,537 lines - most complex, multiple encoders)
- QRCode (16 files, ~2,851 lines - version specs, matrix building, masking)
- Key challenges: Complex algorithms, large lookup tables, format-specific bit placement

**Phase 4: Element Types (1 hr, ~18 files, ~450 lines)**
- Graphic elements: Box, Circle, DiagonalLine, Field (complex - handles images), Symbol
- Text element: TextField
- Barcode elements: All 7 types plus BarcodeInfo, MaxiCode
- StoredGraphics for image caching
- Key challenge: GraphicField complexity (embedded images, base64, compression)

**Phase 5: Command Parsers (2-2.5 hrs, 33 files, ~1,629 lines)**
- Base CommandParser trait
- Field parsers: Origin, Data, Separator (179 lines - most complex), Value, Orientation, Block, Typeset, ReversePrint
- Graphic parsers: Box, Circle, DiagonalLine, Field, Symbol
- Barcode parsers: All 7 types plus FieldDefaults
- Font/charset: ChangeFont, ChangeDefaultFont, ChangeCharset
- Image parsers: DownloadGraphics, ImageLoad, RecallGraphics
- Utility: HexEscape (202 lines), LabelHome, LabelReversePrint, PrintWidth
- Key challenges: FieldSeparator complexity, HexEscape binary handling, state management

**Phase 6: Drawer System (1.5-2 hrs, 15 files, ~1,039 lines)**
- ElementDrawer trait definition
- DrawerState for render state management
- TextField drawer (~210 lines - complex text rendering with rotations)
- Graphic drawers: Box, Circle, DiagonalLine, Field
- Barcode drawers: All 7 types integrating encoders
- MaxiCode drawer
- Key challenges: Text rendering with fonts/rotations, field blocks (wrapping, alignment), barcode image generation

**Phase 7: Image Utilities (0.5 hr, 5 files, ~129 lines)**
- Color constants and utilities
- Monochrome PNG encoding (threshold conversion)
- Reverse print compositing (XOR/invert operations)
- Image scaling
- Zero-fill (buffer clearing)
- Key challenge: Efficient pixel manipulation, proper alpha blending

**Phase 8: Core API (0.5 hr, 4 files, ~276 lines)**
- VirtualPrinter state machine (~80 lines)
- Parser command dispatching (~170 lines)
- Drawer element dispatching (~111 lines)
- DrawerOptions configuration (~28 lines)
- Assets/font embedding (~16 lines)
- Key challenges: State management, dynamic dispatch, error propagation

**Phase 9: Dependencies (0.5 hr)**
Update `Cargo.toml`:
```toml
image = "0.25"          # Already present
imageproc = "0.25"      # Already present
ab_glyph = "0.2"        # Already present
rusttype = "0.9"        # Font rendering alternative
encoding_rs = "0.8"     # Character encoding (replaces golang.org/x/text)
base64 = "0.22"         # Base64 for embedded images
flate2 = "1.0"          # Compression support
```

**Phase 10: Testing & Integration (1-2 hrs)**
- Port `parser_test.go` (326 lines) to Rust integration tests
- Add unit tests for barcode encoders (validate against Go outputs)
- Visual comparison tests using `zebrash/testdata/` fixtures
- Pixel-perfect matching with Go implementation
- Performance benchmarking
- Fix edge cases and encoding differences

#### File Translation Priority Order

**Must-Do-First (Foundation - files 1-8):**
1. `internal/elements/label_position.go`
2. `internal/elements/reverse_print.go`
3. `internal/elements/field_orientation.go`
4. `internal/elements/field_alignment.go`
5. `internal/elements/text_alignment.go`
6. `internal/elements/line_color.go`
7. `internal/elements/font.go` (complex font sizing)
8. `internal/elements/field_block.go`

**Barcode Foundation (files 9-16):**
9-16. `internal/barcodes/utils/*.go` (8 files: bit arrays, matrices, Galois Field, Reed-Solomon)

**Barcode Encoders (files 17-64):**
17. 2of5 (simplest - validation test)
18. Code39
19-20. Code128 (2 files)
21-26. PDF417 (6 files)
27-32. Aztec (6 files)
33-48. DataMatrix (16 files - largest)
49-64. QRCode (16 files)

**Elements (files 65-80):**
65. `elements/label_info.go`
66-79. All element types (graphics, text, barcodes)
80. `internal/elements/stored_graphics.go`

**Support Modules (files 81-83):**
81. `internal/hex/decode.go`
82. `internal/printers/virtual.go`
83. `drawers/drawer_options.go`

**Parsers (files 84-116):**
84. `internal/parsers/command_parser.go` (base trait)
85-116. All 32 command parsers (order: label → field → graphic → barcode → image)

**Image Utils (files 117-121):**
117-121. `internal/images/*.go` (5 files)

**Drawers (files 122-136):**
122-123. Drawer trait + state
124-136. All element drawers (13 files)

**Core API (files 137-139):**
137. `internal/assets/assets.go`
138. `parser.go`
139. `drawer.go`

**Testing (files 140-142):**
140. `parser_test.go` → integration tests
141. Module unit tests
142. Barcode encoder validation tests

#### Success Criteria
- [ ] All 33 parsers functional
- [ ] All 7 barcode types encoding correctly
- [ ] All graphics rendering correctly
- [ ] Text rendering with all fonts/rotations
- [ ] Reverse print compositing working
- [ ] State management correct
- [ ] All zebrash Go tests passing in Rust
- [ ] Pixel-perfect output vs Go
- [ ] No clippy warnings
- [ ] Performance within 2x of Go

#### Risk Mitigation
**High Risk:** Barcode encoders (complex algorithms)
- Strategy: Generate test vectors from Go, exhaustive validation

**High Risk:** Galois Field / Reed-Solomon (math-heavy)
- Strategy: Port tests first, validate against reference implementations

**Medium Risk:** Text rendering (fonts, rotations, field blocks)
- Strategy: Visual comparison tests, pixel-perfect matching

**Medium Risk:** State management (VirtualPrinter across commands)
- Strategy: State machine testing, command sequence validation

#### Post-Translation
1. Add rustdoc to all public APIs
2. Update main.rs to use new zebrash parser/drawer
3. Profile and optimize hot paths
4. Update CLAUDE.md/AGENTS.md with new architecture
5. Create migration guide from old implementation
