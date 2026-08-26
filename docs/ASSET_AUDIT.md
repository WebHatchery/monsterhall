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
- Source images are large because they are embedded at authored resolution.
  Sample lossless recompression saved 0–3%, so a bulk rewrite is not justified
  before release. Package size should be reconsidered only after measuring the
  new candidate; the embedded PNG payload is the dominant straightforward cost.
- The release icon is derived from the title screen's eye-and-horns crest and
  contains 16, 24, 32, 48, 64, 128, and 256 pixel variants. It introduces no new
  visual subject, but still needs brand approval.

## Human art-direction gates

The owner must approve final crops, silhouettes, portrait variants, generated-art
rights, title treatment, and whether the existing UI density is release quality.
Credits and ownership claims cannot be completed from image files alone.
