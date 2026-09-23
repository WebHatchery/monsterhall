//! Contract generation and qualification helpers.

use std::collections::HashSet;

use super::contracts::contract_follow_up_request;
pub use super::contracts::request_template_available;
use super::day_cycle::{
    apply_guild_job_progression, charm_training_bonus, companion_effectiveness_pct,
    preview_guild_job, scale_by_effectiveness,
};
use super::{
    active_situation_guest_bonus, apply_monster_relationship_gain, contract_partial_success,
};
use crate::data::{ContractData, GameData};
use crate::state::{
    CompanionJobState, CompanionState, ContractHistoryRequirementState,
    ContractSkillRequirementState, ContractState, ContractStatus, GameState, ResourcesState,
};

const MIN_ACTIVE_CONTRACTS: usize = 3;
const MAX_ACTIVE_CONTRACTS: usize = 6;

fn story_text(template: &str, replacements: &[(&str, String)]) -> String {
    let mut output = template.to_owned();
    for (token, value) in replacements {
        output = output.replace(token, value);
    }
    output
}

#[derive(Debug, Clone)]
pub struct ContractEligibilityReport {
    pub is_eligible: bool,
    pub failure_reasons: Vec<String>,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct ContractRefreshReport {
    pub generated: usize,
    pub rejected: usize,
}

#[derive(Debug, Default)]
pub struct ContractResolutionReport {
    pub serviced_monster_ids: HashSet<String>,
    pub generated_follow_ups: usize,
    pub completed: usize,
    pub failed: usize,
    pub expired: usize,
    pub declined: usize,
}

fn active_contract_limit(game_state: &GameState) -> usize {
    MIN_ACTIVE_CONTRACTS
        .saturating_add(game_state.monsters.len() / 5)
        .saturating_add(game_state.town.unlocked_room_ids.len().saturating_sub(1))
        .saturating_add(game_state.town.patron_tiers.len().saturating_sub(1))
        .saturating_add(game_state.town.constructed_building_ids.len() / 4)
        .saturating_add(active_situation_guest_bonus(game_state) as usize)
        .min(MAX_ACTIVE_CONTRACTS)
}

fn scaled_guest_deadline_days(
    data: &GameData,
    game_state: &GameState,
    template: &ContractData,
) -> u32 {
    let room_tier = request_room_tier(data, &template.requested_room_id);
    let reputation_pressure = game_state.town.patron_tiers.len().saturating_sub(1) as u32;
    let roster_pressure = (game_state.monsters.len() / 8) as u32;
    let tier_pressure = room_tier.saturating_sub(1);
    let pressure = reputation_pressure
        .saturating_add(roster_pressure)
        .saturating_add(tier_pressure);
    let reduction = pressure.min(3);
    template.deadline_days.saturating_sub(reduction).max(2)
}

fn request_pressure_priority(
    data: &GameData,
    game_state: &GameState,
    template: &ContractData,
) -> u32 {
    let room_tier = request_room_tier(data, &template.requested_room_id);
    let target_tier = game_state
        .town
        .unlocked_room_ids
        .iter()
        .map(|room_id| request_room_tier(data, room_id))
        .max()
        .unwrap_or(1);
    let tier_fit_bonus = 40u32.saturating_sub(room_tier.abs_diff(target_tier) * 12);
    let reward_score = template.reward.gold / 4 + template.reward.arcane_residue;
    let special_bonus = if template.is_special { 18 } else { 0 };
    let pressure_bonus = active_contract_limit(game_state) as u32 * 3;

    let base = room_tier
        .saturating_mul(35)
        .saturating_add(tier_fit_bonus)
        .saturating_add(reward_score)
        .saturating_add(special_bonus)
        .saturating_add(pressure_bonus);

    // How often this patron shows up at all. `spawn_weight` is authored on every
    // archetype and validated to be positive, and until now decided nothing —
    // a Tower Scholar at weight 3 crowded onto the board exactly as readily as a
    // Curious Local at 10. Scaling the priority is the deterministic reading of
    // the field: rarer patrons lose ties and drop off a full board first.
    //
    // A weighted random draw was tried instead and rejected. It is the more
    // literal reading of "spawn weight", but the campaign is tuned around a
    // best-first board, and flattening it cost enough income that the guild
    // stopped reaching its final debt milestone at all.
    let spawn_weight = data
        .patron_archetypes
        .archetypes
        .iter()
        .find(|entry| entry.id == template.archetype_id)
        .map(|archetype| archetype.spawn_weight)
        .unwrap_or(DEFAULT_SPAWN_WEIGHT);

    let weighted_base = base.saturating_mul(spawn_weight) / DEFAULT_SPAWN_WEIGHT;

    // A full late-game desk used to rank only by room, reward, and patron
    // frequency. The rare patrons who carry the final chains therefore sat
    // permanently below six repeatable common offers: satisfying their depth,
    // species, rank, and training gates still could not make them visible.
    // Depth is progression, not rarity. Add it after the frequency weighting so
    // newly reached work reaches the board while spawn weight continues to
    // order patrons competing at roughly the same stage.
    let progression_bonus = template.minimum_surveyed_depth.saturating_mul(20);
    weighted_base.saturating_add(progression_bonus)
}

/// The weight a patron carries when the catalogue is silent, and the divisor
/// that keeps a common patron's priority unchanged.
const DEFAULT_SPAWN_WEIGHT: u32 = 10;

fn request_room_tier(data: &GameData, room_id: &str) -> u32 {
    data.guild_rooms
        .rooms
        .iter()
        .find(|room| room.id == room_id)
        .map(|room| room.service_tier as u32)
        .unwrap_or(1)
}

/// What sending this companion to this booking would come to.
///
/// The three-line expression behind this existed in three places — the
/// assignment, the day's resolution, and the check that decides whether a
/// contract is worth offering at all — and the contract desk had a fourth,
/// shorter answer: eligible or blocked. So a companion who would have been
/// accepted and paid **half** was drawn as "Blocked" with a live Assign button
/// beside her, the assignment then succeeded, and the halving was discovered a
/// day later in the report. One function now, so the screen and the engine
/// cannot disagree about what a booking is worth.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContractServiceOutcome {
    /// She meets the booking's terms. It pays in full, unless the hall itself
    /// falls short of `preparation_quality_required` on the day.
    Full,
    /// She does not meet them, but she is close enough to be sent for half.
    Partial,
    /// The booking would refuse her.
    Refused,
}

