# Monsterhall First PC Release — Human-Required Work

Audit date: 2026-08-26  
Scope: first public Windows PC release only; browser, Linux, macOS, console, and mobile work are excluded.

## Why a human is still required

Monsterhall is technically mature enough that the remaining calendar is governed by
judgment, ownership, identity, real-world testing, and irreversible release actions.
An AI agent can prepare options and execute implementation, but it cannot truthfully
decide what the game should mean, prove that people enjoy it, attest ownership of
assets, accept store contracts, hold tax/payment identities, safeguard signing keys,
or take responsibility for publishing a commercial product.

For the current Windows-only scope, **6–9 months is too high as a remaining estimate**.
Plan on **3–6 weeks to reach a release candidate** and **6–10 weeks for a more
confident first commercial release**, provided the human gates below are answered
promptly. Human playtesting and approvals—not coding throughput—are the critical path.

## Decisions needed before agent work can converge

The release owner should record these answers in the project before RC1.

### Release promise

- [ ] Confirm the store and format. Recommended narrow scope: itch.io, Windows
  10/11 x64, portable zip, English, mouse-first, single-player, offline.
- [ ] Confirm whether this is a free build, paid early access, or a complete paid
  first release.
- [ ] Choose the public version number and whether saves are promised to remain
  compatible across patches.
- [ ] Choose the minimum hardware/display promise. Current evidence covers desktop
  layouts at 1280x720, 1600x900, and 1920x1080, not every GPU or DPI configuration.
- [ ] Decide whether controller, keyboard-only navigation, localization, audio,
  achievements, an installer, and crash telemetry are explicitly out of scope.

### Creative finish line

- [x] Choose the positive campaign ending. The Hall Beyond the Crown now requires
  a successful floor-39 expedition, both final specialist requests, and payment
  of Founder's Due VII with no debt remaining.
- [ ] Approve final art direction and exact credits/attribution wording. The ending
  text, credits transition, and continue-after-victory behavior are implemented.
- [ ] Set a target first-playthrough length and acceptable ranges for failure,
  repetition, roster churn, and late-game surplus.
- [ ] Decide whether a silent release is an intentional aesthetic choice. There are
  no audio assets in the audited project; music and sound would add production and
  licensing work.
- [ ] Approve which existing portraits, silhouettes, backgrounds, icons, and UI
  density are release quality rather than placeholders.

These are human decisions because implementing an unapproved answer would silently
change the product, not merely finish it.

## Human playtesting

Automated simulations show mechanical reachability and balance invariants. They do
not show whether a human understands, enjoys, or tolerates a 365-day campaign.

### Internal owner playthroughs

- [ ] Complete one fresh campaign without developer shortcuts while narrating points
  of confusion and recording total playtime.
- [ ] Complete or substantially progress a deliberately weak/mistake-heavy campaign
  to judge recovery, foreclosure clarity, and fairness.
- [ ] Load an old save and verify that migration, resumed objectives, roster state,
  relics, contracts, and late-floor progress feel correct.
- [ ] Test every settings option, quit path, destructive action, error state, and
  positive/negative ending on the packaged build.
- [ ] Decide whether the all-simulations-hit-cap roster pattern and large late-game
  resource totals feel rewarding, trivial, or tedious in actual play.

### External usability sessions

- [ ] Recruit at least 5 people who have never seen Monsterhall for a first-30-minute
  usability test. Do not coach them except to resolve a true blocker.
- [ ] Recruit at least 3 management-sim players for multi-session or full-campaign
  testing.
- [ ] Include at least one tester using 1280x720 or a small laptop, one using Windows
  DPI scaling above 100%, and one with relevant visual/motor accessibility needs if
  those players are within the intended audience.
- [ ] Obtain informed consent before collecting recordings, logs, save files, email
  addresses, hardware details, or quotes.
- [ ] Ask testers to describe goals, risks, and next actions in their own words; do
  not rely only on satisfaction scores.
- [ ] Classify feedback into release blockers, patch candidates, and intentional
  design. Give the agent reproducible steps and save files for defects.
- [ ] Run a second confirmation round on RC1 after fixes. New players should be able
  to start, understand the daily loop, recover from mistakes, save/continue, and
  identify the campaign goal without coaching.

### Physical PC compatibility

- [ ] Run the exact packaged candidate on at least three physical Windows PCs,
  including integrated graphics and a non-development account.
- [ ] Test launch from Downloads, an itch app installation, a path containing spaces,
  a non-system drive, and a Windows username containing non-ASCII characters.
- [ ] Check SmartScreen/antivirus behavior, window/fullscreen switching, alt-tab,
  sleep/resume, multi-monitor use, DPI scaling, and save persistence after an update.
- [ ] Confirm acceptable CPU/GPU use, fan noise, memory growth, and input latency over
  a long session.
- [ ] Verify that uninstall/update behavior does not unexpectedly erase saves.

Humans are required here because physical diversity and subjective usability cannot
be certified by repository inspection or deterministic tests.

## Ownership, legal, and safety attestations

An AI agent may inventory files and draft documents. A human with authority over the
project must verify and approve the claims.

- [ ] Identify the owner and permitted commercial use of every image, font, icon,
  title treatment, generated asset, code dependency, sound, music track, trailer
  element, and marketing asset.
- [ ] Preserve source prompts, licenses, receipts, contracts, model/tool terms, and
  contributor permissions needed to support those rights.
- [ ] Add an appropriate project license or explicit all-rights-reserved notice.
  The audited repository has no root `LICENSE`, `COPYING`, `NOTICE`, or `CREDITS` file.
