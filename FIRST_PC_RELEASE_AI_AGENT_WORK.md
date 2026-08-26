# Monsterhall First PC Release — AI-Agent Work

Audit date: 2026-08-26  
Scope: first public Windows PC release only; browser, Linux, macOS, console, and mobile work are excluded.

## Estimate verdict

The quoted **6–9 months is not a correct remaining estimate** for a Windows-only
first release at the game's current scope.

Monsterhall is already well beyond its GDD's MVP. The repository currently has:

- about 37,953 physical lines of Rust in 170 Rust files, all below the 800-line limit;
- 225 Rust tests (224 passing and one deliberately ignored);
- 18 species, 39 tower floors, 34 authored requests, 87 events, 42 relics,
  13 buildings, 4 guild rooms, and 7 illustrated patron archetypes;
- a complete mouse-driven management loop, onboarding, contracts, expeditions,
  hatching, roster replacement, buildings, debt and foreclosure, save/load,
  fullscreen/windowed settings, and responsive layouts at 1280x720 and 1920x1080;
- deterministic 30-, 90-, 180-, and 365-day simulation evidence, including a
  ten-seed 365-day cohort;
- Windows CI, an executable-only Windows zip, a WebHatchery publisher, an itch.io
  wrapper, UI capture support, and extensive verification screenshots;
- authored title, backdrop, room, building, floor, egg, patron, and paired
  companion portrait art.

The original row is directionally fair about the project's size and the remaining
presentation/tuning risks, but its figures are stale and LOC is a poor release
forecast. The active tree is roughly 38.0k Rust lines rather than 36.7k, 170 Rust
files rather than 164, with 225 tests. More importantly, the
remaining work is release hardening and human validation, not six to nine months
of core game construction.

Assuming one capable AI coding agent, prompt human decisions, and an itch.io-style
Windows zip release:

| Target | Calendar estimate | Meaning |
| --- | ---: | --- |
| Release candidate | 3–6 weeks | All critical technical gates closed, complete ending, clean-package validation, candidate ready for external testing. |
| Confident first commercial release | 6–10 weeks | Includes at least two human playtest/tuning cycles, compatibility checks, storefront preparation, and a release buffer. |
| 6–9 months | Not recommended | Only justified if scope expands into major new systems, extensive narrative/audio production, Steam platform work, localization, or a large visual overhaul. |

These are calendar estimates, not continuous AI runtime. Human playthroughs,
store approvals, creative decisions, and feedback cycles set the lower bound.

## What the audit says is already strong

- The implemented breadth is substantially larger than the written MVP.
- Core rules are unusually well covered for a game at this stage.
- Data validation catches missing references and progression errors.
- Save-version migration exists and newer unsupported saves are rejected.
- Long deterministic simulations exercise economy, roster growth, roles,
  expeditions, contracts, debt, failure, and deep progression.
- Current screenshots show a coherent, authored visual identity and dense but
  functional desktop layouts.
- The existing Windows package contains a single self-contained executable;
  runtime assets are embedded rather than easy to omit accidentally.
- The game is operable with visible mouse controls; a keyboard is supplementary.

## Release-critical AI work

An AI agent can implement and verify everything in this section. Items marked
**decision dependency** need a short human answer before implementation, but the
technical work itself is agent work.

Progress update, 2026-08-26: durable native persistence, Windows identity and
candidate packaging, CI artifact retention, release documentation, exact-control
tutorial copy, destructive-action confirmations, long-save soak coverage, and a
player-rule reachability proof for all floors and both Crown requests are
implemented. Native catalogs now retain their editable development sources but
fall back to copies embedded in the executable, closing a clean-package launch
defect that the earlier six-second window check did not detect. The packaged
action smoke now completes the opening, first assignment, first day, save/menu
flow, relaunch/continue flow, settings, and exit, then renders late-game paging
and replacement fixtures at three resolutions. The first-30-minute mouse trace,
data-driven compact-code legends, and a consistent 1920x1080 candidate capture
set with authored unique companion names are also complete. Packaged compatibility
smoke now minimizes/restores the native window, cycles every configured resolution
and fullscreen/windowed mode, quits immediately after autosave, and proves the
next process restores that autosaved day. The reachability run also fixed a full-board ordering defect that
could hide eligible late-game requests behind repeatable early work. The remaining
unchecked work is either still technically incomplete or depends on the
decisions/tests named beside it; unchecked items are not being represented as
passed. See `docs/POSITIVE_ENDING_PROPOSAL.md`, `docs/PC_RELEASE_GUIDE.md`, and
`docs/ASSET_AUDIT.md` for prepared owner-review material.

### P0 — Product-complete campaign

- [x] Propose a precise positive completion condition based on the deepest floor,
  final request chain, final debt state, or an explicit combination.
  **Decision dependency:** a human must choose the intended ending.
