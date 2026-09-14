use super::*;

#[test]
fn a_stronger_species_costs_more_to_keep() {
    let data = crate::support::test_game_data();
    let day_cycle = &data.config.day_cycle;
    let monster = test_monster(Vec::new());

    let species_by_id = |id: &str| {
        data.species
            .species
            .iter()
            .find(|species| species.id == id)
            .expect("species should exist")
    };
    let slime = species_by_id("slime_companion");
    let gargoyle = species_by_id("gargoyle_stairwarden");

    let slime_wage = companion_daily_wage(day_cycle, Some(slime), &monster);
    let gargoyle_wage = companion_daily_wage(day_cycle, Some(gargoyle), &monster);

    assert!(
        gargoyle_wage > slime_wage,
        "the same companion should cost more as a gargoyle ({gargoyle_wage}) than as a slime ({slime_wage})"
    );

    // Every species with better total stats than another must cost at least as
    // much, so a future species cannot be authored as strictly free power.
    let stat_total = |species: &monsterhall::data::SpeciesData| {
        species.base_stats.power
            + species.base_stats.charm
            + species.base_stats.endurance
            + species.base_stats.instinct
    };
    for stronger in &data.species.species {
        for weaker in &data.species.species {
            if stat_total(stronger) <= stat_total(weaker) {
                continue;
            }
            assert!(
                companion_daily_wage(day_cycle, Some(stronger), &monster)
                    >= companion_daily_wage(day_cycle, Some(weaker), &monster),
                "'{}' outclasses '{}' but does not cost more to keep",
                stronger.id,
                weaker.id
            );
        }
    }
}
#[test]
fn a_stronger_species_is_less_flexible_outside_its_role() {
    let data = crate::support::test_game_data();

    // Power well above charm makes both `delver`, so tier is the only thing
    // separating them. A `versatile` companion is deliberately exempt — being
    // flexible is what that role *is* — so this must not test one.
    let with_species = |species_id: &str| {
        let mut monster = test_monster(Vec::new());
        monster.species_id = species_id.to_owned();
        monster.stats.power = 9;
        monster.stats.charm = 2;
        monster
    };
    let slime = with_species("slime_companion");
    let gargoyle = with_species("gargoyle_stairwarden");
    let role = monsterhall::engine::monster_role(&data, &slime);
    assert_eq!(
        role,
        monsterhall::engine::monster_role(&data, &gargoyle),
        "this test only isolates tier if both companions hold the same role"
    );
    assert_ne!(role, "versatile", "versatile is exempt from the penalty");

    // On her own role, tier costs nothing.
    assert_eq!(
        monsterhall::engine::depth::role_affinity(&data, &slime, role),
        monsterhall::engine::depth::role_affinity(&data, &gargoyle, role),
        "a matching role should pay the same whatever the species"
    );

    // Off it, the stronger species gives up more.
    let off_role = "comfort";
    let slime_off = monsterhall::engine::depth::role_affinity(&data, &slime, off_role);
    let gargoyle_off = monsterhall::engine::depth::role_affinity(&data, &gargoyle, off_role);
    assert!(
        gargoyle_off < slime_off,
        "a gargoyle ({gargoyle_off}) should lose more off-role than a slime ({slime_off})"
    );
}
#[test]
fn resting_settles_instability_and_idling_does_not() {
    let data = crate::support::test_game_data();
    let relief = data
        .config
        .day_cycle
        .condition_effects
        .resting_corruption_recovery;
    assert!(
        relief > 0,
        "this test is about the relief the catalogue authors"
    );

    let resolve_with = |job: CompanionJobState| {
        let mut game_state = monsterhall::engine::create_new_game_state(&data);
        let mut companion = test_monster(Vec::new());
        companion.id = "monster_001".to_owned();
        // Well above every mutation threshold in the catalogue, so the day's
        // mutation check cannot be what moves this number.
        companion.species_id = "gargoyle_stairwarden".to_owned();
        companion.corruption = 400;
        companion.current_job = job;
        game_state.monsters = vec![companion];
        let _ = resolve_day(&data, &mut game_state);
        game_state.monsters[0].corruption
    };

    assert_eq!(
        resolve_with(CompanionJobState::Resting),
        400 - relief,
        "a rested companion should settle exactly the authored relief"
    );
    assert_eq!(
        resolve_with(CompanionJobState::Idle),
        400,
        "idling must not settle instability, or holding her back costs nothing"
    );
}
#[test]
fn every_authored_mutation_fires_when_its_conditions_are_met() {
    let data = crate::support::test_game_data();
    assert!(
        !data.mutations.mutations.is_empty(),
        "the catalogue should author mutations"
    );

    for mutation in &data.mutations.mutations {
        let mut game_state = monsterhall::engine::create_new_game_state(&data);
        let mut companion = test_monster(Vec::new());
        companion.id = "monster_001".to_owned();
        companion.species_id = mutation.source_species_id.clone();
        companion.trait_ids = mutation.required_trait_ids.clone();
        companion.corruption = mutation.minimum_corruption;
        // Idle rather than Resting: resting settles instability first, which is
        // the whole point of the relief, and would hold her under the bar.
        companion.current_job = CompanionJobState::Idle;
        game_state.monsters = vec![companion];

        let _ = resolve_day(&data, &mut game_state);

        assert_eq!(
            game_state.monsters[0].species_id, mutation.target_species_id,
            "mutation '{}' did not fire for a companion standing at its source with its traits and exactly its instability",
            mutation.id
        );
    }
}
#[test]
fn the_campaign_log_stops_growing_at_the_authored_bound() {
    let data = crate::support::test_game_data();
    let maximum = data.config.persistence.max_event_log_entries;
    assert!(maximum > 0, "this test is about the authored bound");

    let mut game_state = monsterhall::engine::create_new_game_state(&data);
    game_state.monsters = vec![test_monster(Vec::new())];
    // Start it over the line so one resolved day has to bring it back.
    game_state.event_log = (0..maximum + 40)
        .map(|index| format!("old entry {index}"))
        .collect();

    let _ = resolve_day(&data, &mut game_state);

    assert!(
        game_state.event_log.len() <= maximum,
        "the log should be held to {maximum}, got {}",
        game_state.event_log.len()
    );
    assert!(
        !game_state
            .event_log
            .iter()
            .any(|entry| entry == "old entry 0"),
        "the oldest entries are the ones let go"
    );
    assert!(
        game_state
            .event_log
            .iter()
            .any(|entry| entry == &format!("old entry {}", maximum + 39)),
        "the newest entries must survive"
    );
}
#[test]
fn a_building_cannot_skip_its_authored_foundation() {
    let data = crate::support::test_game_data();
    let mut game_state = monsterhall::engine::create_new_game_state(&data);
    game_state.resources = ResourcesState {
        gold: 100_000,
        tower_materials: 100_000,
        eggs: 100_000,
        relics: 100_000,
        arcane_residue: 100_000,
    };
    let starting_resources = game_state.resources.clone();

    let error = purchase_building(&data, &mut game_state, "forge_corner")
        .expect_err("the forge should require its authored foundation");
    assert!(error.contains("Alchemy Bench"), "{error}");
    assert_eq!(game_state.resources.gold, starting_resources.gold);
    assert!(!game_state
        .town
        .constructed_building_ids
        .contains(&"forge_corner".to_owned()));

    purchase_building(&data, &mut game_state, "residue_alchemy_bench")
        .expect("a root foundation should be purchasable");
    purchase_building(&data, &mut game_state, "forge_corner")
        .expect("the forge should unlock after its foundation stands");
}
