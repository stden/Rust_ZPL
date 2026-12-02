#!/usr/bin/env python3
"""
Анализирует pixel-by-pixel различия между нашими PNG и Labelary.
Выдаёт точные координаты и величины сдвигов.
"""

import sys
from pathlib import Path
from PIL import Image
import numpy as np
from collections import Counter

def find_offset_pattern(our_img, labelary_img, element_type="text"):
    """
    Ищет оптимальный сдвиг для максимального совпадения.
    Возвращает (dx, dy, match_percentage)
    """
    our_arr = np.array(our_img)
    lab_arr = np.array(labelary_img)

    if our_arr.shape != lab_arr.shape:
        return None, None, 0.0

    height, width = our_arr.shape[:2]
    best_match = 0.0
    best_dx, best_dy = 0, 0

    # Пробуем сдвиги от -10 до +10 пикселей
    for dy in range(-10, 11):
        for dx in range(-10, 11):
            if dy == 0 and dx == 0:
                continue

            # Сдвигаем наше изображение
            shifted = np.zeros_like(our_arr)

            src_y_start = max(0, -dy)
            src_y_end = min(height, height - dy)
            src_x_start = max(0, -dx)
            src_x_end = min(width, width - dx)

            dst_y_start = max(0, dy)
            dst_x_start = max(0, dx)

            shifted[dst_y_start:dst_y_start + (src_y_end - src_y_start),
                    dst_x_start:dst_x_start + (src_x_end - src_x_start)] = \
                our_arr[src_y_start:src_y_end, src_x_start:src_x_end]

            # Вычисляем совпадение
            diff = np.abs(shifted.astype(int) - lab_arr.astype(int))
            # Считаем пиксели с разницей меньше 10 как совпадающие
            matches = np.sum(np.all(diff[:, :, :3] < 10, axis=2))
            total = height * width
            match_pct = 100.0 * matches / total

            if match_pct > best_match:
                best_match = match_pct
                best_dx, best_dy = dx, dy

    return best_dx, best_dy, best_match


def analyze_barcode_differences(our_img, labelary_img):
    """
    Анализирует различия в штрихкодах:
    - Ширина модулей
    - Высота штрихкода
    - Позиционирование
    """
    our_arr = np.array(our_img.convert('L'))  # Grayscale
    lab_arr = np.array(labelary_img.convert('L'))

    # Находим границы штрихкода (области с чёрными пикселями)
    threshold = 128

    our_black = our_arr < threshold
    lab_black = lab_arr < threshold

    # Находим bounding boxes
    our_rows = np.any(our_black, axis=1)
    our_cols = np.any(our_black, axis=0)
    lab_rows = np.any(lab_black, axis=1)
    lab_cols = np.any(lab_black, axis=0)

    if not np.any(our_rows) or not np.any(lab_rows):
        return None

    our_y_min, our_y_max = np.where(our_rows)[0][[0, -1]]
    our_x_min, our_x_max = np.where(our_cols)[0][[0, -1]]
    lab_y_min, lab_y_max = np.where(lab_rows)[0][[0, -1]]
    lab_x_min, lab_x_max = np.where(lab_cols)[0][[0, -1]]

    our_height = our_y_max - our_y_min + 1
    our_width = our_x_max - our_x_min + 1
    lab_height = lab_y_max - lab_y_min + 1
    lab_width = lab_x_max - lab_x_min + 1

    return {
        'our_bbox': (our_x_min, our_y_min, our_width, our_height),
        'labelary_bbox': (lab_x_min, lab_y_min, lab_width, lab_height),
        'offset_x': lab_x_min - our_x_min,
        'offset_y': lab_y_min - our_y_min,
        'width_diff': lab_width - our_width,
        'height_diff': lab_height - our_height,
    }


