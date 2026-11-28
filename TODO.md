# Monsterhall TODO

Reviewed 2026-11-16 against the current source and project plans. Agent-only work,
ordered by priority: P1 fixes/reliability, then P2 improvements. Verification uses
local builds and agent-driven input; investigation items are not confirmed bugs.

- [ ] **P1 — Verify Hatchery replacement decisions.** Exercise egg and target selection, booked
  and assigned warnings, cancellation, confirmation, and dense roster at 1920x1080;
  fix truncated companion losses or inaccessible choices. Check touch input at that size.

- [ ] **P1 — Fix Town and assignment truncation.** Check worker cards and route controls at 1920x1080 in
  `src/ui/screens/town_overview_roster.rs` and related assignment views. Reflow complete decision
  text and avoid duplicating already implemented Jobs/Contracts cleanup.

- [ ] **P2 — Replace persistent management instructions with contextual help.** Retire routine
  subtitles, idle entry messages, duplicate selection ribbons, and irrelevant footer routes after
  first use. Keep Help, Guild Hall, relevant lateral routes, End Day, and unresolved errors
  accessible.

- [ ] **P2 — Focus the Guild Hall on upkeep and actionable roster state.** Keep next upkeep, gold,
  debt/due date, payment consequences, assignments, skills, and condition visible; disclose
  component calculations and bond/reputation through details/Profile.

- [ ] **P2 — Simplify Buildings and expedition decisions.** Move repeatable-project explanations to
  Projects and optional flavour to details. Preserve exact costs, prerequisites, limits, effects,
  party condition, preparation, route hazards, and one clear risk summary.

- [ ] **P2 — Complete contract history and candidate disclosure.** In the contract detail views,
  keep live offers and requirements prominent, archive resolved requests, and show only legends
  relevant to visible candidate codes. Verify the current implementation before removing any
  remaining redundant totals.

- [ ] **P2 — Simplify egg selection and empty states.** Integrate egg counts with inventory, keep
  grade/quality/readiness/cost beside the selected egg, and provide one useful no-eggs recovery
  route. Remove single-outcome selectors and repeated status panels where they add no choice.

- [ ] **P2 — Lead Day Results with consequences.** Update `src/ui/screens/day_results.rs` to give
  upkeep, contract payment, and preparation spending one home; omit inactive panels and irrelevant
  zero rows while retaining failures, injuries, debt changes, and missing expected rewards in
  retrievable history. Inactive expeditions and several zero-value rows are now omitted; review
  remaining duplication and provide access to reports that overflow.

- [ ] **P2 — Finish Journal, opening, and Settings disclosure.** Keep logs/relics and companion
  identity central, retire repeated opening prose, and move version/content/save metadata under
  About. Preserve paging, retention warnings, save feedback, and navigation.

- [ ] **P2 — Verify the revised management loop locally.** Use agent-driven browser input for
  Profile, roster, hatch/replacement, contracts, expeditions, End Day, ending, and credits at
  1920x1080; fix reproduced urgent-state or confirmation failures and replace affected
  captures.
