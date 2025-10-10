#!/usr/bin/env python3
"""
Простое но детальное сравнение изображений без тяжёлых зависимостей.
Использует только PIL/Pillow (уже установлена).
"""

import sys
from pathlib import Path
from PIL import Image
import json


def compare_images(path1, path2):
    """Сравнение двух изображений с детальным анализом"""

    img1 = Image.open(path1).convert('RGB')
    img2 = Image.open(path2).convert('RGB')

    w1, h1 = img1.size
    w2, h2 = img2.size

    print(f"📐 Размеры:")
    print(f"   Image 1: {w1} × {h1} px")
    print(f"   Image 2: {w2} × {h2} px")

    if (w1, h1) != (w2, h2):
        print(f"   ⚠️  Δ: ({w2-w1:+d}px, {h2-h1:+d}px)")

        # Resize для попиксельного сравнения
        max_w, max_h = max(w1, w2), max(h1, h2)
        if (w1, h1) != (max_w, max_h):
            img1 = img1.resize((max_w, max_h))
        if (w2, h2) != (max_w, max_h):
            img2 = img2.resize((max_w, max_h))

    print()

    # Попиксельное сравнение
    pixels1 = img1.load()
    pixels2 = img2.load()

    width, height = img1.size

    total_pixels = width * height
    diff_pixels = 0
    diff_sum = 0

    # Карта различий
    diff_img = Image.new('RGB', (width, height), (255, 255, 255))
    diff_pixels_map = diff_img.load()

    # Поиск регионов с различиями
    diff_regions = []

    for y in range(height):
        for x in range(width):
            p1 = pixels1[x, y]
            p2 = pixels2[x, y]

            # Вычисление разницы
            r_diff = abs(p1[0] - p2[0])
            g_diff = abs(p1[1] - p2[1])
            b_diff = abs(p1[2] - p2[2])

            pixel_diff = (r_diff + g_diff + b_diff) / 3

            if pixel_diff > 10:  # Порог чувствительности
                diff_pixels += 1
                diff_sum += pixel_diff

                # Красная точка на карте различий
                diff_pixels_map[x, y] = (255, 0, 0)

                # Запись координат для анализа регионов
                diff_regions.append((x, y, pixel_diff))

    # Вычисление метрик
    match_percentage = (1 - diff_pixels / total_pixels) * 100
    avg_diff = diff_sum / diff_pixels if diff_pixels > 0 else 0

    print(f"📊 Статистика:")
    print(f"   Совпадение: {match_percentage:.2f}%")
    print(f"   Различающихся пикселей: {diff_pixels:,} / {total_pixels:,}")
    print(f"   Средняя разница: {avg_diff:.2f} / 255")
    print()

    # Анализ распределения различий
    if diff_regions:
        # Найти границы области различий
        xs = [x for x, y, _ in diff_regions]
        ys = [y for x, y, _ in diff_regions]

        min_x, max_x = min(xs), max(xs)
        min_y, max_y = min(ys), max(ys)

        bbox_w = max_x - min_x + 1
        bbox_h = max_y - min_y + 1

        print(f"🔍 Область различий:")
        print(f"   Позиция: ({min_x}, {min_y})")
        print(f"   Размер: {bbox_w} × {bbox_h} px")
        print(f"   Покрытие: {(bbox_w * bbox_h / total_pixels) * 100:.1f}% изображения")
        print()

        # Анализ паттерна (вертикальные полосы штрихкода?)
        if bbox_h > bbox_w:
            print(f"   📏 Паттерн: вертикальный (похоже на штрихкод)")
        elif bbox_w > bbox_h * 2:
            print(f"   📏 Паттерн: горизонтальный")
        else:
            print(f"   📏 Паттерн: область / блок")
        print()

    # Сохранение карты различий
    output_dir = Path("comparison/analysis")
    output_dir.mkdir(parents=True, exist_ok=True)

    name = Path(path1).stem
    diff_path = output_dir / f"{name}_simple_diff.png"
    diff_img.save(diff_path)

    # JSON отчёт
    report = {
        'image1': str(path1),
        'image2': str(path2),
        'size1': [w1, h1],
        'size2': [w2, h2],
        'match_percentage': round(match_percentage, 2),
        'diff_pixels': diff_pixels,
        'total_pixels': total_pixels,
        'avg_diff': round(avg_diff, 2),
    }

    if diff_regions:
        report['diff_region'] = {
            'x': min_x,
            'y': min_y,
            'width': bbox_w,
            'height': bbox_h,
        }

    json_path = output_dir / f"{name}_simple_report.json"
    with open(json_path, 'w') as f:
        json.dump(report, f, indent=2)

    print(f"💾 Результаты:")
    print(f"   Diff map: {diff_path}")
    print(f"   JSON: {json_path}")

    return match_percentage


def main():
    if len(sys.argv) != 3:
        print("Usage: python simple_image_diff.py <image1> <image2>")
        print()
        print("Пример:")
        print("  python tools/simple_image_diff.py \\")
        print("    comparison/ours/barcode128_mode_a.png \\")
        print("    comparison/labelary/barcode128_mode_a.png")
        sys.exit(1)

    img1_path = Path(sys.argv[1])
    img2_path = Path(sys.argv[2])

    if not img1_path.exists():
        print(f"❌ Файл не найден: {img1_path}")
        sys.exit(1)

    if not img2_path.exists():
        print(f"❌ Файл не найден: {img2_path}")
        sys.exit(1)

    print(f"🔬 Сравнение изображений")
    print(f"   Image 1: {img1_path}")
    print(f"   Image 2: {img2_path}")
    print()

    match = compare_images(img1_path, img2_path)

    print()
    if match > 99:
        print(f"✅ Отлично! Совпадение {match:.2f}%")
    elif match > 95:
        print(f"👍 Хорошо! Совпадение {match:.2f}%")
    elif match > 90:
        print(f"⚠️  Приемлемо, но есть различия: {match:.2f}%")
    else:
        print(f"❌ Значительные различия: {match:.2f}%")


if __name__ == '__main__':
    main()
