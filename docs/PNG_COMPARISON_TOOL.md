# PNG Comparison Tool

## Обзор

Инструмент для детального сравнения PNG изображений, разработанный специально для анализа качества рендеринга ZPL лейблов.

**Файлы:**
- `tools/png_compare.rs` - основной модуль сравнения
- `tools/compare_png.rs` - CLI инструмент

## Возможности

### 🔍 Метрики сравнения
- **RMSE (Root Mean Square Error)** - среднеквадратичное отклонение
- **Процент различающихся пикселей** - количество пикселей с различиями >5 в RGB
- **Общее количество различий** - absolute difference count

### 📊 Анализ регионов
- **Автоматическое обнаружение** проблемных областей (grid-based detection)
- **Классификация регионов:**
  - `TEXT` - текстовые элементы
  - `BARCODE` - штрихкоды (детекция вертикальных паттернов)
  - `HORIZONTAL_LINE` - горизонтальные линии
  - `VERTICAL_LINE` - вертикальные линии
  - `GRAPHIC_BOX` - графические блоки
  - `UNKNOWN` - неопределённые регионы

### 💡 Рекомендации по исправлению
- **Автоматический расчёт оптимальных смещений** (dx, dy)
- **Процент ожидаемого улучшения** при применении смещения
- **Приоритизация** регионов по степени различий

### 📄 Форматы отчётов
1. **Текстовый отчёт** (`comparison_report.txt`)
   - Сводная статистика
   - ТОП-20 регионов с различиями
   - Группировка по типам регионов
   - Рекомендации по исправлению

2. **JSON отчёт** (`comparison_report.json`)
   - Структурированные данные для программной обработки
   - Полная информация о всех регионах
   - Метрики и координаты

3. **Визуализация различий** (`comparison_diff.png`)
   - Красным выделены различающиеся пиксели
   - Жёлтые рамки - регионы TEXT
   - Оранжевые рамки - регионы BARCODE
   - Зелёные рамки - линии

## Использование

### Базовое сравнение

```bash
# Компиляция
cargo build --release --bin compare_png

# Запуск
./target/release/compare_png image1.png image2.png

# С указанием директории вывода
./target/release/compare_png our.png labelary.png ./output_dir
```

### Пример вывода

```
🔍 Comparing PNG images...
   Image 1: /tmp/test_our_render.png
   Image 2: zpl/test_labelary.png

📊 COMPARISON SUMMARY
   Image size: 812x1218 pixels
   Total pixels: 989016
   Different pixels: 179906 (18.19%)
   RMSE: 106.14
   Regions with issues: 83

   Status: ❌ NEEDS IMPROVEMENT (81.8% match)

📄 Text report saved: ./output/comparison_report.txt
📄 JSON report saved: ./output/comparison_report.json
🖼️  Diff image saved: ./output/comparison_diff.png

✅ Comparison complete!
```

### Статусы качества

| Различия | Статус | Описание |
|----------|--------|----------|
| < 1% | ✅ EXCELLENT | Практически идеальное совпадение |
| 1-5% | ✅ GOOD | Хорошее качество |
| 5-15% | ⚠️ ACCEPTABLE | Приемлемо, но есть заметные различия |
| > 15% | ❌ NEEDS IMPROVEMENT | Требуется исправление |

## Примеры отчётов

### Текстовый отчёт

```
================================================================================
PNG COMPARISON REPORT
================================================================================

Image size: 812x1218 pixels
Total pixels: 989016
Different pixels: 179906 (18.19%)
RMSE: 106.14
Regions with issues: 83

================================================================================
TOP 20 REGIONS WITH DIFFERENCES
================================================================================

Region #1 - TEXT
  Coordinates: x=243, y=243, w=81, h=81
  Differences: 60.49% (3969/6561 pixels)
  RMSE: 198.33
  ⚠️  RECOMMENDATION: Shift by dx=-5, dy=-5
      Expected improvement: 4.1%

Region #2 - TEXT
  Coordinates: x=324, y=891, w=81, h=81
  Differences: 58.25% (3822/6561 pixels)
  RMSE: 185.35
  ⚠️  RECOMMENDATION: Shift by dx=2, dy=5
      Expected improvement: 7.8%
...
```

### JSON отчёт (структура)

```json
{
  "width": 812,
  "height": 1218,
  "total_pixels": 989016,
  "different_pixels": 179906,
  "diff_percentage": 18.19,
  "rmse": 106.14,
  "regions_with_issues": 83,
  "regions": [
    {
      "x": 243,
      "y": 243,
      "width": 81,
      "height": 81,
      "diff_pixels": 3969,
      "total_pixels": 6561,
      "diff_percentage": 60.49,
      "rmse": 198.33,
      "region_type": "Text",
      "recommended_offset": [-5, -5],
      "improvement_percentage": 4.1
    }
    // ... более регионов
  ]
}
```

## Интеграция в код

### Использование как библиотеки

