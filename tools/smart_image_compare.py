#!/usr/bin/env python3
"""
Интеллектуальное сравнение изображений с подробным анализом отличий.

Использует OpenCV для продвинутого анализа:
- Структурное сходство (SSIM)
- Попиксельные различия
- Выделение контуров и объектов
- Определение областей с максимальными отличиями
- Визуализация различий с аннотациями
"""

import sys
from pathlib import Path
import numpy as np
from PIL import Image
import json

try:
    import cv2
    from skimage.metrics import structural_similarity as ssim
except ImportError:
    print("❌ Требуется установка зависимостей:")
    print("   pip install opencv-python scikit-image pillow")
    sys.exit(1)


def load_image(path):
    """Загрузка изображения в формате OpenCV (BGR)"""
    img = cv2.imread(str(path))
    if img is None:
        raise ValueError(f"Не удалось загрузить изображение: {path}")
    return img


def compute_ssim(img1, img2):
    """
    Вычисление структурного сходства (SSIM).

    SSIM учитывает:
    - Яркость
    - Контраст
    - Структуру

    Возвращает значение от -1 до 1 (1 = идентичны)
    """
    gray1 = cv2.cvtColor(img1, cv2.COLOR_BGR2GRAY)
    gray2 = cv2.cvtColor(img2, cv2.COLOR_BGR2GRAY)

    score, diff = ssim(gray1, gray2, full=True)
    diff = (diff * 255).astype("uint8")

    return score, diff


def find_differences(img1, img2, threshold=30):
    """
    Поиск областей с различиями.

    Args:
        img1, img2: Исходные изображения
        threshold: Порог чувствительности (0-255)

    Returns:
        diff_map: Карта различий
        regions: Список регионов с отличиями
    """
    # Перевод в grayscale
    gray1 = cv2.cvtColor(img1, cv2.COLOR_BGR2GRAY)
    gray2 = cv2.cvtColor(img2, cv2.COLOR_BGR2GRAY)

    # Абсолютная разница
    diff = cv2.absdiff(gray1, gray2)

    # Бинаризация
    _, thresh = cv2.threshold(diff, threshold, 255, cv2.THRESH_BINARY)

    # Поиск контуров различий
    contours, _ = cv2.findContours(thresh, cv2.RETR_EXTERNAL, cv2.CHAIN_APPROX_SIMPLE)

    regions = []
    for cnt in contours:
        x, y, w, h = cv2.boundingRect(cnt)
        area = w * h
        if area > 10:  # Игнорируем очень маленькие области
            regions.append({
                'x': int(x),
                'y': int(y),
                'width': int(w),
                'height': int(h),
                'area': int(area)
            })

    # Сортировка по площади (самые большие - первые)
    regions.sort(key=lambda r: r['area'], reverse=True)

    return diff, regions


def analyze_barcode_region(img1, img2, region):
    """
    Детальный анализ региона штрихкода.

    Определяет:
    - Ширину полос
    - Высоту
    - Плотность чёрных пикселей
    """
    x, y, w, h = region['x'], region['y'], region['width'], region['height']

    roi1 = img1[y:y+h, x:x+w]
    roi2 = img2[y:y+h, x:x+w]

    gray1 = cv2.cvtColor(roi1, cv2.COLOR_BGR2GRAY) if len(roi1.shape) == 3 else roi1
    gray2 = cv2.cvtColor(roi2, cv2.COLOR_BGR2GRAY) if len(roi2.shape) == 3 else roi2

    # Анализ плотности чёрных пикселей
    black_density1 = np.sum(gray1 < 128) / gray1.size
    black_density2 = np.sum(gray2 < 128) / gray2.size

    # Анализ вертикальных полос (для штрихкодов)
    vertical_profile1 = np.mean(gray1, axis=0)
    vertical_profile2 = np.mean(gray2, axis=0)

    # Подсчёт переходов black-white (количество полос)
    bars1 = np.sum(np.diff((vertical_profile1 < 128).astype(int)) != 0)
    bars2 = np.sum(np.diff((vertical_profile2 < 128).astype(int)) != 0)

    return {
        'black_density_img1': float(black_density1),
        'black_density_img2': float(black_density2),
        'bars_img1': int(bars1),
        'bars_img2': int(bars2),
        'height_img1': roi1.shape[0],
        'height_img2': roi2.shape[0],
        'width_img1': roi1.shape[1],
        'width_img2': roi2.shape[1],
    }


def create_visual_diff(img1, img2, regions, output_path):
    """
    Создание визуализации различий с аннотациями.

    - Красные рамки вокруг различий
    - Подписи с размерами
    - Нумерация областей
    """
    # Создание копии для рисования
    result = img1.copy()

    for i, region in enumerate(regions[:10], 1):  # Топ 10 регионов
        x, y, w, h = region['x'], region['y'], region['width'], region['height']

        # Красная рамка
        cv2.rectangle(result, (x, y), (x + w, y + h), (0, 0, 255), 2)

        # Подпись с номером и размером
        label = f"#{i}: {w}x{h}px"
        cv2.putText(result, label, (x, y - 5),
                    cv2.FONT_HERSHEY_SIMPLEX, 0.5, (0, 0, 255), 1)

    cv2.imwrite(str(output_path), result)
    return result


