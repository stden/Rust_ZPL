#!/usr/bin/env python3
"""
Детальный анализ различий между нашим рендером и Labelary.
Создаёт отчёт с конкретными координатами и рекомендациями по исправлению.
"""

import cv2
import numpy as np
from pathlib import Path
from collections import defaultdict
import json

def load_images(our_path, labelary_path):
    """Загрузить изображения для сравнения."""
    our = cv2.imread(str(our_path), cv2.IMREAD_GRAYSCALE)
    labelary = cv2.imread(str(labelary_path), cv2.IMREAD_GRAYSCALE)

    if our is None:
        raise FileNotFoundError(f"Не найдено: {our_path}")
    if labelary is None:
        raise FileNotFoundError(f"Не найдено: {labelary_path}")

    if our.shape != labelary.shape:
        raise ValueError(f"Размеры не совпадают: {our.shape} vs {labelary.shape}")

    return our, labelary

def find_text_regions(image, min_area=100):
    """Найти регионы с текстом/графикой."""
    # Инвертируем (текст чёрный на белом фоне)
    inverted = 255 - image

    # Бинаризация
    _, binary = cv2.threshold(inverted, 30, 255, cv2.THRESH_BINARY)

    # Морфологические операции для объединения букв
    kernel = cv2.getStructuringElement(cv2.MORPH_RECT, (10, 3))
    dilated = cv2.dilate(binary, kernel, iterations=2)

    # Найти контуры
    contours, _ = cv2.findContours(dilated, cv2.RETR_EXTERNAL, cv2.CHAIN_APPROX_SIMPLE)

    regions = []
    for contour in contours:
        area = cv2.contourArea(contour)
        if area < min_area:
            continue

        x, y, w, h = cv2.boundingRect(contour)
        regions.append({
            'x': int(x),
            'y': int(y),
            'width': int(w),
            'height': int(h),
            'area': int(area)
        })

    # Сортировать по Y, затем X (сверху вниз, слева направо)
    regions.sort(key=lambda r: (r['y'], r['x']))

    return regions

def calculate_region_diff(our, labelary, region):
    """Вычислить различия в конкретном регионе."""
    x, y, w, h = region['x'], region['y'], region['width'], region['height']

    # Извлечь регионы
    our_region = our[y:y+h, x:x+w]
    labelary_region = labelary[y:y+h, x:x+w]

    # Вычислить различия
    diff = cv2.absdiff(our_region, labelary_region)
    diff_pixels = np.sum(diff > 30)  # Пиксели с разницей > 30
    total_pixels = w * h
    diff_percentage = (diff_pixels / total_pixels) * 100

    # RMSE для региона
    rmse = np.sqrt(np.mean((our_region.astype(float) - labelary_region.astype(float)) ** 2))

    # Попытаться найти смещение
    best_offset = find_best_offset(our, labelary, region)

    return {
        'diff_pixels': int(diff_pixels),
        'total_pixels': int(total_pixels),
        'diff_percentage': float(diff_percentage),
        'rmse': float(rmse),
        'offset': best_offset
    }

def find_best_offset(our, labelary, region, search_radius=10):
    """Найти наилучшее смещение для минимизации различий."""
    x, y, w, h = region['x'], region['y'], region['width'], region['height']

    if y < search_radius or x < search_radius:
        return {'dx': 0, 'dy': 0, 'improvement': 0}

    if y + h + search_radius > our.shape[0] or x + w + search_radius > our.shape[1]:
        return {'dx': 0, 'dy': 0, 'improvement': 0}

    our_region = our[y:y+h, x:x+w]

    # Текущий RMSE
    labelary_region = labelary[y:y+h, x:x+w]
    current_rmse = np.sqrt(np.mean((our_region.astype(float) - labelary_region.astype(float)) ** 2))

    best_rmse = current_rmse
    best_dx, best_dy = 0, 0

    # Поиск в окрестности
    for dy in range(-search_radius, search_radius + 1):
        for dx in range(-search_radius, search_radius + 1):
            if dx == 0 and dy == 0:
                continue

            # Сравнить со смещённым регионом
            shifted_labelary = labelary[y+dy:y+dy+h, x+dx:x+dx+w]
            if shifted_labelary.shape != our_region.shape:
                continue

            rmse = np.sqrt(np.mean((our_region.astype(float) - shifted_labelary.astype(float)) ** 2))

            if rmse < best_rmse:
                best_rmse = rmse
                best_dx, best_dy = dx, dy

    improvement = ((current_rmse - best_rmse) / current_rmse * 100) if current_rmse > 0 else 0

    return {
        'dx': int(best_dx),
        'dy': int(best_dy),
        'improvement': float(improvement),
        'current_rmse': float(current_rmse),
        'best_rmse': float(best_rmse)
    }

