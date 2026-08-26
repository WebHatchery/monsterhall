# Credits and License Review Draft

This file is an ownership worksheet, not an approved legal notice. The release
owner must verify every entry and decide the final license/copyright language.

## Proposed in-game credits

Monsterhall

- Design, programming, writing, art direction, and publishing: **owner to name**
- Publisher identity: WebHatchery (**owner approval required**)
- Additional contributors and tools: **owner to supply and verify**

The game currently has no audio assets. Do not credit music or sound unless the
final candidate actually includes approved material.

## Direct software dependencies

- Rust standard library and toolchain.
- macroquad 0.4 — declared MIT or Apache-2.0.
- macroquad-toolkit — shared WebHatchery code; ownership/license must be stated.
- serde 1.0 and serde_json 1.0 — declared MIT or Apache-2.0.
- winresource 0.1.31 — declared MIT; build-time only, used for Windows metadata.

The executable also incorporates transitive dependencies. Before RC1, generate
the exact dependency closure from the locked candidate, retain each license
text, and review attribution/notice requirements. Package metadata is useful
inventory evidence but is not a substitute for reading the licenses.

## Fonts and runtime assets

The game asks `macroquad-toolkit` to install its default UI font. The owner must
identify that font file, license, modification/embedding permissions, and any
required attribution from the exact toolkit revision used to build the release.

There are 59 player-facing PNGs under `assets/images`, plus the catalog
thumbnail, root title image, and Windows icon derived from the title artwork.
For each source asset, retain:

- creator/owner;
- source file and creation date;
- generation prompt/tool terms where applicable;
- commercial-use permission or license;
- contributor agreement, receipt, or contract where applicable;
- approval of the final crop/variant used in the candidate.

## Approval gate

Do not ship this worksheet as final credits. Replace every placeholder, add the
project's approved license or all-rights-reserved notice, include required
third-party notices, and have the release owner approve the exact text shown in
game and distributed with the package.
