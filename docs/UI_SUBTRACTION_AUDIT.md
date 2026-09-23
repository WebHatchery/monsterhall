# UI subtraction audit — 2026-09-23

This is an audit and backlog update, not an implemented UI change. The current
decision in Monsterhall is usually choosing staff, purchases or expeditions;
the comparison is the play area. Decorative scenery need not replace it.

## Evidence and limits

Reviewed root `UI_STYLE.md`, `CODE_STANDARDS.md`, the project UI guide and README,
every phase renderer under `src/ui/screens/`, shared chrome/cards, the compact
renderers, UI copy and relevant view models. Current code is the authority for
whether an element still exists. Existing screenshots are historical composition
evidence, not fresh validation of this checkout.

Inspected these retained files in `docs/verification/`: `ui_town.png`,
`ui_town_full.png`, `ui_planner_full.png`, `ui_guildhall_full.png`,
`ui_contracts_deep_full.png`, `ui_expedition_deep_full.png`, `ui_hatchery.png`,
`ui_hatchery_replacement_full.png`, `ui_profile_full.png`, `ui_journal_full.png`,
`ui_dayresults_deep_full.png`, `ui_settings.png`, `ui_campaign_ending.png`,
`ui_hatchery_mobile.png` and `ui_journal_mobile.png`. These include large desktop,
1280×720 and 390×844 views. Some predate current portraits, legends and controls;
no asset defect or current clipping failure is inferred from those differences.
Opening, reveal, loading, menu and credits were audited from their render paths.

No launch, fresh capture, browser/touch exercise, Rust tests or publishing was
performed: only documentation changed. The normal/minimum canvas contract is
still incomplete; existing phone evidence does not establish a supported minimum.

## Classification inventory

Each table groups elements with the same disposition. **Required now** means
needed throughout that screen's decision. **Contextual** means selection,
disclosure or event-triggered visibility. **Deferred** means another view/phase.
**Redundant** means a duplicate copy, not that its underlying fact is disposable.
**Unnecessary** means no material player value. Conditional warnings become
required while their condition holds. Shared entries apply to every phase using
that component.

### Shared gameplay chrome

| Visible elements | Classification and disposition |
| --- | --- |
| Screen title, selected name, labelled actions, settings entry, back/recovery, relevant lateral navigation, End Day | Required now; preserve explicit touch access. A title/list selection repeating in its inspector is useful orientation. |
| Permanent instructional subtitles | Deferred to reopenable Help after contextual first-use teaching; do not hide costs or unfamiliar-control instructions before they are understood. |
| Entry messages: Back in town, Room plan ready, Contract desk ready, Town growth review, Plan expedition, Hatchery inventory review, Inspecting… | Unnecessary as permanent state. Successful action feedback is Contextual; errors and destructive confirmations remain required until handled. |
| All eight navigation tiles on every management screen | Contextual for unrelated destinations through a visible navigation disclosure; current-screen action is Redundant. Town remains the destination hub. |
| Selected Building/Room/Contract/Egg, Floor Details, Profile Summary, Character Art, Town Snapshot ribbons | Redundant with the named object, portrait or labelled values. Remove their label-only decoration. |
| Selection borders, clickable card outlines, meaningful list/comparison grouping and legible background contrast | Required now; do not globally strip every frame or badge. Extra nested frames around a single fact or sparse group are Unnecessary. |
| Portraits, object art and atmospheric backdrops | Required now as recognition, focus and game setting; an illustration need not convey a numeric fact to earn its place. Duplicate captions are Redundant. |
| Collection paging, page/range indicators, empty-state recovery and status legends actually needed to interpret visible symbols | Required now. Wheel-scroll instructions beside equivalent labelled paging are Redundant. |

### Guild Hall / Town — decide today's assignments and commitments

Sources: `town_overview_sections.rs`, `town_overview_roster.rs`,
`town_overview_footer.rs`.

| Visible elements | Classification and disposition |
| --- | --- |
| Today's priority/title, reason and destination; resource balances; debt amount/due date; next upkeep; Pay Debt when affordable; foreclosure warning | Required now for daily planning. Zero gold can be meaningful; do not blanket-hide zero balances. Keep one priority route. |
| Wages/supplies/repairs, active upkeep band and next-companion/building projections | Contextual upkeep breakdown; Deferred purchase projections beside recruitment/build decisions. |
| Debt status sentence repeating the due date | Redundant; tile owns the current due date. Previous payment narrative is Deferred to Results/Journal; active default consequences stay visible. |
| Roster portrait/name/species, job, useful skills, condition badges, Profile/Rest/Idle, paging | Required now for work/rest and inspection. Zero condition values can establish health; do not remove the only readiness evidence. |
| Bond/reputation appended to every roster skill line | Deferred to Profile. Rest for an already resting companion is Redundant. |
| Screen-filling roster enclosure with one card | Unnecessary surplus framing; retain actual cards and paging. |

