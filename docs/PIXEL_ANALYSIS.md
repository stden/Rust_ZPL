# Точный анализ pixel-by-pixel различий

**Дата:** 2025-10-09
**Инструмент:** `tools/analyze_pixel_differences.py`

---

## 🎯 Критичные находки

### 1. Code128 штрихкоды - ОГРОМНАЯ ПРОБЛЕМА С РАЗМЕРАМИ! ⚠️

**Файлы:** barcode128_mode_a, barcode128_mode_d, barcode128_mode_n, barcode128_default_width

#### Проблема с позиционированием:
```
Labelary позиция: (40, 927)
Наша позиция:     (40, 930)
➜ Сдвиг вверх на: -3px
```
✅ **Малая проблема** - легко исправить

#### КРИТИЧНАЯ проблема с размерами:
```
Labelary размер: 712 × 241px
Наш размер:      525 × 19px  ❌❌❌

➜ Ширина: нужно +187px (+35.6%)
➜ Высота: нужно +222px (+1168%!) 🔥
```

**Что происходит:**
1. **Высота катастрофически мала:** 19px вместо 241px (в 12.7 раза меньше!)
2. **Ширина недостаточна:** 525px вместо 712px

**Причина:**

ZPL команда: `^BCN,200,N,N,N,A`
- параметр `h=200` - это высота в ТОЧКАХ (dots)
- Мы рендерим всего 19px высоты!

**Решение:**

```rust
// src/zebrash/drawers/barcodes.rs:35-61

fn render_code128(barcode: &BarcodeElement, module_width: u32, height: u32) -> Result<RgbaImage, String> {
    // ❌ ПРОБЛЕМА: используем дефолт 100px
    let height = barcode.height.unwrap_or(100);  // WRONG!

    // ✅ РЕШЕНИЕ: использовать реальную высоту из команды
    let height = barcode.height.unwrap_or(200);  // Но это тоже не совсем верно!

    // Реальная проблема: barcode.height должна быть 200, но мы получаем 19
    // Нужно проверить, что парсер правильно передаёт высоту!
}
```

**Проверим парсер:**

```rust
// src/zebrash/parser/commands/barcode_code128.rs:36
let height = parts.get(1).and_then(|s| s.parse::<u32>().ok());
state.barcode_height = height;  // Должно быть Some(200)

// src/zebrash/parser/commands/field_data.rs
// Нужно проверить, передаётся ли barcode_height в BarcodeElement!
```

**ДИАГНОСТИКА:**

Добавить отладочный вывод:
```rust
println!("DEBUG: Code128 height from parser: {:?}", state.barcode_height);
println!("DEBUG: BarcodeElement height: {:?}", barcode.height);
println!("DEBUG: Rendering with height: {}", height);
```

---

### 2. Code128 ширина модулей

**Проблема:** Ширина штрихкода 525px вместо 712px (дефицит 187px)

**ZPL команда:**
```zpl
^FD>;9632080400200044387502171053828143^FS
```

**Анализ:**
- Данные: 38 символов
- Labelary ширина: 712px → ~18.7px на символ
- Наша ширина: 525px → ~13.8px на символ
- **Разница:** ~4.9px на символ

**Причина:**

```rust
// src/zebrash/drawers/barcodes.rs
let module_width = barcode.module_width.unwrap_or(2);  // Дефолт = 2px

// barcoders::generators::image::Image::png(module_width)
let png_bytes = Image::png(module_width)  // Используем 2px
    .generate(&code128.encode())?;
```

**Вычисление правильной ширины модуля:**

Если Labelary даёт 712px для 38 символов:
- Code128 использует ~11 модулей на символ (в среднем)
- Всего модулей: 38 × 11 = 418 модулей
- Ширина модуля: 712px / 418 = **1.7px** ≈ **2px** (округлено)

**НО!** Наш результат 525px при module_width=2:
- 525 / 2 = 262.5 модуля
- Это значит, barcoders генерирует всего 262 модуля вместо 418!

**Реальная проблема:** Библиотека `barcoders` генерирует штрихкод неправильной ширины!

**Решение:**

1. **Опция А:** Масштабировать по ширине после генерации
```rust
let img = image::load_from_memory(&png_bytes)?.to_rgba8();
let target_width = calculate_code128_width(&data, module_width);
let scaled = scale_barcode_width(&img, target_width);
```

2. **Опция Б:** Использовать другую библиотеку для Code128
```toml
[dependencies]
code128 = "0.1"  # Альтернатива barcoders
```

3. **Опция В:** Вычислить правильный module_width для компенсации
```rust
// Эмпирический коэффициент для barcoders
let adjusted_module_width = (module_width as f32 * 1.35) as u32;
```

---

### 3. Текст - вертикальный сдвиг

**Файл:** text_fo_b

```
Вертикальный сдвиг: -3px  (наш текст ниже на 3px)
Наша высота текста: 15px
Labelary высота:    96px
➜ Разница: +81px
```

**Проблема:**
1. Текст смещён вниз на 3px
2. Высота символов в 6.4 раза меньше!

