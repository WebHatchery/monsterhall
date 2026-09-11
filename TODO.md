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

## Architecture and validation

### Move tests behind the library boundary

- [ ] Add `src/lib.rs` as the public testable library boundary, move shared
  modules out of `main.rs`, and leave `main.rs` responsible for window setup
  and the game loop.
- [ ] Migrate every `#[cfg(test)]` module and `src/**/tests.rs` file into the
  crate-level `tests/` directory. Expose only intentional public API seams,
  keep test-only helpers outside `src/`, and split the migrated suites by
  responsibility.
- [ ] Review the migrated feature suites against the five-case target. Use
  table-driven assertions for related inputs and document why any distinct
  coverage remains above the target; the current high-count suites include
  day-cycle, guest, persistence, game-flow, expedition-planning, and decision
  view-model tests.

### Bring source structure under the current limits

- [ ] Split production files that are already at or above the 600-line planning
  threshold before adding more features: `src/engine/depth.rs`,
  `src/state/game_state.rs`, `src/ui/art.rs`,
  `src/ui/screens/contract_desk_sections.rs`,
  `src/ui/screens/expedition_planning.rs`,
  `src/ui/screens/hatchery_management_sections.rs`,
  `src/ui/screens/monster_profile.rs`, and
  `src/ui/screens/town_overview_sections.rs`.
- [ ] Add a concise `//!` purpose comment to each production module that lacks
  one, then add or reuse a check so new modules do not silently omit their
  module-level documentation.
- [ ] Remove the crate-wide `clippy::too_many_arguments` allowance in
  `src/main.rs`, replace broad argument lists with focused parameter structs
  where practical, and document the reason for every deliberate remaining
  `#[allow(...)]` in the engine, state, UI, and test code.
- [ ] Update the stale comment in `tests/code_standards.rs` and keep the
  integration gate aligned with the strict total-line policy: all Rust files,
  including tests, are scanned and the exception list stays empty.

## UI, data, and browser support

### Finish the player-facing text catalogue

- [ ] Move the remaining runtime-facing status, error, confirmation, and phase
  messages out of `src/game/actions.rs`, `src/game/actions/campaign.rs`,
  `src/game/navigation.rs`, `src/game/settings.rs`,
  `src/ui/screens/campaign_ending.rs`, and `src/ui/view_models.rs` into
  `assets/data/ui_text.json`.
- [ ] Extend `tests/ui_text_catalog.rs` beyond the current audited screen list
  to cover action handlers, navigation, view models, ending screens, and new
  production UI modules while allowing internal IDs and diagnostics.

### Make the browser workflow touch-first

- [ ] Exercise starting, tutorial, core assignment, paging, destructive
  confirmation, recovery, settings, and campaign-ending flows with visible
  tap/click controls in a WebGL build at a mobile-sized viewport. Add or repair
  controls and tutorial prompts where a physical keyboard or wheel is still
  required, and retain the resulting verification captures directly in
  `docs/verification/`.
- [ ] Route ordinary buttons through the toolkit's release-click semantics, or
  document an intentional press action. The current custom mouse-down paths in
  `src/ui/core.rs`, `src/ui/chrome.rs`,
  `src/ui/screens/town_overview_footer.rs`, and
  `src/ui/screens/town_overview_sections.rs` need this review.
- [ ] Replace mouse-only wording in `game_page.json`, `README.md`,
  `docs/FIRST_30_MINUTE_TRACE.md`, `docs/PC_RELEASE_GUIDE.md`, and
  `docs/UI_RELEASE_AUDIT.md` with the verified tap/click workflow and record
  any platform-specific limitation honestly.
