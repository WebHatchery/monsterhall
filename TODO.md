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

- [ ] **P2 — Verify the revised management loop locally.** Use agent-driven browser input for
  Profile, roster, hatch/replacement, contracts, expeditions, End Day, ending, and credits at
  1920x1080; fix reproduced urgent-state or confirmation failures and replace affected
  captures.

## UI Simplification

Use Carriage Run’s Routes screen as a composition reference. Give the current
choice room, show one selection in depth and leave the artwork exposed.
On dense views aim to cut roughly half the default facts and seven in ten
ornaments. Make lighter cuts on sparse views. Preserve the art, palette,
type, atmosphere, focus cues, danger signals and control sizes.

These are design findings from source and selected snapshots in
`docs/verification/`. Treat fit and input risks as checks pending live
reproduction. For each task compare before and after at desktop and minimum
size, including the embedded browser canvas. Try long translated labels and
enlarged text. Verify selection, disclosure, dismissal and recovery by touch
without hover. Reflow before shrinking anything. Leave options alone.

### P1

- [ ] **Town** (`src/ui/screens/town_overview.rs`, `src/ui/screens/town_overview_roster.rs`, `src/ui/screens/town_overview_footer.rs`, `src/ui/chrome.rs`).
  Retire idle messages, routine subtitles and duplicate selection ribbons after
  first use. Keep urgent errors, Help, Guild Hall, relevant routes and End Day
  around the town art. Check dense worker names and unresolved debt.

- [ ] **Guild Hall and Profile** (`src/ui/screens/guild_hall_management.rs`, `src/ui/screens/guild_hall_worker_cards.rs`, `src/ui/screens/monster_profile.rs`).
  Lose nested worker frames. Keep assignments, skills and condition in rows below
  gold, next upkeep, debt due and payment consequences. Expand calculations, bond
  and reputation in Profile. Check overdue and fully staffed days.

- [ ] **Hatchery** (`src/ui/screens/hatchery_management.rs`, `src/ui/screens/hatchery_management_detail.rs`, `src/ui/screens/hatchery_replacement.rs`, `src/ui/screens/hatch_reveal.rs`).
  Merge egg counts into inventory and remove repeated status plates and single-
  option selectors. Put grade, quality, readiness and cost beside selected egg.
  Show the departing companion and lost assignments before replacement. Test no-
  eggs recovery, full roster and reveal.

- [ ] **Buildings and expeditions** (`src/ui/screens/expedition_planning.rs`, `src/ui/screens/expedition_planning_team.rs`, `src/ui/screens/town_management.rs`).
  Remove duplicate risk boxes. Move repeatable explanations to Projects and
  flavour into inspection. Pair price, prerequisites, limits and effects with
  build, then party condition, preparation and hazards with departure. Check
  capped projects and injured party.

### P2

- [ ] **Contracts** (`src/ui/screens/contract_desk.rs`, `src/ui/screens/contract_desk_candidates.rs`, `src/ui/screens/contract_desk_sections.rs`).
  Check existing cleanup first. Remove residual duplicate totals and inactive
  legend bands. Archive resolved requests. Align live requirements and pay above
  candidates with only relevant codes. Check deep full list and no match.

- [ ] **Day results and ending** (`src/ui/screens/day_results.rs`, `src/ui/screens/campaign_ending.rs`).
  Keep existing inactive and zero omissions. Strip residual empty panels and give
  upkeep, contract payment and preparation spending one line each. Keep injuries,
  debt changes, failures and missing rewards in retrievable history. Check report
  overflow and campaign end.

- [ ] **Journal, opening and credits** (`src/ui/screens/journal.rs`, `src/ui/screens/opening.rs`, `src/ui/screens/main_menu.rs`, `src/ui/screens/credits.rs`).
  Retire repeated opening prose and empty log frames. Keep companion identity,
  logs or relics central with paging, retention warnings, save feedback and
  return. Put version, content and save metadata under About. Verify empty journal
  and post-credits return.
