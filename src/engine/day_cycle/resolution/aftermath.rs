//! End-of-day costs, special events, and small resolution helpers.

use super::*;

/// Charges the day's operating costs.
///
/// `forecast` is taken before the day resolves, because wages scale with skills
/// and companions train during resolution — billing afterwards charged the
/// player for lessons learned the same morning, and the Town Overview had
/// already quoted the pre-training figure.
pub(super) fn apply_daily_upkeep(
    game_state: &mut GameState,
    summary: &mut DayResolutionSummary,
    forecast: &UpkeepForecast,
) {
    let total_upkeep = forecast.total_gold;
    if total_upkeep == 0 {
        return;
    }

    let paid = game_state.resources.gold.min(total_upkeep);
    game_state.resources.gold = game_state.resources.gold.saturating_sub(paid);
    let shortfall = total_upkeep.saturating_sub(paid);
    summary.upkeep_wage_gold = forecast.wage_gold;
    summary.upkeep_cleaning_gold = forecast.cleaning_gold;
    summary.upkeep_maintenance_gold = forecast.maintenance_gold;
    summary.upkeep_gold = paid;
    summary.upkeep_shortfall = shortfall;

    if shortfall == 0 {
        summary.debt_updates.push(format!(
            "Paid {} gold in upkeep: {} wages, {} supplies, {} repairs.",
            paid, forecast.wage_gold, forecast.cleaning_gold, forecast.maintenance_gold
        ));
        return;
    }

    let stress_penalty = 1 + shortfall / 75;
    for monster in &mut game_state.monsters {
        monster.stress = monster.stress.saturating_add(stress_penalty);
    }
    summary.debt_updates.push(format!(
        "Upkeep cost {} gold, but only {} was paid. Shortfall {} stressed the roster by {}.",
        total_upkeep, paid, shortfall, stress_penalty
    ));
}

pub(super) fn display_room_niche(niche: &str) -> &str {
    match niche {
        "comfort" => "hospitality",
        "performance" => "reception",
        "hatchery" => "hatchery care",
        "corruption" => "hazard support",
        other => other,
    }
}

pub(crate) fn ensure_active_expedition(game_state: &mut GameState, floor_id: &str) {
    if game_state.active_expedition.is_none() {
        game_state.active_expedition = Some(ExpeditionState {
            expedition_id: "expedition_001".to_owned(),
            floor_id: floor_id.to_owned(),
            mission_id: "resource_run".to_owned(),
            priority: ExpeditionPriority::Balanced,
            assigned_monster_ids: Vec::new(),
        });
    }
}

pub(super) fn apply_special_day_event(
    data: &GameData,
    game_state: &mut GameState,
    summary: &mut DayResolutionSummary,
) {
    let Some(event) = select_special_event(data, game_state) else {
        return;
    };

    let mut gold_delta = 0i32;
    if let Some(cost) = &event.cost {
        let scaled_gold = scaled_special_event_gold(data, game_state, cost.gold);
        let gold_paid = game_state.resources.gold.min(scaled_gold);
        game_state.resources.gold = game_state.resources.gold.saturating_sub(gold_paid);
        game_state.resources.tower_materials = game_state
            .resources
            .tower_materials
            .saturating_sub(cost.tower_materials);
        game_state.resources.eggs = game_state.resources.eggs.saturating_sub(cost.eggs);
        game_state.resources.relics = game_state.resources.relics.saturating_sub(cost.relics);
        game_state.resources.arcane_residue = game_state
            .resources
            .arcane_residue
            .saturating_sub(cost.arcane_residue);
        gold_delta -= gold_paid as i32;
    }

    if let Some(reward) = &event.reward {
        let scaled_gold = scaled_special_event_gold(data, game_state, reward.gold);
        game_state.resources.gold = game_state.resources.gold.saturating_add(scaled_gold);
        game_state.resources.tower_materials = game_state
            .resources
            .tower_materials
            .saturating_add(reward.tower_materials);
        game_state.resources.eggs = game_state.resources.eggs.saturating_add(reward.eggs);
        game_state.resources.relics = game_state.resources.relics.saturating_add(reward.relics);
        game_state.resources.arcane_residue = game_state
            .resources
            .arcane_residue
            .saturating_add(reward.arcane_residue);
        gold_delta += scaled_gold as i32;
    }

    summary.special_event_count += 1;
    summary.special_event_gold_delta += gold_delta;
    summary.special_event_lines.push(event.text.clone());
    if let Some(situation_line) = start_town_situation_from_event(game_state, event) {
        summary.special_event_lines.push(situation_line);
    }

    if gold_delta > 0 {
        let line = format!("Special event windfall: +{} gold.", gold_delta);
        summary.debt_updates.push(line.clone());
        summary.special_event_lines.push(line);
    } else if gold_delta < 0 {
        let line = format!("Special event expense: {} gold.", gold_delta);
        summary.debt_updates.push(line.clone());
        summary.special_event_lines.push(line);
    }
}

pub(crate) fn scaled_special_event_gold(data: &GameData, game_state: &GameState, gold: u32) -> u32 {
    if gold == 0 {
        return 0;
    }
    let tier_index = game_state.town.patron_tiers.len().saturating_sub(1);
    let multiplier = data
        .config
        .day_cycle
        .special_event_gold_multipliers_pct
        .get(tier_index)
        .copied()
        .or_else(|| {
            data.config
                .day_cycle
                .special_event_gold_multipliers_pct
                .last()
                .copied()
        })
        .unwrap_or(100);
    u32::try_from(
        u64::from(gold)
            .saturating_mul(u64::from(multiplier))
            .div_ceil(100),
    )
    .unwrap_or(u32::MAX)
}
