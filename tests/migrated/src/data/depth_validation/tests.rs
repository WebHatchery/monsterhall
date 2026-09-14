use super::*;

/// The validator's two closed sets, checked against the code that consumes
/// them rather than against each other.
///
/// They were one list over the union of both vocabularies, so each side
/// accepted values only the other understood — and both failures are silent
/// at runtime. This is the assertion that keeps them apart: a role the
/// validator accepts must be one `monster_role` can return, or `role_affinity`
/// will match nobody and penalise the whole party.
#[test]
fn every_accepted_role_is_a_role_the_engine_can_infer() {
    let data = crate::support::test_game_data();
    let mut monster = monsterhall::state::CompanionState {
        quality_rank: 1,
        ..monsterhall::state::CompanionState::default()
    };

    let mut inferable = std::collections::HashSet::new();
    // Sweep the branches of `monster_role` by driving the inputs it reads.
    // Traits are one of those inputs: `corruption_adept` is reached by
    // carrying `corruption_tuned`, not by a meter reading, because
    // corruption only ever climbs and a threshold on it latches the whole
    // roster into one role for the rest of the campaign.
    for trait_ids in [vec![], vec!["corruption_tuned".to_owned()]] {
        for hatchery_assists in [0, 1] {
            for charm_skill in [0, 3] {
                for (power, charm) in [(1, 1), (9, 1), (1, 9)] {
                    for bond in [0, 9] {
                        monster.trait_ids.clone_from(&trait_ids);
                        monster.work_history.hatchery_assists = hatchery_assists;
                        monster.skills.charm = charm_skill;
                        monster.stats.power = power;
                        monster.stats.charm = charm;
                        monster.bond = bond;
                        inferable.insert(monsterhall::engine::monster_role(&data, &monster));
                    }
                }
            }
        }
    }

    for role in COMPANION_ROLES {
        assert!(
            inferable.contains(role),
            "'{role}' is accepted on missions and contracts but no companion can ever hold it"
        );
    }
    for role in &inferable {
        assert!(
            COMPANION_ROLES.contains(role),
            "the engine infers '{role}' but the validator would reject content asking for it"
        );
    }
    assert!(
        !COMPANION_ROLES.contains(&"performance"),
        "'performance' is a room niche; a mission asking for it matches nobody"
    );
}

/// And the niches, against the profile that actually branches on them.
#[test]
fn every_room_authors_a_niche_the_profile_understands() {
    let data = crate::support::test_game_data();

    for room in &data.guild_rooms.rooms {
        let niche = room.strategic_niche.as_deref().unwrap_or_default();
        assert!(
            ROOM_NICHES.contains(&niche),
            "room '{}' has niche '{niche}', which falls through to the generic bias",
            room.id
        );
    }
}

#[test]
fn floor_counter_must_answer_one_of_its_own_hazards() {
    let mut data = crate::support::test_game_data();
    let floor = data
        .floors
        .floors
        .iter_mut()
        .find(|floor| floor.id == "mirror_foundry")
        .expect("deep floor should exist");
    floor.hazard_countermeasures[0].hazard_tag = "some_other_floor".to_owned();

    let error = validate_depth_systems(&data).expect_err("unknown floor hazard should fail");
    assert!(
        error.contains("hazard the floor does not declare"),
        "{error}"
    );
}

#[test]
fn floor_counter_party_criteria_must_reference_known_content() {
    let mut data = crate::support::test_game_data();
    let floor = data
        .floors
        .floors
        .iter_mut()
        .find(|floor| floor.id == "mirror_foundry")
        .expect("deep floor should exist");
    floor.hazard_countermeasures[0].trait_ids = vec!["invented_trait".to_owned()];

    let error = validate_depth_systems(&data).expect_err("unknown counter trait should fail");
    assert!(error.contains("unknown id 'invented_trait'"), "{error}");
}
