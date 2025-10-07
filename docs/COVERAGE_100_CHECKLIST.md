# Чеклист: Достижение 100% Покрытия Кода

**Статус**: В процессе
**Текущее покрытие**: 84.92%
**Цель**: 100%
**Оценка времени**: 39-54 часа

---

## 📊 Quick Stats

- [x] Покрытие 84.92% (2005/2361 строк)
- [ ] Покрытие 90%+ (Phase 1-2)
- [ ] Покрытие 95%+ (Phase 3)
- [ ] Покрытие 100% (Final)

**Непокрытых модулей**: 31 из 61
**Непокрытых строк**: ~356

---

## Phase 0: Рефакторинг (8-12h)

### DRY (Don't Repeat Yourself)

- [ ] **P0.1.1**: Создать `src/drawers/calibration.rs` с константами
  - [ ] `LABELARY_HORIZONTAL_OFFSET`
  - [ ] `LABELARY_VERTICAL_CALIBRATION`
  - [ ] `FIELD_BLOCK_VERTICAL_OFFSET`
  - [ ] Barcode offsets

- [ ] **P0.1.2**: Создать `src/drawers/coordinates.rs`
  - [ ] `CoordinateCalculator` struct
  - [ ] `calculate_text_position()`
  - [ ] `apply_baseline()`
  - [ ] Tests (100% coverage)

- [ ] **P0.1.3**: Объединить `render_text()` и `render_text_with_fonts()`
  - [ ] Использовать `CoordinateCalculator`
  - [ ] Убрать дублирование

### KISS (Keep It Simple, Stupid)

- [ ] **P0.2.1**: Создать `src/drawers/font_loader.rs`
  - [ ] `try_load_custom_font()`
  - [ ] `calculate_scale()`
  - [ ] Tests

- [ ] **P0.2.2**: Упростить `render_text_with_fonts()`
  - [ ] Убрать глубокую вложенность (4 → 1-2 уровня)
  - [ ] Early returns
  - [ ] Извлечь helper-функции

- [ ] **P0.2.3**: Разбить `src/drawers/barcodes.rs` (287 строк)
  - [ ] Извлечь `render_code128_with_mode()` в отдельный файл
  - [ ] Разделить на модули по символологиям

### SOLID

- [ ] **P0.3.1**: SRP - Создать `src/drawers/text_renderer.rs`
  - [ ] `render_text_element()` function
  - [ ] `render_with_font()` helper
  - [ ] Tests

- [ ] **P0.3.2**: SRP - Уменьшить `src/drawers/mod.rs`
  - [ ] Цель: <200 строк
  - [ ] Делегировать в specialized renderers

- [ ] **P0.3.3**: OCP - Создать `BarcodeRenderer` trait
  - [ ] Trait definition
  - [ ] `BarcodeRendererRegistry`
  - [ ] Реализации для Code128, QR, etc.

**Оценка Phase 0**: 8-12 часов

---

## Phase 1: Критические Зоны 0-50% (9-13h)

### P1.1: src/main.rs (0% → 100%)

- [ ] **P1.1.1**: Создать `tests/cli_integration_tests.rs`
- [ ] **P1.1.2**: Тесты запуска CLI
  - [ ] `test_main_help_output`
  - [ ] `test_main_version`
  - [ ] `test_main_with_valid_input`
  - [ ] `test_main_with_invalid_input`
  - [ ] `test_main_missing_arguments`
  - [ ] `test_main_file_not_found`
  - [ ] `test_main_invalid_zpl`
  - [ ] `test_main_custom_dimensions`
  - [ ] `test_main_custom_dpi`
  - [ ] `test_main_label_selection`
  - [ ] +10 edge cases

**Тестов**: 20
**Оценка**: 4-6 часов

### P1.2: src/parser/commands/download_graphics.rs (10.53% → 100%)

- [ ] **P1.2.1**: Тесты с DSL
  - [ ] Storage locations (R:, E:, B:, A:)
  - [ ] Large payloads (>10KB)
  - [ ] Row bytes calculation
  - [ ] Hex validation
  - [ ] Empty names
  - [ ] Invalid formats
  - [ ] Compression (Z64, B64)
  - [ ] Edge cases

**Тестов**: 25
**Оценка**: 3-4 часа

### P1.3: src/parser/commands/download_unbounded_font.rs (15.38% → 100%)

- [ ] **P1.3.1**: Font download tests
  - [ ] Valid font with different extensions
  - [ ] Invalid hex data
  - [ ] Empty font name
  - [ ] Large font files
  - [ ] Multiple fonts
  - [ ] Font replacement

**Тестов**: 10
**Оценка**: 2-3 часа

**Оценка Phase 1**: 9-13 часов

---

## Phase 2: Средняя Критичность 50-90% (14-19h)

### P2.1: src/hex/decode.rs (61.64% → 100%)

- [ ] **P2.1.1**: Unit tests для edge cases
  - [ ] Odd-length hex strings
  - [ ] Very long strings (>10KB)
  - [ ] Invalid characters
  - [ ] Z64 base64 decoding
  - [ ] Escape sequences
  - [ ] Empty input

- [ ] **P2.1.2**: Property-based tests
  - [ ] Roundtrip encode/decode
  - [ ] Invalid input handling
  - [ ] Length preservation

**Тестов**: 30 (20 unit + 10 property-based)
**Оценка**: 5-7 часов