- [ ] Implement the approved victory state, final scene/copy, persistent completion
  flag, continue-after-ending behavior, and a visible return-to-menu path.
- [ ] Add tests for winning, losing through foreclosure, saving/loading both terminal
  states, and preventing duplicate final rewards or scenes.
- [ ] Make the campaign goal and progress toward it legible in onboarding, the
  Journal, and the late game.
- [x] Verify that all 39 floors and every final request are reachable through actual
  player-facing rules, not only through direct test fixtures.

Why this is P0: the game has a permanent negative ending (foreclosure), but the
audit found no equivalent positive campaign completion state or credits/end card.
Deep content currently continues without a clear first-release finish.

### P0 — Durable native saves

- [x] Move Windows saves and settings from the process working directory to a stable
  per-user application-data directory through `macroquad-toolkit` if appropriate.
- [x] Migrate an existing adjacent `save.json` and `settings.json` safely, retaining
  the originals until the new copy has been read back successfully.
- [x] Add rolling backup and recovery behavior for corrupt or interrupted saves.
- [x] Show actionable load/save errors rather than leaving the player with an opaque
  failure.
- [x] Test new save, autosave, manual save, migration, upgrade, downgrade rejection,
  corrupt-save recovery, read-only install directory, and Unicode Windows username.

Why this is P0: writing next to the executable depends on the launch working
directory and its permissions. That is fragile across launchers, install locations,
updates, shortcuts, and manually moved executables.

### P0 — Windows release identity and package

- [ ] Align the public release number across `Cargo.toml` (`0.1.0` today), content
  data (`1.51.0` today), the storefront build, save schema, and release notes. Keep
  the save schema independently versioned.
- [x] Add Windows executable metadata: product name, company/publisher, semantic
  version, copyright string, and a proper multi-resolution icon.
- [ ] Decide and document the minimum supported Windows version and architecture.
  **Decision dependency:** human chooses the support promise; Windows 10/11 x64 is
  the conservative default.
- [x] Produce a clean Windows-only package from source and verify that it launches
  outside the repository with no compiler, toolkit checkout, or developer files.
- [x] Add a version-visible diagnostic location in the settings screen or main menu.
- [x] Generate SHA-256 checksums and a machine-readable build manifest.
- [x] Check package contents for accidental saves, settings, screenshots, test data,
  secrets, absolute paths, or developer-only files.
- [x] Investigate reducing the approximately 119 MB executable/package. A
  full-catalog pixel-hash audit found a safe lossless normalization missed by
  the earlier sample. It reduced the executable by 4,936,192 bytes and the zip
  by 4,482,487 bytes while preserving the sole metadata-bearing source.

### P0 — Publishing pipeline repair

- [ ] Add the missing `itch.json` configuration after the human supplies the itch.io
  owner/game target and release version. **Credential/account dependency.**
- [x] Configure only the Windows channel; do not publish an HTML5 channel for this
  release scope.
- [x] Make the Windows CI upload its package, checksum, and manifest as artifacts;
  it currently verifies an executable but does not retain the release package.
- [x] Add a release-candidate workflow that runs formatting, linting, all tests,
  release build, asset validation, package inspection, and smoke launch before
  producing the candidate.
- [x] Keep the irreversible storefront push as a separate, human-approved action.
- [x] Document rollback: identify a previous Butler build, restore it, and confirm
  save compatibility before the release day.

Why this is P0: `publish-itch.ps1 -Status` currently fails because the promised
`itch.json` does not exist.

### P0 — Release QA automation

- [x] Add clean-start smoke coverage from the packaged executable: launch, new
  campaign, opening, first hatch, first assignment, end day, save, quit, relaunch,
  continue, settings, and exit.
- [ ] Add a packaged late-game fixture and smoke the deepest floor, crowded roster,
  request paging, relic archive paging, replacement flow, and terminal states.
  All named non-terminal fixtures are packaged and captured; terminal-state
  fixtures remain coupled to the approved positive-ending implementation.
- [ ] Run capture comparisons at 1280x720, 1600x900, and 1920x1080, fullscreen and
  windowed, including Windows DPI scaling at 100%, 125%, 150%, and 200% where the
  harness permits.
- [ ] Test alt-tab, minimize/restore, display mode changes, monitor changes, and
  quitting during/after autosave. Automated minimize/restore, display-mode
  cycling, and quit-after-autosave recovery pass; alt-tab, interruption during
  the synchronous atomic write, and physical multi-monitor changes remain manual
  compatibility gates.
- [x] Add a soak test that repeatedly advances and saves a long campaign while
  checking invariants and memory growth.
- [ ] Verify a release executable on a clean Windows VM without Rust or repository
  dependencies. An agent can automate the VM checks; a human should still test
  physical PCs.
- [x] Turn every reproducible failure into a regression test where practical.

### P1 — Onboarding and usability pass

