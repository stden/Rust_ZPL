# Rust_ZPL
Конвертер ZPL (Zebra Printer Language) в PNG на языке Rust

## Описание

Это утилита командной строки для преобразования файлов ZPL (Zebra Printer Language) в изображения PNG. Поддерживает основные команды ZPL, включая рендеринг текста, графических примитивов и штрихкодов.

## Руководство для контрибьюторов

Новым участникам следует ознакомиться с [`AGENTS.md`](AGENTS.md) и [`CLAUDE.md`](CLAUDE.md) для понимания структуры репозитория, требований к стилю кода и рабочего процесса перед созданием pull request.

## Возможности

- Преобразование ZPL файлов в PNG изображения
- Настраиваемые размеры выходного изображения
- Поддержка 12+ команд ZPL:
  - `^XA` / `^XZ` - Начало/конец метки
  - `^FO` - Позиционирование поля (Field Origin)
  - `^FD` / `^FS` - Данные поля и разделитель
  - `^GB` - Графический прямоугольник
  - `^BC` - Штрихкод Code128
  - `^BQ` - QR код
  - `^PW` / `^LL` - Ширина и длина печати
  - `^LH` - Начало метки (Label Home)
  - `^MM` - Режим печати
  - `^CI` - Кодировка (UTF-8, CP1252, USA1)
  - `^A` / `^CF` - Шрифты

## Установка

### Готовые бинарные файлы

