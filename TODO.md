# TODO — Monsterhall

Only concrete implementation and content tasks belong here. Product decisions
and balance reviews belong in the design documents until their requirements are
settled.

## Gameplay

### Player-selected roster replacement

- Replace the automatic at-cap replacement target with a selectable roster
  target.
- Show the pending egg and selected companion side by side, including species,
  quality, stats, skills, traits, and replacement warnings.
- Route the selected companion through the existing replacement action and
  preserve the current hatchery validation and resource rules.
- Add action and UI tests for successful replacement, invalid targets, and
  attempting to hatch while under the population cap.

## UI and data

### Centralize player-facing copy

- Move Expedition Desk metric labels and status text into `ui_text.json`.
- Move Town Management tab labels into `ui_text.json`.
- Move Hatchery conversion and action labels into `ui_text.json`.
- Move Monster Profile labels and section headings into `ui_text.json`.
- Move Hatch Reveal copy into `ui_text.json`.
- Extend the UI-text audit so newly added player-facing literals cannot bypass
  the catalogue.

## Art

### Replace remaining procedural visuals

- Create and wire authored room thumbnail assets, with a tested fallback.
- Create and wire authored building thumbnail assets, with a tested fallback.
- Create and wire authored floor thumbnail assets, with a tested fallback.
- Replace the opening story-CG placeholder with an authored image asset.
- Create and wire patron artwork for contract-desk guests.
- Create and wire egg artwork for hatchery inventory and reveal states.

### Make portrait assets data-driven

- Load portrait textures through `SpeciesData.portrait_key` instead of the
  hardcoded species list in Rust.
- Preserve the girl/boy variant selection and procedural fallback for missing
  or unknown content.
- Add a loader test covering a valid key, a missing key, and an unknown species.