def main():
    if len(sys.argv) != 3:
        print("Usage: python smart_image_compare.py <image1> <image2>")
        print()
        print("Пример:")
        print("  python tools/smart_image_compare.py \\")
        print("    comparison/ours/barcode128_mode_a.png \\")
        print("    comparison/labelary/barcode128_mode_a.png")
        sys.exit(1)

    img1_path = Path(sys.argv[1])
    img2_path = Path(sys.argv[2])

    print(f"📊 Интеллектуальное сравнение изображений")
    print(f"   Image 1: {img1_path}")
    print(f"   Image 2: {img2_path}")
    print()

    # Загрузка изображений
    img1 = load_image(img1_path)
    img2 = load_image(img2_path)

    # Проверка размеров
    h1, w1 = img1.shape[:2]
    h2, w2 = img2.shape[:2]

    print(f"📐 Размеры:")
    print(f"   Image 1: {w1} × {h1} px")
    print(f"   Image 2: {w2} × {h2} px")

    if (h1, w1) != (h2, w2):
        print(f"   ⚠️  Размеры различаются: Δw={w2-w1}, Δh={h2-h1}")

        # Изменение размера для сравнения
        if h1 * w1 < h2 * w2:
            img1 = cv2.resize(img1, (w2, h2))
            print(f"   ℹ️  Image 1 масштабирован до {w2}×{h2}")
        else:
            img2 = cv2.resize(img2, (w1, h1))
            print(f"   ℹ️  Image 2 масштабирован до {w1}×{h1}")

    print()

    # SSIM анализ
    print("🔬 Структурное сходство (SSIM):")
    ssim_score, ssim_diff = compute_ssim(img1, img2)
    print(f"   SSIM: {ssim_score:.4f} (1.0 = идентичны)")
    print(f"   Сходство: {ssim_score * 100:.2f}%")
    print()

    # Поиск различий
    print("🔍 Анализ различий:")
    diff_map, regions = find_differences(img1, img2, threshold=30)

    total_diff_pixels = np.sum(diff_map > 0)
    total_pixels = diff_map.size
    diff_percentage = (total_diff_pixels / total_pixels) * 100

    print(f"   Различающихся пикселей: {total_diff_pixels:,} / {total_pixels:,}")
    print(f"   Процент различий: {diff_percentage:.2f}%")
    print(f"   Найдено регионов: {len(regions)}")
    print()

    # Детальный анализ топ регионов
    if regions:
        print("📍 Топ-5 областей с отличиями:")
        for i, region in enumerate(regions[:5], 1):
            print(f"\n   Регион #{i}:")
            print(f"     Позиция: ({region['x']}, {region['y']})")
            print(f"     Размер: {region['width']} × {region['height']} px")
            print(f"     Площадь: {region['area']:,} px²")

            # Детальный анализ штрихкода
            barcode_info = analyze_barcode_region(img1, img2, region)
            print(f"     Плотность чёрного:")
            print(f"       Image 1: {barcode_info['black_density_img1']:.2%}")
            print(f"       Image 2: {barcode_info['black_density_img2']:.2%}")
            print(f"     Количество полос:")
            print(f"       Image 1: {barcode_info['bars_img1']}")
            print(f"       Image 2: {barcode_info['bars_img2']}")

    # Создание визуализации
    output_dir = Path("comparison/analysis")
    output_dir.mkdir(parents=True, exist_ok=True)

    name = img1_path.stem

    # SSIM разница
    ssim_path = output_dir / f"{name}_ssim_diff.png"
    cv2.imwrite(str(ssim_path), ssim_diff)

    # Карта различий
    diff_path = output_dir / f"{name}_diff_map.png"
    cv2.imwrite(str(diff_path), diff_map)

    # Аннотированное изображение
    annotated_path = output_dir / f"{name}_annotated.png"
    create_visual_diff(img1, img2, regions, annotated_path)

    # JSON отчёт
    report = {
        'ssim_score': float(ssim_score),
        'similarity_percentage': float(ssim_score * 100),
        'diff_pixels': int(total_diff_pixels),
        'total_pixels': int(total_pixels),
        'diff_percentage': float(diff_percentage),
        'num_regions': len(regions),
        'top_regions': regions[:5]
    }

    json_path = output_dir / f"{name}_report.json"
    with open(json_path, 'w') as f:
        json.dump(report, f, indent=2)

    print(f"\n💾 Результаты сохранены:")
    print(f"   SSIM diff: {ssim_path}")
    print(f"   Diff map: {diff_path}")
    print(f"   Annotated: {annotated_path}")
    print(f"   JSON report: {json_path}")

    print(f"\n✅ Анализ завершён!")


if __name__ == '__main__':
    main()