pub fn contract_service_outcome(
    data: &GameData,
    game_state: &GameState,
    request: &ContractState,
    monster: &CompanionState,
) -> ContractServiceOutcome {
    if evaluate_contract_eligibility(data, game_state, request, monster).is_eligible {
        return ContractServiceOutcome::Full;
    }
    if meets_guest_hard_gates(data, game_state, request, monster)
        && contract_partial_success(data, game_state, request, monster)
    {
        return ContractServiceOutcome::Partial;
    }
    ContractServiceOutcome::Refused
}

pub struct ContractResolutionOutput<'a> {
    pub guild_job_gold: &'a mut u32,
    pub contract_gold: &'a mut u32,
    pub guild_job_arcane_residue: &'a mut u32,
    pub contract_updates: &'a mut Vec<String>,
    pub event_lines: &'a mut Vec<String>,
    pub roster_updates: &'a mut Vec<String>,
}

pub fn resolve_contracts(
    data: &GameData,
    game_state: &mut GameState,
    output: ContractResolutionOutput<'_>,
) -> ContractResolutionReport {
    let ContractResolutionOutput {
        guild_job_gold,
        contract_gold,
        guild_job_arcane_residue,
        contract_updates,
        event_lines,
        roster_updates,
    } = output;
    let resolved_day = game_state.current_day;
    let mut report = ContractResolutionReport {
        declined: std::mem::take(&mut game_state.resolved_contracts)
            .into_iter()
            .filter(|request| matches!(request.status, ContractStatus::Declined))
            .count(),
        ..ContractResolutionReport::default()
    };
    let mut remaining_requests = Vec::new();
    let mut follow_up_requests = Vec::new();
    let mut resolved_contracts = Vec::new();
    let charm_training_flat = charm_training_bonus(data, game_state);
    // Read before the bookings are taken out of the state, and before guild
    // jobs are resolved and their companions sent back to Idle: this is the
    // hall as it stood when the player ended the day, which is the figure the
    // contract desk showed them. Computing it per request inside the loop
    // reads a hall that has already been partly dismantled.
    let town_preparation = crate::engine::depth::hall_preparation_quality(data, game_state);
    let requests = std::mem::take(&mut game_state.active_contracts);

    for mut request in requests {
        match request.status {
            ContractStatus::Accepted => {
                let Some(monster_id) = request.assigned_monster_id.clone() else {
                    request.status = ContractStatus::Pending;
                    remaining_requests.push(request);
                    continue;
                };

                let Some(monster_index) = game_state
                    .monsters
                    .iter()
                    .position(|monster| monster.id == monster_id)
                else {
                    event_lines.push(story_text(
                        &data
                            .story_events
                            .guest_missing_assigned_companion_event_template,
                        &[("{guest}", request.guest_name.clone())],
                    ));
                    request.status = ContractStatus::Failed;
                    resolved_contracts.push(request);
                    report.failed += 1;
                    continue;
                };

                let outcome = contract_service_outcome(
                    data,
                    game_state,
                    &request,
                    &game_state.monsters[monster_index],
                );
                let partial_success = outcome == ContractServiceOutcome::Partial;
                let eligibility_report = evaluate_contract_eligibility(
                    data,
                    game_state,
                    &request,
                    &game_state.monsters[monster_index],
                );
                // `preparation_quality_required` is authored on 13 of 16
                // contracts and printed on the desk, and until now nothing read
                // it. It cannot gate the *booking*: a guild books its contracts
                // before it staffs its rooms — the policy at `policy.rs:22`
                // then `:24`, and a player in the same order — so the figure
                // reads zero at that moment and every demanding contract would
                // be refused outright. It bites here instead, on the day the
                // work is done, where the hall either was ready for it or was
                // not. Delivering under-prepared is a completion, not a
                // failure; it is worth half.
                let under_prepared = town_preparation < request.preparation_quality_required;
                if !eligibility_report.is_eligible && !partial_success {
                    event_lines.push(story_text(
                        &data.story_events.guest_failed_event_template,
                        &[
                            ("{guest}", request.guest_name.clone()),
                            ("{reason}", eligibility_report.failure_reasons.join(" ")),
                        ],
                    ));
                    game_state.resources.gold = game_state
                        .resources
                        .gold
                        .saturating_sub(request.penalty_gold);
                    request.status = ContractStatus::Failed;
                    resolved_contracts.push(request);
                    report.failed += 1;
                    continue;
                }

                let Some(room) = data
                    .guild_rooms
                    .rooms
                    .iter()
                    .find(|room| room.id == request.requested_room_id)
                else {
                    remaining_requests.push(request);
                    continue;
                };

                let monster = &mut game_state.monsters[monster_index];
                // Contracts were the last place the condition meters were
                // ignored: a companion the guild had run into the ground served
                // a booking exactly as well as a rested one, while the same
                // exhaustion visibly cut her guild-job and expedition output.
                let effectiveness_pct =
                    companion_effectiveness_pct(&data.config.day_cycle, monster);
                let reward_divisor = if partial_success || under_prepared {
                    2
                } else {
                    1
                };
                let scaled = |amount: u32| {
                    scale_by_effectiveness(amount / reward_divisor, effectiveness_pct)
                };
                let gold_reward = scaled(request.reward.gold);
                let residue_reward = scaled(request.reward.arcane_residue);
                game_state.resources.gold += gold_reward;
                game_state.resources.tower_materials += scaled(request.reward.tower_materials);
                game_state.resources.relics += scaled(request.reward.relics);
                game_state.resources.arcane_residue += residue_reward;
                *guild_job_gold += gold_reward;
                *contract_gold += gold_reward;
                *guild_job_arcane_residue += residue_reward;
                monster.fatigue = monster.fatigue.saturating_add(room.stamina_cost);
                monster.stress = monster
                    .stress
                    .saturating_add(if partial_success { 4 } else { 2 });
                let progression_update =
                    apply_guild_job_progression(monster, room, true, charm_training_flat);
                let relationship_request = if partial_success {
                    None
                } else {
                    Some(&request)
                };
                apply_monster_relationship_gain(
                    data,
                    monster,
                    relationship_request,
                    if partial_success { 1 } else { 2 },
                    if partial_success { 0 } else { 1 },
                );
                monster.current_job = CompanionJobState::Idle;
                report.serviced_monster_ids.insert(monster.id.clone());

                event_lines.push(story_text(
                    &data.story_events.guest_satisfied_event_template,
                    &[
                        ("{guest}", request.guest_name.clone()),
                        ("{companion}", monster.name.clone()),
                        ("{room}", room.name.clone()),
                    ],
                ));
                contract_updates.push(story_text(
                    &data.story_events.guest_completed_update_template,
                    &[
                        ("{guest}", request.guest_name.clone()),
                        ("{gold}", gold_reward.to_string()),
                        ("{residue}", residue_reward.to_string()),
                    ],
                ));
                roster_updates.push(story_text(
                    &data.story_events.guest_completed_roster_template,
                    &[
                        ("{companion}", monster.name.clone()),
                        ("{gold}", gold_reward.to_string()),
                    ],
                ));
                if partial_success {
                    contract_updates.push(format!(
                        "{} accepted a partial fulfillment; reputation holds, but the booking paid less.",
                        request.guest_name
                    ));
                } else if under_prepared {
                    contract_updates.push(story_text(
                        &data.story_events.guest_under_prepared_update_template,
                        &[
                            ("{guest}", request.guest_name.clone()),
                            ("{quality}", town_preparation.to_string()),
                            (
                                "{required}",
                                request.preparation_quality_required.to_string(),
                            ),
                        ],
                    ));
                }
                if let Some(progression_update) = progression_update {
                    roster_updates.push(progression_update);
                }
                if !partial_success {
                    if let Some(mut follow_up) =
                        contract_follow_up_request(data, game_state, &request)
                    {
                        price_contract_request(data, game_state, &mut follow_up);
                        follow_up_requests.push(follow_up);
                    }
                }
                request.status = ContractStatus::Completed;
                if !game_state
                    .story_progress
                    .completed_contract_template_ids
                    .contains(&request.template_id)
                {
                    game_state
                        .story_progress
                        .completed_contract_template_ids
                        .push(request.template_id.clone());
                }
                resolved_contracts.push(request);
                report.completed += 1;
            }
            ContractStatus::Pending if request.deadline_day <= resolved_day => {
                game_state.resources.gold = game_state
                    .resources
                    .gold
                    .saturating_sub(request.penalty_gold);
                contract_updates.push(story_text(
                    &data.story_events.guest_expired_update_template,
                    &[
                        ("{guest}", request.guest_name.clone()),
                        ("{gold}", request.penalty_gold.to_string()),
                    ],
                ));
                event_lines.push(story_text(
                    &data.story_events.guest_expired_event_template,
                    &[
                        ("{guest}", request.guest_name.clone()),
                        ("{gold}", request.penalty_gold.to_string()),
                    ],
                ));
                request.status = ContractStatus::Failed;
                resolved_contracts.push(request);
                report.expired += 1;
            }
            ContractStatus::Pending => remaining_requests.push(request),
            // Swept a day after they resolved, which is what gives the player a
            // turn to read the outcome on the contract desk.
            ContractStatus::Completed | ContractStatus::Failed | ContractStatus::Declined => {}
        }
    }

    report.generated_follow_ups = follow_up_requests.len();
    remaining_requests.extend(follow_up_requests);
    game_state.active_contracts = remaining_requests;
    game_state.resolved_contracts = resolved_contracts;
    report
}