def extract_text_sample(image, region, max_chars=20):
    """Попытаться распознать текст в регионе (упрощённо)."""
    x, y, w, h = region['x'], region['y'], region['width'], region['height']
    roi = image[y:y+h, x:x+w]

    # Простая эвристика: если регион горизонтальный и небольшой - скорее всего текст
    aspect = w / h if h > 0 else 0

    if aspect > 3 and h < 100:
        return "text_line"
    elif aspect > 1 and h < 200:
        return "text_block"
    elif w > 100 and h > 100:
        return "barcode"
    elif w < 50 and h < 50:
        return "small_element"
    else:
        return "unknown"

def categorize_region(region, our, labelary):
    """Категоризировать тип региона."""
    x, y, w, h = region['x'], region['y'], region['width'], region['height']
    aspect = w / h if h > 0 else 0

    # Штрихкод: широкий и высокий, много вертикальных линий
    if h > 100 and w > 200:
        roi = our[y:y+h, x:x+w]
        _, binary = cv2.threshold(roi, 127, 255, cv2.THRESH_BINARY)
        vertical_lines = np.sum(np.diff(binary, axis=1) != 0)
        if vertical_lines > w * 0.3:
            return "barcode"

    # Горизонтальная линия
    if aspect > 10 and h < 10:
        return "horizontal_line"

    # Вертикальная линия
    if aspect < 0.1 and w < 10:
        return "vertical_line"

    # Текст (горизонтальный)
    if aspect > 2 and h < 80:
        return "text_line"

    # Текстовый блок
    if h < 150 and w < 400:
        return "text_block"

    # Большой элемент
    if region['area'] > 50000:
        return "large_element"

    return "unknown"

def create_visual_diff(our, labelary, regions, output_path):
    """Создать визуальное изображение с отмеченными различиями."""
    # Создать RGB изображение
    diff_img = cv2.cvtColor(our, cv2.COLOR_GRAY2BGR)

    for i, region in enumerate(regions):
        bbox = region.get('bbox', region)  # Поддержка обоих форматов
        x, y, w, h = bbox['x'], bbox['y'], bbox['width'], bbox['height']
        stats = region.get('stats', {})
        diff_pct = stats.get('diff_percentage', 0)

        # Цвет в зависимости от различий
        if diff_pct > 50:
            color = (0, 0, 255)  # Красный - большие различия
        elif diff_pct > 20:
            color = (0, 165, 255)  # Оранжевый - средние различия
        elif diff_pct > 5:
            color = (0, 255, 255)  # Жёлтый - малые различия
        else:
            color = (0, 255, 0)  # Зелёный - почти нет различий

        # Нарисовать прямоугольник
        cv2.rectangle(diff_img, (x, y), (x+w, y+h), color, 2)

        # Добавить номер региона
        cv2.putText(diff_img, f"#{i+1}", (x, y-5),
                    cv2.FONT_HERSHEY_SIMPLEX, 0.5, color, 1)

    cv2.imwrite(str(output_path), diff_img)
    print(f"✅ Визуализация сохранена: {output_path}")

