use super::*;
use crate::support::test_game_data;

fn floor(id: &str, requires: &[&str], required_surveys: u32) -> monsterhall::data::TowerFloorData {
    monsterhall::data::TowerFloorData {
        id: id.to_owned(),
        name: id.to_owned(),
        depth: 1,
        description: String::new(),
        difficulty: 10,
        requires_building_ids: Vec::new(),
        requires_surveyed_floor_ids: requires.iter().map(|id| (*id).to_owned()).collect(),
        required_surveys,
        required_roster: Vec::new(),
        mission_ids: vec!["resource_run".to_owned()],
        prep_cost: Default::default(),
        baseline_rewards: Default::default(),
        egg_species_entries: Vec::new(),
        relic_drop_ids: Vec::new(),
        hazard_tags: Vec::new(),
        hazard_countermeasures: Vec::new(),
        egg_grade_bonus: 0,
        corruption_pressure: 0,
    }
}

fn town_with(unlocked: &[&str]) -> PlayerTownState {
    PlayerTownState {
        unlocked_floor_ids: unlocked.iter().map(|id| (*id).to_owned()).collect(),
        ..Default::default()
    }
}

#[test]
fn surveys_accumulate_per_floor_and_by_mission_worth() {
    let mut town = PlayerTownState::default();

    record_floor_survey(&mut town, "floor_a", 1);
    record_floor_survey(&mut town, "floor_a", 2);
    record_floor_survey(&mut town, "floor_b", 1);

    assert_eq!(survey_count(&town, "floor_a"), 3);
    assert_eq!(survey_count(&town, "floor_b"), 1);
    assert_eq!(survey_count(&town, "floor_never_run"), 0);
}

#[test]
fn a_worthless_survey_records_nothing() {
    let mut town = PlayerTownState::default();

    record_floor_survey(&mut town, "floor_a", 0);

    assert!(town.floor_surveys.is_empty());
}

#[test]
fn a_floor_opens_only_once_its_chain_is_surveyed_deeply_enough() {
    let mut town = town_with(&["floor_a"]);
    let floors = [floor("floor_b", &["floor_a"], 2)];

    record_floor_survey(&mut town, "floor_a", 1);
    assert!(!chain_unlock_is_satisfied(
        &test_game_data(),
        &town,
        &floors[0]
    ));

    record_floor_survey(&mut town, "floor_a", 1);
    assert!(chain_unlock_is_satisfied(
        &test_game_data(),
        &town,
        &floors[0]
    ));
}

#[test]
fn every_prerequisite_floor_must_be_surveyed_not_just_one() {
    let mut town = town_with(&["floor_a", "floor_b"]);
    let deep = floor("floor_c", &["floor_a", "floor_b"], 1);

    record_floor_survey(&mut town, "floor_a", 5);
    assert!(!chain_unlock_is_satisfied(&test_game_data(), &town, &deep));

    record_floor_survey(&mut town, "floor_b", 1);
    assert!(chain_unlock_is_satisfied(&test_game_data(), &town, &deep));
}

/// The band gate: surveys alone do not open a floor whose building is unbuilt.
#[test]
fn a_required_building_still_gates_a_surveyed_floor() {
    let mut town = town_with(&["floor_a"]);
    let mut deep = floor("floor_b", &["floor_a"], 1);
    deep.requires_building_ids = vec!["route_map_chamber".to_owned()];
    record_floor_survey(&mut town, "floor_a", 3);

    assert!(!chain_unlock_is_satisfied(&test_game_data(), &town, &deep));

    town.constructed_building_ids
        .push("route_map_chamber".to_owned());
    assert!(chain_unlock_is_satisfied(&test_game_data(), &town, &deep));
}

/// Floors with no survey prerequisites keep their old behaviour exactly:
/// a building's `unlocks.floor_ids` is the only thing that opens them.
#[test]
fn a_floor_without_a_survey_chain_is_never_opened_by_this_path() {
    let mut town = town_with(&[]);
    let building_gated = floor("floor_b", &[], 1);
    record_floor_survey(&mut town, "floor_a", 99);

    assert!(!chain_unlock_is_satisfied(
        &test_game_data(),
        &town,
        &building_gated
    ));
}

#[test]
fn an_already_unlocked_floor_is_not_reopened() {
    let data_floors = vec![floor("floor_b", &["floor_a"], 1)];
    let mut town = town_with(&["floor_a", "floor_b"]);
    record_floor_survey(&mut town, "floor_a", 4);

    let opened = unlock_floors_for(&data_floors, &mut town);

    assert!(opened.is_empty());
    assert_eq!(town.unlocked_floor_ids.len(), 2);
}

/// One deep run can open a cascade when several floors share a prerequisite.
#[test]
fn one_sweep_opens_every_floor_the_chain_now_reaches() {
    let data_floors = vec![
        floor("floor_b", &["floor_a"], 2),
        floor("floor_c", &["floor_a"], 2),
        floor("floor_d", &["floor_a"], 9),
    ];
    let mut town = town_with(&["floor_a"]);
    record_floor_survey(&mut town, "floor_a", 2);

    let opened = unlock_floors_for(&data_floors, &mut town);

    assert_eq!(opened.len(), 2);
    assert!(town.unlocked_floor_ids.contains(&"floor_b".to_owned()));
    assert!(town.unlocked_floor_ids.contains(&"floor_c".to_owned()));
    assert!(
        !town.unlocked_floor_ids.contains(&"floor_d".to_owned()),
        "floor_d wants a deeper survey than has been earned"
    );
}

/// Mirrors `unlock_surveyed_floors` without needing a whole `GameData`.
fn unlock_floors_for(
    floors: &[monsterhall::data::TowerFloorData],
    town: &mut PlayerTownState,
) -> Vec<String> {
    let mut opened = Vec::new();
    for floor in floors {
        if town.unlocked_floor_ids.contains(&floor.id) {
            continue;
        }
        if !chain_unlock_is_satisfied(&test_game_data(), town, floor) {
            continue;
        }
        town.unlocked_floor_ids.push(floor.id.clone());
        opened.push(floor.name.clone());
    }
    opened
}

/// A guild that routinely runs a deep floor has walked every floor above it,
/// so those count as known. Without this a shallow floor that is never the
/// best available run stalls the whole chain beneath it.
#[test]
fn deeper_running_credits_the_floors_walked_through() {
    let data = test_game_data();
    let mut town = PlayerTownState::default();

    // Nobody has ever made the Lamp Gallery the destination...
    assert_eq!(survey_count(&town, "lamp_gallery"), 0);
    // ...but the guild runs the Molten Baths, far below it, constantly.
    record_floor_survey(&mut town, "floor_2_molten_baths", 6);

    assert_eq!(
        route_survey_count(&data, &town, "lamp_gallery"),
        6,
        "running a deeper floor should count as knowing the shallower ones"
    );
    // Depth still has to be earned: nothing credits a floor below the deepest run.
    assert_eq!(route_survey_count(&data, &town, "cinder_nursery"), 0);
}
