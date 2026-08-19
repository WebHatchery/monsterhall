# TODO — Monsterhall

Only unresolved work belongs here. Completed fixes, measurements, rejected
experiments, and review history belong in the commit log or design notes.

## Gameplay and balance

- Decide how expedition incentives should keep a well-resourced guild exploring
  after the early game, so later floors and non-slime egg lineages remain part
  of normal play.
- Add a one-step hatchery flow that compares a pending egg with the roster and
  replaces a companion when the population cap is full; define a worthwhile
  non-egg mission purpose at the cap.
- Decide what should prevent a strong guild from finishing the campaign early:
  a scalable late-game cost, a different simulation target, or an explicitly
  winnable day-365 campaign. Revisit the 30-, 90-, 180-, and 365-day balance
  targets after that decision.
- Decide whether navigation, arcana, and strength should receive new training
  sources; they currently function as authored requirements and scoring inputs
  but are not taught by guild-room work history.
- Decide whether the simulation's replacement policy should value all skills
  and work-history categories (`monster_service_score`); the complete version
  changes campaign balance and needs an intentional rebaseline.
- Decide whether a fourth patron tier is needed. If it is, author the matching
  room, building, contracts, and upkeep behavior.
- Decide whether patron satisfaction needs explicit state beyond contract
  completions and expirations.
- Review whether special-event costs should scale with roster size, reputation,
  or project count.

## UI and data

- Move the remaining hardcoded player-facing copy on the Expedition Desk, Town
  Management, Hatchery, Profile, and Hatch Reveal screens into `ui_text.json`.
- Clarify or rename the misleading `*_pct` fields whose values are added to
  scores rather than applied as percentages, while preserving save/data
  compatibility.

## Art

- Replace the remaining procedural art: room, building, and floor thumbnails,
  the opening story CG, patron art, and egg art.
- Make image lookup data-driven through `SpeciesData.portrait_key` instead of
  maintaining the portrait species list in Rust, with a tested fallback for
  missing content.