/// Price a booking against the ordinary room shift it displaces.
///
/// Contract gold used to stay at its day-one authored amount while room income
/// multiplied with rank, patrons, skills, buildings and depth. By the end of a
/// campaign a booking paid tens of gold against thousands for the same worker's
/// shift. Quote the best currently eligible companion at full condition, then
/// let resolution apply her real condition exactly once when she serves it.
pub fn price_contract_request(
    data: &GameData,
    game_state: &GameState,
    request: &mut ContractState,
) {
    let best_shift_gold = request_candidates(data, game_state, request)
        .into_iter()
        .filter(|(monster, _)| {
            contract_service_outcome(data, game_state, request, monster)
                != ContractServiceOutcome::Refused
        })
        .filter_map(|(monster, _)| {
            let mut ready_monster = monster.clone();
            ready_monster.fatigue = 0;
            ready_monster.stress = 0;
            ready_monster.injury = 0;
            data.guild_rooms
                .rooms
                .iter()
                .filter(|room| {
                    game_state.town.unlocked_room_ids.contains(&room.id)
                        && (game_state.current_day > 30 || room.id == request.requested_room_id)
                })
                .filter_map(|room| {
                    preview_guild_job(data, game_state, &ready_monster, &room.id)
                        .ok()
                        .map(|preview| preview.projected_gold)
                })
                .max()
        })
        .max()
        .unwrap_or(0);
    let progression_premium_pct = data
        .contracts
        .requests
        .iter()
        .find(|template| template.id == request.template_id)
        .map(contract_progression_premium_pct)
        .unwrap_or(100);
    let market_maturity_pct = contract_market_maturity_pct(best_shift_gold);
    let market_quote = u64::from(best_shift_gold)
        .saturating_mul(u64::from(
            data.config.day_cycle.contract_income_multiplier_pct,
        ))
        .saturating_mul(u64::from(progression_premium_pct))
        .saturating_mul(u64::from(market_maturity_pct))
        .div_ceil(100)
        .div_ceil(100)
        .div_ceil(100);
    request.reward.gold = request
        .reward
        .gold
        .max(u32::try_from(market_quote).unwrap_or(u32::MAX));
    let market_penalty = u64::from(request.reward.gold)
        .saturating_mul(u64::from(data.config.day_cycle.contract_penalty_pct))
        .div_ceil(100);
    request.penalty_gold = request
        .penalty_gold
        .max(u32::try_from(market_penalty).unwrap_or(u32::MAX));
}