def analyze_label_differences(our_path, labelary_path, output_dir):
    """Главная функция анализа."""
    print("🔍 Загрузка изображений...")
    our, labelary = load_images(our_path, labelary_path)

    print(f"📐 Размер: {our.shape[1]}x{our.shape[0]} пикселей")

    print("\n🔍 Поиск текстовых регионов...")
    our_regions = find_text_regions(our, min_area=100)
    labelary_regions = find_text_regions(labelary, min_area=100)

    print(f"✅ Найдено регионов: наш={len(our_regions)}, Labelary={len(labelary_regions)}")

    print("\n📊 Анализ различий в регионах...")
    results = []

    for i, region in enumerate(our_regions):
        category = categorize_region(region, our, labelary)
        stats = calculate_region_diff(our, labelary, region)

        result = {
            'id': i + 1,
            'category': category,
            'bbox': region,
            'stats': stats
        }
        results.append(result)

        # Вывод прогресса
        if stats['diff_percentage'] > 5:
            print(f"  Region #{i+1} ({category}): {stats['diff_percentage']:.1f}% различий")
            if abs(stats['offset']['dx']) > 1 or abs(stats['offset']['dy']) > 1:
                print(f"    → Рекомендуемое смещение: dx={stats['offset']['dx']}, dy={stats['offset']['dy']}")

    # Сортировать по проценту различий (убывание)
    results.sort(key=lambda r: r['stats']['diff_percentage'], reverse=True)

    # Создать отчёт
    output_dir = Path(output_dir)
    output_dir.mkdir(parents=True, exist_ok=True)

    report = {
        'summary': {
            'our_path': str(our_path),
            'labelary_path': str(labelary_path),
            'image_size': {'width': int(our.shape[1]), 'height': int(our.shape[0])},
            'total_regions': len(results),
            'regions_with_differences': sum(1 for r in results if r['stats']['diff_percentage'] > 5)
        },
        'regions': results
    }

    # Сохранить JSON отчёт
    report_path = output_dir / 'diff_analysis.json'
    with open(report_path, 'w', encoding='utf-8') as f:
        json.dump(report, f, indent=2, ensure_ascii=False)
    print(f"\n✅ JSON отчёт сохранён: {report_path}")

    # Создать визуализацию
    visual_path = output_dir / 'diff_visual.png'
    create_visual_diff(our, labelary, results, visual_path)

    # Создать текстовый отчёт
    report_txt_path = output_dir / 'diff_analysis.txt'
    with open(report_txt_path, 'w', encoding='utf-8') as f:
        f.write("=" * 80 + "\n")
        f.write("ДЕТАЛЬНЫЙ АНАЛИЗ РАЗЛИЧИЙ test.png vs test_labelary.png\n")
        f.write("=" * 80 + "\n\n")

        f.write(f"Размер изображения: {our.shape[1]}x{our.shape[0]} пикселей\n")
        f.write(f"Всего регионов: {len(results)}\n")
        f.write(f"Регионов с различиями >5%: {sum(1 for r in results if r['stats']['diff_percentage'] > 5)}\n\n")

        f.write("=" * 80 + "\n")
        f.write("ТОП-20 РЕГИОНОВ С НАИБОЛЬШИМИ РАЗЛИЧИЯМИ\n")
        f.write("=" * 80 + "\n\n")

        for i, result in enumerate(results[:20]):
            bbox = result['bbox']
            stats = result['stats']

            f.write(f"Region #{result['id']} - {result['category'].upper()}\n")
            f.write(f"  Координаты: x={bbox['x']}, y={bbox['y']}, w={bbox['width']}, h={bbox['height']}\n")
            f.write(f"  Различий: {stats['diff_percentage']:.2f}% ({stats['diff_pixels']}/{stats['total_pixels']} пикселей)\n")
            f.write(f"  RMSE: {stats['rmse']:.2f}\n")

            if abs(stats['offset']['dx']) > 1 or abs(stats['offset']['dy']) > 1:
                f.write(f"  ⚠️  РЕКОМЕНДАЦИЯ: Сдвинуть на dx={stats['offset']['dx']}, dy={stats['offset']['dy']}\n")
                f.write(f"      Улучшение: {stats['offset']['improvement']:.1f}%\n")

            f.write("\n")

        f.write("=" * 80 + "\n")
        f.write("РЕКОМЕНДАЦИИ ПО ИСПРАВЛЕНИЮ\n")
        f.write("=" * 80 + "\n\n")

        # Группировать рекомендации по категориям
        recommendations = defaultdict(list)
        for result in results:
            if result['stats']['diff_percentage'] > 5:
                category = result['category']
                recommendations[category].append(result)

        for category, items in sorted(recommendations.items()):
            f.write(f"\n{category.upper()} ({len(items)} регионов):\n")
            for item in items[:5]:  # Топ-5 в категории
                bbox = item['bbox']
                stats = item['stats']
                f.write(f"  • Region #{item['id']}: y={bbox['y']} ")
                if abs(stats['offset']['dx']) > 1 or abs(stats['offset']['dy']) > 1:
                    f.write(f"→ сдвиг ({stats['offset']['dx']}, {stats['offset']['dy']})\n")
                else:
                    f.write(f"→ {stats['diff_percentage']:.1f}% различий\n")

    print(f"✅ Текстовый отчёт сохранён: {report_txt_path}")

    return report

if __name__ == '__main__':
    import sys

    if len(sys.argv) < 3:
        print("Использование: python analyze_label_diff.py <our.png> <labelary.png> [output_dir]")
        sys.exit(1)

    our_path = Path(sys.argv[1])
    labelary_path = Path(sys.argv[2])
    output_dir = Path(sys.argv[3]) if len(sys.argv) > 3 else Path('comparison/analysis')

    print("🚀 Запуск детального анализа различий...")
    print(f"   Наш рендер: {our_path}")
    print(f"   Labelary: {labelary_path}")
    print(f"   Выходная папка: {output_dir}")
    print()

    report = analyze_label_differences(our_path, labelary_path, output_dir)

    print("\n" + "=" * 80)
    print("✅ АНАЛИЗ ЗАВЕРШЁН")
    print("=" * 80)
    print(f"Всего регионов: {report['summary']['total_regions']}")
    print(f"С различиями >5%: {report['summary']['regions_with_differences']}")
    print(f"\nФайлы:")
    print(f"  • JSON: {output_dir}/diff_analysis.json")
    print(f"  • Текст: {output_dir}/diff_analysis.txt")
    print(f"  • Визуализация: {output_dir}/diff_visual.png")
