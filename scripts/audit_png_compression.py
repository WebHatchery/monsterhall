"""Audit lossless PNG recompression without modifying source artwork."""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import shutil
import tempfile
from pathlib import Path

from PIL import Image


def pixel_hash(image: Image.Image) -> str:
    digest = hashlib.sha256()
    digest.update(image.mode.encode("ascii"))
    digest.update(f"{image.width}x{image.height}".encode("ascii"))
    digest.update(image.tobytes())
    return digest.hexdigest()


def audit(root: Path, apply: bool) -> dict[str, object]:
    files = sorted((root / "assets" / "images").rglob("*.png"))
    rows: list[dict[str, object]] = []
    with tempfile.TemporaryDirectory(prefix="monsterhall_png_audit_") as temp_dir:
        temp_root = Path(temp_dir)
        for index, source in enumerate(files):
            with Image.open(source) as image:
                image.load()
                original_hash = pixel_hash(image)
                mode = image.mode
                size = image.size
                metadata_keys = sorted(image.info.keys())
                output = temp_root / f"{index:03}.png"
                image.save(output, format="PNG", optimize=True, compress_level=9)

            with Image.open(output) as recompressed:
                recompressed.load()
                lossless = (
                    recompressed.mode == mode
                    and recompressed.size == size
                    and pixel_hash(recompressed) == original_hash
                )
            original_bytes = source.stat().st_size
            optimized_bytes = output.stat().st_size
            eligible = lossless and not metadata_keys and optimized_bytes < original_bytes
            if apply and eligible:
                staging = source.with_suffix(source.suffix + ".compression-audit.tmp")
                shutil.copyfile(output, staging)
                os.replace(staging, source)
            rows.append(
                {
                    "path": source.relative_to(root).as_posix(),
                    "mode": mode,
                    "width": size[0],
                    "height": size[1],
                    "originalBytes": original_bytes,
                    "optimizedBytes": optimized_bytes,
                    "savedBytes": original_bytes - optimized_bytes,
                    "savedPct": round(
                        (original_bytes - optimized_bytes) * 100 / original_bytes, 3
                    ),
                    "pixelIdentical": lossless,
                    "metadataKeys": metadata_keys,
                    "eligible": eligible,
                    "applied": apply and eligible,
                }
            )

    original_total = sum(int(row["originalBytes"]) for row in rows)
    optimized_total = sum(int(row["optimizedBytes"]) for row in rows)
    return {
        "files": len(rows),
        "originalBytes": original_total,
        "optimizedBytes": optimized_total,
        "savedBytes": original_total - optimized_total,
        "savedPct": round(
            (original_total - optimized_total) * 100 / original_total, 3
        ),
        "allPixelIdentical": all(bool(row["pixelIdentical"]) for row in rows),
        "modes": sorted({str(row["mode"]) for row in rows}),
        "largestSavings": sorted(
            rows, key=lambda row: int(row["savedBytes"]), reverse=True
        )[:10],
        "filesThatGrow": sum(int(row["savedBytes"]) < 0 for row in rows),
        "filesWithMetadata": sum(bool(row["metadataKeys"]) for row in rows),
        "eligibleFiles": sum(bool(row["eligible"]) for row in rows),
        "appliedFiles": sum(bool(row["applied"]) for row in rows),
        "appliedSavedBytes": sum(
            int(row["savedBytes"]) for row in rows if bool(row["applied"])
        ),
    }


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument(
        "--project-root", type=Path, default=Path(__file__).resolve().parents[1]
    )
    parser.add_argument(
        "--apply",
        action="store_true",
        help="Replace only smaller, pixel-identical PNGs that contain no metadata.",
    )
    args = parser.parse_args()
    print(json.dumps(audit(args.project_root.resolve(), args.apply), indent=2))


if __name__ == "__main__":
    main()