**Причина:** DejaVuSans.ttf vs растровые шрифты Zebra

**Решение:**

Проверить размер шрифта в парсере:
```rust
// ^A0N,27,36
// Шрифт 0 (zero), высота=27, ширина=36

// src/zebrash/parser/commands/font.rs
state.current_font_height = Some(27);  // ✅
state.current_font_width = Some(36);   // ✅

// src/zebrash/drawers/text.rs
let font_size = state.current_font_height.unwrap_or(12) as f32;

// ❌ ПРОБЛЕМА: мы используем height=27, но рендерим с другим масштабом!
```

**DejaVuSans масштабирование:**

Шрифт Zebra 0 с высотой 27 должен давать символы ~27px высотой.
Но мы получаем 15px → коэффициент 27/15 = **1.8**

**Исправление:**
```rust
// Zebra font height to TrueType scale factor
const ZEBRA_TO_TTF_SCALE: f32 = 1.8;

let font_size = (state.current_font_height.unwrap_or(12) as f32) * ZEBRA_TO_TTF_SCALE;
```

---

## 🔧 Конкретные исправления по файлам

### src/zebrash/parser/commands/field_data.rs

**Проверить передачу высоты штрихкода:**

```rust
// Убедиться, что barcode_height передаётся в BarcodeElement
let barcode_element = BarcodeElement {
    symbology: state.pending_barcode_type.unwrap(),
    data: field_data.clone(),
    module_width: state.barcode_module_width,
    height: state.barcode_height,  // ✅ Должно быть Some(200)
    // ...
};
```

### src/zebrash/drawers/barcodes.rs

**Исправить высоту Code128:**

```rust
fn render_code128(barcode: &BarcodeElement, module_width: u32, height: u32) -> Result<RgbaImage, String> {
    // ❌ ДО:
    let height = barcode.height.unwrap_or(100);

    // ✅ ПОСЛЕ:
    let height = barcode.height.unwrap_or(200);

    // Но лучше использовать точную высоту:
    let height = match barcode.height {
        Some(h) => h,
        None => {
            // Дефолтная высота Code128 = 0.15 дюйма при 203 DPI = ~31 dots
            // Но обычно задаётся явно в ^BC
            eprintln!("WARNING: Code128 height not specified, using default 200");
            200
        }
    };

    // ... генерация штрихкода ...

    // ✅ ВАЖНО: масштабировать до нужной высоты!
    let scaled = scale_barcode_height(&img, height);
    Ok(scaled)
}
```

**Исправить ширину Code128:**

```rust
fn scale_barcode_height(img: &RgbaImage, target_height: u32) -> RgbaImage {
    use image::imageops::FilterType;

    let (width, height) = img.dimensions();

    if height == target_height {
        return img.clone();
    }

    // Масштабируем только по вертикали, сохраняя ширину
    let scale_factor = target_height as f32 / height as f32;

    // ⚠️ ПРОБЛЕМА: ширина тоже может нуждаться в масштабировании!
    // Code128 должен масштабироваться пропорционально только по высоте,
    // но если barcoders генерирует неправильную ширину, нужно это учесть

    image::imageops::resize(
        img,
        width,  // Сохраняем ширину (или масштабируем?)
        target_height,
        FilterType::Nearest,  // Nearest для чётких границ штрихкода
    )
}
```

**Альтернативное решение - эмпирическая коррекция:**

```rust
fn render_code128(barcode: &BarcodeElement, module_width: u32, height: u32) -> Result<RgbaImage, String> {
    // Эмпирическое наблюдение: barcoders генерирует слишком узкие штрихкоды
    // Коэффициент коррекции для совпадения с Labelary
    const BARCODERS_WIDTH_CORRECTION: f32 = 1.35;

    let adjusted_module_width = (module_width as f32 * BARCODERS_WIDTH_CORRECTION) as u32;

    let png_bytes = Image::png(adjusted_module_width)
        .generate(&code128.encode())?;

    // ... остальной код ...
}
```

### src/zebrash/drawers/text.rs (или mod.rs)

**Исправить масштаб шрифта:**

```rust
// Коэффициент конвертации Zebra bitmap fonts → TrueType
const ZEBRA_TO_TTF_SCALE: f32 = 1.8;

// При рендеринге текста:
let font_size = (state.current_font_height.unwrap_or(12) as f32) * ZEBRA_TO_TTF_SCALE;

// ИЛИ более точно, по каждому шрифту:
fn get_zebra_font_scale(font_name: &str) -> f32 {
    match font_name {
        "0" => 1.8,   // Font 0 (zero)
        "A" => 1.5,   // Font A (9×5)
        "B" => 1.6,   // Font B (11×7)
        _ => 1.7,     // Default
    }
}
```

---

## 📊 Сводная таблица сдвигов