```rust
use png_compare::{compare_images, generate_text_report, generate_json_report};
use std::path::Path;

fn main() {
    let img1 = Path::new("our_render.png");
    let img2 = Path::new("labelary_reference.png");

    // Сравнить изображения
    let result = compare_images(img1, img2).expect("Comparison failed");

    // Вывести сводку
    println!("RMSE: {:.2}", result.rmse);
    println!("Differences: {:.2}%", result.diff_percentage);
    println!("Match: {:.2}%", 100.0 - result.diff_percentage);

    // Сгенерировать отчёты
    let text_report = generate_text_report(&result);
    let json_report = generate_json_report(&result).unwrap();

    // Сохранить отчёты
    std::fs::write("report.txt", text_report).ok();
    std::fs::write("report.json", json_report).ok();

    // Анализ регионов
    for region in result.regions.iter().take(5) {
        println!("Region at ({}, {}): {:.1}% differences",
            region.x, region.y, region.diff_percentage);

        if let Some((dx, dy)) = region.recommended_offset {
            println!("  → Recommended shift: ({}, {})", dx, dy);
        }
    }
}
```

### Создание diff изображения

```rust
use png_compare::create_diff_image;
use image::open;

let img1 = open("our.png")?.to_rgba8();
let img2 = open("ref.png")?.to_rgba8();
let result = compare_images(Path::new("our.png"), Path::new("ref.png"))?;

// Создать визуализацию различий
let diff_img = create_diff_image(&img1, &img2, &result.regions);
diff_img.save("diff.png")?;
```

## Алгоритмы

### Grid-based region detection

Изображение делится на сетку 10×15 ячеек. Для каждой ячейки:
1. Вычисляется процент различающихся пикселей
2. Вычисляется RMSE для региона
3. Классифицируется тип региона (текст, штрихкод, линия)
4. Если различия >5%, регион добавляется в отчёт

### Классификация регионов

- **Горизонтальная линия:** высота < 10px, ширина > 100px
- **Вертикальная линия:** ширина < 10px, высота > 100px
- **Штрихкод:** aspect ratio > 2.0, детекция вертикальных паттернов
- **Текст:** средний размер (20-300px × 10-100px)

### Расчёт оптимального смещения

Для каждого региона проверяются смещения в диапазоне [-5, +5] по X и Y:
1. Вычисляется количество различий при текущем положении
2. Вычисляется количество различий при смещении на (dx, dy)
3. Рассчитывается процент улучшения
4. Выбирается смещение с максимальным улучшением >1%

## Производительность

### Оптимизации
- **Release mode обязателен** для приемлемой скорости
- **Сетка 10×15** (вместо 20×30) для баланса точности/скорости
- **Ограниченный диапазон смещений** (±5 вместо ±10)
- **Пороги для фильтрации** (>5% различий для включения в отчёт)

### Типичное время выполнения
- **Изображение 812×1218:** ~5-10 секунд (release mode)
- **Изображение 1600×1200:** ~10-15 секунд (release mode)

## Кейсы использования

### 1. Отладка рендеринга
```bash
# Сравнить наш рендер с эталоном Labelary
./target/release/compare_png \
  output/test.png \
  reference/test_labelary.png \
  ./debug_output
```

### 2. Regression testing
```bash
# В CI/CD pipeline
for file in zpl/*.zpl; do
  ./render_zpl "$file" "/tmp/rendered.png"
  ./compare_png "/tmp/rendered.png" "golden/${file%.zpl}.png" "./results"

  # Проверить RMSE < threshold
  if [ $(jq '.rmse' results/comparison_report.json) -gt 100 ]; then
    echo "REGRESSION: $file"
    exit 1
  fi
done
```

### 3. Анализ улучшений
```bash
# До исправления
./compare_png before.png reference.png ./before_results

# После исправления
./compare_png after.png reference.png ./after_results

# Сравнить RMSE
echo "Before: $(jq '.rmse' before_results/comparison_report.json)"
echo "After:  $(jq '.rmse' after_results/comparison_report.json)"
```

## Ограничения

1. **Grid-based detection** может пропустить маленькие детали между ячейками сетки
2. **Threshold 5%** может скрыть регионы с минорными различиями
3. **Классификация типов** основана на эвристиках и может быть неточной
4. **Оптимальное смещение** вычисляется локально (не учитывает глобальную оптимизацию)

## Будущие улучшения

- [ ] Adaptive grid size (мелкая сетка для проблемных областей)
- [ ] Морфологический анализ для лучшей классификации
- [ ] Перцептивные метрики (SSIM, MS-SSIM)
- [ ] Параллельная обработка регионов
- [ ] Интерактивная HTML визуализация
- [ ] Поддержка batch comparison (множественные файлы)

## См. также

- [TEST_ZPL_COMPLETE_ANALYSIS.md](TEST_ZPL_COMPLETE_ANALYSIS.md) - полный анализ test.zpl
- [COMPARISON_REPORT.md](COMPARISON_REPORT.md) - отчёт о сравнении с Labelary
- Python-версия: `tools/analyze_label_diff.py`

---

**Дата:** 2025-10-13
**Версия:** 1.0
**Автор:** Claude Agent
