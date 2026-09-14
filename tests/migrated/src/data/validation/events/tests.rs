#[test]
fn floor_requirement_on_an_unrelated_event_phase_fails_validation() {
    let mut data = crate::support::test_game_data();
    let event = data
        .events
        .events
        .iter_mut()
        .find(|event| event.category == "town")
        .expect("shipped data should contain a town event");
    event.required_floor_ids = vec!["mirror_foundry".to_owned()];

    let error = data
        .validate()
        .expect_err("a floor gate on an unhandled event phase should fail");
    assert!(
        error.contains("not an expedition-resolution event"),
        "{error}"
    );
}

#[test]
fn every_post_core_floor_has_its_own_expedition_event() {
    let data = crate::support::test_game_data();

    for floor in data.floors.floors.iter().filter(|floor| floor.depth >= 26) {
        assert!(
            data.events.events.iter().any(|event| {
                event.category == "expedition"
                    && event.phase == "expedition_resolution"
                    && event.required_floor_ids.contains(&floor.id)
            }),
            "post-core floor '{}' has no floor-gated expedition event",
            floor.id
        );
    }
}

#[test]
fn every_post_core_species_has_a_species_specific_event() {
    let data = crate::support::test_game_data();
    let post_core_species = [
        "mirror_drake_cartographer",
        "mycelial_apothecary",
        "abyssal_bellkeeper",
        "threadseer_weaver",
    ];

    for species_id in post_core_species {
        assert!(
            data.events
                .events
                .iter()
                .any(|event| event.required_species_ids.iter().any(|id| id == species_id)),
            "post-core species '{species_id}' has no species-specific event"
        );
    }
}