- [ ] Review the licenses and attribution obligations of `macroquad`, Serde,
  `macroquad-toolkit`, fonts, and all transitive dependencies used in the distributed
  executable.
- [ ] Approve the in-game credits and third-party notices for accuracy.
- [ ] Decide and disclose the game's content rating, themes, and any age restriction.
- [ ] Approve privacy language. If telemetry, crash reports, mailing lists, or
  playtest recordings are collected, obtain appropriate consent and publish the
  applicable policy.
- [ ] Approve the EULA/refund/support position required by the chosen storefront and
  jurisdiction; obtain professional advice where necessary.
- [ ] Ensure the title, logo, company/publisher name, and marketing claims do not
  knowingly infringe others or misrepresent features.

## Storefront and business actions

These actions require a real account holder and must not be delegated to an agent as
an autonomous final action.

- [ ] Create or select the itch.io account and exact `owner/game` target needed by
  `itch.json`.
- [ ] Accept storefront terms and complete identity, tax, payout, pricing, refund,
  currency, and two-factor-authentication setup.
- [ ] Choose price, launch discount if any, release date/time, visibility, community
  settings, donation settings, and whether free keys will be issued.
- [ ] Provide only the minimum publishing configuration to the agent. Keep passwords,
  2FA recovery codes, tax documents, payout data, Butler credentials, and private
  keys out of the repository and chat logs.
- [ ] Review and approve the store description, tags, screenshots, capsule/cover,
  trailer, system requirements, content disclosures, support link, and credits.
- [ ] Check every storefront claim against the final build. In particular, do not
  advertise browser support for this PC-only release even though the repository can
  build WebGL.
- [ ] Preview the private/draft page on desktop and mobile before making it public.

### Optional trust and signing decisions

- [ ] Decide whether to purchase a Windows code-signing certificate. This is a
  business cost and identity-verification decision, not an AI task.
- [ ] If signing, keep the private key and PIN in human-controlled secure storage or
  an approved secret manager. Authorize each release-signing operation.
- [ ] Submit false-positive reports to antivirus vendors when needed; an agent may
  prepare hashes and evidence, but the publisher must make the attestation.

## Marketing and community work

- [ ] Identify the audience and approve the one-sentence pitch in the publisher's
  own voice.
- [ ] Select truthful screenshots showing early, mid, and late play without exposing
  developer fixtures, placeholder names, or unreadable scaled text.
- [ ] Record representative gameplay for a trailer if one is required and approve
  its claims, pacing, music rights, and final edit.
- [ ] Decide whether to run a demo, creator outreach, press outreach, community post,
  mailing list, or launch event. None is technically required for an itch.io zip.
- [ ] Personally handle relationship-based outreach, keys, embargoes, promises,
  moderation expectations, and responses to players. An agent may draft messages,
  but should not impersonate the publisher or send them without authorization.

## Final release gate

The release owner must personally review and record all of the following:

- [ ] The candidate's filename, public version, SHA-256 checksum, build date, source
  commit, save version, and Windows support promise.
- [ ] Required automated checks and `publish.ps1` pass from a clean source state.
- [ ] RC1 was tested on clean/physical PCs and through the chosen launcher.
- [ ] A fresh campaign and an upgraded late-game save both work.
- [ ] The positive ending, foreclosure ending, credits, save location, settings,
  support path, and known issues are acceptable.
- [ ] Store page and package contain no secrets, private saves, personal information,
  unlicensed material, or unsupported claims.
- [ ] The rollback build and rollback procedure are available.
- [ ] No known P0 defect remains; accepted P1 issues are disclosed or scheduled.
- [ ] The exact candidate is approved without substituting a later untested build.

Only after this checklist is signed off should the human explicitly authorize the
public Butler push or upload and press the storefront's release/publish control.

## Release-day human actions

- [ ] Make the approved page/build public.
- [ ] Immediately install/download it as a customer would and perform a short launch,
  new-game, save, quit, and continue smoke test.
- [ ] Verify price, payment/download flow, channel/platform labels, version, file,
  screenshots, support links, and public visibility.
- [ ] Publish only pre-approved announcements and links.
- [ ] Monitor the first reports, downloads, crashes, antivirus warnings, payment
  issues, and save failures; preserve affected saves and exact build versions.
- [ ] Invoke rollback if a P0 issue appears. Do not patch forward under pressure
  without rebuilding and smoke-testing a new immutable candidate.

## First two weeks after release

- [ ] Acknowledge support requests and privacy/security reports promptly.
- [ ] Triage by severity: data loss/security, cannot launch/progress, serious rules
  defect, presentation/usability, enhancement.
- [ ] Approve hotfix scope and regression risk; avoid combining unrelated polish with
  emergency fixes.
- [ ] Re-test save compatibility and the old release candidate before each patch.
- [ ] Review refunds, playtime reports, ending reach, recurring confusion, and player
  sentiment without treating a small sample as statistically definitive.
- [ ] Decide after real evidence whether audio, controller support, localization,
  Steam, more content, or campaign retuning belongs in the next milestone.

## Human-side definition of done

The human work is complete when the release owner can honestly state:

1. This exact Windows build is the game intended for the first release.
2. Real new players can understand and play it, and physical target PCs can run it.
3. The ending, length, difficulty, art, copy, audio decision, and known issues are
   acceptable creative choices.
4. The publisher has the right to distribute every included and advertised element.
5. Store, tax, payout, privacy, rating, pricing, support, and signing decisions were
   made by an authorized person.
6. Saves survive normal launch, update, and recovery scenarios.
7. The storefront accurately represents the final candidate.
8. A rollback and post-release support plan exist.
9. The public release was explicitly authorized by a human after reviewing the final
   checksum—not inferred from a request to prepare or stage it.
