#!/usr/bin/env python3
"""
AI-powered image comparison for ZPL labels with advanced techniques:
- Multi-scale SSIM (Structural Similarity Index)
- Perceptual hashing
- Barcode region detection and separate analysis
- Edge artifact removal
- Intelligent difference visualization
"""

import sys
import json
from pathlib import Path
from typing import Tuple, Dict, List, Optional
import numpy as np
from PIL import Image, ImageDraw, ImageFont
import cv2
from skimage.metrics import structural_similarity as ssim
from skimage.transform import pyramid_gaussian
import imagehash


class AIImageComparator:
    """Advanced image comparison using multiple AI/ML techniques"""

    def __init__(self, tolerance: int = 5):
        self.tolerance = tolerance
        self.debug = False

    def preprocess_image(self, img_path: str) -> Tuple[np.ndarray, np.ndarray]:
        """
        Preprocess image for comparison:
        - Convert to grayscale
        - Remove noise
        - Binarize
        - Remove border artifacts
        """
        img = Image.open(img_path).convert('L')
        img_array = np.array(img)

        # Remove noise with median filter
        denoised = cv2.medianBlur(img_array, 3)

        # Binarize (labels are black & white)
        _, binary = cv2.threshold(denoised, 127, 255, cv2.THRESH_BINARY)

        # Remove border artifacts (1-pixel margin)
        clean = self._remove_border_noise(binary)

        return img_array, clean

    def _remove_border_noise(self, img: np.ndarray, margin: int = 1) -> np.ndarray:
        """Remove artifacts at image borders"""
        result = img.copy()
        h, w = img.shape

        # Clear borders
        result[:margin, :] = 255  # top
        result[-margin:, :] = 255  # bottom
        result[:, :margin] = 255  # left
        result[:, -margin:] = 255  # right

        return result

    def detect_barcode_regions(self, img: np.ndarray) -> List[Tuple[int, int, int, int]]:
        """
        Detect barcode regions using morphological operations.
        Returns list of (x, y, width, height) tuples.
        """
        # Create horizontal kernel to detect barcode patterns
        kernel = cv2.getStructuringElement(cv2.MORPH_RECT, (21, 7))

        # Morphological gradient to find edges
        gradient = cv2.morphologyEx(img, cv2.MORPH_GRADIENT, kernel)

        # Threshold and dilate
        _, thresh = cv2.threshold(gradient, 0, 255, cv2.THRESH_BINARY | cv2.THRESH_OTSU)
        kernel = cv2.getStructuringElement(cv2.MORPH_RECT, (21, 7))
        closed = cv2.morphologyEx(thresh, cv2.MORPH_CLOSE, kernel)

        # Erode to separate connected components
        eroded = cv2.erode(closed, None, iterations=4)
        dilated = cv2.dilate(eroded, None, iterations=4)

        # Find contours
        contours, _ = cv2.findContours(dilated, cv2.RETR_EXTERNAL, cv2.CHAIN_APPROX_SIMPLE)

        regions = []
        for contour in contours:
            x, y, w, h = cv2.boundingRect(contour)
            # Filter by aspect ratio and size (barcodes are wide and short)
            aspect_ratio = w / float(h) if h > 0 else 0
            if aspect_ratio > 2 and w > 50 and h > 20:
                regions.append((x, y, w, h))

        return regions

    def compute_perceptual_hash(self, img_path: str) -> str:
        """Compute perceptual hash for quick similarity check"""
        img = Image.open(img_path)
        return str(imagehash.phash(img))

    def compute_multiscale_ssim(self, img1: np.ndarray, img2: np.ndarray) -> Dict[str, float]:
        """
        Compute SSIM at multiple scales using Gaussian pyramid.
        This captures both fine details and overall structure.
        """
        # Ensure same size
        if img1.shape != img2.shape:
            h = min(img1.shape[0], img2.shape[0])
            w = min(img1.shape[1], img2.shape[1])
            img1 = img1[:h, :w]
            img2 = img2[:h, :w]

        # Compute SSIM at original scale
        ssim_full, ssim_map = ssim(img1, img2, full=True, data_range=255)

        # Compute at multiple scales
        scales = []
        pyramid1 = list(pyramid_gaussian(img1, max_layer=2, downscale=2))
        pyramid2 = list(pyramid_gaussian(img2, max_layer=2, downscale=2))

        for level, (p1, p2) in enumerate(zip(pyramid1, pyramid2)):
            if p1.shape[0] < 7 or p1.shape[1] < 7:
                break

            # Convert back to uint8 range
            p1_uint8 = (p1 * 255).astype(np.uint8)
            p2_uint8 = (p2 * 255).astype(np.uint8)

            scale_ssim = ssim(p1_uint8, p2_uint8, data_range=255)
            scales.append(scale_ssim)

        return {
            'full_resolution': float(ssim_full),
            'scale_0': float(scales[0]) if len(scales) > 0 else float(ssim_full),
            'scale_1': float(scales[1]) if len(scales) > 1 else float(ssim_full),
            'scale_2': float(scales[2]) if len(scales) > 2 else float(ssim_full),
            'average': float(np.mean([ssim_full] + scales)),
            'ssim_map': ssim_map
        }

    def compute_regional_similarity(self, img1: np.ndarray, img2: np.ndarray,
                                   region: Tuple[int, int, int, int]) -> float:
        """Compute similarity for a specific region"""
        x, y, w, h = region
        roi1 = img1[y:y+h, x:x+w]
        roi2 = img2[y:y+h, x:x+w]

        if roi1.shape != roi2.shape:
            return 0.0

        if roi1.size == 0 or roi2.size == 0:
            return 0.0

        return ssim(roi1, roi2, data_range=255)

    def create_smart_diff_image(self, img1: np.ndarray, img2: np.ndarray,
                               ssim_map: np.ndarray, output_path: str):
        """
        Create intelligent difference visualization:
        - Highlights actual differences
        - Color-codes by severity
        - Ignores noise/minor variations
        """
        # Convert to RGB
        img1_rgb = cv2.cvtColor(img1, cv2.COLOR_GRAY2RGB)
        img2_rgb = cv2.cvtColor(img2, cv2.COLOR_GRAY2RGB)

        # Ensure same size
        if img1_rgb.shape != img2_rgb.shape:
            h = min(img1_rgb.shape[0], img2_rgb.shape[0])
            w = min(img1_rgb.shape[1], img2_rgb.shape[1])
            img1_rgb = img1_rgb[:h, :w]
            img2_rgb = img2_rgb[:h, :w]

        # Resize SSIM map to match image size
        ssim_resized = cv2.resize(ssim_map, (img1_rgb.shape[1], img1_rgb.shape[0]))

        # Create difference map (inverse of SSIM)
        diff_map = 1 - ssim_resized

        # Threshold to find significant differences
        significant_diff = diff_map > 0.2

        # Create overlay
        overlay = img1_rgb.copy()

        # Color-code differences:
        # Minor differences (0.2-0.5): Yellow
        # Major differences (>0.5): Red
        minor_diff = (diff_map > 0.2) & (diff_map <= 0.5)
        major_diff = diff_map > 0.5

        overlay[minor_diff] = [255, 255, 0]  # Yellow
        overlay[major_diff] = [255, 0, 0]    # Red

        # Blend with original
        alpha = 0.4
        result = cv2.addWeighted(img1_rgb, 1-alpha, overlay, alpha, 0)

        # Save
        Image.fromarray(result).save(output_path)

    def compare(self, img1_path: str, img2_path: str,
                output_dir: Optional[str] = None) -> Dict:
        """
        Comprehensive comparison using multiple techniques.
        Returns detailed metrics and visualizations.
        """
        # Preprocess images
        img1_raw, img1_clean = self.preprocess_image(img1_path)
        img2_raw, img2_clean = self.preprocess_image(img2_path)

        # 1. Perceptual hash (quick check)
        hash1 = self.compute_perceptual_hash(img1_path)
        hash2 = self.compute_perceptual_hash(img2_path)
        hash_distance = imagehash.hex_to_hash(hash1) - imagehash.hex_to_hash(hash2)
        hash_similarity = 1.0 - (hash_distance / 64.0)  # phash is 64 bits

        # 2. Multi-scale SSIM
        ssim_results = self.compute_multiscale_ssim(img1_clean, img2_clean)

        # 3. Pixel-level comparison
        if img1_clean.shape == img2_clean.shape:
            diff = cv2.absdiff(img1_clean, img2_clean)
            total_pixels = img1_clean.size
            different_pixels = np.count_nonzero(diff > self.tolerance)
            pixel_similarity = 1.0 - (different_pixels / total_pixels)
        else:
            pixel_similarity = 0.0

        # 4. Barcode region analysis
        barcodes1 = self.detect_barcode_regions(255 - img1_clean)  # Invert for detection
        barcodes2 = self.detect_barcode_regions(255 - img2_clean)

        barcode_scores = []
        if len(barcodes1) == len(barcodes2):
            for bc1, bc2 in zip(barcodes1, barcodes2):
                score = self.compute_regional_similarity(img1_clean, img2_clean, bc1)
                barcode_scores.append(score)

        barcode_similarity = np.mean(barcode_scores) if barcode_scores else 0.0

        # 5. Compute overall score (weighted average)
        weights = {
            'ssim': 0.4,
            'pixel': 0.3,
            'hash': 0.2,
            'barcode': 0.1 if barcode_scores else 0.0
        }

        # Normalize weights
        total_weight = sum(weights.values())
        weights = {k: v/total_weight for k, v in weights.items()}

        overall_score = (
            weights['ssim'] * ssim_results['average'] +
            weights['pixel'] * pixel_similarity +
            weights['hash'] * hash_similarity +
            weights['barcode'] * barcode_similarity
        )

        # Create visualizations
        if output_dir:
            output_path = Path(output_dir)
            output_path.mkdir(parents=True, exist_ok=True)

            # Smart diff image
            diff_path = output_path / f"{Path(img1_path).stem}_ai_diff.png"
            self.create_smart_diff_image(
                img1_raw, img2_raw,
                ssim_results['ssim_map'],
                str(diff_path)
            )

        return {
            'overall_similarity': float(overall_score),
            'metrics': {
                'perceptual_hash': {
                    'similarity': float(hash_similarity),
                    'distance': int(hash_distance)
                },
                'ssim': ssim_results,
                'pixel_level': {
                    'similarity': float(pixel_similarity),
                    'different_pixels': int(different_pixels) if img1_clean.shape == img2_clean.shape else 0,
                    'total_pixels': int(total_pixels) if img1_clean.shape == img2_clean.shape else 0
                },
                'barcode_regions': {
                    'detected_ours': len(barcodes1),
                    'detected_labelary': len(barcodes2),
                    'similarity': float(barcode_similarity),
                    'scores': [float(s) for s in barcode_scores]
                }
            },
            'weights': weights
        }


