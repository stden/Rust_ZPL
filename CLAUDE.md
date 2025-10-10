# Claude Agent Guide

## Цель документа

Этот файл описывает, как агент Claude работает с репозиторием `Rust_ZPL`.  
Используй его как краткую шпаргалку перед началом задачи и обновляй при изменениях процессов.

## Основные принципы
- Опираться на правила из `AGENTS.md`; расширять библиотеку в `src/lib.rs` перед правками CLI (`src/main.rs`).
- Переиспользовать уже существующие функции; новые модули оформлять с `rustdoc` и тестами в том же файле.
- Поддерживать читаемость в стиле `rustfmt` (4 пробела, snake_case для функций, PascalCase для типов).
- Перед PR обязательно запускать `cargo fmt`, `cargo clippy -- -D warnings` и `cargo test`; фиксировать найденные проблемы.
- Тесты писать на Rust в `src/lib.rs`; для CLI регрессий сохранять шаги ручной проверки с файлами из `examples/`.
- Коммиты формулировать в императиве на английском, например: `Add parser guard for empty labels`; пачки логически связанных правок объединять в один коммит.

## Типовой рабочий процесс
1. Изучи запрос пользователя и убедись, что он не противоречит репо-гайдлайнам.
2. Измерь текущее состояние кода (`cargo check`, просмотр модулей) и составь план.
3. Вноси изменения преимущественно в библиотеку, затем подключай их в CLI.
4. Пиши или обновляй тесты. Для сложных сценариев используй `zpl/examples_*.zpl`.
5. Запусти `cargo fmt`, `cargo clippy -- -D warnings`, `cargo test`. При необходимости добавь скрипты сравнения с Labelary (см. раздел ниже).
6. Обнови документацию (README, CLAUDE.md) только по делу; избегай дублирования.

## Полезные команды
```bash
cargo check                     # Быстрая проверка компиляции
cargo build                     # Debug-сборка
cargo build --release           # Сборка релизного бинарника
cargo fmt                       # Форматирование
cargo clippy -- -D warnings     # Статический анализ
cargo test                      # Запуск тестов (26 тестов в src/lib.rs)
cargo test -- --show-output     # Тесты с выводом stdout/stderr
```

## План миграции zebrash (Go) -> Rust
- Собрать полный обзор функциональности `zebrash/`: перечень команд, зависимостей, форматов входа/выхода, особенности рендеринга и используемые шрифты.
- Спроектировать целевую архитектуру в `src/`: определить модули, публичные API, модель ошибок и возможные дополнения к `Cargo.toml`.
- Спроектировать структуры данных и перечисления в Rust, соответствующие состояниям и сущностям Go-проекта (геометрия, команды, состояние принтера), описать соглашения сериализации.
- Разбить перенос на этапы: утилиты и общие типы -> парсер -> генераторы графики -> рендер текста и штрихкодов -> интеграция с CLI; сохранять обратную совместимость с текущим `lib.rs`.
- Перенести тесты: адаптировать Go-тесты под `#[test]`, добавить интеграционные проверки с `examples/` и сравнение PNG с эталонами.
- Внедрять промежуточную валидацию: после каждого этапа запускать `cargo fmt`, `cargo clippy -- -D warnings`, `cargo test`, документировать отличия.
- После завершения заменить Go-код, обновить документацию и инструкции, зафиксировать контрольные изображения и сценарии ручной проверки.

## Работа с CLI
```bash
cargo run --bin rust_zpl -- --input zpl/examples_hello_world.zpl --output /tmp/hello.png
cargo run --bin rust_zpl -- --input zpl/examples_hello_world.zpl --output /tmp/hello.png -w 800 -H 600
cargo run --bin rust_zpl -- --help
```

## Сравнение с Labelary

### Запуск сравнения
```bash
cargo build --release --bin compare_with_labelary
./target/release/compare_with_labelary
# PNG-файлы появятся в comparison/{ours,labelary,diff}/
```

### Текущий статус (2025-10-10)
- **Тестовых файлов:** 96 ZPL из `zpl/`
- **Успешно обработано:** 85/96 (88.5%)
- **Среднее совпадение:** 92.63%
- **Идеальное совпадение (>99.9%):** 6 файлов
- **Хорошее совпадение (≥95%):** 48 файлов
- **Ошибки парсинга:** 11 файлов

