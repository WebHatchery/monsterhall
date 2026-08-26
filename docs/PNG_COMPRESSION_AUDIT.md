# Lossless PNG Compression Audit

Audit date: 2026-08-27. Scope: all 59 PNG files under `assets/images`.

The reusable `scripts/audit_png_compression.py` decodes each source, saves a
maximum-compression temporary PNG, then compares mode, dimensions, and a SHA-256
hash over the complete decoded pixel buffer. `--apply` replaces a source only
when the candidate is smaller, pixel-identical, and the source has no ancillary
metadata. Replacement is staged beside the source and atomically renamed.

## Result

- 59 files decoded successfully as RGB or RGBA.
- All 59 temporary candidates were pixel-identical.
- 56 metadata-free files became smaller and were replaced.
- Source payload changed from 127,193,598 to 121,669,462 bytes: a 5,524,136-byte
  reduction (4.34%) with no decoded-pixel change.
- `deep_floor_thumbnails_atlas.png` contains DPI, gamma, and sRGB chunks. It was
  deliberately retained byte-for-byte even though re-encoding could save more,
  so color/rendering metadata was not silently discarded.
- One already-efficient file would grow and one had no saving; neither changed.
- A second dry audit reports zero eligible files, proving the normalization is
  stable rather than repeatedly rewriting the same sources.

## Candidate impact

Against the immediately preceding candidate built from the same code:

| Artifact | Before | After | Reduction |
| --- | ---: | ---: | ---: |
| Embedded Windows executable | 122,423,296 bytes | 117,487,104 bytes | 4,936,192 bytes |
| Windows zip | 118,828,605 bytes | 114,346,118 bytes | 4,482,487 bytes |

The extracted executable then passed the full action, persistence, window-state,
display-mode, autosave-quit, and 21-scene capture smoke. This work changes PNG
encoding only; it does not rescale, quantize, recolor, or remove image content.
