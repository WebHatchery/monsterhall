# Windows UI Release Audit

Audit date: 2026-08-26. Scope: every player-facing screen in the Windows PC
candidate, reviewed against deterministic captures at 1280x720, 1600x900, and
1920x1080 plus the shared input, button, paging, scrolling, and error paths.

## Cross-screen findings

- All actions required by the opening and repeatable management loop have visible
  tap/click targets. Keyboard shortcuts are supplementary and are not named as the
  required route in player-facing copy.
- Primary, secondary, and utility buttons share normal, hover, pressed, border,
  text, and disabled colors. The pointer hit rectangle matches the complete
  drawn control; no decorative label is used as the only target.
- Single-line button labels are width-measured and end in an ellipsis rather than
  drawing through an adjacent control. Whenever a compact selector can truncate
  a floor, species, room, or request name, the selected-detail panel shows the
  full name and description.
- Errors appear beside the action area or in the shared settings/status band.
  Save/load failures retain their actionable path and are not replaced by a
  generic modal. Destructive actions keep the consequence visible until the
  player repeats the same control.
- Long collections have explicit paging or bounded scrolling: town roster,
  contract candidates, guild workers, expedition team, floor list, hatchery
  inventory, Journal log, and relic archive. Page calculations clamp after a
  collection shrinks and never land on an empty out-of-range page.
- The smallest dense assignment buttons are 24 pixels high with at least a
  six-pixel separation in the fixed desktop layouts. The controls are visible
  to touch and pointer users, but this is not being claimed as a 44-pixel
  mobile touch target or keyboard-focus implementation.

## Screen-by-screen review

| Screen | Primary path checked | Dense-state and recovery evidence |
| --- | --- | --- |
| Loading | Startup success and labeled load failure | Embedded native catalogs now make the one-executable package independent of the repository. |
| Main Menu | New Campaign, confirmation, Continue, Settings, Quit | Existing-save replacement requires a repeated visible click; Continue survives a separate packaged process. |
| Opening Chapter | Six exact named controls and hatch reveal Continue | Fixed starting resources cover the only mandatory purchase; the action-layer opening test reaches town. |
| Guild Hall | Priority button, debt payment, roster Profile/Rest/Idle, footer navigation | Multi-row roster paging reaches all 20 companions; large resource values have dedicated snapshot tiles. |
| Buildings | Category and building selection, Build, destination guidance | Prerequisite, affordability, build-limit, unlock, and repeatable-project status are distinct. |
| Guild Jobs | Room selection and Assign/Rest/Idle | Worker paging, projected output, training focus, work-history odds, and assignment errors remain inside their panels. |
| Contract Desk | Offer selection, Assign, Clear Assignment, Decline | Full/half/refused outcomes are distinct; missing requirements use full names; adjacent legends expand every compact code. |
| Hatchery | Visible Earlier/Later paging, egg review, hatch/conversion, replacement | Full-roster replacement names lost progress, blocked assignments, and the selected target before mutation. |
| Expedition Desk | Floor/mission/priority selection and Assign/Rest/Idle | Floor and roster paging reach the deepest route; costs, chance, injury, route surveys, relic insight, and hazard counters remain visible together. |
| Companion Profile | Full identity, skills, condition, traits, assignment, Release | Profile expands roster shorthand; release requires the same visible control twice and cannot empty the roster. |
| Journal | Priority route, guidance, visible Newer/Older event-log paging, relic paging | Long-log rendering only allocates visible rows; the log states when its authored retention bound has trimmed older entries. |
| Day Results | Continue To Town | Work, upkeep, contract, expedition, debt, event, and roster sections use bounded panels and state when additional lines were omitted. |
| Campaign Ending | Continue the Hall, Main Menu, Credits | The one-time ending, Crown Seed reward, credits transition, continued-play route, and completed-save label are exercised by packaged smoke and captures. |
| Settings | Fullscreen/windowed, all resolutions, Save, Main Menu, Quit, Close | The packaged four-process smoke persists every configured mode and reloads after quitting immediately after autosave. |

## Capture evidence

The release-candidate builder renders eleven dense and terminal scenes at each
of the three desktop sizes (33 packaged captures). The retained candidate set in
`docs/verification/` covers a crowded town, paged contracts, deep expedition,
paged relic archive, and full-roster replacement at 1920x1080; the Contract Desk
legend was additionally inspected at 1280x720 before the retained candidate was
regenerated. Capture state is isolated from player persistence and uses unique
names from the authored species name pools.

The harness forces a deterministic windowed framebuffer. It therefore proves
windowed layout and exercises fullscreen mode transitions, but it does not prove
physical-monitor DPI behavior, OS-level alt-tab/sleep, or multi-monitor placement.
Those remain explicit compatibility tests for the release owner rather than
being inferred from screenshots.

The narrow-viewport capture pass also exercises the compact touch renderer at
390x844. It keeps the required navigation, hatchery action, settings entry, and
Journal Older/Newer paging controls visible in
`docs/verification/ui_hatchery_mobile.png` and
`docs/verification/ui_journal_mobile.png`.