### P2.2: src/printers/mod.rs (73.02% → 100%)

- [ ] **P2.2.1**: State management tests
  - [ ] All reset methods
  - [ ] Concurrent operations
  - [ ] Edge cases (empty, null)

**Тестов**: 15
**Оценка**: 3-4 часа

### P2.3: src/drawers/mod.rs (76.45% → 100%)

- [ ] **P2.3.1**: Edge case tests
  - [ ] Minimum dimensions (1×1)
  - [ ] Large dimensions (10000×10000)
  - [ ] Negative coordinates
  - [ ] Empty labels
  - [ ] All rotations
  - [ ] Overlapping elements
  - [ ] Custom DPI values

**Тестов**: 40
**Оценка**: 6-8 часов

**Оценка Phase 2**: 14-19 часов

---

## Phase 3: Финальные Модули 90-100% (8-10h)

### 14 модулей с 1-7 непокрытыми строками

- [ ] `src/parser/commands/media_type.rs` (90.91%, 1 строка)
- [ ] `src/parser/commands/print_width.rs` (91.67%, 1 строка)
- [ ] `src/parser/commands/print_mode.rs` (92.86%, 1 строка)
- [ ] `src/parser/commands/media_tracking.rs` (94.12%, 1 строка)
- [ ] `src/parser/commands/graphic_box.rs` (95.24%, 1 строка)
- [ ] `src/parser/commands/image_load.rs` (95.45%, 1 строка)
- [ ] `src/parser/commands/recall_graphics.rs` (96.15%, 1 строка)
- [ ] `src/parser/commands/barcode_qr.rs` (96.55%, 1 строка)
- [ ] `src/parser/commands/field_separator.rs` (98.00%, 1 строка)
- [ ] `src/drawers/font_metrics.rs` (95.45%, 1 строка)
- [ ] `src/drawers/notdef_decoder.rs` (98.46%, 1 строка)
- [ ] `src/elements/font.rs` (97.87%, 1 строка)
- [ ] `src/elements/line_color.rs` (87.50%, 1 строка)
- [ ] `src/elements/text_alignment.rs` (71.43%, 2 строки)

**Стратегия**: Быстрое покрытие оставшихся веток

**Тестов**: ~50 (3-5 на модуль)
**Оценка**: 8-10 часов

---

## Инструменты

### Test Utilities

- [ ] **Tool.1**: Создать `src/test_utils.rs`
  - [x] `ZplTestBuilder` (DSL)
  - [x] `ParsedZplAssertion`
  - [x] `zpl_test()` entry point
  - [ ] `RenderTestBuilder`
  - [ ] `render_test()` entry point

- [ ] **Tool.2**: Assertion helpers
  - [ ] `assert_pixel_color()`
  - [ ] `assert_region_matches()`
  - [ ] `assert_rmse_below()`

- [ ] **Tool.3**: Test fixtures
  - [ ] `sample_zpl_*()`
  - [ ] `sample_label_*()`
  - [ ] `sample_font_*()`

---

## Метрики Качества

### Line Coverage

- [x] 84.92% (текущее)
- [ ] 90.00% (Phase 1-2)
- [ ] 95.00% (Phase 3)
- [ ] 100.00% (финал)

### Branch Coverage

- [ ] 75% (текущее, оценка)
- [ ] 85% (Phase 2)
- [ ] 95% (финал)

### Code Quality

- [ ] Cyclomatic complexity < 10
- [ ] Functions < 50 lines
- [ ] No code duplication (max 3 lines)
- [ ] All public API documented

---

## Timeline

| Week | Phase | Часов | Покрытие |
|------|-------|-------|----------|
| 1 | P0 (Refactoring) | 8-12 | 85% |
| 2 | P1 (Critical 0-50%) | 9-13 | 92% |
| 3 | P2 (Medium 50-90%) | 14-19 | 97% |
| 4 | P3 (Final 90-100%) | 8-10 | **100%** |
| **Total** | | **39-54h** | **100%** |

---

## Acceptance Criteria

### ✅ Код готов когда:

1. [ ] **Coverage**: 100% line, 95%+ branch
2. [ ] **DRY**: Нет дублирования (max 3 строки)
3. [ ] **KISS**: Функции <50 строк, complexity <10
4. [ ] **SOLID**: Каждый модуль = одна задача
5. [ ] **DSL**: Тесты читаются как спецификация
6. [ ] **CI**: Все тесты проходят
7. [ ] **Performance**: Тесты <2 минут
8. [ ] **Docs**: Public API документирован

---

## Команды

### Проверка покрытия
```bash
cargo tarpaulin --out Xml --output-dir coverage
```

### Анализ покрытия
```bash
python3 << 'EOF'
# См. скрипт выше в спецификации
EOF
```

### Запуск тестов
```bash
cargo test
cargo test -- --show-output
cargo test --test cli_integration_tests
```

### Форматирование
```bash
cargo fmt
cargo clippy -- -D warnings
```

---

## Полезные Ссылки

- 📄 **Основная спецификация**: `docs/COVERAGE_100_PERCENT_SPEC.md`
- 📄 **Примеры рефакторинга**: `docs/REFACTORING_EXAMPLES.md`
- 📄 **Test DSL**: `src/test_utils.rs`

---

**Создано**: 2025-10-21
**Автор**: Claude Code
**Версия**: 1.0
