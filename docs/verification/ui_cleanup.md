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
Strict all-target Clippy is blocked by nine existing warnings: argument counts
in guest resolution, art, mobile cards, hatch reveal and Town footer; manual
division rounding and optional-value handling in mobile UI. These remain a TODO.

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