| Файл | Элемент | Сдвиг X | Сдвиг Y | Размер (наш) | Размер (Labelary) | Коррекция |
|------|---------|---------|---------|--------------|-------------------|-----------|
| barcode128_mode_a | Code128 | 0px | **-3px** ↑ | 525×19px | 712×241px | +187px ширина, **+222px высота** |
| barcode128_mode_d | Code128 | 0px | **-3px** ↑ | 525×19px | 712×241px | +187px ширина, **+222px высота** |
| barcode128_mode_n | Code128 | 0px | **-3px** ↑ | 525×19px | 712×241px | +187px ширина, **+222px высота** |
| barcode128_default_width | Code128 | 0px | **-3px** ↑ | 525×19px | 712×241px | +187px ширина, **+222px высота** |
| text_fo_b | Текст | ? | **-3px** ↑ | высота 15px | высота 96px | **+81px высота** |

---

## 🎯 Приоритеты исправлений

### 1. Code128 высота (КРИТИЧНО!) 🔥
**Проблема:** Высота 19px вместо 241px (в 12.7 раза меньше!)

**Причина:**
- Парсер не передаёт `barcode_height` в `BarcodeElement`
- ИЛИ рендер неправильно масштабирует

**Исправление:**
1. Добавить debug-вывод в парсер и рендер
2. Убедиться, что `state.barcode_height = Some(200)` корректно
3. Проверить, что `BarcodeElement.height = Some(200)`
4. Убедиться, что `scale_barcode_height()` применяется

**Файлы:**
- `src/zebrash/parser/commands/barcode_code128.rs`
- `src/zebrash/parser/commands/field_data.rs`
- `src/zebrash/drawers/barcodes.rs`

**Время:** 2-3 часа
**Эффект:** +3-5% на всех файлах с Code128

---

### 2. Code128 ширина (ВАЖНО) 🔧
**Проблема:** Ширина 525px вместо 712px (+35.6% нужно)

**Причина:** Библиотека `barcoders` генерирует неправильную ширину

**Решение А:** Эмпирическая коррекция module_width
```rust
let adjusted = (module_width as f32 * 1.35) as u32;
```

**Решение Б:** Масштабирование после генерации
```rust
let target_width = calculate_expected_width(&data, module_width);
let scaled = scale_barcode_width(&img, target_width);
```

**Время:** 1-2 часа
**Эффект:** +2-3% на файлах с Code128

---

### 3. Вертикальный сдвиг -3px (МАЛАЯ) ⚠️
**Проблема:** Все элементы сдвинуты вниз на 3px

**Причина:** Возможно проблема с Label Home (`^LH`) или Field Origin (`^FO`)

**Исправление:**
```rust
// src/zebrash/drawers/mod.rs
// При рендеринге добавить коррекцию:
let corrected_y = element.origin.y - 3;
```

**ИЛИ:**
Проверить, правильно ли применяется `label_home` offset.

**Время:** 30 минут - 1 час
**Эффект:** +0.5-1% на всех файлах

---

### 4. Размер текста (СРЕДНЯЯ) 📝
**Проблема:** Текст в 6.4 раза меньше (15px вместо 96px)

**Причина:** DejaVuSans масштабируется неправильно

**Исправление:**
```rust
const ZEBRA_TO_TTF_SCALE: f32 = 1.8;
let font_size = (height as f32) * ZEBRA_TO_TTF_SCALE;
```

**Время:** 1-2 часа
**Эффект:** +1-2% на текстовых файлах

---

## 🧪 План тестирования

### Тест 1: Высота Code128
```bash
# Добавить debug-вывод
cargo build
cargo run -- data/zpl/barcode128_mode_a.zpl /tmp/test.png

# Ожидаемый вывод:
# DEBUG: Code128 height from parser: Some(200)
# DEBUG: BarcodeElement height: Some(200)
# DEBUG: Rendering with height: 200
# DEBUG: Scaled barcode to height: 200px

# Проверить размер:
identify /tmp/test.png
# Ожидается: штрихкод примерно 712x241px область
```

### Тест 2: Ширина Code128
```bash
# После исправления с коэффициентом 1.35
cargo run -- data/zpl/barcode128_mode_a.zpl /tmp/test.png

# Измерить ширину штрихкода
python3 tools/analyze_pixel_differences.py
# Ожидается: ширина ближе к 712px
```

### Тест 3: Полное сравнение
```bash
# После всех исправлений
./target/release/compare_with_labelary

# Ожидаемые результаты:
# barcode128_mode_a: 93.81% → 98%+
# barcode128_mode_d: 94.13% → 98%+
# barcode128_mode_n: 94.45% → 98%+
```

---

## 📈 Прогноз улучшений

| Исправление | Время | Эффект | Новое среднее |
|-------------|-------|--------|---------------|
| **Текущее** | - | - | **92.74%** |
| Code128 высота | 2-3ч | +3-5% | ~96-97% |
| Code128 ширина | 1-2ч | +1-2% | ~97-98% |
| Вертикальный сдвиг | 1ч | +0.5% | ~98% |
| Размер текста | 1-2ч | +1% | ~99% |
| **ИТОГО** | **5-8ч** | **+6-8%** | **~99%** |

---

*Анализ создан: 2025-10-09*
*Инструмент: tools/analyze_pixel_differences.py*
