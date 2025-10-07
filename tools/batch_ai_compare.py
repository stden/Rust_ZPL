#!/usr/bin/env python3
"""
Batch AI comparison for all ZPL test files.
Compares our renders with Labelary outputs using AI-powered analysis.
"""

import sys
import json
from pathlib import Path
from typing import Dict, List
import subprocess
import time

def run_ai_comparison(ours_path: str, labelary_path: str, output_dir: str) -> Dict:
    """Run AI comparison and return results"""
    cmd = [
        'python3',
        'tools/simple_ai_compare.py',
        ours_path,
        labelary_path,
        output_dir
    ]

    try:
        result = subprocess.run(cmd, capture_output=True, text=True, timeout=30)

        # Read the JSON report
        stem = Path(ours_path).stem
        report_path = Path(output_dir) / f"{stem}_simple_ai_report.json"

        if report_path.exists():
            with open(report_path, 'r') as f:
                return json.load(f)
        else:
            print(f"  ⚠️  No report generated for {stem}")
            return None

    except subprocess.TimeoutExpired:
        print(f"  ⏱️  Timeout for {ours_path}")
        return None
    except Exception as e:
        print(f"  ❌ Error: {e}")
        return None


def main():
    """Batch compare all ZPL files"""
    ours_dir = Path('comparison/ours')
    labelary_dir = Path('comparison/labelary')
    output_dir = Path('comparison/ai_analysis')

    output_dir.mkdir(parents=True, exist_ok=True)

    # Find all PNG files
    ours_files = sorted(ours_dir.glob('*.png'))

    results = []
    total = len(ours_files)

    print(f"\n{'='*60}")
    print(f"AI Batch Comparison: {total} files")
    print(f"{'='*60}\n")

    start_time = time.time()

    for i, ours_file in enumerate(ours_files, 1):
        labelary_file = labelary_dir / ours_file.name

        if not labelary_file.exists():
            print(f"[{i}/{total}] ⚠️  {ours_file.stem}: No Labelary reference")
            continue

        print(f"[{i}/{total}] Processing: {ours_file.stem}... ", end='', flush=True)

        result = run_ai_comparison(
            str(ours_file),
            str(labelary_file),
            str(output_dir)
        )

        if result:
            similarity = result['overall_similarity'] * 100
            print(f"{similarity:.2f}%")

            results.append({
                'file': ours_file.stem,
                'similarity': similarity,
                'metrics': result['metrics']
            })
        else:
            print("Failed")

    elapsed = time.time() - start_time

    # Summary statistics
    if results:
        similarities = [r['similarity'] for r in results]
        avg_similarity = sum(similarities) / len(similarities)
        min_similarity = min(similarities)
        max_similarity = max(similarities)

        # Sort by similarity (worst first)
        results_sorted = sorted(results, key=lambda x: x['similarity'])

        print(f"\n{'='*60}")
        print("Summary Statistics")
        print(f"{'='*60}\n")

        print(f"Total files: {len(results)}")
        print(f"Average similarity: {avg_similarity:.2f}%")
        print(f"Min similarity: {min_similarity:.2f}%")
        print(f"Max similarity: {max_similarity:.2f}%")
        print(f"Time elapsed: {elapsed:.1f}s")
        print(f"Average per file: {elapsed/len(results):.1f}s")

        # Show worst performers
        print(f"\n{'='*60}")
        print("Worst 10 matches (need improvement):")
        print(f"{'='*60}\n")

        for i, result in enumerate(results_sorted[:10], 1):
            print(f"{i}. {result['file']}: {result['similarity']:.2f}%")

            # Show breakdown
            metrics = result['metrics']
            print(f"   Perceptual: {metrics['perceptual_hash']['similarity']*100:.1f}%", end='')
            if metrics['ssim']['score']:
                print(f" | SSIM: {metrics['ssim']['score']*100:.1f}%", end='')
            print(f" | Pixel: {metrics['pixel_level']['similarity']*100:.1f}%")

        # Show best performers
        print(f"\n{'='*60}")
        print("Best 10 matches:")
        print(f"{'='*60}\n")

        for i, result in enumerate(results_sorted[-10:][::-1], 1):
            print(f"{i}. {result['file']}: {result['similarity']:.2f}%")

        # Save summary
        summary_path = output_dir / 'ai_batch_summary.json'
        with open(summary_path, 'w') as f:
            json.dump({
                'total_files': len(results),
                'average_similarity': avg_similarity,
                'min_similarity': min_similarity,
                'max_similarity': max_similarity,
                'time_elapsed': elapsed,
                'results': results_sorted
            }, f, indent=2)

        print(f"\n{'='*60}")
        print(f"Detailed report saved to: {summary_path}")
        print(f"Individual reports in: {output_dir}/")
        print(f"{'='*60}\n")

        # Return exit code based on avg similarity
        if avg_similarity < 90:
            print("❌ Average similarity < 90% - needs improvement")
            sys.exit(1)
        elif avg_similarity < 95:
            print("⚠️  Average similarity < 95% - good but can be better")
            sys.exit(0)
        else:
            print("✅ Average similarity >= 95% - excellent!")
            sys.exit(0)
    else:
        print("\n❌ No results generated")
        sys.exit(1)


if __name__ == '__main__':
    main()