Скачайте последнюю версию для вашей платформы со страницы [Releases](https://github.com/stden/Rust_ZPL/releases):
- `rust_zpl-linux-x86_64` - Linux исполняемый файл
- `rust_zpl-windows-x86_64.exe` - Windows исполняемый файл

### Сборка из исходников

1. Установите Rust: https://rustup.rs/
2. Клонируйте репозиторий:
   ```bash
   git clone https://github.com/stden/Rust_ZPL.git
   cd Rust_ZPL
   ```
3. Соберите проект:
   ```bash
   cargo build --release
   ```
4. Исполняемый файл будет в `target/release/rust_zpl` (или `rust_zpl.exe` в Windows)

## Использование

```bash
rust_zpl <ВХОДНОЙ_ФАЙЛ> <ВЫХОДНОЙ_ФАЙЛ> [ОПЦИИ]
```

### Опции

- `-w, --width <WIDTH>` - Ширина изображения в пикселях (по умолчанию: 600)
- `-H, --height <HEIGHT>` - Высота изображения в пикселях (по умолчанию: 400)
- `-d, --dpi <DPI>` - DPI для рендеринга (по умолчанию: 203)
- `-h, --help` - Показать справку
- `-V, --version` - Показать версию

### Примеры

```bash
# Простая конвертация ZPL файла в PNG
rust_zpl label.zpl label.png

# Конвертация с пользовательскими размерами
rust_zpl label.zpl label.png -w 800 -H 600

# С указанием DPI
rust_zpl label.zpl label.png -d 300
```

### Пример ZPL файла

Создайте файл `sample.zpl`:

```zpl
^XA
^FO50,50
^FDПривет, мир!^FS
^FO50,100
^FDZPL to PNG Конвертер^FS
^FO50,150
^GB200,100,5^FS
^FO300,150
^FDДемонстрация прямоугольника^FS
^XZ
```

Затем конвертируйте:

```bash
rust_zpl --input sample.zpl --output sample.png
```

## Архитектура

### Модульная структура

Подробный обзор портируемого модуля `src/zebrash/` доступен в [`docs/ZEBRASH.md`](docs/ZEBRASH.md).

```
src/
├── lib.rs              # Публичный API библиотеки
├── main.rs             # CLI интерфейс
└── zebrash/            # Модульная архитектура
    ├── parser/         # Парсеры ZPL команд
    │   ├── mod.rs
    │   ├── tokenizer.rs
    │   └── commands/   # 12 обработчиков команд
    ├── drawers/        # Рендеринг PNG
    │   ├── mod.rs
    │   └── barcodes.rs # Рендеринг штрихкодов
    ├── elements/       # Типы данных
    │   ├── mod.rs
    │   ├── font.rs
    │   ├── field_*.rs
    │   └── label_*.rs
    └── printers/       # Состояние виртуального принтера
        └── mod.rs
```

### Поддерживаемые штрихкоды

- Code128 (режимы A, B, C, D, N, U)
- Code39
- QR коды
- EAN13
- Codabar
- PDF417
- DataMatrix

## Сравнение с Labelary

Инструмент `compare_with_labelary` автоматически сравнивает результаты рендеринга с эталонным Labelary API:

```bash
# Сборка инструмента сравнения
cargo build --release --bin compare_with_labelary

# Запуск сравнения всех 96 тестовых ZPL файлов
./target/release/compare_with_labelary

# Результаты:
# - comparison/ours/      - наши PNG
# - comparison/labelary/  - PNG от Labelary
# - comparison/diff/      - визуализация различий (красным)
```

**Текущая точность (2025-10-10):**
- ✅ 6/96 файлов - идеальное совпадение (>99.9%)
- ⚠️ 48/96 файлов - хорошее совпадение (≥95%)
- ❌ 31/96 файлов - требуют доработки (<95%)
- 🚫 11/96 файлов - ошибки парсинга
- **Средний процент совпадения: 92.63%**
- **Успешно обработано: 85/96 (88.5%)**

**Документация:**
- Подробный отчёт: [docs/COMPARISON_REPORT.md](docs/COMPARISON_REPORT.md)
- План развития: [ROADMAP.md](ROADMAP.md) - путь к 99.5% совпадению
- План улучшений: [docs/IMPROVEMENT_PLAN.md](docs/IMPROVEMENT_PLAN.md)

## Тестирование

Проект включает комплексные тесты:

```bash
# Запуск всех тестов
cargo test

# Тесты с подробным выводом
cargo test -- --show-output

# Только тесты парсера
cargo test --lib parser

# Только тесты drawer
cargo test drawer_tests
```

### Покрытие тестами

- **parser_tests** - 23 теста парсинга команд
- **drawer_tests** - 23 теста рендеринга
- **integration_tests** - 18 интеграционных тестов
- Всего: **96 тестовых ZPL файлов** для валидации

## Линтинг и форматирование

```bash
# Проверка стиля кода
cargo clippy -- -D warnings

# Форматирование кода
cargo fmt

# Быстрая проверка компиляции
cargo check
```

## Непрерывная интеграция (CI/CD)

Проект использует GitHub Actions для автоматической сборки:
- Сборка для Linux и Windows при каждом push
- Создание релизов при push тегов `v*` (например, `v1.0.0`)
- Запуск тестов и линтеров

Workflow файлы:
- `.github/workflows/build.yml` - сборка исполняемых файлов
- `.github/workflows/ci.yml` - тесты и проверки качества кода

## Использование как библиотеки

```rust
use rust_zpl::{ZplDocument, ZplCommand};

// Создание нового ZPL документа
let mut doc = ZplDocument::new();
doc.add_command(ZplCommand::StartFormat);
doc.add_command(ZplCommand::FieldOrigin { x: 100, y: 200 });
doc.add_command(ZplCommand::FieldData("Привет, мир!".to_string()));
doc.add_command(ZplCommand::FieldSeparator);
doc.add_command(ZplCommand::EndFormat);

// Валидация документа
assert!(doc.is_valid());

// Преобразование в ZPL строку
let zpl_string = doc.to_zpl();
println!("{}", zpl_string); // ^XA^FO100,200^FDПривет, мир!^FS^XZ

// Парсинг ZPL строки
let parsed_doc = ZplDocument::parse("^XA^FO50,100^FDТест^FS^XZ").unwrap();
assert!(parsed_doc.is_valid());
```

## Производительность

Benchmarks доступны через:

```bash
cargo bench
```

Результаты включают замеры:
- Скорости парсинга различных ZPL файлов
- Времени рендеринга PNG
- Производительности штрихкодов

## Что дальше?

Проект следует четырёхфазному плану для достижения 99.5% совпадения с Labelary:

### Phase 1 (P0): Критичные исправления → 94.5% среднее
- [ ] Команды вне метки (^CI, ^MN, ^MM до ^XA)
- [x] Базовая поддержка Tilde-команд (~TA, ~CD, ~CC) - **Завершено в PR #19**
- [ ] Исправление integer overflow в compare_with_labelary

### Phase 2 (P1): Code128 штрихкоды → 96.5% среднее
- [ ] Корректные режимы Code128 (A/D/N/U)
- [ ] Спецсимволы Code128 (>6, >;, >:, >5)
- [ ] Команда ^BY (Bar Code Field Default)

### Phase 3 (P2): Графика и layout → 97.5% среднее
- [ ] Алгоритм rounded corners для ^GB
- [ ] Графические команды ^GC и ^GD
- [ ] Улучшения ^FB (Field Block) - alignment и перенос строк

### Phase 4 (P3): Типографика → 99.0% среднее
- [ ] Портирование растровых шрифтов Zebra

**Полный roadmap:** [ROADMAP.md](ROADMAP.md) (37-52 часа, ~1-1.5 недели)

## Калибровка рендеринга

Проект включает инфраструктуру для тонкой настройки метрик рендеринга для максимального соответствия выводу Labelary:

- **[CALIBRATION_README.md](CALIBRATION_README.md)** - Краткое руководство по калибровке
- **[CALIBRATION_GUIDE.md](CALIBRATION_GUIDE.md)** - Подробное руководство по тестированию констант калибровки
- **[FINE_TUNING_SUMMARY.md](FINE_TUNING_SUMMARY.md)** - Технические детали и результаты
- **test_calibration.sh** - Автоматизированный скрипт тестирования

**Текущее состояние:** Все константы калибровки уже оптимизированы (~92% соответствие Labelary).

**Ключевые константы:**
- Font Scale Factor: 0.95
- Horizontal Offset: -6px
- Vertical Calibration: 8px
- Barcode Module Width: 1.0

Для разработчиков: см. CALIBRATION_GUIDE.md для инструкций по тестированию новых значений.

## Содействие проекту

Приветствуются pull requests! Пожалуйста:
1. Ознакомьтесь с [AGENTS.md](AGENTS.md) и [CLAUDE.md](CLAUDE.md)
2. Убедитесь, что `cargo test` и `cargo clippy` проходят
3. Добавьте тесты для новой функциональности
4. Обновите документацию при необходимости

## Лицензия

Этот проект является открытым исходным кодом и доступен под лицензией MIT.

## Благодарности

- [Labelary](http://labelary.com/) - эталонный онлайн рендерер ZPL
- Zebra Technologies - за спецификацию ZPL
- Сообщество Rust за отличные библиотеки (image, imageproc, ab_glyph)

## Testing

- Repository-wide testing/TDD guide: `TESTING_TDD_GUIDE.md`
- Stack checklist: `TESTING_CHECKLIST_RUST.md`

### Проверка покрытия Rust

Выполните из корня проекта с Rust 1.100.1.

```sh
rustup component add llvm-tools-preview
cargo install cargo-tarpaulin --version 0.39.0 --locked
cargo tarpaulin --locked --out xml --output-dir target/coverage
```

[Настройки Tarpaulin](.tarpaulin.toml) включают LLVM и учёт дочерних процессов.
Порог CI составляет 100% исполняемых строк библиотеки, CLI и вспомогательных
бинарных файлов Rust. Отчёт сохраняется в `target/coverage/cobertura.xml`.
Покрытие ветвей отдельно не измеряется.

### Спецификации Lean 4

Установите Elan и выполните `(cd lean && lake build)`. Версия Lean закреплена
в `lean/lean-toolchain`. Внешние библиотеки Lean не требуются.

[Модель](lean/Zpl.lean) доказывает два свойства.

- Выбор этикетки сохраняет корректный индекс непустой этикетки. При выборе
  пустой этикетки берётся первая непустая. Если все пусты, индекс сохраняется.
  Индекс за границами списка возвращает ошибку.
- Генерация и повторный разбор одной этикетки `^XA…^XZ` сохраняют список фигур
  и их порядок. Модель охватывает `^GB`, `^GC` и `^GD` с явно заданными параметрами
  и `^FS` после каждой фигуры. Числа моделируются натуральными, в Rust они
  ограничены диапазоном `u32` для `ZplDocument`.

Доказательства относятся к модели. Связь с реализацией проверяют тесты CLI
и [общий пример ZPL](lean/graphics.zpl), который читают Lean и Rust.