### Buildings — choose a purchase and understand its effects

Source: `town_management.rs`.

| Visible elements | Classification and disposition |
| --- | --- |
| Core/Projects tabs, building selector/status markers and legend, name/art, availability, build count/limit, cost, Build, missing prerequisites, immediate effects and unlocks | Required now. Unlock destination hints remain when they explain a purchase consequence. |
| Building flavour description | Contextual expanded details; extract any unique mechanics before collapsing. |
| Raw Category, aggregate Built/Rooms/Floors/Species tiles | Deferred to optional progression/details; aggregate counts are not the selected building's cost or benefit. |
| Repeatable-project explanation, built totals and spending while on Core | Contextual to Projects; valuable there, unrelated to a core purchase. |
| Large Effects container and individual effect badges | Effects are Required now; empty expanse and nested decorative surfaces are Unnecessary where they add no grouping. |

### Guild Jobs — compare workers for a selected room

Sources: `guild_hall_management_sections.rs`, `guild_hall_worker_cards.rs`.

| Visible elements | Classification and disposition |
| --- | --- |
| Room picker/name/art; tier, trained skills, history-gain odds; nonzero projected output and preparation; worker identity, score/output, condition, booking state; changing assignments and paging | Required now: training and history are real job outcomes, not expendable flavour. Per-worker and room-total projections serve different comparisons. |
| Room description | Contextual details. Raw job-kind metadata can accompany those details if it adds no distinct decision information. |
| Focus repeated in output after Trains | Redundant; keep training in its existing field. |
| No workers assigned plus a separate empty Assigned Here panel; empty Available frame/title/body; zero materials/preparation with no workers | Redundant absence messages/Unnecessary zero projections. One compact absence message per distinct empty group suffices. |

### Contract Desk — choose an offer and an eligible assignee

Sources: `contract_desk_sections.rs`, `contract_desk_candidates.rs`,
`contract_candidate.rs`, `contract_chain.rs`, `art_thumbnails.rs`.

| Visible elements | Classification and disposition |
| --- | --- |
| Live offer selector with deadline, selected patron/name, pending/accepted state, requested room, preparation actual/required, full rewards, penalty, deadline, species/skill/quality/history requirements | Required now. List deadline supports comparing offers; selected deadline supports committing one. Gold supports penalty assessment. |
| Assigned identity, candidate portrait/name/species/quality, full/half/refused outcome and unmet requirements, Assign, Clear Assignment, Decline, paging | Required now. Half pay is a real choice; do not hide it as blocked. |
| Roster/Accepted aggregate tiles, repeated patron-name art caption, Eligible repeated in candidate detail, Assigned action for current assignee | Redundant or Unnecessary: current list/assignment/state owns these facts. Refused Assign is Unnecessary while its reason remains visible. |
| Category and patron-tier identifiers, chain step/next commission/final-request breadcrumb | Contextual contract details. Keep any actual prerequisite or consequence required by the current offer in the main comparison. |
| Yesterday's resolved offers taking rows away from active offers | Deferred to retrievable history/Journal. Preserve outcomes rather than simply dropping them. |
| Full glossary of every skill/history code, unrelated history on already eligible cards | Contextual details; retain explanations for codes actually visible, plus relevant candidate comparison and deficits. |
| No-live-offer state with resolved history still present: detail and candidate “No Contract Selected” panels | Redundant; one no-live-offer message and useful next route. Gold/roster tiles with no decision are Unnecessary in that empty state. |

### Expedition — select route, mission, stance and team

Sources: `expedition_planning_view.rs`, `expedition_planning_sections.rs`,
`expedition_planning_team.rs`, `expedition_hazards.rs`, `expedition_roster.rs`.

| Visible elements | Classification and disposition |
| --- | --- |
| Floor list/depth/paging, selected name/art/difficulty, mission and stance selectors, party count, success, injury risk, effectiveness, nonzero rewards and preparation cost | Required now. Selected options remain visible as selection state, not removable same-state actions. |
| Route survey progress/next unlock, relic risk benefit, applicable hazards and counters; candidate role/stats/quality/readiness/instability, booking status and assignment controls | Required now when applicable to the selected run. Hazard counters and supply requirements must not be removed to shorten the line. |
| Qualitative risk in status plus numerical Injury Risk tile | Redundant copies; combine value and interpretation into one labelled home. Difficulty is distinct from team-dependent risk and stays. |
| Floor description | Contextual details, preserving any unique operational warning. Mission/stance outer surfaces without meaningful grouping are Unnecessary; their controls remain. |

