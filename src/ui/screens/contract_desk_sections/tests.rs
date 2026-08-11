use super::*;
use crate::state::{ContractHistoryRequirementState, ContractSkillRequirementState};

/// The gap badges must name every requirement that is blocking, not the
/// first five skills and first three histories.
#[test]
fn a_blocked_candidate_shows_every_requirement_she_is_short_of() {
    let request = ContractState {
        required_skill_thresholds: ContractSkillRequirementState {
            charm: 2,
            arcana: 3,
            strength: 1,
            ..ContractSkillRequirementState::default()
        },
        required_work_history_thresholds: ContractHistoryRequirementState {
            hatchery_assists: 3,
            craft_jobs: 2,
            contracts_completed: 1,
            ..ContractHistoryRequirementState::default()
        },
        ..ContractState::default()
    };
    let monster = CompanionState {
        quality_rank: 1,
        ..CompanionState::default()
    };

    let summary = blocked_candidate_summary(&request, &monster);

    for expected in [
        "Charm",
        "Arcana",
        "Strength",
        "Hatchery Assists",
        "Crafting Jobs",
        "Contracts Completed",
    ] {
        assert!(
            summary.contains(expected),
            "'{expected}' is blocking her and the desk does not say so: {summary}"
        );
    }
}

/// And the labels are the engine's, so a badge cannot call a requirement one
/// thing while the refusal reason calls it another.
#[test]
fn gap_badges_use_the_same_names_as_the_refusal_reasons() {
    for category in crate::engine::WORK_HISTORY_IDS {
        let label = crate::engine::work_history_label(category);
        let request = ContractState {
            required_work_history_thresholds: history_requiring(category),
            ..ContractState::default()
        };
        let monster = CompanionState {
            quality_rank: 1,
            ..CompanionState::default()
        };

        let summary = blocked_candidate_summary(&request, &monster);
        assert!(
            summary.contains(label),
            "'{category}' should appear as '{label}': {summary}"
        );
    }
}

fn history_requiring(category: &str) -> ContractHistoryRequirementState {
    let mut history = ContractHistoryRequirementState::default();
    match category {
        "scouting_runs" => history.scouting_runs = 1,
        "guard_duties" => history.guard_duties = 1,
        "hospitality_jobs" => history.hospitality_jobs = 1,
        "craft_jobs" => history.craft_jobs = 1,
        "contracts_completed" => history.contracts_completed = 1,
        "recovery_shifts" => history.recovery_shifts = 1,
        "hatchery_assists" => history.hatchery_assists = 1,
        other => panic!("unknown work-history category '{other}'"),
    }
    history
}
