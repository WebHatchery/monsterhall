//! Contract-desk offer generation.

use super::super::contracts::request_template_available;
use super::*;

pub fn refresh_contracts(
    data: &GameData,
    game_state: &mut GameState,
) -> Result<ContractRefreshReport, String> {
    game_state
        .active_contracts
        .retain(|request| request.status.is_live());

    let mut candidate_templates = data
        .contracts
        .requests
        .iter()
        .filter(|template| {
            !game_state
                .live_contracts()
                .any(|request| request.template_id == template.id)
                && request_template_available(data, game_state, template)
        })
        .cloned()
        .collect::<Vec<_>>();
    candidate_templates
        .sort_by_key(|template| request_pressure_priority(data, game_state, template));
    candidate_templates.reverse();

    let active_request_limit = active_contract_limit(game_state);
    let mut report = ContractRefreshReport::default();
    let mut next_sequence = game_state.live_contract_count() + 1;
    for template in candidate_templates {
        if game_state.live_contract_count() >= active_request_limit {
            break;
        }
        let archetype = data
            .patron_archetypes
            .archetypes
            .iter()
            .find(|entry| entry.id == template.archetype_id)
            .ok_or_else(|| {
                format!(
                    "Contract '{}' references missing archetype '{}'.",
                    template.id, template.archetype_id
                )
            })?;

        if template.is_special && !game_state.story_progress.first_special_guest_seen {
            game_state.story_progress.first_special_guest_seen = true;
        }

        let mut candidate_request = ContractState {
            request_id: format!(
                "contract_{:03}",
                game_state.current_day as usize * 10 + next_sequence
            ),
            template_id: template.id.clone(),
            category: template.category.clone(),
            patron_tier_id: template.patron_tier_id.clone(),
            guest_name: story_text(
                &data.story_events.guest_name_template,
                &[("{archetype}", archetype.name.clone())],
            ),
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
            deadline_day: game_state.current_day
                + scaled_guest_deadline_days(data, game_state, &template),
            preparation_quality_required: template.preparation_quality_required,
            preparation_quality_bonus: template.preparation_quality_bonus,
            status: ContractStatus::Pending,
            assigned_monster_id: None,
            chain_depth: 0,
        };

        let candidate_reports = request_candidates(data, game_state, &candidate_request);
        let has_eligible_candidate = candidate_reports.iter().any(|(monster, _)| {
            contract_service_outcome(data, game_state, &candidate_request, monster)
                != ContractServiceOutcome::Refused
        });
        if !has_eligible_candidate {
            report.rejected += 1;
            continue;
        }

        price_contract_request(data, game_state, &mut candidate_request);

        game_state.active_contracts.push(candidate_request);
        report.generated += 1;
        next_sequence += 1;
    }

    Ok(report)
}
