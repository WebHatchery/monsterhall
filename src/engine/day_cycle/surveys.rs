//! Floor surveys: how depth is earned.
//!
//! Buildings open a *band* of the tower. Running the floors of that band is what
//! opens the floors themselves — a twenty-five floor tower cannot mean
//! twenty-five buildings. A floor accumulates survey points every time an
//! expedition completes on it, and a deeper floor lists the floors it wants
//! surveyed plus how deeply, in `floors.json`.

use super::*;
use crate::state::FloorSurveyState;

/// Records one successful expedition against `floor_id`, worth the mission's
/// `survey_value`. Failed runs do not call this: reaching a floor is not the
/// same as bringing home a route the next party can trust.
pub(super) fn record_floor_survey(town: &mut PlayerTownState, floor_id: &str, survey_value: u32) {
    if survey_value == 0 {
        return;
    }
    if let Some(entry) = town
        .floor_surveys
        .iter_mut()
        .find(|entry| entry.floor_id == floor_id)
    {
        entry.surveys = entry.surveys.saturating_add(survey_value);
        return;
    }
    town.floor_surveys.push(FloorSurveyState {
        floor_id: floor_id.to_owned(),
        surveys: survey_value,
    });
}

/// Records the survey a finished expedition earned, worth whatever its mission
/// is worth. An unknown mission still counts for the default single point — the
/// party walked the floor either way.
pub(super) fn record_expedition_survey(
    data: &GameData,
    town: &mut PlayerTownState,
    expedition: &ExpeditionState,
    floor_id: &str,
) {
    let survey_value = data
        .missions
        .missions
        .iter()
        .find(|mission| mission.id == expedition.mission_id)
        .map(|mission| mission.survey_value)
        .unwrap_or(1);
    record_floor_survey(town, floor_id, survey_value);
}

pub(super) fn survey_count(town: &PlayerTownState, floor_id: &str) -> u32 {
    town.floor_surveys
        .iter()
        .find(|entry| entry.floor_id == floor_id)
        .map(|entry| entry.surveys)
        .unwrap_or_default()
}

/// True when every prerequisite floor is surveyed deeply enough and every
/// required building stands. Floors with no survey prerequisites are never
/// chain-unlocked by this path — a building's `unlocks.floor_ids` opens those.
fn chain_unlock_is_satisfied(
    data: &GameData,
    town: &PlayerTownState,
    floor: &crate::data::TowerFloorData,
) -> bool {
    if floor.requires_surveyed_floor_ids.is_empty() {
        return false;
    }
    floor
        .requires_surveyed_floor_ids
        .iter()
        .all(|required_id| route_survey_count(data, town, required_id) >= floor.required_surveys)
        && floor
            .requires_building_ids
            .iter()
            .all(|building_id| town.constructed_building_ids.contains(building_id))
}

/// Surveys credited towards knowing a floor, counting the floor itself and
/// anything deeper.
///
/// A party running the tenth floor walks the third to get there, so a guild that
/// routinely delves past a floor knows it whether or not that floor was ever the
/// day's destination. Without this a shallow floor that is never the best choice
/// stalls every floor beneath it forever — the chain is serial, and the planner
/// only ever picks the single most valuable run available.
fn route_survey_count(data: &GameData, town: &PlayerTownState, floor_id: &str) -> u32 {
    let Some(required_depth) = data
        .floors
        .floors
        .iter()
        .find(|floor| floor.id == floor_id)
        .map(|floor| floor.depth)
    else {
        return survey_count(town, floor_id);
    };

    data.floors
        .floors
        .iter()
        .filter(|floor| floor.depth >= required_depth)
        .map(|floor| survey_count(town, &floor.id))
        .max()
        .unwrap_or_default()
}

/// Opens every floor whose survey chain is now satisfied. Swept once per day so
/// it catches both the run that finished the survey and the building raised
/// afterwards. Returns one log line per floor opened.
pub(super) fn unlock_surveyed_floors(data: &GameData, town: &mut PlayerTownState) -> Vec<String> {
    let mut opened = Vec::new();
    for floor in &data.floors.floors {
        if town.unlocked_floor_ids.contains(&floor.id) {
            continue;
        }
        if !chain_unlock_is_satisfied(data, town, floor) {
            continue;
        }
        town.unlocked_floor_ids.push(floor.id.clone());
        opened.push(format!(
            "Survey notes from the floors above chart a way down to {}.",
            floor.name
        ));
    }
    opened
}

#[cfg(test)]
mod tests;
