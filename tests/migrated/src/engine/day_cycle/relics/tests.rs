use super::*;
use crate::support::test_game_data;

fn floor<'a>(data: &'a GameData, id: &str) -> &'a monsterhall::data::TowerFloorData {
    data.floors
        .floors
        .iter()
        .find(|floor| floor.id == id)
        .expect("test floor should exist")
}

#[test]
fn a_floor_that_holds_a_relic_names_what_came_up() {
    let data = test_game_data();

    let line = relic_discovery_line(&data, floor(&data, "floor_2_molten_baths"), 1)
        .expect("a relic-bearing floor should name its find");

    assert!(!line.trim().is_empty());
}

#[test]
fn a_floor_with_no_relics_names_nothing() {
    let data = test_game_data();
    let bare = floor(&data, "floor_1_slick_cellars");
    assert!(bare.relic_drop_ids.is_empty());

    assert!(relic_discovery_line(&data, bare, 1).is_none());
}

/// Rotation must cover every relic a floor declares, or the second relic on
/// a two-relic floor is prose nobody ever sees.
#[test]
fn rotation_reaches_every_relic_a_floor_declares() {
    let data = test_game_data();
    let two_relic = floor(&data, "handlers_vault");
    assert_eq!(two_relic.relic_drop_ids.len(), 2);

    let seen: std::collections::HashSet<_> = (0..8)
        .filter_map(|day| relic_discovery_line(&data, two_relic, day))
        .collect();

    assert_eq!(
        seen.len(),
        2,
        "both relics should appear across successive days"
    );
}

/// Every relic a floor can drop has to be reportable, or the player collects
/// a number instead of an object.
#[test]
fn every_declared_relic_has_a_discovery_note() {
    let data = test_game_data();

    for floor in &data.floors.floors {
        for relic_id in &floor.relic_drop_ids {
            let relic = data
                .relics
                .relics
                .iter()
                .find(|entry| &entry.id == relic_id)
                .unwrap_or_else(|| panic!("floor '{}' drops unknown relic", floor.id));
            assert!(
                !relic.discovery_note.trim().is_empty(),
                "relic '{relic_id}' has no discovery note"
            );
        }
    }
}

#[test]
fn named_find_enters_the_archive_only_once() {
    let data = test_game_data();
    let relic_floor = floor(&data, "floor_2_molten_baths");
    let mut town = monsterhall::state::PlayerTownState::default();

    let first = record_relic_discovery(&data, &mut town, relic_floor, 1);
    let repeated = record_relic_discovery(&data, &mut town, relic_floor, 1);

    assert!(first.is_some());
    assert_eq!(repeated, first);
    assert_eq!(town.discovered_relic_ids, relic_floor.relic_drop_ids);
}
