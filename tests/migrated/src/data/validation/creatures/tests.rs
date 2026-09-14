use crate::support::test_game_data;

/// `calming_presence` was authored with a description, stat block and icon,
/// listed as preferred by `common_room` and `nursery_wing`, wanted by three
/// guest contracts, and read by `contract_depth_score` — and no species
/// started with it and no mutation granted it, so no companion ever had it.
#[test]
fn every_authored_trait_is_one_some_companion_can_hold() {
    let data = test_game_data();
    let reachable = data.reachable_trait_states();

    for trait_data in &data.traits.traits {
        assert!(
            reachable
                .iter()
                .any(|(_, traits)| traits.contains(&trait_data.id)),
            "trait '{}' is authored but unreachable: no species starts with it and no mutation grants it.",
            trait_data.id
        );
    }
}

/// The trait a room or contract prefers is the one it pays a bonus for, so
/// a preference naming a trait nobody holds is a bonus that never lands.
#[test]
fn every_preferred_trait_is_one_some_companion_can_hold() {
    let data = test_game_data();
    let reachable = data.reachable_trait_states();
    let holdable = |trait_id: &String| {
        reachable
            .iter()
            .any(|(_, traits)| traits.contains(trait_id))
    };

    for room in &data.guild_rooms.rooms {
        for trait_id in &room.preferred_trait_ids {
            assert!(
                holdable(trait_id),
                "room '{}' prefers '{trait_id}', which no companion can hold.",
                room.id
            );
        }
    }

    for request in &data.contracts.requests {
        for trait_id in &request.preferred_trait_ids {
            assert!(
                holdable(trait_id),
                "contract '{}' prefers '{trait_id}', which no companion can hold.",
                request.id
            );
        }
    }
}

/// `golemkin_warden` mutates, and for most of the game's life only one of
/// the three routes into it could: the exit to `gargoyle_stairwarden` needs
/// `resilient`, which arrives with a `minotaur_porter` and with nothing
/// else. A hatched golemkin and a grown-up slime both stood at a species
/// the tower was visibly still changing, and were never changed again.
#[test]
fn every_route_into_a_mutating_species_can_mutate() {
    let data = test_game_data();
    let reachable = data.reachable_trait_states();
    data.validate_mutation_exits_are_satisfiable(&reachable)
        .expect("the shipped catalogue should leave every lineage a way on");

    let mut planted = test_game_data();
    planted
        .mutations
        .mutations
        .retain(|mutation| mutation.id != "golemkin_warden_to_salamander_corekeeper");
    let reachable = planted.reachable_trait_states();
    let error = planted
        .validate_mutation_exits_are_satisfiable(&reachable)
        .expect_err(
            "without the corekeeper exit a golemkin who never carried `resilient` is stuck",
        );
    assert!(
        error.contains("golemkin_warden"),
        "the error should name the species with the unreachable exit: {error}"
    );
}
/// Two exits from one species are chosen by list order, not by cost, so the
/// cheaper one has to be authored first or it is dead for anybody who
/// qualifies for both.
#[test]
fn a_species_with_two_exits_offers_the_cheaper_one_first() {
    let data = test_game_data();
    let reachable = data.reachable_trait_states();
    data.validate_mutation_exits_are_ordered(&reachable)
        .expect("the shipped catalogue should offer the cheaper exit first");

    let mut planted = test_game_data();
    let stair = planted
        .mutations
        .mutations
        .iter()
        .position(|mutation| mutation.id == "golemkin_warden_to_gargoyle_stairwarden")
        .expect("the stair exit should exist");
    let warm_room = planted
        .mutations
        .mutations
        .iter()
        .position(|mutation| mutation.id == "golemkin_warden_to_salamander_corekeeper")
        .expect("the warm room exit should exist");
    planted.mutations.mutations.swap(stair, warm_room);

    let reachable = planted.reachable_trait_states();
    let error = planted
        .validate_mutation_exits_are_ordered(&reachable)
        .expect_err("the dearer exit listed first should be rejected");
    assert!(
        error.contains("golemkin_warden"),
        "the error should name the species holding both exits: {error}"
    );
}
