# Monsterhall

Monsterhall is a fantasy guild management sim about running a guild hall beside a tower too lethal for ordinary adventurers to explore alone.

The game is about daily assignment choices: who works the hall, who rests, who supports expeditions, what to build, which contracts to accept, and how to keep growth ahead of debt and danger.

## Gameplay

- Hatch and grow a roster of monster companions.
- Assign companions to guild work, contracts, expeditions, or recovery.
- Earn gold, arcane residue, materials, eggs, and relics.
- Expand guild rooms, unlock species, and improve the surrounding outpost.
- Balance fatigue, stress, injury, instability, and debt milestones.
- Send teams into the tower for resources, discoveries, and new opportunities.

## Goal

Build the only guild capable of surviving the tower by proving that monster companions make impossible exploration practical.

## Controls

Day Results lets the player review the day's earnings, operating costs, expedition
outcomes, debt and contracts before continuing to Town. The financial summary leads;
roster and event reports support it, and inactive expedition results stay out of the
way. Continue is the primary touch action, with save errors alongside it. Roster
and event reports below the summary indicate when entries overflow; access to
those omitted entries remains outstanding.

- Tap or click: use the visible interface and make assignments, page lists, and recover from errors.
- Escape (or the Menu button): open the menu — Resume, Settings (volume, fullscreen), Window Size, Save Campaign, Exit to Menu, Exit Game. Escape also closes the Window Size sheet.

At roster capacity, Review opens a dedicated hatchery comparison: choose an egg
outcome and a companion, inspect the comparison and assignment warnings, then
replace or return to the egg inventory. The desktop comparison uses the available
width for the roster at both 1920x1080 and the 1280x720 minimum.

## Current Scope

Playable management campaign with hatching, assignments, daily results, expeditions, contracts, debt progression, rooms, species, and events.

- 18 recruitable monster species with authored girl and boy portraits.
- 34 adventurer requests, including reputation-gated multi-part request chains.
- Request-chain cards show their current step and the next commission at the desk.
- 7 illustrated patron archetypes, with a distinct patron for each deep request chain.
- Deep contract, expedition, and archive layouts are verified at 1280x720 as well
  as the full reference desktop resolution.
- 39 tower floors with discoveries, hazards, route surveys, relics, and floor artwork.
- Floors 26-39 have location-specific expedition encounters; the first four react
  to their new specialist creatures.
- Post-core expeditions require material supplies and reward teams that bring species,
  traits, or roles suited to each floor's hazards; roster cards name each adventurer's
  applicable counters before assignment.
- Named relics enter a permanent Journal archive and provide a small familiarity
  benefit when the guild returns to their source floor; every archived find remains
  readable through visible Previous and Next controls.

## Documentation

- `monsterhall_gdd.md` — the game design document.
- `docs/UI_STYLE_GUIDE.md` — layout, hierarchy, component behaviour, and copy rules.
- `docs/UI_THEME_SHEET.md` — palette, mood, and colour semantics.
- `assets/images/README.md` — backdrop and icon-atlas asset notes.
- `TODO.md` — open gameplay, UI, data, and art work.
- `docs/PC_RELEASE_GUIDE.md` — Windows requirements, saves, troubleshooting, known issues, support, release notes, storefront draft, and rollback procedure.
- `docs/ASSET_AUDIT.md` — release-candidate image inventory and presentation findings.

## Windows saves

Native saves and settings are stored per Windows user under
`%LOCALAPPDATA%\WebHatchery\game_apps\monsterhall`. On first launch after the
change, an older `save.json` or `settings.json` beside the executable is copied
there and verified; the original is retained. The previous valid save is kept as
`save.json.bak` and restored automatically if the primary save is damaged.

## Companion inspection UI

At the 1920x1080 reference size and 1280x720 desktop minimum, Profile focuses
on choosing a companion's next assignment. The portrait anchors the left side;
one summary owns species, assignment, readiness and quality. Best Next Use
keeps the recommendation beside condition costs; Core Stats owns attributes
and trained skills. Traits form a compact unframed group. Release remains a
visible, separate action with confirmation feedback. Guild Hall cards and
paging remain the touch route to profiles; a sparse roster has no outer frame.
Trait labels use authored names in Profile, hatch reveals and replacement.

Campaign Ending and Credits focus on the completed story and attribution,
respectively. Each uses its screen heading once, with scene, completion day
and reward or credit lines below. At 1920x1080 and 1280x720, visible continuation
and return controls remain below the reading area; no required facts are hidden.

## Assignment screen focus

Choose a patron's offer, then compare one companion with the terms before
accepting. At 1920x1080 and 1280x720 the offer list and filtered roster flank
the comparison. On narrower screens switch between Offers, Terms and Team.
Tap a portrait to preview the match. Check the reward, deadline, penalty,
lost work and any half pay before assigning. Accepted offers show the current
worker and can be cleared. Scroll long lists and terms by wheel or swipe.
Full training and work records stay in Profile.

Guild Jobs focuses on choosing a room and comparing available workers. Room
training has one label; staffed rooms retain their projected output. Unstaffed
rooms show an absence message without a row of zero output. Empty worker groups
use a short unframed message, while occupied groups keep their assignment,
condition, preview, paging and touch controls.

## Daily decisions at 1920×1080 and 1280×720

Keep the hall painting open between today's objective and a single row of
companions. Tap the suggested destination or choose another desk below.
Tap a portrait for training and history, or rest a tired worker in place.
Keep cash, next upkeep and the debt deadline visible above End Day. Help
opens the ledger and guidance in place of the objective. Errors stay visible.
Use fewer companions per page at minimum size and keep paging below them.

Guild Jobs compares one room’s yield with the skills and condition of a
stable, paged worker list. Tap arrows to change rooms and use the actions
beside each portrait. Keep debt and the next charge above the room. In
Profile give the portrait and recommendation the most space, followed by
trait adjustments, training and relationships. Keep release feedback apart
from navigation. At minimum size use fewer rows and the same action columns.
Use the same bottom bar across the hall and management desks. Keep Guild
Hall first and highlight the current desk. End Day stays in the hall and
the expedition departure panel. At phone width keep the return to the hall
available while the hall supplies the full list of destinations.

Hatchery starts with the eggs even at capacity. Touch a row and inspect
one lineage, grade, readiness and price beside Hatch or Review. Change
lineages with arrows. At capacity compare one departure, its lost work and
price before Replace, or go Back to eggs. Use the same five-column target
list at minimum height. The reveal centers the new companion and Continue.
With no eggs, head straight to the Expedition Desk.

In Buildings, compare the selected illustration, requirements, effects,
limit and price. Only Projects explains repeatable work.

In Expeditions, choose a destination, assemble the party and weigh the
return against injury and supplies. Keep destinations, the illustrated
route and the party side by side at 1280x720 and above. On narrow screens
switch among those views. Scroll destinations and recruits by wheel or
swipe. Tap the route or a portrait for details. Compare the forecast and
work lost before assigning. Manage rest in the hall. Departure ends the day.
