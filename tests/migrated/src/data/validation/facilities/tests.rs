#[test]
fn every_shipped_building_is_an_explicit_root_or_names_a_prerequisite() {
    let data = crate::support::test_game_data();

    data.validate()
        .expect("the shipped building tree should be valid");
    for building in &data.buildings.buildings {
        assert_eq!(
            building.is_root_choice,
            building.prerequisite_building_ids.is_empty(),
            "building '{}' has no explicit place in the tree",
            building.id
        );
    }
}

#[test]
fn an_unknown_building_prerequisite_fails_validation() {
    let mut data = crate::support::test_game_data();
    let building = data
        .buildings
        .buildings
        .iter_mut()
        .find(|building| !building.is_root_choice)
        .expect("the catalogue should include a dependent building");
    building.prerequisite_building_ids = vec!["missing_foundation".to_owned()];

    let error = data
        .validate()
        .expect_err("an unknown prerequisite should reject the catalogue");
    assert!(error.contains("missing_foundation"), "{error}");
}

#[test]
fn a_building_prerequisite_cycle_fails_validation() {
    let mut data = crate::support::test_game_data();
    let first_id = data.buildings.buildings[0].id.clone();
    let second_id = data.buildings.buildings[1].id.clone();
    data.buildings.buildings[0].is_root_choice = false;
    data.buildings.buildings[0].prerequisite_building_ids = vec![second_id.clone()];
    data.buildings.buildings[1].is_root_choice = false;
    data.buildings.buildings[1].prerequisite_building_ids = vec![first_id.clone()];

    let error = data
        .validate()
        .expect_err("a prerequisite cycle should reject the catalogue");
    assert!(error.contains("cycle"), "{error}");
    assert!(
        error.contains(&first_id) && error.contains(&second_id),
        "{error}"
    );
}