def analyze_text_differences(our_img, labelary_img):
    """
    Анализирует различия в тексте:
    - Размер символов
    - Интервалы между символами
    - Позиционирование
    """
    our_arr = np.array(our_img.convert('L'))
    lab_arr = np.array(labelary_img.convert('L'))

    threshold = 128

    our_black = our_arr < threshold
    lab_black = lab_arr < threshold

    # Анализируем по строкам (горизонтальным полосам)
    our_row_sums = np.sum(our_black, axis=1)
    lab_row_sums = np.sum(lab_black, axis=1)

    # Находим строки с текстом
    our_text_rows = np.where(our_row_sums > 0)[0]
    lab_text_rows = np.where(lab_row_sums > 0)[0]

    if len(our_text_rows) == 0 or len(lab_text_rows) == 0:
        return None

    # Вертикальный сдвиг текста
    vertical_offset = lab_text_rows[0] - our_text_rows[0]

    # Средняя высота текстовых блоков
    our_text_height = len(our_text_rows)
    lab_text_height = len(lab_text_rows)

    return {
        'vertical_offset': vertical_offset,
        'our_text_height': our_text_height,
        'labelary_text_height': lab_text_height,
        'height_diff': lab_text_height - our_text_height,
    }


def analyze_file(zpl_name):
    """Анализирует конкретный ZPL файл"""
    our_path = Path(f"comparison/ours/{zpl_name}.png")
    labelary_path = Path(f"comparison/labelary/{zpl_name}.png")

    if not our_path.exists() or not labelary_path.exists():
        return None

    our_img = Image.open(our_path)
    labelary_img = Image.open(labelary_path)

    result = {
        'name': zpl_name,
        'dimensions': {
            'ours': our_img.size,
            'labelary': labelary_img.size,
        }
    }

    # Определяем тип элемента по имени файла
    if 'barcode' in zpl_name.lower() or 'code128' in zpl_name or 'code39' in zpl_name:
        barcode_analysis = analyze_barcode_differences(our_img, labelary_img)
        if barcode_analysis:
            result['barcode'] = barcode_analysis

    if 'text' in zpl_name.lower() or 'font' in zpl_name:
        text_analysis = analyze_text_differences(our_img, labelary_img)
        if text_analysis:
            result['text'] = text_analysis

    # Поиск оптимального сдвига
    dx, dy, match = find_offset_pattern(our_img, labelary_img)
    if dx is not None:
        result['optimal_shift'] = {
            'dx': dx,
            'dy': dy,
            'match_after_shift': match,
        }

    return result


def main():
    # Список файлов для анализа (приоритет - те, что близки к 95%, чтобы понять, что не хватает)
    priority_files = [
        'barcode128_mode_a',
        'barcode128_mode_d',
        'barcode128_mode_n',
        'barcode128_default_width',
        'gb_rounded',
        'text_fo_b',
        'text_ft_b',
        'barcode128_line',
        'barcode128_rotated',
        'asset_tag',
    ]

    print("🔍 Pixel-level Analysis of Differences")
    print("=" * 60)

    for filename in priority_files:
        result = analyze_file(filename)
        if not result:
            print(f"\n⚠️  {filename}: Files not found")
            continue

        print(f"\n📄 {filename}")
        print("-" * 60)

        if 'barcode' in result:
            bc = result['barcode']
            print(f"  Barcode Analysis:")
            print(f"    Labelary position: ({bc['labelary_bbox'][0]}, {bc['labelary_bbox'][1]})")
            print(f"    Our position:      ({bc['our_bbox'][0]}, {bc['our_bbox'][1]})")
            print(f"    ➜ OFFSET needed:   ({bc['offset_x']:+d}px, {bc['offset_y']:+d}px)")
            print(f"    Labelary size:     {bc['labelary_bbox'][2]} × {bc['labelary_bbox'][3]}px")
            print(f"    Our size:          {bc['our_bbox'][2]} × {bc['our_bbox'][3]}px")
            print(f"    ➜ SIZE diff:       ({bc['width_diff']:+d}px, {bc['height_diff']:+d}px)")

        if 'text' in result:
            txt = result['text']
            print(f"  Text Analysis:")
            print(f"    ➜ Vertical offset: {txt['vertical_offset']:+d}px")
            print(f"    Our height:        {txt['our_text_height']}px")
            print(f"    Labelary height:   {txt['labelary_text_height']}px")
            print(f"    ➜ Height diff:     {txt['height_diff']:+d}px")

        if 'optimal_shift' in result:
            shift = result['optimal_shift']
            if shift['dx'] != 0 or shift['dy'] != 0:
                print(f"  Optimal Shift Analysis:")
                print(f"    ➜ Best shift:      ({shift['dx']:+d}px, {shift['dy']:+d}px)")
                print(f"    Match after shift: {shift['match_after_shift']:.2f}%")

    print("\n" + "=" * 60)
    print("Analysis complete!")


if __name__ == '__main__':
    main()
