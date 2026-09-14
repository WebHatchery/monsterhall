//! Town projects and temporary situations that alter daily pressure.

use crate::data::{EventData, GameData};
use crate::state::{GameState, TownSituationState};

pub fn complete_town_project_if_needed(
    data: &GameData,
    game_state: &mut GameState,
    building_id: &str,
) {
    let Some(building) = data
        .buildings
        .buildings
        .iter()
        .find(|building| building.id == building_id)
    else {
        return;
    };
    if matches!(building.category.as_str(), "project" | "prestige")
        && !game_state.town.completed_project_ids.contains(&building.id)
    {
        game_state
            .town
            .completed_project_ids
            .push(building.id.clone());
    }
}

pub fn town_project_count(data: &GameData, game_state: &GameState) -> u32 {
    let constructed_projects = game_state
        .town
        .constructed_building_ids
        .iter()
        .filter(|building_id| {
            data.buildings.buildings.iter().any(|building| {
                building.id == **building_id
                    && matches!(building.category.as_str(), "project" | "prestige")
            })
        })
        .count() as u32;
    constructed_projects.max(game_state.town.completed_project_ids.len() as u32)
}

pub fn tick_town_situations(game_state: &mut GameState) -> Vec<String> {
    let mut expired = Vec::new();
    for situation in &mut game_state.town.active_situations {
        situation.days_remaining = situation.days_remaining.saturating_sub(1);
        if situation.days_remaining == 0 {
            expired.push(format!("{} has passed.", situation.label));
        }
    }
    game_state
        .town
        .active_situations
        .retain(|situation| situation.days_remaining > 0);
    expired
}

pub fn start_town_situation_from_event(
    game_state: &mut GameState,
    event: &EventData,
) -> Option<String> {
    if event.situation_days == 0 {
        return None;
    }
    let label = event
        .situation_label
        .clone()
        .unwrap_or_else(|| event.text.chars().take(42).collect::<String>());
    if game_state
        .town
        .active_situations
        .iter()
        .any(|situation| situation.event_id == event.id)
    {
        return None;
    }
    game_state.town.active_situations.push(TownSituationState {
        event_id: event.id.clone(),
        label: label.clone(),
        days_remaining: event.situation_days,
        upkeep_pressure_pct: event.situation_upkeep_pressure_pct,
        guest_pressure_bonus: event.situation_guest_bonus,
    });
    Some(format!(
        "{label} will shape the next {} days.",
        event.situation_days
    ))
}

pub fn upkeep_pressure_pct(game_state: &GameState) -> u32 {
    game_state
        .town
        .active_situations
        .iter()
        .map(|situation| situation.upkeep_pressure_pct)
        .sum()
}

pub fn active_situation_guest_bonus(game_state: &GameState) -> u32 {
    game_state
        .town
        .active_situations
        .iter()
        .map(|situation| situation.guest_pressure_bonus)
        .sum()
}

