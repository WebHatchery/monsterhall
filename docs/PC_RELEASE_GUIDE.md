# Monsterhall Windows Release Guide

Status: release-candidate draft, 2026-08-26. Claims marked **owner approval
required** are proposals, not final promises.

## Requirements and scope

- Platform: Windows 10 or Windows 11, 64-bit (**owner approval required**).
- Distribution: portable Windows zip on itch.io (**owner approval required**).
- Input: visible tap/click controls; keyboard shortcuts are optional and never required.
- Display: 1280x720 minimum, with authored layouts at 1280x720, 1600x900, and
  1920x1080. Windowed and fullscreen modes are available.
- Language: English only (**owner approval required**).
- Play: offline, single-player. No account, network connection, telemetry, or
  crash upload is required by the current build.
- Audio: the current build is intentionally silent; it exposes no nonfunctional
  volume controls (**creative approval required**).

CPU, GPU, RAM, storage, DPI, and broader Windows compatibility claims remain
unset until the exact candidate is tested on physical target PCs. The automated
evidence must not be turned into invented hardware requirements.

## Controls

Every campaign action is available through a visible tap/click control. Tap or
click buttons and cards to navigate, assign companions, choose tower plans,
manage eggs, page through lists, save, return to the main menu, and quit.
Use the visible Previous and Next controls for paged archives and rosters.

Escape opens Settings as an optional shortcut. No keyboard command is required
to start, play, recover, save, or exit the game.

## Save location and safety

Windows save files live under:

`%LOCALAPPDATA%\WebHatchery\game_apps\monsterhall`

The folder contains `save.json` and `settings.json` once those files have been
written, plus `save.json.bak` or `settings.json.bak` after a prior generation is
available. Each `.bak` file is the previous valid generation.
If `save.json` is missing or damaged, Monsterhall tries the backup, restores it,
and tells the player that recovery occurred.

Older builds wrote `save.json` and `settings.json` beside the executable or in
the launch working directory. When a new app-data file does not exist,
Monsterhall copies a valid legacy file to the durable location, reads it back,
and retains the original. It never deletes the legacy copy automatically.

Back up the entire folder before moving between versions. A newer save schema is
rejected by an older build with a visible version message rather than being
silently rewritten.

## Troubleshooting

### The game will not start

Extract the zip completely before launching `monsterhall.exe`. Try a path owned
by your Windows account, such as Documents or an itch app install. Record the
Windows version, GPU, exact package name, and whether antivirus or SmartScreen
displayed a warning. Do not disable security software merely to test the game.

### Continue Campaign is unavailable

Check the save folder above for `save.json` or `save.json.bak`. If upgrading from
an adjacent-save build, keep the old file where it is for one launch. Preserve
all save files before renaming or copying anything.

### A save error appears

Copy the full on-screen message. Check free disk space and permissions on the
per-user app-data folder. Preserve both the primary and `.bak` files. If the
backup is valid, copying it to `save.json` is the manual recovery path; work on a
copy rather than the only remaining file.

### The window is unreadable or opens in the wrong mode

Open Settings with its visible button (or Escape), select Windowed, and choose
1280x720, 1600x900, or 1920x1080. If settings are corrupt the game falls back to
the configured safe defaults and reports the load problem.

## Known issues before RC1

- The campaign has a permanent foreclosure ending but no approved positive
  ending. This is a release blocker awaiting the release owner's ending choice.
- Public version, final support promise, publisher/copyright wording, ownership
  credits, and itch.io target still require owner approval.
- Physical-PC, DPI, multi-monitor, sleep/resume, antivirus, and clean-VM checks
  have not yet been completed on an immutable candidate.
- Human first-30-minute and full-campaign playtests are still required.
- Automated long campaigns reach all 39 floors, but late economies commonly
  hit the 20-companion cap and accumulate large resource surpluses. Balance
  changes require explicit owner goals and human play evidence.

## Support report template

Include:

1. Monsterhall product/content/save versions shown in Settings.
2. Package filename and SHA-256 from the release manifest.
3. Windows version, display resolution, DPI scale, and GPU.
4. What you clicked, what happened, and what you expected.
5. Whether the problem repeats after restarting.
6. A screenshot of the full error, if safe to share.
7. A copy of the save folder only after removing personal information and
   agreeing to share it.

