//! Internal expedition supplies module.

use crate::data::{MissionData, ResourceAmountData, TowerFloorData};
use crate::state::{CompanionJobState, DayResolutionSummary, GameState};

/// The complete logistics bill for a planned run. Mission kit and floor kit
/// are independent: a rescue still needs stretchers, while a deep floor also
/// needs the rope, wards, filters, and porters that simply reaching it costs.
pub fn expedition_prep_cost(floor: &TowerFloorData, mission: &MissionData) -> ResourceAmountData {
    ResourceAmountData {
        gold: mission.prep_cost.gold.saturating_add(floor.prep_cost.gold),
        tower_materials: mission
            .prep_cost
            .tower_materials
            .saturating_add(floor.prep_cost.tower_materials),
        eggs: mission.prep_cost.eggs.saturating_add(floor.prep_cost.eggs),
        relics: mission
            .prep_cost
            .relics
            .saturating_add(floor.prep_cost.relics),
        arcane_residue: mission
            .prep_cost
            .arcane_residue
            .saturating_add(floor.prep_cost.arcane_residue),
    }
}

pub fn apply_expedition_prep_cost(
    game_state: &mut GameState,
    summary: &mut DayResolutionSummary,
    floor: &TowerFloorData,
    mission: &MissionData,
) {
    let cost = expedition_prep_cost(floor, mission);
    let gold_paid = game_state.resources.gold.min(cost.gold);
    let materials_paid = game_state
        .resources
        .tower_materials
        .min(cost.tower_materials);
    let residue_paid = game_state.resources.arcane_residue.min(cost.arcane_residue);

    game_state.resources.gold = game_state.resources.gold.saturating_sub(gold_paid);
    game_state.resources.tower_materials = game_state
        .resources
        .tower_materials
        .saturating_sub(materials_paid);
    game_state.resources.arcane_residue = game_state
        .resources
        .arcane_residue
        .saturating_sub(residue_paid);

    summary.expedition_prep_gold = gold_paid;
    summary.expedition_prep_materials = materials_paid;
    summary.expedition_prep_arcane_residue = residue_paid;
    summary.expedition_prep_shortfall = cost
        .gold
        .saturating_sub(gold_paid)
        .saturating_add(cost.tower_materials.saturating_sub(materials_paid))
        .saturating_add(cost.arcane_residue.saturating_sub(residue_paid));

    if gold_paid > 0 || materials_paid > 0 || residue_paid > 0 {
        summary.event_lines.push(format!(
            "Prepared {} at {} for {} gold, {} materials, and {} arcane residue.",
            mission.name, floor.name, gold_paid, materials_paid, residue_paid
        ));
    }

    if summary.expedition_prep_shortfall > 0 {
        let stress_penalty = 1 + summary.expedition_prep_shortfall / 10;
        for monster in &mut game_state.monsters {
            if matches!(monster.current_job, CompanionJobState::OnExpedition { .. }) {
                monster.stress = monster.stress.saturating_add(stress_penalty);
            }
        }
        summary.roster_updates.push(format!(
            "Thin expedition supplies added {} stress to the tower team.",
            stress_penalty
        ));
    }
}