Подробный отчёт в `docs/COMPARISON_REPORT.md`.

## Visual Regression Testing

### Автоматическое регрессионное тестирование
Система сравнивает наш рендер с эталонными изображениями от Labelary (без сетевых запросов):

```bash
# Локальный запуск
cargo build --release --bin visual_regression_test
./target/release/visual_regression_test

# Результаты:
# - comparison/regression/     - наши PNG
# - comparison/regression/diff/ - визуализация различий
```

### Текущие метрики
- ✅ **Passed:** 55/96 тестов (57%)
- ❌ **Failed:** 41/96 тестов (43%)
- 📊 **Average Match:** 93.38%

### GitHub Actions
Автоматически запускается при каждом push/PR:
- Проверяет порог: 93% среднее совпадение
- Загружает diff-изображения как артефакты
- Комментирует результаты в PR

### Эталонные изображения
- `zpl/*_labelary.png` - эталонные PNG от Labelary (209 файлов, 812×1218 пикселей)
- `comparison/labelary/` - дополнительные эталоны (если есть)
- Все изображения: 4×6 дюймов при 203 DPI / 8 dpmm

## Структура репозитория
- `src/lib.rs` — основной парсер с тестами и публичным API.
- `src/main.rs` — CLI на базе clap; минимальная логика, только связывает парсер и рендер.
- `src/zebrash/` — порт Go-библиотеки BinaryKits.Zpl; поддерживай код модульно и синхронизируй с документом `docs/ZEBRASH.md`.
- `zpl/` — все ZPL файлы (100 ZPL) и эталонные PNG от Labelary (209 PNG с суффиксом `_labelary.png`).
- `resources/DejaVuSans.ttf` — внедрённый шрифт; при замене обнови путь в коде.
- `docs/` — архитектурные заметки, планы миграции, отчёты сравнения (см. `ARCHITECTURE.md`, `PARSER.md`, `IMPROVEMENT_PLAN.md`).
- `zebrash/` — независимый Go-проект; запускать `go test ./...` только при изменениях в этой части.

## GitHub Actions CI/CD

### Оптимизированные workflows
- ⚡ **Умное кеширование** с Swatinem/rust-cache@v2 (~90% cache hit rate)
- 🔀 **Параллельный запуск:** 3 независимых workflows
- 📊 **Visual Regression Testing** с автоматическими diff-артефактами
- 💾 **Экономия времени:** 30-60 секунд на каждом запуске благодаря кешу

**Активные workflows:**
- `ci.yml` - форматирование, clippy, тесты (~1 мин)
- `visual-regression.yml` - сравнение с Labelary (~50 сек)
- `build.yml` - Windows executable (~3-4 мин)

Подробности: [docs/CI_OPTIMIZATION.md](docs/CI_OPTIMIZATION.md), [docs/CACHING_STRATEGY.md](docs/CACHING_STRATEGY.md)

### Типичное время выполнения
- **ci.yml (lint + test):** ~1 минута
- **visual-regression.yml:** ~50 секунд
- **build.yml (Windows):** ~3-4 минуты
- **Общее время (параллельно):** ~4 минуты (самый долгий workflow)

## Проверка изменений перед PR
- Убедись, что все автоматические проверки (`fmt`, `clippy`, `test`) прошли успешно.
- Для визуальных изменений приложи путь к сгенерированным PNG (например, `/tmp/hello.png`).
- Обнови документацию при появлении новых опций CLI или изменения архитектуры.
- Приводи результаты сравнения с Labelary, если исправлял рендеринг.

## Дополнительные материалы
- Обзор архитектуры: `docs/ARCHITECTURE.md`
- Детали парсера: `docs/PARSER.md`
- План улучшений: `docs/IMPROVEMENT_PLAN.md`
- Статистика сравнения: `docs/COMPARISON_REPORT.md`
- **Roadmap к 99.5%:** [`ROADMAP.md`](ROADMAP.md) ⭐ - основной план развития
- Сводка команд ZPL: `docs/zpl_command_summary.md`