def main():
    """CLI interface for AI image comparison"""
    if len(sys.argv) < 3:
        print("Usage: ai_image_compare.py <image1> <image2> [output_dir]")
        sys.exit(1)

    img1_path = sys.argv[1]
    img2_path = sys.argv[2]
    output_dir = sys.argv[3] if len(sys.argv) > 3 else None

    comparator = AIImageComparator(tolerance=5)
    results = comparator.compare(img1_path, img2_path, output_dir)

    # Pretty print results
    print(f"\n{'='*60}")
    print("AI-Powered Image Comparison Results")
    print(f"{'='*60}\n")

    print(f"Overall Similarity: {results['overall_similarity']*100:.2f}%\n")

    print("Detailed Metrics:")
    print(f"  Perceptual Hash: {results['metrics']['perceptual_hash']['similarity']*100:.2f}%")
    print(f"  SSIM (multi-scale): {results['metrics']['ssim']['average']*100:.2f}%")
    print(f"    - Full resolution: {results['metrics']['ssim']['full_resolution']*100:.2f}%")
    print(f"    - Scale 0: {results['metrics']['ssim']['scale_0']*100:.2f}%")
    print(f"    - Scale 1: {results['metrics']['ssim']['scale_1']*100:.2f}%")
    print(f"  Pixel-level: {results['metrics']['pixel_level']['similarity']*100:.2f}%")

    if results['metrics']['barcode_regions']['detected_ours'] > 0:
        print(f"  Barcode regions: {results['metrics']['barcode_regions']['similarity']*100:.2f}%")
        print(f"    - Detected: {results['metrics']['barcode_regions']['detected_ours']} regions")

    print(f"\n{'='*60}\n")

    # Save JSON report
    if output_dir:
        report_path = Path(output_dir) / f"{Path(img1_path).stem}_ai_report.json"
        with open(report_path, 'w') as f:
            json.dump(results, f, indent=2)
        print(f"Detailed report saved to: {report_path}")
        print(f"Diff visualization saved to: {Path(output_dir) / f'{Path(img1_path).stem}_ai_diff.png'}")


if __name__ == '__main__':
    main()
