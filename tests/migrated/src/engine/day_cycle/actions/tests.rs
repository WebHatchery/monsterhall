use super::*;

fn state_at_population_cap(data: &GameData) -> GameState {
    let mut game_state = monsterhall::engine::create_new_game_state(data);
    game_state.resources.gold = 100_000;
    game_state.resources.tower_materials = 100_000;
    game_state.resources.arcane_residue = 100_000;
    game_state.resources.relics = 100_000;

    monsterhall::engine::create_opening_egg(&mut game_state, "slime_companion");
    hatch_selected_egg(data, &mut game_state, "egg_001", Some("slime_companion"))
        .expect("the first test companion should hatch below the cap");

    let cap = monsterhall::engine::effective_population_cap(data, &game_state);
    while game_state.monsters.len() < cap {
        let mut monster = game_state.monsters[0].clone();
        let next_number = game_state.monsters.len() + 1;
        monster.id = format!("monster_{next_number:03}");
        monster.name = format!("Cap Test {next_number}");
        game_state.monsters.push(monster);
    }
    game_state
}

#[test]
fn hatching_under_the_cap_consumes_the_selected_egg() {
    let data = crate::support::test_game_data();
    let mut game_state = monsterhall::engine::create_new_game_state(&data);
    game_state.resources.gold = 100_000;
    game_state.resources.arcane_residue = 100_000;
    monsterhall::engine::create_opening_egg(&mut game_state, "slime_companion");

    hatch_selected_egg(&data, &mut game_state, "egg_001", Some("slime_companion"))
        .expect("a roster with room should hatch the selected egg");

    assert_eq!(game_state.monsters.len(), 1);
    assert!(game_state.egg_inventory.is_empty());
}

#[test]
fn selected_replacement_swaps_only_the_requested_companion() {
    let data = crate::support::test_game_data();
    let mut game_state = state_at_population_cap(&data);
    let cap = game_state.monsters.len();
    let replacement_id = game_state.monsters[0].id.clone();
    monsterhall::engine::create_opening_egg(&mut game_state, "slime_companion");

    replace_monster_with_selected_egg(
        &data,
        &mut game_state,
        "egg_001",
        Some("slime_companion"),
        &replacement_id,
    )
    .expect("a selected valid target should be replaced");

    assert_eq!(game_state.monsters.len(), cap);
    assert!(!game_state
        .monsters
        .iter()
        .any(|monster| monster.id == replacement_id));
    assert_eq!(game_state.egg_inventory.len(), 0);
}

#[test]
fn invalid_replacement_targets_leave_the_egg_and_roster_untouched() {
    let data = crate::support::test_game_data();
    let mut game_state = state_at_population_cap(&data);
    let roster_before = game_state
        .monsters
        .iter()
        .map(|monster| monster.id.clone())
        .collect::<Vec<_>>();
    monsterhall::engine::create_opening_egg(&mut game_state, "slime_companion");

    let error = replace_monster_with_selected_egg(
        &data,
        &mut game_state,
        "egg_001",
        Some("slime_companion"),
        "monster_missing",
    )
    .expect_err("an unknown target must be refused");

    assert!(error.contains("Unknown replacement monster id"));
    assert_eq!(
        game_state
            .monsters
            .iter()
            .map(|monster| monster.id.clone())
            .collect::<Vec<_>>(),
        roster_before
    );
    assert_eq!(game_state.egg_inventory.len(), 1);
}