### Hatchery and replacement — choose an outcome or a replacement tradeoff

Sources: `hatchery_management_sections.rs`, `hatchery_management_detail.rs`,
`hatchery_replacement.rs`.

| Visible elements | Classification and disposition |
| --- | --- |
| Egg inventory identity/art, grade/provenance, readiness/outcome summary, Review and paging; selected grade/quality, outcome options, readiness and hatch cost/action | Required now. Egg identifiers currently distinguish otherwise similar eggs; do not erase that identity without a replacement. |
| Global egg count and Sources list in full-width Hatchery Status frame | Count belongs with inventory (Redundant separate home); source aggregation is Contextual provenance detail; the standalone frame is Unnecessary. |
| Single-outcome preview, “1 possible species”, Possible Hatchery Outcomes, result card repeating that species and bound/ready messages | Redundant where they repeat one known outcome/state. Keep one outcome card and readiness home, never hide a genuinely unavailable outcome. |
| Species flavour paragraphs for all outcomes | Contextual details; retain decision-relevant differences and costs. |
| No eggs, zero count, Sources: None and No Egg Selected | Redundant descriptions of one absence. Keep one recovery-oriented empty state and visible navigation. |
| Replacement incoming/outgoing identity, stats, skills, quality, traits, lost progress, booking/assignment warnings, target picker and Replace | Required now for an irreversible comparison. Already contextual at capacity; do not defer its warnings further. |
| Single-option replacement species selector | Redundant; comparison names the sole outcome. |
| Inventory context and Sell/Dissolve/Refine during replacement | Contextual disclosure/back-to-selection and conversion view. Preserve these valuable alternatives with a visible route. |

### Companion Profile — inspect this companion

Sources: `monster_profile.rs`, `monster_profile_stats.rs`,
`view_models.rs::trait_names_for_monster`.

| Visible elements | Classification and disposition |
| --- | --- |
| Identity/portrait, species, quality, current assignment, readiness, recommended use, condition meters, trained skills/bond, effective stats/trait bonuses, trait names, Release and confirmation | Required now: this is already the inspector. Zero condition values and full stats are legitimate here. |
| Species and assignment twice; readiness three times; recommended use twice; Power/Charm/Endurance twice | Redundant. Keep identity/assignment/readiness once, recommended use in Best Next Use and attributes in Core Stats. |
| Today label introducing a duplicate recommendation; oversized short Traits frame | Unnecessary after consolidation. Traits still belong here. |
| Parenthesized trait icon keys, also reused in reveal/replacement | Unnecessary implementation information. Keep trait names; icon keys are not descriptions of effects. |

### Day Results — understand what changed before continuing

Sources: `day_results.rs`, `engine/day_cycle/resolution.rs`.

| Visible elements | Classification and disposition |
| --- | --- |
| Resolved day, actual earnings/spending, important outcomes, failures/salvage, injuries/transformation, debt pressure, offers gained/lost, Continue and errors | Required now. An expected reward of zero after a failed run is meaningful, unlike an inactive-system zero. |
| Upkeep total/breakdown repeated in debt prose; contract payment repeated across Contracts/Roster/Event Log; preparation spend in summary and event prose | Redundant default copies; one visible home for each fact, full detail on demand. |
| Routine per-worker narratives, detailed accounting, random roll number | Contextual expandable report; roll details can explain fairness but need not dominate the summary. |
| Zero shortfalls, no special events, inactive expedition/contract panels; generic another-day subtitle | Unnecessary in a quiet report. Preserve active-system failure and unmet-cost warnings. |
| Overflow note stating entries are omitted | Required now until all lines are accessible. Never remove narratives on the assumption Journal contains them: roster updates are not all archived. |

### Journal — retrieve history, relics or guidance

Source: `journal.rs` and `journal_relics.rs`.

| Visible elements | Classification and disposition |
| --- | --- |
| Campaign log, relic archive names/descriptions/counts, meaningful empty states, both pagers and retention-limit notice | Required now. History and flavour are the purpose of this phase, not clutter to delete. |
| Current Priority repeating Town, general Guidance/Campaign Progress beside every archive/log view | Deferred to explicitly opened guidance/progress; Town owns the persistent daily priority. Preserve access to onboarding and campaign-completion requirements. |
| Priority prefix under Current Priority title, wheel-scroll prose beside labelled buttons | Redundant. |

### Opening, reveal, menus and recovery