/// Deep clients are paying for a capability the hall had to earn, not merely
/// buying another ordinary room shift. The two progression gates each add one
/// percentage point, capped independently so future content cannot turn a gate
/// typo into an unbounded payout. Ungated contracts stay exactly at 100%.
pub fn contract_progression_premium_pct(template: &ContractData) -> u32 {
    100u32
        .saturating_add(template.minimum_reputation.min(30))
        .saturating_add(template.minimum_surveyed_depth.min(30))
}

/// Mature rooms compound rank, skills, buildings, and reputation faster than
/// the authored contract pool changes. A late client adds up to ten
/// percent to the displaced-shift quote, but the first 250 gold and every
/// starter booking remain untouched. The 250-gold steps matter only once room
/// shifts are already mature; they keep contracts competitive without
/// recreating the blanket markup that compensated for unstaffed bookings.
pub fn contract_market_maturity_pct(best_shift_gold: u32) -> u32 {
    100u32.saturating_add(best_shift_gold.saturating_sub(250).div_ceil(250).min(10))
}

fn request_candidates<'a>(
    data: &GameData,
    game_state: &'a GameState,
    request: &ContractState,
) -> Vec<(&'a CompanionState, ContractEligibilityReport)> {
    game_state
        .monsters
        .iter()
        .map(|monster| {
            (
                monster,
                evaluate_contract_eligibility(data, game_state, request, monster),
            )
        })
        .collect()
}

fn room_name_by_id(data: &GameData, room_id: &str) -> String {
    data.guild_rooms
        .rooms
        .iter()
        .find(|room| room.id == room_id)
        .map(|room| room.name.clone())
        .unwrap_or_else(|| room_id.to_owned())
}

fn species_name_by_id(data: &GameData, species_id: &str) -> String {
    data.species
        .species
        .iter()
        .find(|species| species.id == species_id)
        .map(|species| species.name.clone())
        .unwrap_or_else(|| species_id.to_owned())
}

mod actions;
pub mod eligibility;
mod refresh;

pub use actions::{assign_monster_to_contract, clear_contract_assignment, decline_contract};
use eligibility::*;
pub use eligibility::{evaluate_contract_eligibility, work_history_label};
pub use refresh::refresh_contracts;