## План достижения 99.5% совпадения с Labelary

**См. подробный roadmap:** [`ROADMAP.md`](ROADMAP.md)

### Краткая сводка:

### Phase 1: Критичные исправления (P0) → 94.5% среднее [7-11 часов]
1. **Парсер: Команды вне метки** - разрешить `^CI`, `^MN`, `^MM` до `^XA`
2. **Парсер: Tilde-команды** - ✅ **Завершено в PR #19** - `~TA`, `~CD`, `~CC`, `~JSN`, `~SD`, `~DUR`
3. **Фикс integer overflow** - исправить баг в compare_with_labelary
4. **Результат:** 96/96 файлов обработано (100%)

### Phase 2: Code128 штрихкоды (P1) → 96.5% среднее [13-17 часов]
1. **Режимы A/D/N/U** - корректное переключение подмножеств
2. **Спецсимволы** - `>6`, `>;`, `>:`, `>5` (shift chars, FNC1-3)
3. **Команда ^BY** - ширина модуля штрихкода
4. **Результат:** +15 файлов 69-93% → >95%

### Phase 3: Графика и layout (P2) → 97.5% среднее [9-12 часов]
1. **^GB rounded corners** - портировать алгоритм из Go
2. **^GC, ^GD** - полная реализация графических команд
3. **^FB улучшения** - alignment, перенос строк
4. **Результат:** +10 файлов 86-94% → >95%

### Phase 4: Типографика (P3) → 99.0% среднее [8-12 часов]
1. **Растровые шрифты Zebra** - портировать Font 0, A-E
2. **Калибровка метрик** - интервалы, высота, базовая линия
3. **DPI/DPMM синхронизация** - проверка на реальных принтерах
4. **Ожидаемый результат:** Все файлы >99.5%

**Целевая метрика:** 99.5% среднее совпадение на всех 96 файлах
**Подробности:** `docs/COMPARISON_REPORT.md`

## Каталог ZPL файлов

### 📦 Examples (4 файла)
Простые обучающие примеры для быстрого старта:
- `examples_hello_world.zpl` - минимальный "Hello World"
- `examples_barcode_widths.zpl` - демонстрация ширины штрихкодов
- `examples_shipping_label.zpl` - шаблон этикетки доставки
- `examples_simple_receipt.zpl` - простой чек

### 🏷️ Штрихкоды (21 файл)

**Code 128:**
- `barcode128.zpl` - базовый Code128
- `barcode128_default_width.zpl` - стандартная ширина
- `barcode128_line.zpl` - с линией под кодом
- `barcode128_line_above.zpl` - с линией над кодом
- `barcode128_mode_a.zpl` - режим A (ASCII)
- `barcode128_mode_d.zpl` - режим D (данные)
- `barcode128_mode_n.zpl` - режим N (числа)
- `barcode128_mode_u.zpl` - режим U (UCC/EAN)
- `barcode128_mode_n_cba_sets.zpl` - переключение наборов символов
- `barcode128_rotated.zpl` - повёрнутый код
- `barcode_code128.zpl` - альтернативная реализация

**Другие типы:**
- `barcode39.zpl`, `barcode_code39.zpl` - Code 39
- `aztec_ec.zpl` - Aztec код с коррекцией ошибок
- `codabar.zpl` - Codabar
- `datamatrix.zpl` - DataMatrix
- `ean13.zpl`, `ean13_barcode.zpl` - EAN-13
- `gs1_databar_stacked.zpl` - GS1 DataBar Stacked
- `itf.zpl` - Interleaved 2 of 5
- `pdf417.zpl` - PDF417 2D код
- `upca.zpl`, `upca_barcode.zpl` - UPC-A
- `barcode_with_rotation.zpl` - с поворотом

**QR коды:**
- `qrcode.zpl` - базовый QR
- `qr_code_label.zpl` - QR на этикетке
- `qr_code_ft_manual.zpl` - ручное позиционирование
- `qr_code_offset.zpl` - со смещением
- `lc_qr.zpl` - Labelary совместимый QR

### 📝 Текст и шрифты (16 файлов)

