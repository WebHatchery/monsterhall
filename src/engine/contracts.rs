//! Shared contract-template rules used by the desk and the depth engine.
//!
//! Keeping template availability and follow-up construction here prevents the
//! contract desk from depending on depth calculations while depth calculations
//! depend on desk internals. Both callers now depend on this small rules
//! boundary instead of depending on one another.

use crate::data::{ContractData, GameData};
use crate::state::{
    CompanionState, ContractHistoryRequirementState, ContractSkillRequirementState, ContractState,
    ContractStatus, GameState, ResourcesState,
};

pub(crate) fn contract_follow_up_request(
    data: &GameData,
    game_state: &GameState,
    completed_request: &ContractState,
) -> Option<ContractState> {
    let completed_template = data
        .contracts
        .requests
        .iter()
        .find(|template| template.id == completed_request.template_id)?;
    let follow_up_id = completed_template.follow_up_request_id.as_deref()?;
    if game_state
        .live_contracts()
        .any(|request| request.template_id == follow_up_id)
    {
        return None;
    }
    let template = data
        .contracts
        .requests
        .iter()
        .find(|template| template.id == follow_up_id)?;
    if !request_template_available(data, game_state, template) {
        return None;
    }
    Some(request_from_template(
        data,
        game_state,
        template,
        completed_request.chain_depth + 1,
    ))
}

pub fn request_from_template(
    data: &GameData,
    game_state: &GameState,
    template: &ContractData,
    chain_depth: u32,
) -> ContractState {
    let archetype_name = data
        .patron_archetypes
        .archetypes
        .iter()
        .find(|archetype| archetype.id == template.archetype_id)
        .map(|archetype| archetype.name.clone())
        .unwrap_or_else(|| template.archetype_id.clone());
    ContractState {
        request_id: format!(
            "contract_{:03}_chain_{chain_depth}",
            game_state.current_day as usize * 10 + game_state.live_contract_count() + 1
        ),
        template_id: template.id.clone(),
        category: template.category.clone(),
        patron_tier_id: template.patron_tier_id.clone(),
        guest_name: data
            .story_events
            .guest_name_template
            .replace("{archetype}", &archetype_name),
        archetype_id: template.archetype_id.clone(),
        requested_room_id: template.requested_room_id.clone(),
        required_species_ids: template.required_species_ids.clone(),
        minimum_quality_rank: template.minimum_quality_rank,
        required_skill_thresholds: ContractSkillRequirementState {
            scouting: template.required_skill_thresholds.scouting,
            guarding: template.required_skill_thresholds.guarding,
            hospitality: template.required_skill_thresholds.hospitality,
            crafting: template.required_skill_thresholds.crafting,
            charm: template.required_skill_thresholds.charm,
            recovery: template.required_skill_thresholds.recovery,
            bargaining: template.required_skill_thresholds.bargaining,
            navigation: template.required_skill_thresholds.navigation,
            arcana: template.required_skill_thresholds.arcana,
            strength: template.required_skill_thresholds.strength,
        },
        required_work_history_thresholds: ContractHistoryRequirementState {
            scouting_runs: template.required_work_history_thresholds.scouting_runs,
            guard_duties: template.required_work_history_thresholds.guard_duties,
            hospitality_jobs: template.required_work_history_thresholds.hospitality_jobs,
            craft_jobs: template.required_work_history_thresholds.craft_jobs,
            contracts_completed: template
                .required_work_history_thresholds
                .contracts_completed,
            recovery_shifts: template.required_work_history_thresholds.recovery_shifts,
            hatchery_assists: template.required_work_history_thresholds.hatchery_assists,
        },
        reward: ResourcesState {
            gold: template.reward.gold,
            tower_materials: template.reward.tower_materials,
            eggs: template.reward.eggs,
            relics: template.reward.relics,
            arcane_residue: template.reward.arcane_residue,
        },
        penalty_gold: template.penalty_gold,
        deadline_day: game_state.current_day + template.deadline_days,
        preparation_quality_required: template.preparation_quality_required,
        preparation_quality_bonus: template.preparation_quality_bonus,
        status: ContractStatus::Pending,
        assigned_monster_id: None,
        chain_depth,
    }
}

pub(crate) fn request_template_available(
    data: &GameData,
    game_state: &GameState,
    template: &ContractData,
) -> bool {
    (!template.is_special || game_state.current_day >= 3)
        && guild_reputation(game_state) >= template.minimum_reputation
        && deepest_surveyed_depth(data, game_state) >= template.minimum_surveyed_depth
        && game_state
            .town
            .unlocked_room_ids
            .iter()
            .any(|room_id| room_id == &template.requested_room_id)
        && template.required_species_ids.iter().all(|species_id| {
            game_state
                .monsters
                .iter()
                .any(|monster| &monster.species_id == species_id)
        })
        && template
            .patron_tier_id
            .as_ref()
            .map(|tier_id| {
                game_state
                    .town
                    .patron_tiers
                    .iter()
                    .any(|entry| entry == tier_id)
            })
            .unwrap_or(true)
        && data
            .patron_archetypes
            .archetypes
            .iter()
            .any(|archetype| archetype.id == template.archetype_id)
}

fn guild_reputation(game_state: &GameState) -> u32 {
    game_state
        .monsters
        .iter()
        .map(|monster: &CompanionState| monster.reputation.max(0) as u32)
        .max()
        .unwrap_or_default()
}

fn deepest_surveyed_depth(data: &GameData, game_state: &GameState) -> u32 {
    data.floors
        .floors
        .iter()
        .filter(|floor| {
            game_state
                .town
                .floor_surveys
                .iter()
                .any(|survey| survey.floor_id == floor.id && survey.surveys > 0)
        })
        .map(|floor| floor.depth)
        .max()
        .unwrap_or_default()
}