| Phase and visible elements | Classification and disposition |
| --- | --- |
| Opening step title, narrative/art, exact named next action, purchase cost, first-client reward/training/history gains and errors | Required now for onboarding. Resource/day/roster counters are Contextual to steps that spend/change them; unrelated counters are Deferred to Town. |
| Hatch reveal stage/title/body, egg animation/portrait, identity/species/quality/traits, Continue, waiting/failure state | Required now as event feedback. Repeated emergence/stabilizing sentences are Redundant; initial bond/reputation is Deferred to Profile. |
| Main Menu backdrop/title, New Campaign, save-dependent Continue, no-save explanation, Settings, Quit and replacement/error feedback | Required now for starting/recovery. Save and menu controls belong here; no subtraction task solely for their prominence. |
| Loading title/status, pending indicator and explicit load error | Required now; no proven useless technical diagnostics on this failure path. |
| Campaign Ending title, completion statement/day, narrative/reward, Continue the Hall/Main Menu/Credits | Required now. Inner panel repeating title is Redundant. |
| Credits heading, attribution/subtitle and return | Required now. Inner repeated heading is Redundant. |
| Settings mode/resolution selection, Save, Close, supported Menu/Quit, save/error feedback | Required now. Version/content/save-format identifiers are Deferred to visible About/support details; Mode label and extra container are Unnecessary around self-labelled options. |

### Compact renderer (below 720 pixels wide)

Sources: `mobile.rs`, `mobile_intro.rs`, `game.rs::draw`.

| Visible elements | Classification and disposition |
| --- | --- |
| Screen titles, Settings, changing actions, return routes, meaningful errors, opening instructions, menu/save controls, pagers | Required now, subject to the missing-content findings below. Do not delete a needed pager because its content is currently absent. |
| Permanent routine subtitles | Deferred to Help as on desktop; first-use control teaching remains. |
| Town priority destination also present in navigation rows | Redundant; highlight its one navigation home. |
| Already-current Assign/Rest/Idle, no-contract fallback drawing Guild Hall twice | Redundant; retain one changing action/return route. |
| Empty areas instead of comparison information | Not clutter. Further hiding information would worsen an already incomplete decision flow. |

## Prior outstanding work preserved from the 2026-09-20 review

The former verbose TODO mixed subtraction, redesign proposals, confirmed missing
content and future verification. Its cleanup findings are consolidated into the
30 unchecked tasks in `TODO.md`; none is claimed implemented. The following
remaining findings are preserved here rather than presented as subtraction tasks:

- **UI-01:** README/GDD still need screen decision briefs and a supported canvas
  contract; the older local guide's mandatory chip/footer recipes must be read
  beneath root `UI_STYLE.md`. This audit supplies decision/classification evidence,
  not a new screen design or minimum-size promise.
- **UI-02–03:** Compact Town omits resources/debt/upkeep/roster; Jobs, Contracts and
  Expedition select the first companion without a chooser; rooms/offers/floors,
  missions/stances/buildings cannot be fully compared/selected. Hatchery exposes
  actions without identity/outcome/cost, paging does not render/select a new egg,
  the empty branch omits the return action, and hatching/replacement depends on
  the first monster. Profile reduces to Release; Results/reveal omit actual
  outcome content; Journal has paging without entries or relics. These are
  confirmed render-path omissions requiring a separate content/accessibility
  implementation, not successes of subtraction.
- **UI-04–10:** Broader recomposition remains unimplemented. In particular, long
  mission names/reward/requirement/hazard text need fully readable touch details,
  replacement needs visible cancellation, Results need all roster lines retrievable
  after Continue, and errors must not disappear on unrelated pointer release.
  Preserve costs, warning lifetime and consequences when executing the cleanup.
- **UI-11:** Thin 22–30-pixel desktop actions and 34-pixel compact Settings still
  require actual displayed-target/readability work, including touch on wide
  screens. Do not solve clutter by shrinking controls or hiding their labels.
- **UI-12–13:** Fresh native/browser/touch validation remains outstanding at normal
  and minimum canvas sizes, 1280×720, 390×844, the 719/720/721 breakpoint and short
  landscape. Cover first-use, dense roster/deep floors, expanded details, empty
  inventory, failed actions, foreclosure, save/recovery and ending. Replace stable
  captures in `docs/verification/`, use the shared capture/build tools, verify
  capture processes exit and run no-argument `publish.ps1` after implementation.
  Old screenshots establish neither present clipping nor successful interaction.

## Outcome

Largest clutter sources are repeated profile facts, permanent entry/help text,
global navigation on focused screens, oversized empty groups and duplicated daily
report narratives. Remove duplicate copies, raw trait icon keys, no-op actions,
obvious ribbon headings and inactive-system noise. Make explanations, historical
outcomes, progression metadata, conversion alternatives and detailed reports
contextual or deferred. Retain actionable costs, risk, eligibility, condition,
replacement consequences, urgent state and visible navigation. The TODO contains
only concrete unfinished cleanup; no UI implementation or restyling occurred.
