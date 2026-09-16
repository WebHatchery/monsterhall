use super::*;

fn floor_event_fixture() -> (GameData, CompanionState) {
    let mut data = crate::support::test_game_data();
    let mut game_state = monsterhall::engine::create_new_game_state(&data);
    game_state.resources.gold = 100_000;
    game_state.resources.arcane_residue = 100_000;
    monsterhall::engine::create_opening_egg(&mut game_state, "slime_companion");
    monsterhall::engine::hatch_selected_egg(
        &data,
        &mut game_state,
        "egg_001",
        Some("slime_companion"),
    )
    .expect("the fixture companion should hatch");
    let monster = game_state.monsters[0].clone();
    let mut event = data
        .events
        .events
        .iter()
        .find(|event| event.category == "expedition")
        .expect("shipped data should contain an expedition event")
        .clone();
    event.id = "floor_gate_fixture".to_owned();
    event.text = "The correct floor answered.".to_owned();
    event.required_trait_ids.clear();
    event.required_species_ids.clear();
    event.required_floor_ids = vec!["worldroot_gate".to_owned()];
    data.events.events = vec![event];
    (data, monster)
}

#[test]
fn floor_gated_expedition_event_only_appears_on_its_floor() {
    let (data, monster) = floor_event_fixture();

    assert_eq!(
        select_expedition_event_text(&data, &monster, "worldroot_gate").as_deref(),
        Some("The correct floor answered.")
    );
    assert_eq!(
        select_expedition_event_text(&data, &monster, "mirror_foundry"),
        None
    );
}

#[test]
fn floor_gated_event_cannot_leak_into_context_free_selection() {
    let (data, monster) = floor_event_fixture();

    assert_eq!(
        select_event_text(&data, "expedition", "expedition_resolution", &monster),
        None
    );
}
