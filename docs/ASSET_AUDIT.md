# PC Release Image Audit

Audit date: 2026-08-26. Scope: the 59 player-facing PNGs under
`assets/images`; the derived Windows icon is reviewed separately.

## Inventory

- 36 paired companion portraits at 1254x1254.
- 7 thumbnail/inventory atlases, ranging from 512x384 to 2368x1774.
- 6 title/town/room backdrops at 1672x941.
- 9 feature and guild-room scenes at 1672x941.
- 1 UI icon atlas at 512x384.
- Total source PNG payload: approximately 127 MB before the Windows icon preview.

All files decoded successfully during the audit. Portrait dimensions are
consistent, backdrop/scene dimensions are consistent, and the atlas-specific
layout checks remain in the automated test suite. The existing screenshot set
shows the assets through the same crops and panels players see rather than only
as source files.

## Findings

- No missing-asset fallback leakage was found by the asset registry and UI asset
  tests.
- The visual language is coherent: dark violet tower architecture, warm guild
  interiors, parchment/gold controls, and square companion portrait framing.
- The paired `rootbound_colossus` and `void_lantern` portrait files are
  byte-for-byte identical within each pair. The art owner should confirm whether
  reusing the same image for both variants is intentional.
- Source images are large because they are embedded at authored resolution. A
  full-catalog lossless audit superseded the earlier small sample: 56 metadata-free
  images were recompressed only when decoded mode, dimensions, and every pixel
  hashed identically. Source payload fell from 127,193,598 to 121,669,462 bytes
  (5,524,136 bytes). The one atlas carrying DPI, gamma, and sRGB chunks was left
  unchanged, as was every file that did not shrink. The release executable fell
  from 122,423,296 to 117,487,104 bytes and the zip from 118,828,605 to
  114,346,118 bytes.
- The release icon is derived from the title screen's eye-and-horns crest and
  contains 16, 24, 32, 48, 64, 128, and 256 pixel variants. It introduces no new
  visual subject, but still needs brand approval.

## Human art-direction gates

The owner must approve final crops, silhouettes, portrait variants, generated-art
rights, title treatment, and whether the existing UI density is release quality.
Credits and ownership claims cannot be completed from image files alone.
