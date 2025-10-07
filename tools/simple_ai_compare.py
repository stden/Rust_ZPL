#!/usr/bin/env python3
"""
Simplified AI comparison using only PIL and numpy (no heavy dependencies).
Fast perceptual comparison for ZPL labels.
"""

import sys
import json
from pathlib import Path
from typing import Tuple, Dict
import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageChops


class SimpleAIComparator:
    """Lightweight AI comparison using PIL and numpy only"""

    def __init__(self, tolerance: int = 5):
        self.tolerance = tolerance

    def compute_perceptual_hash(self, img: Image.Image, hash_size: int = 8) -> str:
        """
        Compute perceptual hash (pHash) using DCT.
        Returns hex string representation.
        """
        # Resize to hash_size+1 to allow for DCT
        img = img.convert('L').resize((hash_size + 1, hash_size), Image.Resampling.LANCZOS)
        pixels = np.array(img, dtype=np.float32)

        # Compute DCT (using simple numpy operations instead of scipy)
        dct = self._simple_dct(pixels)

        # Extract top-left 8x8 (excluding first term)
        dct_low = dct[1:hash_size+1, 1:hash_size+1]

        # Compute median
        median = np.median(dct_low)

        # Generate hash
        diff = dct_low > median
        hash_int = 0
        for i in range(hash_size):
            for j in range(hash_size):
                if i < diff.shape[0] and j < diff.shape[1]:
                    if diff[i, j]:
                        hash_int |= (1 << (i * hash_size + j))

        return f"{hash_int:016x}"

    def _simple_dct(self, data: np.ndarray) -> np.ndarray:
        """Simplified DCT implementation using numpy"""
        M, N = data.shape
        dct_result = np.zeros((M, N), dtype=np.float32)

        for u in range(M):
            for v in range(N):
                sum_val = 0.0
                for i in range(M):
                    for j in range(N):
                        sum_val += data[i, j] * \
                                   np.cos(np.pi * u * (2*i + 1) / (2*M)) * \
                                   np.cos(np.pi * v * (2*j + 1) / (2*N))

                cu = 1/np.sqrt(2) if u == 0 else 1
                cv = 1/np.sqrt(2) if v == 0 else 1
                dct_result[u, v] = (2/np.sqrt(M*N)) * cu * cv * sum_val

        return dct_result

    def compute_ssim_simple(self, img1: np.ndarray, img2: np.ndarray,
                           window_size: int = 11) -> float:
        """
        Simplified SSIM computation without skimage.
        Based on the SSIM formula with sliding window.
        """
        if img1.shape != img2.shape:
            return 0.0

        C1 = (0.01 * 255) ** 2
        C2 = (0.03 * 255) ** 2

        img1 = img1.astype(np.float64)
        img2 = img2.astype(np.float64)

        # Compute means
        mu1 = self._uniform_filter(img1, window_size)
        mu2 = self._uniform_filter(img2, window_size)

        mu1_sq = mu1 ** 2
        mu2_sq = mu2 ** 2
        mu1_mu2 = mu1 * mu2

        # Compute variances and covariance
        sigma1_sq = self._uniform_filter(img1 ** 2, window_size) - mu1_sq
        sigma2_sq = self._uniform_filter(img2 ** 2, window_size) - mu2_sq
        sigma12 = self._uniform_filter(img1 * img2, window_size) - mu1_mu2

        # SSIM formula
        ssim_map = ((2 * mu1_mu2 + C1) * (2 * sigma12 + C2)) / \
                   ((mu1_sq + mu2_sq + C1) * (sigma1_sq + sigma2_sq + C2))

        return float(np.mean(ssim_map))

    def _uniform_filter(self, data: np.ndarray, size: int) -> np.ndarray:
        """Simple uniform filter (moving average)"""
        from scipy.ndimage import uniform_filter
        return uniform_filter(data, size=size)

    def preprocess_image(self, img_path: str) -> Tuple[np.ndarray, Image.Image]:
        """Preprocess image: denoise, binarize"""
        img = Image.open(img_path).convert('L')

        # Denoise with median filter
        img_filtered = img.filter(ImageFilter.MedianFilter(size=3))

        # Binarize
        threshold = 127
        img_binary = img_filtered.point(lambda x: 255 if x > threshold else 0)

        return np.array(img_binary), img_binary

    def detect_barcode_regions_simple(self, img: Image.Image) -> list:
        """
        Simple barcode detection using horizontal projection.
        Barcodes have strong horizontal patterns.
        """
        arr = np.array(img)

        # Horizontal projection (sum along rows)
        h_proj = np.sum(arr == 0, axis=1)  # Count black pixels per row

        # Find rows with significant black pixels (potential barcode rows)
        threshold = arr.shape[1] * 0.3  # 30% of width
        barcode_rows = h_proj > threshold

        # Find contiguous regions
        regions = []
        in_region = False
        start_row = 0

        for i, is_barcode in enumerate(barcode_rows):
            if is_barcode and not in_region:
                start_row = i
                in_region = True
            elif not is_barcode and in_region:
                # End of region
                height = i - start_row
                if height > 20:  # Minimum barcode height
                    regions.append((0, start_row, arr.shape[1], height))
                in_region = False

        return regions

    def create_diff_visualization(self, img1: Image.Image, img2: Image.Image,
                                 output_path: str):
        """Create visual diff with color-coded differences"""
        # Ensure same size and mode
        if img1.size != img2.size:
            # Resize to smallest common size
            w = min(img1.width, img2.width)
            h = min(img1.height, img2.height)
            img1 = img1.crop((0, 0, w, h))
            img2 = img2.crop((0, 0, w, h))

        # Ensure same mode
        if img1.mode != img2.mode:
            img1 = img1.convert('L')
            img2 = img2.convert('L')

        # Compute difference
        diff = ImageChops.difference(img1, img2)

        # Convert to RGB for coloring
        img1_rgb = img1.convert('RGB')
        diff_gray = diff.convert('L')

        # Create overlay
        overlay = Image.new('RGB', img1.size, (255, 255, 255))
        draw = ImageDraw.Draw(overlay, 'RGBA')

        # Color-code differences
        arr = np.array(diff_gray)
        for y in range(arr.shape[0]):
            for x in range(arr.shape[1]):
                diff_val = arr[y, x]
                if diff_val > 50:  # Significant difference
                    color = (255, 0, 0, 100) if diff_val > 150 else (255, 255, 0, 100)
                    draw.point((x, y), fill=color)

        # Blend
        result = Image.blend(img1_rgb, overlay, 0.4)
        result.save(output_path)

    def compare(self, img1_path: str, img2_path: str,
                output_dir: str = None) -> Dict:
        """
        Complete comparison pipeline.
        Returns similarity metrics and creates visualizations.
        """
        # Load and preprocess
        img1_arr, img1_clean = self.preprocess_image(img1_path)
        img2_arr, img2_clean = self.preprocess_image(img2_path)

        # 1. Perceptual hash
        hash1 = self.compute_perceptual_hash(img1_clean)
        hash2 = self.compute_perceptual_hash(img2_clean)

        # Hamming distance between hashes
        hash_distance = sum(c1 != c2 for c1, c2 in zip(hash1, hash2))
        hash_similarity = 1.0 - (hash_distance / (len(hash1) * 4))  # 4 bits per hex char

        # 2. SSIM (if scipy available, otherwise skip)
        try:
            ssim_score = self.compute_ssim_simple(img1_arr, img2_arr)
        except ImportError:
            ssim_score = 0.0

        # 3. Pixel-level comparison
        if img1_arr.shape == img2_arr.shape:
            diff = np.abs(img1_arr.astype(int) - img2_arr.astype(int))
            total_pixels = img1_arr.size
            different_pixels = np.count_nonzero(diff > self.tolerance)
            pixel_similarity = 1.0 - (different_pixels / total_pixels)
        else:
            pixel_similarity = 0.0
            different_pixels = 0
            total_pixels = 0

        # 4. Barcode detection
        barcodes1 = self.detect_barcode_regions_simple(img1_clean)
        barcodes2 = self.detect_barcode_regions_simple(img2_clean)

        # Compute overall score
        if ssim_score > 0:
            overall_score = (
                0.4 * ssim_score +
                0.3 * pixel_similarity +
                0.3 * hash_similarity
            )
        else:
            overall_score = (
                0.5 * pixel_similarity +
                0.5 * hash_similarity
            )

        # Create visualization
        if output_dir:
            output_path = Path(output_dir)
            output_path.mkdir(parents=True, exist_ok=True)

            diff_path = output_path / f"{Path(img1_path).stem}_simple_ai_diff.png"
            self.create_diff_visualization(
                Image.open(img1_path),
                Image.open(img2_path),
                str(diff_path)
            )

        return {
            'overall_similarity': float(overall_score),
            'metrics': {
                'perceptual_hash': {
                    'similarity': float(hash_similarity),
                    'distance': int(hash_distance),
                    'hash1': hash1,
                    'hash2': hash2
                },
                'ssim': {
                    'score': float(ssim_score) if ssim_score > 0 else None
                },
                'pixel_level': {
                    'similarity': float(pixel_similarity),
                    'different_pixels': int(different_pixels),
                    'total_pixels': int(total_pixels)
                },
                'barcode_regions': {
                    'detected_ours': len(barcodes1),
                    'detected_labelary': len(barcodes2),
                    'regions_ours': barcodes1,
                    'regions_labelary': barcodes2
                }
            }
        }