Never send passwords, store credentials, private keys, tax/payment information,
or unrelated files from the Windows profile.

## Changelog and release-notes draft

### Monsterhall 0.1.0 — first Windows candidate

Build a monster-run guild beside an impossible tower. Hatch and develop 18
companion species, staff four guild rooms, answer 34 authored requests, explore
39 tower floors, recover named relics, expand the outpost, and keep the
Founder's Due from ending the hall.

This candidate adds durable per-user Windows saves, safe migration from adjacent
legacy saves, rolling backup recovery, visible version diagnostics, Windows
executable metadata and icon, and an inspected release package with a SHA-256
checksum and machine-readable manifest.

The public version number and positive-ending copy are placeholders until owner
approval. Save schema 12 remains independently versioned.

## Storefront copy draft

### Short description

Run a monster guild at the foot of an impossible tower: hatch companions, staff
the hall, fulfil strange contracts, and build expedition teams that can survive
all 39 floors.

### Long description

Monsterhall is a tap/click-friendly fantasy management game about turning an abandoned
outpost into the only guild capable of making a cursed tower practical.

Each day is a choice between dependable work and dangerous growth. Train a
roster of unusual companions, match their strengths to patrons, prepare teams
for floor-specific hazards, recover eggs and relics, build new facilities, and
stay ahead of a debt that will not wait for your plans.

The campaign combines authored requests and story events with systemic roster
development. Deeper routes demand broader teams: fatigue, injury, stress,
instability, skills, traits, species, supplies, and route knowledge all shape
the next decision.

### Features

- 18 companion species with paired authored portraits.
- 39 illustrated tower floors with hazards, surveys, encounters, and relics.
- 34 authored requests, including multi-part patron chains.
- Guild work, contracts, expeditions, hatching, recovery, buildings, and debt.
- Tap/click campaign play with visible paging and recovery controls.
- Offline single-player play and durable local saves.

### Suggested tags

Management, Strategy, Fantasy, Simulation, Resource Management, Singleplayer,
Offline, Touch-Friendly, Mouse-Compatible.

### FAQ

**Is a keyboard required?** No. All required actions have visible tap/click controls.

**Is the game online?** No. The current build is offline and single-player.

**Where are saves stored?** In the per-user Windows app-data folder documented
above, with a rolling backup.

**Does it have sound or music?** The current candidate is silent; final wording
requires creative approval.

**Can I continue after the ending?** Yes. After The Hall Beyond the Crown, choose
Continue the Hall to return to Town Overview. The completion scene and Crown
Seed reward do not repeat.

### Content disclosures draft

Fantasy peril, debt/foreclosure pressure, monster characters, and references to
injury and magical instability. Final age/content wording requires owner review.

## Trailer shot list and copy

Target 45–60 seconds. Use a fresh candidate build and curated saves with varied,
non-placeholder companion names.

1. Title and one-line premise (3 seconds).
2. Town overview with the day's competing priorities (5 seconds).
3. Hatch reveal and roster growth (6 seconds).
4. Guild-room assignment and contract matching (8 seconds).
5. Expedition planning with visible hazard counters (8 seconds).
6. Three escalating floor artworks and a relic discovery (8 seconds).
7. Building/outpost progression and crowded late roster (7 seconds).
8. Approved positive-ending beat (5 seconds; unavailable until implemented).
9. Logo, Windows/itch.io call to action, approved version (4 seconds).

Candidate card: “Build the hall. Know your companions. Climb what ordinary
adventurers cannot.” Music, footage, logo, ratings, and storefront claims require
owner approval before export.

## Rollback procedure

1. Before release, record the approved candidate's Butler build number, source
   commit, manifest, checksum, save schema, and package in immutable storage.
2. Preserve the immediately previous known-good package and its equivalent data.
3. If a release blocker appears, make the affected channel private if needed and
   use the itch.io account holder's Butler dashboard/CLI to promote the recorded
   previous build. Do not rebuild “the same” version.
4. Confirm the restored package checksum matches its stored manifest.
5. Launch, load a save written by that build, save, quit, and continue.
6. Do not roll a save written by a newer schema into an older build. If the newer
   release changed save schema, pause distribution and provide explicit recovery
   guidance instead.
7. Record the incident, affected build numbers, player-data risk, and follow-up
   candidate. Public rollback/push remains a human-approved storefront action.
