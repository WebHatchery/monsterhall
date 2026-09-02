# Positive Campaign Ending Proposal

Implementation status: implemented on 2026-09-02 following the explicit request
to implement this proposal.

## Recommended finish line: The Hall Beyond the Crown

Trigger victory after all four conditions are true:

1. The Crown of the Worldroot (floor 39) has at least one successful expedition.
2. `crown_opening_audience`, the final cartographer/ward-envoy request, is completed.
3. `fourfold_anchor_protocol`, the final physician/bellwarden request, is completed.
4. The final `founders_due_7` debt milestone is paid and no debt remains.

This is the strongest first-release condition because it closes every major
promise the campaign already makes: master the full tower route, prove the two
late specialist lines in public work, and secure the hall's ownership. Merely
unlocking floor 39 can happen before the player has succeeded there; merely
paying the debt ignores the tower; requiring only one final request strands the
other authored endgame chain.

## Proposed presentation

The next resolved action that satisfies the final missing condition sets one
persistent `CampaignCompletionState` containing the completion day. It awards
the final reward exactly once, autosaves, and opens a dedicated full-screen end
card titled “The Hall Beyond the Crown.”

Draft scene copy:

> The last note is paid. The Crown answers without closing. At the foot of the
> impossible tower, Monsterhall no longer borrows its right to exist — it has
> become the reason the road remains open.

Visible buttons:

- **Continue the Hall** — returns to Town Overview. The campaign remains fully
  playable, but the ending never repeats and no reward can be claimed twice.
- **Return to Main Menu** — saves and returns to the menu.
- **Credits** — opens the approved credits/attribution screen.

The main menu should mark the save “Campaign Complete,” the Journal should
record the four requirements and completion date, and late-game priority copy
should always name the nearest unfinished condition.

## Proposed one-time reward

Use a ceremonial, non-balance-breaking reward: add a permanent event-log entry
and `crown_seed` discovery if not already present, but no large fungible resource
payout. The existing final request and debt rewards already pay for the work.

## Implemented test coverage

- Each condition alone and every three-of-four combination does not win.
- Completing the fourth condition wins once, records the day, and autosaves.
- Loading a completed campaign restores the completion flag and continue path.
- Further days, requests, debt checks, and floor runs do not replay the scene or
  duplicate the reward.
- Foreclosure remains terminal and cannot later become victory.
- A completed campaign cannot become foreclosed through continued play unless
  the owner explicitly chooses that post-ending rule.
- Both positive completion and foreclosure survive save migration and round-trip.

## Implementation record

The four-part condition, title, scene copy, one-time Crown Seed reward,
continue-after-ending behavior, and post-ending foreclosure immunity are now in
the game. Final release approval of the complete credits/attribution wording
remains tracked separately in `CREDITS_AND_LICENSE_REVIEW.md`.