def main():
    """CLI interface"""
    if len(sys.argv) < 3:
        print("Usage: simple_ai_compare.py <image1> <image2> [output_dir]")
        sys.exit(1)

    img1_path = sys.argv[1]
    img2_path = sys.argv[2]
    output_dir = sys.argv[3] if len(sys.argv) > 3 else None

    comparator = SimpleAIComparator(tolerance=5)
    results = comparator.compare(img1_path, img2_path, output_dir)

    # Print results
    print(f"\n{'='*60}")
    print("AI Image Comparison Results (Simplified)")
    print(f"{'='*60}\n")

    print(f"Overall Similarity: {results['overall_similarity']*100:.2f}%\n")

    print("Detailed Metrics:")
    print(f"  Perceptual Hash: {results['metrics']['perceptual_hash']['similarity']*100:.2f}%")
    print(f"    Distance: {results['metrics']['perceptual_hash']['distance']}")

    if results['metrics']['ssim']['score'] is not None:
        print(f"  SSIM: {results['metrics']['ssim']['score']*100:.2f}%")

    print(f"  Pixel-level: {results['metrics']['pixel_level']['similarity']*100:.2f}%")
    print(f"    Different pixels: {results['metrics']['pixel_level']['different_pixels']:,}")

    print(f"  Barcode regions detected:")
    print(f"    Ours: {results['metrics']['barcode_regions']['detected_ours']}")
    print(f"    Labelary: {results['metrics']['barcode_regions']['detected_labelary']}")

    print(f"\n{'='*60}\n")

    # Save JSON report
    if output_dir:
        report_path = Path(output_dir) / f"{Path(img1_path).stem}_simple_ai_report.json"
        with open(report_path, 'w') as f:
            json.dump(results, f, indent=2)
        print(f"Report saved to: {report_path}")


if __name__ == '__main__':
    main()
