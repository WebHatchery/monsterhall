# TODO — Monsterhall

Only concrete implementation and content tasks belong here. Product decisions
and balance reviews belong in the design documents until their requirements are
settled.

## Gameplay

### Player-selected roster replacement

- [x] Replace the automatic at-cap replacement target with a selectable roster
  target.
- [x] Show the pending egg and selected companion side by side, including species,
  quality, stats, skills, traits, and replacement warnings.
- [x] Route the selected companion through the existing replacement action and
  preserve the current hatchery validation and resource rules.
- [x] Add action and UI tests for successful replacement, invalid targets, and
  attempting to hatch while under the population cap.

## UI and data

### Centralize player-facing copy

- [x] Move Expedition Desk metric labels and status text into `ui_text.json`.
- [x] Move Town Management tab labels into `ui_text.json`.
- [x] Move Hatchery conversion and action labels into `ui_text.json`.
- [x] Move Monster Profile labels and section headings into `ui_text.json`.
- [x] Move Hatch Reveal copy into `ui_text.json`.
- [x] Extend the UI-text audit so newly added player-facing literals cannot bypass
  the catalogue.

## Art

### Extend the tower below the core

- [x] Author ten additional floors, from the Mirror Foundry to the Worldroot Gate.
- [x] Give every new floor a distinct thumbnail painting and relic discovery.
- [x] Add data-authored species, trait, and role counters for deep hazards.
- [x] Show counter readiness and route-survey progress in the Expedition Desk.
- [x] Add escalating supply costs so post-core expeditions consume town production.
- [x] Preserve named relic discoveries in the Journal and feed their knowledge
  back into repeat expeditions.
- [x] Make the complete relic archive browsable with touch-first paging controls.
- [x] Give each post-core request chain its own illustrated patron archetype.
- [x] Show request-chain step, length, and next commission on the Contract Desk.
- [x] Show each companion's applicable hazard counters on the Expedition Desk roster.
- [x] Gate expedition events by floor and author encounters for floors 26-35.
- [x] Verify and repair post-core contract, expedition, and archive layouts at 1280x720.

### Replace remaining procedural visuals

- [x] Create and wire authored room thumbnail assets, with a tested fallback.
- [x] Create and wire authored building thumbnail assets, with a tested fallback.
- [x] Create and wire authored floor thumbnail assets, with a tested fallback.
- [x] Replace the opening story-CG placeholder with an authored image asset.
- [x] Create and wire patron artwork for contract-desk guests.
- [x] Create and wire egg artwork for hatchery inventory and reveal states.

### Make portrait assets data-driven

- [x] Load portrait textures through `SpeciesData.portrait_key` instead of the
  hardcoded species list in Rust.
- [x] Preserve the girl/boy variant selection and procedural fallback for missing
  or unknown content.
- [x] Add a loader test covering a valid key, a missing key, and an unknown species.
