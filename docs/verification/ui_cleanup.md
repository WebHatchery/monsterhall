# UI cleanup verification

Companion inspection: Profile gives identity, assignment, readiness and quality
one summary; recommendations and condition remain together, attributes stay in
Core Stats, and traits have a compact unframed group. Guild Hall removes the
outer frame only for sparse rosters, retaining cards and full-roster paging.

The shared capture wrapper rendered Profile and sparse/full Town at 1920x1080
and 1280x720. Screenshots replace the corresponding stable files in this folder.
The minimum-size Profile review found overlapping stat labels; stacking labels
above values corrected it in the refreshed capture. Replacement was also
captured at 1280x720: its existing crowded comparison still overlaps lower
controls, and hatchery layout tasks remain open. Capture processes exited.

Formatting and the source-size scan pass (largest Rust file: 779 lines).
Default publishing builds Windows and WebGL and deploys successfully to Preview.
Strict all-target Clippy now passes after grouping related output/context
arguments and drawing bounds, and using standard rounding/optional handling.
The full suite passes 238 tests with one existing simulation test ignored.

Limitations: native captures verify rendered layouts, not browser touch input.
Interactive touch, release confirmation and urgent profile states were not
exercised; existing action handlers and controls are unchanged.

The batched test run passed 237 tests with one simulation test ignored; its
text-catalog check found three newly unused labels, which were removed.
The targeted text-catalog rerun passes both checks after that correction.

Ending/credits: removed inner titles that repeated the screen headings and
moved the reading content upward. The 1920x1080 captures retain the complete
scene, completion day, reward, attribution and continuation/return buttons.
The full simulation suite was not repeated for these title/spacing-only edits.
The 1280x720 ending/credits captures also retain all text and controls without overlap. Final default Windows/WebGL Preview publishing succeeded; both capture processes exited. Browser interaction remains unverified.


## Assignment cleanup — September 2026

Contract candidates now show eligibility once, replace the current assignee's
button with status, and omit Assign for refused candidates. Half-pay/refusal
status takes precedence over Assigned so a deteriorating booking still warns.
Clear Assignment remains in the request detail and is also available in the
compact contract view. Guild Jobs removes repeated training Focus, uses short
unframed empty-group messages, and omits the extra zero-output row when unstaffed.

Strict all-target Clippy, formatting, and all four source-size/module-doc and
text-catalog checks pass for this batch. The preceding engine-context cleanup
passed the complete suite (238 passed, one existing ignored); simulations were
not repeated for presentation-only edits. Default publishing built Windows and
WebGL and deployed this batch to Preview successfully.

The shared hidden capture wrapper covered sparse/full Guild Jobs and basic/deep
Contracts. Native reference captures were limited by the desktop work area to
1920x1061; minimum captures are exactly 1280x720. The final minimum images replace
ui_guildhall.png, ui_guildhall_full.png, ui_contracts.png and
ui_contracts_deep_full.png. All capture processes exited.

In the published browser preview, a fresh campaign was advanced using visible
controls. At 1920x1080, Assign changed the candidate to Assigned and removed its
button. At 1280x720, Clear Assignment restored eligibility and Assign. Guild
Jobs assignment at 1280x720 restored projected output and changed the empty
worker-group message; Idle remained available. Existing dense text truncation,
full glossary clutter, routine status and footer issues remain in TODO.

The 390x844 browser layout also supports Assign followed by Clear Assignment,
with the duplicate Assign action absent for the current assignee. These checks
used browser clicks; physical touch input, late-game browser paging, and the
separate Profile/ending/release-confirmation scenarios remain unverified.

Fullscreen fix (2026-12-09): startup opened a borderless window at the saved
game resolution (1280x720 here) after the shared menu had entered fullscreen,
so Settings said fullscreen while the screen showed a small window. Only
1920x1080 is supported now; the window is created fullscreen and never resized.
Capture runs had also been flipping fullscreen on and off (the shared menu
applied the saved setting, then the capture undid it), which flashed the
desktop and clamped the hidden window to 1920x1061. Capture, smoke and headless
runs now build the toolkit capture window and never touch fullscreen. All
earlier captures, including the 1920x1061 and mobile images, were deleted.
The 29 ui_* scenes were recaptured with scripts/capture_web.ps1: the WebGL
build in headless Chrome at 1920x1080, with no OS window at any point. Each
scene seeds through Game::seed_capture_scene via a localStorage key; the
mainmenu scene now shows the real main menu instead of the town. Each scene
used to log "glBindTexture called with an already deleted texture": the font
atlas grew mid-frame. The UI font atlas is now prewarmed at startup and the
full 29-scene run logs no console errors. The main menu's Quit Game button
touches the bottom edge of the 1920x1080 frame (existing layout, not fixed).
