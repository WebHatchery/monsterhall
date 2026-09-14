use super::*;
use monsterhall::data::{GuildRoomData, MissionData, TowerFloorData};
use monsterhall::state::{
    CompanionJobState, CompanionSkillState, CompanionState, CompanionWorkHistoryState,
    ContractState, ContractStatus, EggIncubationState, ExpeditionPriority, ExpeditionState,
    GameState, OpeningChapterStep, PlayerTownState, ResourcesState, StoryProgressState,
};

/// The guild-hall card quotes what a companion's shift adds to the hall's
/// readiness; the contract desk scores bookings against the town's total. Those
/// were two copies of one formula and only the preview scaled by condition, so
/// resting someone before a demanding booking visibly changed the quoted number
/// and changed nothing that was scored.
/// A companion booked onto a contract cannot also be rostered elsewhere.
///
/// `resolve_contracts` runs first and skips everyone it serviced in the job
/// loop, so a double-booked companion did the contract and her other assignment
/// was silently thrown away — while the Guild Hall kept quoting her projected
/// gold and the Expedition Desk kept counting her stats into the party preview.
/// With only two guild-job slots, burning one on work the day cycle discards is
/// half the hall's income for that day.
/// Only an *accepted* booking reserves her. A pending offer she has merely been
/// pencilled against must not lock her out of the hall.
/// The other order of the same double booking, which the first fix missed.
///
/// `assign_monster_to_room` refuses a companion who is already booked, but
/// booking a companion who is already working the hall was still allowed — and
/// `resolve_day` settles the contract first and discards her shift, so the guild
/// job slot was held by somebody whose work would never happen. Refusing the
/// booking would be wrong: she can serve the contract perfectly well. It is the
/// slot that is wasted, so the slot goes back.
/// A companion changing species has to be written down somewhere the player can
/// still read tomorrow.
///
/// Mutation text went only to `roster_updates`, which lives on the Day Results
/// screen in a box that holds about seven lines and is never extended into
/// `event_log`. With a full roster the announcement was clipped away and then
/// lost, so the player would find a different species on the roster with nothing
/// anywhere to say when or why — for the one system the whole corruption
/// mechanic exists to drive.
/// A save written before `party_size` and `town_job_limit` existed loads with
/// both at zero, and zero does not mean "no limit" — both gates read
/// `count >= limit`, so it means *nobody may ever be sent on an expedition or
/// given a guild-room shift again*. The save is structurally valid, so the
/// reference check waves it through, and the campaign is left able to end days
/// and nothing else.
///
/// Same shape as the saved display resolution that came back as `0x0`: a
/// `#[serde(default)]` field trusted verbatim. That one was repaired at load and
/// this one was not.
/// The same trap one level down: a companion loaded at rank zero.
///
/// Rank 0 is not a rank the game can produce, but it is what a save predating
/// the field deserializes to — and it is quietly ruinous. She fails every
/// contract, satisfies no floor's roster gate, and is paid the understrength
/// rate on every shift she works, for the rest of the campaign.
/// A limit the guild has *grown* past its baseline must survive the repair.
/// `town_job_limit` climbs through `passive_modifiers.town_job_limit_flat`, so
/// clamping it back to the configured value would quietly demolish every
/// worker-limit building the player bought.
/// Saving and loading a campaign in progress must not quietly drop anything.
/// There was no round-trip guard at all; this is the one that would notice a new
/// state field arriving without its serde wiring.
/// The same promise, checked on charm's own path.
///
/// Charm odds were a `match` on room id in Rust until this pass, so nothing
/// could line them up against `trained_skill_ids` — a room could advertise charm
/// and never teach it, or teach it without saying so, and the only way to find
/// out was to read the match arm.
/// Every skill has to count towards what a companion is worth keeping.
///
/// This sum was written out longhand in three places against the five skills
/// that existed at the time. The wage was fixed once; the hatchery's release
/// recommendation and the validation policy's service score were still counting
/// five, and both of those choose **who gets released** — so training recovery
/// or bargaining made a companion cheaper to throw away and more expensive to
/// keep at the same time.
/// Refining is the only way to *make* a better egg rather than find one, and it
/// used to stop at rank 3 — a literal left behind when the ladder grew to five.
/// Ranks 4 and 5 earn 7x and 10x, so the two ranks that matter most were the two
/// the refinery refused to reach.
/// And it must still refuse at the top, or refining becomes an infinite ladder.
fn test_monster(trait_ids: Vec<String>) -> CompanionState {
    CompanionState {
        id: "monster_001".to_owned(),
        species_id: "slime_companion".to_owned(),
        name: "Mira".to_owned(),
        quality_rank: 1,
        stats: monsterhall::data::StatBlockData {
            power: 3,
            charm: 4,
            endurance: 5,
            instinct: 4,
        },
        trait_ids,
        current_job: CompanionJobState::Idle,
        skills: CompanionSkillState::default(),
        work_history: CompanionWorkHistoryState::default(),
        fatigue: 0,
        stress: 0,
        injury: 0,
        corruption: 0,
        bond: 0,
        reputation: 0,
    }
}

/// A companion who mutates into a stronger species has to become more expensive
/// to keep, or climbing the mutation tree is free power.
///
/// Wages were `quality_rank` plus skills — both properties of the egg she
/// hatched from — so a `gargoyle_stairwarden` at 10/4/10/6 cost exactly what a
/// `slime_companion` at 3/2/5/2 cost. The simulated guild funnelled 18 of 20
/// companions into one late species and never wanted a low tier again; nothing
/// on the ledger said the strong ones were expensive.
/// Capability has to be paid for with narrowness, or a high tier is strictly
/// better than a low one and there is never a reason to keep the low one.
///
/// A matching role pays the same to everybody; what differs is what working
/// *outside* that role costs. The weakest species pay nothing, the strongest pay
/// the full penalty.
/// Instability had three writers, all `saturating_add`, and no reduction path
/// anywhere in the game — so every mutation threshold was a latch and the range
/// above the deepest one was inert. A deliberate day of rest settles some of it,
/// and settles it *before* the day's mutation check, so resting her is how a
/// player holds a companion back from changing species.
///
/// Idling deliberately does not: standing around the hall recovers fatigue and
/// stress, but what the tower put in her costs a day of her work to undo.
/// Every authored mutation must actually fire in play, not merely validate.
///
/// The balance harness used to walk the whole tree by accident, because
/// instability only ever climbed. Now that a resting guild settles it, a
/// campaign tops out around 35 and everything authored at 60 and above — five of
/// the nine mutations, including both deep-species exits — is reached only by a
/// player who deliberately does not rest. That is the intended shape, and it
/// leaves the late tree with no coverage at all unless it is asked directly.
/// The campaign log was the only unbounded structure in the save: about twelve
/// and a half entries a day, never trimmed, measured at 4,586 by day 365 —
/// roughly 300KB of the JSON a web build writes into a localStorage quota that
/// every game on the same origin shares.
#[path = "tests/test_part_1.rs"]
mod test_part_1;
#[path = "tests/test_part_2.rs"]
mod test_part_2;
#[path = "tests/test_part_3.rs"]
mod test_part_3;
