use super::*;

#[test]
fn contract_staffing_preserves_the_worker_with_the_better_room_shift() {
    let data = crate::data::test_game_data();
    let low_opportunity = crate::state::CompanionState {
        id: "monster_low".to_owned(),
        species_id: "slime_companion".to_owned(),
        name: "Mira".to_owned(),
        quality_rank: 1,
        ..crate::state::CompanionState::default()
    };
    let high_opportunity = crate::state::CompanionState {
        id: "monster_high".to_owned(),
        species_id: "slime_companion".to_owned(),
        name: "Tess".to_owned(),
        quality_rank: 3,
        stats: crate::data::StatBlockData {
            power: 12,
            charm: 12,
            endurance: 12,
            instinct: 12,
        },
        skills: crate::state::CompanionSkillState {
            hospitality: 20,
            charm: 20,
            ..crate::state::CompanionSkillState::default()
        },
        ..crate::state::CompanionState::default()
    };
    let mut monsters = vec![low_opportunity.clone(), high_opportunity.clone()];
    for index in 0..3 {
        monsters.push(crate::state::CompanionState {
            id: format!("monster_untrained_{index}"),
            species_id: "slime_companion".to_owned(),
            name: format!("Untrained {index}"),
            quality_rank: 0,
            ..crate::state::CompanionState::default()
        });
    }
    let mut game_state = crate::engine::create_new_game_state(&data);
    game_state.current_day = 4;
    game_state.town.unlocked_room_ids = vec!["common_room".to_owned()];
    game_state.active_contracts = vec![crate::state::ContractState {
        request_id: "contract_001".to_owned(),
        requested_room_id: "common_room".to_owned(),
        minimum_quality_rank: 1,
        deadline_day: 4,
        status: crate::state::ContractStatus::Pending,
        ..crate::state::ContractState::default()
    }];
    game_state.monsters = monsters;
    assert!(
        guest_assignment_opportunity_cost(&data, &game_state, &high_opportunity)
            > guest_assignment_opportunity_cost(&data, &game_state, &low_opportunity),
        "the fixture should give the stronger worker a better alternative shift"
    );

    assign_guest_bookings(&data, &mut game_state);

    assert_eq!(
        game_state.active_contracts[0]
            .assigned_monster_id
            .as_deref(),
        Some("monster_low")
    );
}
