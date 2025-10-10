# План миграции zebrash (Go) → Rust

## 1. Инвентаризация функциональности Go-проекта
- **Прочитать** `zebrash/README.md`, `zebrash/cmd`, `zebrash/pkg` для понимания CLI и библиотечных API.
- **Каталогизация модулей**: составить таблицу `Go модуль → назначение → предполагаемый Rust-модуль`.
- **Фиксация зависимостей**: записать используемые пакеты (например, `golang.org/x/image`, `fogleman/gg`) и их назначение.
- **Сбор тестов**: сохранить список Go-тестов (`*_test.go`) с кратким описанием сценариев для последующей адаптации.

> Example log table (в `docs/migration_inventory.md`):
> ```
> | Go module                  | Purpose                         | Rust target module      |
> |---------------------------|---------------------------------|-------------------------|
> | pkg/zpl/parser            | Tokenize and parse ZPL commands | src/parser/mod.rs       |
> | pkg/drawer/text_renderer  | Render text to raster           | src/drawers/text.rs     |
> ```

## 2. Проектирование целевой архитектуры в Rust
- **Определить новые модули** в `src/` (`src/parser/`, `src/model/`, `src/drawers/`, `src/fonts/`).
- **Спроектировать API слоя** (публичные функции/структуры) с учётом существующего `lib.rs`.
- **Описать модель ошибок**: определить собственные `enum MigrationError` или расширить текущие ошибки.
- **Подготовить изменения `Cargo.toml`**: добавить зависимость от `image`, `rusttype`, `fontdue` или альтернатив при необходимости.

> Code sketch для будущего API:
> ```rust
> // src/parser/mod.rs
> pub fn parse_zpl(input: &str) -> Result<Vec<Command>, ParseError> { /* ... */ }
>
> // src/drawers/mod.rs
> pub fn render(commands: &[Command], opts: &RenderOptions) -> Result<RgbaImage, RenderError> { /* ... */ }
> ```

## 3. Адаптация данных и структур
- **Сравнить Go-структуры** (`structs` / `type`) с текущими Rust-типами.
- **Создать соответствующие Rust-структуры** (например, `PrinterState`, `FieldBlock`, `GraphicBox`).
- **Использовать `serde` при необходимости** для сериализации состояний конфигурации.
- **Документировать преобразования** (например, Go `float64` → Rust `f64`, `image.Point` → `euclid::default::Point2D<f32>`).

> Go структура:
> ```go
> type FieldBlock struct {
>     Width      int
>     Height     int
>     LineSpacing int
> }
> ```
> Эквивалент в Rust:
> ```rust
> #[derive(Debug, Clone, Copy, PartialEq)]
> pub struct FieldBlock {
>     pub width: u32,
>     pub height: u32,
>     pub line_spacing: u32,
> }
> ```

## 4. Перенос базовой инфраструктуры
- **Utility-функции**: портировать математику, работу с цветом, конвертер DPI/мм.
- **Конфиг-парсеры**: реализовать аналог `config` или `options` из Go.
- **Шрифтовый стек**: импортировать `resources/DejaVuSans.ttf`, подготовить загрузку через `include_bytes!`.

> Заготовка под загрузку шрифта:
> ```rust
> pub fn load_default_font() -> Result<Font<'static>, FontError> {
>     let data = include_bytes!("../resources/DejaVuSans.ttf");
>     Font::try_from_bytes(data.as_ref()).ok_or(FontError::InvalidData)
> }
> ```

## 5. Портирование парсера ZPL
- **Перенести лексер**: реализовать токенизацию команд (`^`, `~` и т.д.).
- **Сопоставить команды**: Go `switch` → Rust `match`.
- **Добавить unit-тесты**: перенести Go-тесты со входными строками и ожидаемыми AST.
- **Интегрировать с `lib.rs`**: обеспечить совместимость с текущим API.

> Fragment для `match`:
> ```rust
> match command_id.as_str() {
>     "^FB" => commands.push(Command::FieldBlock(FieldBlock::parse(args)?)),
>     "^FO" => commands.push(Command::FieldOrigin(FieldOrigin::parse(args)?)),
>     "^FD" => commands.push(Command::FieldData(args.to_owned())),
>     other => return Err(ParseError::UnknownCommand(other.to_owned())),
> }
> ```

## 6. Реализация рендеринга
- **Графические примитивы**: перенести отрисовку линий, прямоугольников, окружностей.
- **Текстовый рендеринг**: использовать `rusttype`/`fontdue` для метрик, учесть особенности Go-рендерера (kerning, baseline).
- **Штрихкоды**: воспроизвести алгоритмы (Code128, Code39, QR, PDF417). Рассмотреть использование существующих Rust-крейтов или переписать вручную.
- **Буфер вывода**: заполнить `RgbaImage` (из `image` crate), поддержать различные DPI.

> Пример вспомогательной функции:
> ```rust
> fn draw_rect(buf: &mut RgbaImage, rect: Rect, color: Rgba<u8>) {
>     for y in rect.top()..rect.bottom() {
>         for x in rect.left()..rect.right() {
>             buf.put_pixel(x, y, color);
>         }
>     }
> }
> ```

## 7. Интеграция с CLI
- **Расширить** `src/lib.rs` новыми публичными функциями.
- **Обновить** `src/main.rs`: опции CLI не должны меняться, но внутренний вызов должен использовать новую реализацию.
- **Временно сохранить Go-бинарь** (если нужно сравнение) под отдельной командой/скриптом до полного удаления.

> CLI-обёртка:
> ```rust
> let commands = rust_zpl::parser::parse_zpl(&zpl)?;
> let image = rust_zpl::drawers::render(&commands, &opts)?;
> image.save(output_path)?;
> ```

## 8. Миграция тестов
- **Перенести unit-тесты**: `*_test.go` → `#[cfg(test)]` модули.
- **Добавить интеграционные тесты** в `tests/` с использованием ZPL-примеров.
- **Визуальные регрессионные тесты**: сравнивать PNG с эталонами из `comparison/`.
- **Фиксировать ожидания**: документировать расхождения между Go и Rust реализацией.

> Шаблон теста:
> ```rust
> #[test]
> fn test_parse_field_block_defaults() {
>     let zpl = "^XA^FB200,100,,^FS^XZ";
>     let commands = parse_zpl(zpl).expect("must parse");
>     assert!(matches!(commands[1], Command::FieldBlock(_)));
> }
> ```

## 9. Контроль качества и автоматизация
- **Запустить** `cargo fmt`, `cargo clippy -- -D warnings`, `cargo test` после каждого большого этапа.
- **Добавить** GitHub Actions/CI-пайплайн при необходимости (сравнение PNG, запуск тестов).
- **Документировать прогресс** в `docs/migration_status.md` (этап, процент покрытия, проблемные файлы).

## 10. Финализация и очистка
- **Удалить** `zebrash/` из репозитория после подтверждения эквивалентности.
- **Обновить** README, CLAUDE.md, ROADMAP.md с новым источником реализации.
- **Добавить** миграционный отчёт (что перенесено, какие отличия остались).
- **Подготовить релиз**: `cargo build --release`, приложить примеры PNG и инструкции.

> Финальные проверки:
> ```bash
> cargo fmt
> cargo clippy -- -D warnings
> cargo test
> cargo run -- --input examples/hello_world.zpl --output /tmp/hello.png
> ```