**Команда ^FO (Field Origin):**
- `text_fo_b.zpl` - жирный текст
- `text_fo_i.zpl` - курсив
- `text_fo_n.zpl` - обычный
- `text_fo_r.zpl` - обратный (инверсия)

**Команда ^FT (Field Typeset):**
- `text_ft_b.zpl` - жирный
- `text_ft_i.zpl` - курсив
- `text_ft_n.zpl` - обычный
- `text_ft_r.zpl` - обратный
- `text_ft_auto_pos.zpl` - автопозиционирование

**Прочее:**
- `text_multiline.zpl` - многострочный текст
- `text_fallback_default.zpl` - резервный шрифт
- `simple_text.zpl` - простой текст
- `font.zpl`, `font_command.zpl` - команды шрифтов
- `special_characters.zpl`, `special_chars.zpl` - спецсимволы

### 📐 Графика и формы (10 файлов)
- `gb_normal.zpl` - обычная рамка (Graphic Box)
- `gb_rounded.zpl` - скруглённая рамка
- `gb_0_height.zpl` - нулевая высота
- `gb_0_width.zpl` - нулевая ширина
- `graphic_box.zpl` - графический бокс
- `lc_graphic_box.zpl` - Labelary совместимый
- `reverse.zpl` - инвертированная графика
- `rotation.zpl` - поворот элементов
- `position_1.zpl` - тест позиционирования
- `encodings_013.zpl` - кодировки

### 🏢 Реальные этикетки (27 файлов)

**Логистика/доставка:**
- `amazon.zpl` - Amazon
- `fedex.zpl` - FedEx
- `ups.zpl`, `ups_surepost.zpl` - UPS
- `usps.zpl` - USPS
- `dhlpaket.zpl`, `dhlparceluk.zpl` - DHL
- `dhlecommercetr.zpl` - DHL eCommerce
- `dpdpl.zpl` - DPD Poland
- `glsdk_return.zpl` - GLS Denmark возврат
- `swisspost.zpl` - Swiss Post
- `posten.zpl` - Posten (скандинавская почта)
- `porterbuddy.zpl` - PorterBuddy
- `pocztex.zpl` - Pocztex (Польша)
- `pnldpd.zpl` - PostNL DPD
- `return_qrcode.zpl` - возвратная этикетка с QR

**Розничная торговля:**
- `jcpenney.zpl`, `kmart.zpl` - JCPenney, Kmart
- `bstc.zpl` - BSTC
- `dbs.zpl` - DBS
- `icapaket.zpl` - ICA paket

**Складские/производственные:**
- `asset_tag.zpl` - учёт активов
- `inventory_tag.zpl` - складская бирка
- `warehouse_label.zpl` - складская этикетка
- `product_barcode.zpl` - продуктовый штрихкод
- `name_badge.zpl` - бейдж с именем
- `food_label.zpl` - пищевая этикетка
- `shipping_label.zpl` - этикетка доставки

### 🧪 Тестовые/служебные (14 файлов)

**Сложные сценарии:**
- `complex_label.zpl` - сложная этикетка
- `complex_layout.zpl` - сложная компоновка
- `complex_multiple_barcodes.zpl` - множественные штрихкоды
- `test_complex.zpl` - комплексный тест
- `advanced_features.zpl` - продвинутые функции

**Labelary совместимость:**
- `labelary.zpl` - базовый Labelary тест
- `lc_code128.zpl` - Code128
- `lc_complex_layout.zpl` - сложная компоновка
- `lc_graphic_box.zpl` - графический бокс
- `lc_qr.zpl` - QR код

**DPI/разрешение:**
- `high_dpi.zpl` - высокое разрешение
- `low_dpi.zpl` - низкое разрешение

**Прочее:**
- `example.zpl` - базовый пример
- `different_text_2.zpl` - вариант текста
- `test.zpl` - встроенный шрифт (109 КБ!)

---

**Итого: 100 ZPL файлов**
- ✅ Все файлы в `zpl/`
- 📸 Каждый файл имеет эталонный PNG: `<name>_labelary.png`

> Если обнаружил противоречие между CLAUDE.md и AGENTS.md, приоритет за AGENTS.md — обнови оба файла и упомяни несоответствие в PR.
