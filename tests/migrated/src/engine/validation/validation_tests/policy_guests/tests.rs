use super::*;

#[test]
fn contract_staffing_preserves_the_worker_with_the_better_room_shift() {
    let data = crate::support::test_game_data();
    let low_opportunity = monsterhall::state::CompanionState {
        id: "monster_low".to_owned(),
        species_id: "slime_companion".to_owned(),
        name: "Mira".to_owned(),
        quality_rank: 1,
        ..monsterhall::state::CompanionState::default()
    };
    let high_opportunity = monsterhall::state::CompanionState {
        id: "monster_high".to_owned(),
        species_id: "slime_companion".to_owned(),
        name: "Tess".to_owned(),
        quality_rank: 3,
        stats: monsterhall::data::StatBlockData {
            power: 12,
            charm: 12,
            endurance: 12,
            instinct: 12,
        },
        skills: monsterhall::state::CompanionSkillState {
            hospitality: 20,
            charm: 20,
            ..monsterhall::state::CompanionSkillState::default()
        },
        ..monsterhall::state::CompanionState::default()
    };
    let mut monsters = vec![low_opportunity.clone(), high_opportunity.clone()];
    for index in 0..3 {
        monsters.push(monsterhall::state::CompanionState {
            id: format!("monster_untrained_{index}"),
            species_id: "slime_companion".to_owned(),
            name: format!("Untrained {index}"),
            quality_rank: 0,
            ..monsterhall::state::CompanionState::default()
        });
    }
    let mut game_state = monsterhall::engine::create_new_game_state(&data);
    game_state.current_day = 4;
    game_state.town.unlocked_room_ids = vec!["common_room".to_owned()];
    game_state.active_contracts = vec![monsterhall::state::ContractState {
        request_id: "contract_001".to_owned(),
        requested_room_id: "common_room".to_owned(),
        minimum_quality_rank: 1,
        deadline_day: 4,
        status: monsterhall::state::ContractStatus::Pending,
        ..monsterhall::state::ContractState::default()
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

#[test]
fn contract_staffing_uses_a_valid_half_pay_candidate() {
    let data = crate::support::test_game_data();
    let mut game_state = monsterhall::engine::create_new_game_state(&data);
    game_state.current_day = 8;
    game_state.town.unlocked_room_ids = vec!["common_room".to_owned()];
    game_state.monsters = vec![monsterhall::state::CompanionState {
        id: "monster_marginal".to_owned(),
        species_id: "residue_slime".to_owned(),
        name: "Ola".to_owned(),
        quality_rank: 2,
        bond: 12,
        reputation: 8,
        trait_ids: vec!["corruption_tuned".to_owned(), "eager".to_owned()],
        ..monsterhall::state::CompanionState::default()
    }];
    for index in 0..4 {
        game_state
            .monsters
            .push(monsterhall::state::CompanionState {
                id: format!("monster_wrong_{index}"),
                species_id: "slime_companion".to_owned(),
                name: format!("Wrong {index}"),
                quality_rank: 1,
                ..Default::default()
            });
    }
    game_state.active_contracts = vec![monsterhall::state::ContractState {
        request_id: "contract_001".to_owned(),
        template_id: "residue_consultation".to_owned(),
        requested_room_id: "common_room".to_owned(),
        required_species_ids: vec!["residue_slime".to_owned()],
        minimum_quality_rank: 2,
        required_skill_thresholds: monsterhall::state::ContractSkillRequirementState {
            scouting: 2,
            guarding: 1,
            hospitality: 2,
            charm: 2,
            ..Default::default()
        },
        required_work_history_thresholds: monsterhall::state::ContractHistoryRequirementState {
            scouting_runs: 1,
            hospitality_jobs: 2,
            recovery_shifts: 1,
            ..Default::default()
        },
        deadline_day: 8,
        status: monsterhall::state::ContractStatus::Pending,
        ..Default::default()
    }];
    assert_eq!(
        monsterhall::engine::contract_service_outcome(
            &data,
            &game_state,
            &game_state.active_contracts[0],
            &game_state.monsters[0],
        ),
        monsterhall::engine::ContractServiceOutcome::Partial
    );

    assign_guest_bookings(&data, &mut game_state);

    assert_eq!(
        game_state.active_contracts[0]
            .assigned_monster_id
            .as_deref(),
        Some("monster_marginal")
    );
}
