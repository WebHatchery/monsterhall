# First 30-Minute Tap/Click Trace

Audit date: 2026-08-26. Scope: a clean Windows campaign through the opening and
the first repeatable days, using only visible tap/click targets.

## Action trace

| Step | Player-facing instruction or goal | Exact visible action | Result and recovery |
| ---: | --- | --- | --- |
| 1 | Begin a campaign | Click **New Campaign** | Creates and immediately saves a new campaign. A pre-existing campaign requires the same click a second time and explains that **Continue Campaign** preserves it. |
| 2 | Search the ruined hall | Click **Search The Ruins** | Advances to the hatchery discovery; no resources are spent. |
| 3 | Open the discovered room | Click **Open The Hatchery** | Adds the opening egg and advances. |
| 4 | Claim the egg | Click **Take The Egg** | Moves to the hatch scene; no separate keyboard confirmation exists. |
| 5 | Add the first companion | Click **Welcome Her**, then **Continue** on the reveal | Hatches the founder and visibly adds her to the roster. |
| 6 | Make the hall operational | Click **Build First Room** with its displayed cost | Starting resources always cover the fixed cost. The action cannot strand a clean campaign. |
| 7 | Complete the opening job | Click **Take First Contract** | Pays the displayed reward, records skill/work-history gains, initializes debt, seeds ordinary offers, and enters the Guild Hall. |
| 8 | Read today's immediate and campaign goals | Use the button in **Today's Priority**, then open **Journal** | The opening names all four victory requirements. Today's Priority starts with the achievable floor 3 route milestone, while the Journal records the full checklist. |
| 9 | Inspect a companion | Click **Profile** on her roster card | Full skill names, role, condition, assignment, traits, and Reputation explain the compact roster codes. **Guild Hall** returns to town. |
| 10 | Take reliable work | Click **Guild Jobs**, choose a room, then click **Assign** on a companion | The assignment card immediately changes state. **Idle** or **Rest** reverses the choice without ending the day. |
| 11 | Take patron work | Click **Contract Desk**, select an offer, review requirements, then click **Assign** | Full-pay, half-pay, and refused candidates are visually distinct. Missing requirements are spelled out; compact skill and work-history codes have an adjacent legend. **Clear Assignment** reverses a booking. |
| 12 | Plan a tower run | Click **Expedition Desk**, choose a floor, mission, and priority, then click **Assign** | Visible projections show supplies, success, salvage, injury risk, route progress, and applicable hazard counters. **Idle** removes a companion from the team. |
| 13 | Resolve the plan | Click **End Day** | The day report separates work, upkeep, expeditions, contracts, debt, events, and roster changes. A campaign with no companion cannot advance and names the required recovery action. |
| 14 | Return from the report | Click **Continue To Town** | Returns to the Guild Hall with the next day's priority and guidance. |
| 15 | Hatch a found egg | Click **Hatchery**, click **Review** on an egg, choose a species when offered, then click **Hatch** | Costs and possible outcomes are visible before commitment. At population cap, the screen requires an explicit replacement target and lists what progress will be lost. |
| 16 | Save or leave | Click **Settings**, then **Save Campaign**, **Main Menu**, or **Quit Game** | Manual save reports success/failure; **Main Menu** saves before leaving. The next process exposes **Continue Campaign** and restores the same day. |

## Findings and changes

- Every mandatory opening instruction names its exact visible button, and every
  step has a tap/click route. The packaged action smoke executes steps 1–10, 13–14,
  and 16 against the extracted executable, then relaunches and continues the
  same save.
- The first-day guidance previously used `Rep` and two-character skill/history
  codes without explaining them. Debt guidance now expands `Rep` to Reputation
  and points directly to **Profile**. Contract candidate cards now place a full
  data-driven code legend immediately above the roster.
- Starting resources cover the only mandatory opening purchase, and the opening
  action-layer regression test proves all six transitions reach town without an
  error. The sixty-day action-layer test guards the repeatable loop from phase
  dead ends.
- Destructive actions use a repeated visible click as confirmation: replacing a
  save, declining an offer, releasing a companion, and choosing a replacement
  at the roster cap all state the consequence before mutation.

This trace proves route availability and copy/action agreement. It does not
substitute for the release owner's uncoached first-time-player sessions; any
reproducible confusion from those sessions remains a P1 fix candidate.