- [x] Trace the first 30 minutes action by action and remove unclear or dead-end
  prompts.
- [x] Ensure every tutorial instruction names the exact visible button or mouse
  gesture.
- [x] Add contextual explanations for the most compressed abbreviations and dense
  late-game values.
- [x] Review hit-target size, contrast, focus/hover state, truncation, scrolling,
  paging, and error placement on every screen.
- [ ] Keep mouse-only completion possible throughout the full campaign.
- [x] Make destructive choices—release a companion, replace at cap, decline a
  contract, overwrite/migrate a save—clear and appropriately confirmable.
- [ ] Implement fixes from human usability sessions and update screenshot baselines.

### P1 — Balance and campaign-length support

- [ ] Measure real-player campaign length, decision time, failure frequency, roster
  churn, resource surplus, floor unlock pacing, and ending reach rate from opt-in
  playtest logs or imported saves. **Human/privacy decision dependency.**
- [ ] Compare human routes with the automated steward. The current 365-day cohort is
  useful regression evidence but plays at machine speed and cannot measure boredom,
  clarity, attachment, or perceived fairness.
- [x] Investigate why all ten simulated campaigns hit the 20-companion cap and why
  late campaigns accumulate very large gold, residue, and relic totals.
- [ ] Tune only against explicit goals and preserve a before/after simulation report.
- [ ] Add tests for the agreed campaign-length and completion-rate guardrails.

### P1 — Presentation completion

- [x] Audit the 59 current PNG assets in context for inconsistent rendering,
  cropping, repetition, readability, and fallback leakage.
- [ ] Replace any remaining player-visible procedural silhouettes or generic visual
  stand-ins that the human art director rejects.
- [x] Normalize image compression and embedded texture size without visibly reducing
  quality.
- [ ] Add credits and attribution screens populated from human-verified ownership
  and license data.
- [ ] Draft and integrate sound/music hooks, mixing, mute controls, and persisted
  volume settings if audio is included. **Asset and creative dependency:** humans
  must approve or supply legally usable audio.
- [ ] If the first release intentionally has no audio, remove any implication that
  audio settings are missing and state the choice in release notes where useful.

### P1 — Player-facing release material

- [x] Update stale project copy: the README currently says 16 species, 28 requests,
  and 35 floors while the data has 18, 34, and 39.
- [x] Draft a concise Windows requirements section, controls guide, save location,
  known-issues page, troubleshooting steps, support template, changelog, and release
  notes.
- [x] Draft storefront short/long descriptions, feature list, tags, FAQ, and content
  disclosures for human approval.
- [x] Capture consistent candidate screenshots without developer saves or misleading
  placeholder names such as repeated `Mira` entries.
- [x] Create a trailer shot list and candidate copy; edit supplied footage if a human
  chooses to ship a trailer.

### P2 — Useful but not first-release blockers by default

- [ ] Controller support.
- [ ] Key rebinding and full keyboard navigation.
- [ ] Localization infrastructure and translated content.
- [ ] Steamworks integration, achievements, cloud saves, trading cards, and Steam
  Deck verification.
- [ ] Installer/uninstaller instead of a portable zip.
- [ ] Telemetry, crash reporting, and online services.
- [ ] Major new systems from the GDD expansion list.

These become P0/P1 only if the human changes the release promise or storefront.

## Agent execution order

1. Obtain the human decisions listed in the companion human-work file.
2. Implement and test the positive ending.
3. harden and migrate Windows persistence.
4. Align version/identity and repair the Windows packaging/publishing pipeline.
5. Build automated package, compatibility, UI, and long-campaign checks.
6. Run the first human playtest round; triage and fix P0/P1 findings.
7. Complete presentation, copy, credits, and candidate storefront assets.
8. Cut RC1 and run a clean-machine test plus a second human playtest round.
9. Fix only release blockers, cut the final candidate, freeze data/save schema, and
   hand the signed-off package to the human release owner.

## AI-side definition of done

The agent work is complete only when:

- the campaign has a tested positive ending and tested foreclosure ending;
- a new player can finish the game using visible mouse controls;
- saves live in a durable user location, migrate safely, and recover from corruption;
- a clean Windows package launches, saves, reloads, and exits on a non-development
  machine;
- version, icon, metadata, package manifest, checksum, changelog, and release notes
  agree;
- `publish.ps1` passes with no parameters from this project directory;
- Windows-only storefront staging succeeds without publishing publicly;
- formatting, lint, 215+ tests, asset guards, data validation, simulations, package
  smoke tests, and candidate UI captures pass;
- no known P0 defects remain, and every accepted P1 defect is listed in known issues;
- the human release owner has received the exact immutable candidate and checksum.

Passing this list means the software is technically ready for human release approval.
It does not authorize the agent to accept licenses, spend money, use private signing
keys, make legal claims, or press the public-release button.
