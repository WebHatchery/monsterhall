use super::{
    companion_skill_value, required_skill_value, required_work_history_value, work_history_value,
    SKILL_IDS, WORK_HISTORY_IDS,
};
use monsterhall::state::{
    CompanionSkillState, CompanionWorkHistoryState, ContractHistoryRequirementState,
    ContractSkillRequirementState,
};

/// [`SKILL_IDS`] has to stay the whole list, not most of it.
///
/// Every site that needed all ten skills used to write them out by hand and
/// kept coming out five. The list fixes that only while it is complete, so
/// this fills each field with a distinct value and checks the list can see
/// every one of them: adding an eleventh skill without adding its id here
/// leaves a number this sum cannot reach.
#[test]
fn the_skill_list_reaches_every_field_of_a_companions_skills() {
    let skills = CompanionSkillState {
        scouting: 1,
        guarding: 2,
        hospitality: 4,
        crafting: 8,
        charm: 16,
        recovery: 32,
        bargaining: 64,
        navigation: 128,
        arcana: 256,
        strength: 512,
    };
    let seen: u32 = SKILL_IDS
        .iter()
        .map(|skill_id| companion_skill_value(&skills, skill_id))
        .sum();
    assert_eq!(
        seen, 1023,
        "SKILL_IDS does not name every field on CompanionSkillState."
    );
}

/// The same, for the requirement side the contract desk reads.
#[test]
fn the_skill_list_reaches_every_field_of_a_contracts_requirement() {
    let required = ContractSkillRequirementState {
        scouting: 1,
        guarding: 2,
        hospitality: 4,
        crafting: 8,
        charm: 16,
        recovery: 32,
        bargaining: 64,
        navigation: 128,
        arcana: 256,
        strength: 512,
    };
    let seen: u32 = SKILL_IDS
        .iter()
        .map(|skill_id| required_skill_value(&required, skill_id))
        .sum();
    assert_eq!(
        seen, 1023,
        "SKILL_IDS does not name every field on ContractSkillRequirementState."
    );
}

/// [`WORK_HISTORY_IDS`] has to stay the whole list too.
///
/// Same guard as the skills, for the sibling vocabulary that shipped a
/// five-placeholder summary against seven categories.
#[test]
fn the_work_history_list_reaches_every_field_a_companion_banks() {
    let history = CompanionWorkHistoryState {
        scouting_runs: 1,
        guard_duties: 2,
        hospitality_jobs: 4,
        craft_jobs: 8,
        contracts_completed: 16,
        recovery_shifts: 32,
        hatchery_assists: 64,
    };
    let seen: u32 = WORK_HISTORY_IDS
        .iter()
        .map(|category_id| work_history_value(&history, category_id))
        .sum();
    assert_eq!(
        seen, 127,
        "WORK_HISTORY_IDS does not name every field on CompanionWorkHistoryState."
    );
}

/// The same, for the requirement side the contract desk reads.
#[test]
fn the_work_history_list_reaches_every_field_a_contract_requires() {
    let required = ContractHistoryRequirementState {
        scouting_runs: 1,
        guard_duties: 2,
        hospitality_jobs: 4,
        craft_jobs: 8,
        contracts_completed: 16,
        recovery_shifts: 32,
        hatchery_assists: 64,
    };
    let seen: u32 = WORK_HISTORY_IDS
        .iter()
        .map(|category_id| required_work_history_value(&required, category_id))
        .sum();
    assert_eq!(
        seen, 127,
        "WORK_HISTORY_IDS does not name every field on ContractHistoryRequirementState."
    );
}
