//! Internal contract candidate module.

use crate::state::{CompanionState, ContractState};

/// Why this candidate cannot take this contract, as short gap badges.
///
/// Every skill and work-history axis comes from the engine's authoritative
/// naming/value tables, so the desk cannot hide a second blocker behind the
/// first one it happens to recognize.
pub fn blocked_candidate_summary(
    request: &ContractState,
    monster: &CompanionState,
) -> String {
    let mut parts = Vec::new();
    if monster.quality_rank < request.minimum_quality_rank.max(1) {
        parts.push(format!(
            "Star {}/{}",
            monster.quality_rank.max(1),
            request.minimum_quality_rank.max(1)
        ));
    }

    let skills = &request.required_skill_thresholds;
    for (skill_id, required, current) in [
        ("scouting", skills.scouting, monster.skills.scouting),
        ("guarding", skills.guarding, monster.skills.guarding),
        (
            "hospitality",
            skills.hospitality,
            monster.skills.hospitality,
        ),
        ("crafting", skills.crafting, monster.skills.crafting),
        ("charm", skills.charm, monster.skills.charm),
        ("recovery", skills.recovery, monster.skills.recovery),
        ("bargaining", skills.bargaining, monster.skills.bargaining),
        ("navigation", skills.navigation, monster.skills.navigation),
        ("arcana", skills.arcana, monster.skills.arcana),
        ("strength", skills.strength, monster.skills.strength),
    ] {
        push_requirement_gap(
            &mut parts,
            crate::engine::format_skill_name(skill_id),
            current,
            required,
        );
    }

    let history = &request.required_work_history_thresholds;
    let banked = &monster.work_history;
    for category in crate::engine::WORK_HISTORY_IDS {
        push_requirement_gap(
            &mut parts,
            crate::engine::work_history_label(category),
            crate::engine::work_history_value(banked, category),
            crate::engine::required_work_history_value(history, category),
        );
    }

    parts.join(" | ")
}

fn push_requirement_gap(parts: &mut Vec<String>, label: &str, current: u32, required: u32) {
    if required > 0 && current < required {
        parts.push(format!("{label} {current}/{required}"));
    }
}
