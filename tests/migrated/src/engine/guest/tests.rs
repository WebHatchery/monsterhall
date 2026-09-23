use super::*;
use crate::support::test_game_data;
use monsterhall::state::{
    CompanionSkillState, CompanionWorkHistoryState, FloorSurveyState, GameState,
    OpeningChapterStep, PlayerTownState, ResourcesState, StoryProgressState,
};

#[test]
fn elite_requests_wait_for_both_a_proven_route_and_a_known_companion() {
    let data = test_game_data();
    let shallow = data
        .floors
        .floors
        .iter()
        .find(|floor| floor.depth == 10)
        .expect("shipped tower reaches depth ten");
    let required = data
        .floors
        .floors
        .iter()
        .find(|floor| floor.depth == 12)
        .expect("shipped tower reaches depth twelve");
    let mut template = data.contracts.requests[0].clone();
    template.required_species_ids.clear();
    template.minimum_reputation = 8;
    template.minimum_surveyed_depth = 12;

    let mut game_state = GameState {
        current_day: 20,
        town: PlayerTownState {
            unlocked_room_ids: vec![template.requested_room_id.clone()],
            patron_tiers: vec![template
                .patron_tier_id
                .clone()
                .expect("test contract has a patron tier")],
            floor_surveys: vec![FloorSurveyState {
                floor_id: shallow.id.clone(),
                surveys: 3,
            }],
            ..PlayerTownState::default()
        },
        monsters: vec![CompanionState {
            id: "monster_001".to_owned(),
            species_id: "slime_companion".to_owned(),
            name: "Mira".to_owned(),
            reputation: 7,
            ..CompanionState::default()
        }],
        ..GameState::default()
    };

    assert!(!request_template_available(&data, &game_state, &template));
    game_state.monsters[0].reputation = 8;
    assert!(!request_template_available(&data, &game_state, &template));
    game_state.town.floor_surveys.push(FloorSurveyState {
        floor_id: required.id.clone(),
        surveys: 1,
    });
    assert!(request_template_available(&data, &game_state, &template));
}

#[test]
fn only_progression_gated_requests_receive_the_frontier_fee_premium() {
    let data = test_game_data();
    let starter = data
        .contracts
        .requests
        .iter()
        .find(|request| request.id == "starter_slime_bedding")
        .expect("starter request exists");
    let deep = data
        .contracts
        .requests
        .iter()
        .find(|request| request.id == "deep_concordat")
        .expect("deep request exists");

    assert_eq!(contract_progression_premium_pct(starter), 100);
    assert_eq!(contract_progression_premium_pct(deep), 135);
}

#[test]
fn mature_market_premium_leaves_early_bookings_alone_and_stops_at_ten_percent() {
    assert_eq!(contract_market_maturity_pct(250), 100);
    assert_eq!(contract_market_maturity_pct(251), 101);
    assert_eq!(contract_market_maturity_pct(2_750), 110);
    assert_eq!(contract_market_maturity_pct(u32::MAX), 110);
}

#[test]
fn a_contract_is_quoted_against_the_shift_it_displaces() {
    let data = test_game_data();
    let monster = CompanionState {
        id: "monster_001".to_owned(),
        species_id: "slime_companion".to_owned(),
        name: "Mira".to_owned(),
        quality_rank: 1,
        ..CompanionState::default()
    };
    let game_state = GameState {
        current_day: 31,
        town: PlayerTownState {
            unlocked_room_ids: vec!["common_room".to_owned()],
            patron_tiers: vec!["local_delvers".to_owned()],
            ..PlayerTownState::default()
        },
        monsters: vec![monster.clone()],
        ..GameState::default()
    };
    let shift_gold = preview_guild_job(&data, &game_state, &monster, "common_room")
        .expect("the starting room should quote a shift")
        .projected_gold;
    let mut request = ContractState {
        requested_room_id: "common_room".to_owned(),
        minimum_quality_rank: 1,
        reward: ResourcesState {
            gold: 1,
            ..ResourcesState::default()
        },
        penalty_gold: 1,
        ..ContractState::default()
    };

    price_contract_request(&data, &game_state, &mut request);

    let minimum_quote = shift_gold
        .saturating_mul(data.config.day_cycle.contract_income_multiplier_pct)
        .div_ceil(100);
    let minimum_penalty = request
        .reward
        .gold
        .saturating_mul(data.config.day_cycle.contract_penalty_pct)
        .div_ceil(100);
    assert!(request.reward.gold >= minimum_quote);
    assert!(request.penalty_gold >= minimum_penalty);
}

#[test]
fn a_booking_prices_the_workers_best_unlocked_alternative() {
    let data = test_game_data();
    let monster = CompanionState {
        id: "monster_001".to_owned(),
        species_id: "slime_companion".to_owned(),
        name: "Mira".to_owned(),
        quality_rank: 3,
        ..CompanionState::default()
    };
    let game_state = GameState {
        current_day: 31,
        town: PlayerTownState {
            unlocked_room_ids: vec!["common_room".to_owned(), "reception_hall".to_owned()],
            patron_tiers: vec!["local_delvers".to_owned()],
            ..PlayerTownState::default()
        },
        monsters: vec![monster.clone()],
        ..GameState::default()
    };
    let best_shift_gold = game_state
        .town
        .unlocked_room_ids
        .iter()
        .filter_map(|room_id| preview_guild_job(&data, &game_state, &monster, room_id).ok())
        .map(|preview| preview.projected_gold)
        .max()
        .unwrap();
    let mut request = ContractState {
        requested_room_id: "common_room".to_owned(),
        minimum_quality_rank: 1,
        reward: ResourcesState::default(),
        ..ContractState::default()
    };

    price_contract_request(&data, &game_state, &mut request);

    assert!(
        request.reward.gold
            >= best_shift_gold
                .saturating_mul(data.config.day_cycle.contract_income_multiplier_pct)
                .div_ceil(100)
    );
}

#[test]
fn guest_eligibility_rejects_wrong_species_and_missing_room() {
    let data = test_game_data();
    let game_state = GameState {
        current_day: 4,
        resources: ResourcesState::default(),
        town: PlayerTownState {
            unlocked_room_ids: vec!["common_room".to_owned()],
            unlocked_species_ids: vec!["slime_companion".to_owned(), "residue_slime".to_owned()],
            ..PlayerTownState::default()
        },
        story_progress: StoryProgressState {
            opening_step: OpeningChapterStep::Complete,
            first_client_completed: true,
            ..StoryProgressState::default()
        },
        ..GameState::default()
    };
    let request = ContractState {
        request_id: "contract_001".to_owned(),
        template_id: "residue_consultation".to_owned(),
        category: String::new(),
        patron_tier_id: None,
        guest_name: "Veiled Patron".to_owned(),
        archetype_id: "tower_scholar".to_owned(),
        requested_room_id: "reception_hall".to_owned(),
        required_species_ids: vec!["residue_slime".to_owned()],
        minimum_quality_rank: 1,
        required_skill_thresholds: ContractSkillRequirementState {
            charm: 2,
            ..ContractSkillRequirementState::default()
        },
        required_work_history_thresholds: ContractHistoryRequirementState::default(),
        reward: ResourcesState::default(),
        penalty_gold: 10,
        deadline_day: 6,
        preparation_quality_required: 0,
        preparation_quality_bonus: 0,
        status: ContractStatus::Pending,
        assigned_monster_id: None,
        chain_depth: 0,
    };
    let monster = CompanionState {
        id: "monster_001".to_owned(),
        species_id: "slime_companion".to_owned(),
        name: "Mira".to_owned(),
        skills: CompanionSkillState {
            charm: 2,
            ..CompanionSkillState::default()
        },
        ..CompanionState::default()
    };

    let report = evaluate_contract_eligibility(&data, &game_state, &request, &monster);

    assert!(!report.is_eligible);
    assert!(report
        .failure_reasons
        .iter()
        .any(|reason| reason.contains("Requires Reception Hall.")));
    assert!(report
        .failure_reasons
        .iter()
        .any(|reason| reason.contains("Requires Residue Slime.")));
}

#[test]
fn guest_eligibility_accepts_trained_matching_specialist() {
    let data = test_game_data();
    let game_state = GameState {
        current_day: 4,
        resources: ResourcesState::default(),
        town: PlayerTownState {
            unlocked_room_ids: vec!["nursery_wing".to_owned()],
            unlocked_species_ids: vec!["lamia_routekeeper".to_owned()],
            ..PlayerTownState::default()
        },
        story_progress: StoryProgressState {
            opening_step: OpeningChapterStep::Complete,
            first_client_completed: true,
            ..StoryProgressState::default()
        },
        ..GameState::default()
    };
    let request = ContractState {
        request_id: "contract_002".to_owned(),
        template_id: "lamia_binding_rite".to_owned(),
        category: String::new(),
        patron_tier_id: None,
        guest_name: "Veiled Patron".to_owned(),
        archetype_id: "tower_scholar".to_owned(),
        requested_room_id: "nursery_wing".to_owned(),
        required_species_ids: vec!["lamia_routekeeper".to_owned()],
        minimum_quality_rank: 1,
        required_skill_thresholds: ContractSkillRequirementState {
            scouting: 1,
            hospitality: 2,
            charm: 2,
            ..ContractSkillRequirementState::default()
        },
        required_work_history_thresholds: ContractHistoryRequirementState {
            scouting_runs: 1,
            hospitality_jobs: 2,
            contracts_completed: 1,
            ..ContractHistoryRequirementState::default()
        },
        reward: ResourcesState::default(),
        penalty_gold: 10,
        deadline_day: 6,
        preparation_quality_required: 0,
        preparation_quality_bonus: 0,
        status: ContractStatus::Pending,
        assigned_monster_id: None,
        chain_depth: 0,
    };
    let monster = CompanionState {
        id: "monster_001".to_owned(),
        species_id: "lamia_routekeeper".to_owned(),
        name: "Sesh".to_owned(),
        quality_rank: 2,
        skills: CompanionSkillState {
            scouting: 1,
            hospitality: 2,
            charm: 2,
            ..CompanionSkillState::default()
        },
        work_history: CompanionWorkHistoryState {
            scouting_runs: 1,
            hospitality_jobs: 2,
            contracts_completed: 1,
            ..CompanionWorkHistoryState::default()
        },
        ..CompanionState::default()
    };

    let report = evaluate_contract_eligibility(&data, &game_state, &request, &monster);

    assert!(report.is_eligible);
    assert!(report.failure_reasons.is_empty());
}

/// Every work-history category the contract desk can refuse a booking over must
/// name itself in the guild's current vocabulary.
///
/// Two of these labels were still "Kiss Count" and "Birth Count" from the
/// premise this game was reskinned from — the only place the retired wording
/// survived, and it was on the player's screen. They are string arguments rather
/// than content ids, so the rename pass and every id validation walked straight
/// past them.
#[test]
fn no_work_history_label_carries_the_retired_vocabulary() {
    use super::eligibility::WORK_HISTORY_LABELS;

    let retired = ["kiss", "birth", "girl", "client", "guest request"];
    for (category, label) in WORK_HISTORY_LABELS {
        let lowered = label.to_lowercase();
        for word in retired {
            assert!(
                !lowered.contains(word),
                "'{category}' is shown to the player as '{label}', which is retired vocabulary"
            );
        }
        assert!(
            !label.is_empty(),
            "'{category}' has no label to show the player"
        );
    }
}

/// And each category must be named after the work it actually counts, so a
/// refusal reason cannot point at the wrong meter.
#[test]
fn a_refused_booking_names_the_work_it_is_short_of() {
    let data = crate::support::test_game_data();
    let game_state = monsterhall::engine::create_new_game_state(&data);
    let request = ContractState {
        required_work_history_thresholds: ContractHistoryRequirementState {
            hatchery_assists: 3,
            ..ContractHistoryRequirementState::default()
        },
        ..ContractState::default()
    };
    let monster = CompanionState {
        quality_rank: 1,
        ..CompanionState::default()
    };

    let report = evaluate_contract_eligibility(&data, &game_state, &request, &monster);

    assert!(
        report
            .failure_reasons
            .iter()
            .any(|reason| reason.contains("Hatchery Assists")),
        "a booking short of hatchery work should say so: {:?}",
        report.failure_reasons
    );
}

/// `preparation_quality_required` is authored on 13 of 16 contracts and printed
/// on the desk, and for the game's whole life nothing read it. It cannot gate
/// the booking — a guild books before it staffs, so the figure is zero at that
/// moment — so it settles at resolution: the hall that did not staff up still
/// delivers, for half.
#[test]
fn a_hall_that_did_not_staff_up_delivers_the_booking_for_half() {
    let data = test_game_data();
    let room = data
        .guild_rooms
        .rooms
        .iter()
        .max_by_key(|room| room.preparation_quality_bonus)
        .expect("the catalogue has rooms");
    let required = room.preparation_quality_bonus;
    assert!(
        required > 0,
        "this test needs a room that contributes preparation quality"
    );

    let resolve = |staffed: bool| {
        let mut game_state = GameState {
            current_day: 4,
            town: PlayerTownState {
                unlocked_room_ids: vec![room.id.clone()],
                unlocked_species_ids: vec!["slime_companion".to_owned()],
                ..PlayerTownState::default()
            },
            story_progress: StoryProgressState {
                opening_step: OpeningChapterStep::Complete,
                first_client_completed: true,
                ..StoryProgressState::default()
            },
            ..GameState::default()
        };
        game_state.monsters = vec![
            CompanionState {
                id: "monster_001".to_owned(),
                species_id: "slime_companion".to_owned(),
                name: "Mira".to_owned(),
                quality_rank: 1,
                ..CompanionState::default()
            },
            CompanionState {
                id: "monster_002".to_owned(),
                species_id: "slime_companion".to_owned(),
                name: "Tess".to_owned(),
                quality_rank: 1,
                current_job: if staffed {
                    CompanionJobState::GuildJob {
                        room_id: room.id.clone(),
                    }
                } else {
                    CompanionJobState::Idle
                },
                ..CompanionState::default()
            },
        ];
        game_state.active_contracts = vec![ContractState {
            request_id: "contract_001".to_owned(),
            template_id: "starter_slime_bedding".to_owned(),
            guest_name: "Veiled Patron".to_owned(),
            archetype_id: "tower_scholar".to_owned(),
            requested_room_id: room.id.clone(),
            minimum_quality_rank: 1,
            reward: ResourcesState {
                gold: 100,
                ..ResourcesState::default()
            },
            deadline_day: 6,
            preparation_quality_required: required,
            status: ContractStatus::Accepted,
            assigned_monster_id: Some("monster_001".to_owned()),
            ..ContractState::default()
        }];

        let mut gold = 0;
        let mut contract_gold = 0;
        let mut residue = 0;
        let (mut updates, mut events, mut roster) = (Vec::new(), Vec::new(), Vec::new());
        resolve_contracts(
            &data,
            &mut game_state,
            monsterhall::engine::guest::ContractResolutionOutput {
                guild_job_gold: &mut gold,
                contract_gold: &mut contract_gold,
                guild_job_arcane_residue: &mut residue,
                contract_updates: &mut updates,
                event_lines: &mut events,
                roster_updates: &mut roster,
            },
        );
        assert_eq!(contract_gold, gold);
        (gold, updates)
    };

    let (prepared_gold, prepared_updates) = resolve(true);
    let (short_gold, short_updates) = resolve(false);

    assert!(prepared_gold > 0, "a staffed hall should be paid in full");
    assert_eq!(
        short_gold,
        prepared_gold / 2,
        "an under-prepared hall should be paid half"
    );
    // And it must say so, because a booking that quietly pays half reads as a
    // reward that was authored lower.
    assert!(
        short_updates
            .iter()
            .any(|line| line.contains("under-prepared")),
        "the day's contract updates should name the shortfall: {short_updates:?}"
    );
    assert!(
        !prepared_updates
            .iter()
            .any(|line| line.contains("under-prepared")),
        "a prepared hall should not be told it fell short: {prepared_updates:?}"
    );
}

/// The contract desk and the assignment must agree about what a booking is
/// worth, because the desk draws the answer and the engine enforces it.
///
/// The desk knew two states, eligible and blocked, against an engine that has
/// always had three: a companion the booking refuses can still be close enough
/// to send for **half**. She was drawn as "Blocked" with a live Assign button
/// beside her, the assignment then succeeded, and the halving showed up a day
/// later in the report.
#[test]
fn the_desk_and_the_assignment_agree_on_what_a_booking_is_worth() {
    let data = test_game_data();
    let mut game_state = GameState {
        current_day: 4,
        town: PlayerTownState {
            unlocked_room_ids: vec!["common_room".to_owned()],
            unlocked_species_ids: vec!["slime_companion".to_owned(), "residue_slime".to_owned()],
            ..PlayerTownState::default()
        },
        story_progress: StoryProgressState {
            opening_step: OpeningChapterStep::Complete,
            first_client_completed: true,
            ..StoryProgressState::default()
        },
        ..GameState::default()
    };
    let qualified = CompanionState {
        id: "monster_qualified".to_owned(),
        species_id: "residue_slime".to_owned(),
        name: "Sesh".to_owned(),
        quality_rank: 2,
        skills: CompanionSkillState {
            scouting: 2,
            guarding: 1,
            hospitality: 2,
            charm: 2,
            ..CompanionSkillState::default()
        },
        work_history: CompanionWorkHistoryState {
            scouting_runs: 1,
            hospitality_jobs: 2,
            recovery_shifts: 1,
            ..CompanionWorkHistoryState::default()
        },
        trait_ids: vec!["corruption_tuned".to_owned(), "eager".to_owned()],
        ..CompanionState::default()
    };
    // Right species, none of the training — but she carries both traits the
    // patron prefers, which is what "close enough to send" means.
    let marginal = CompanionState {
        id: "monster_marginal".to_owned(),
        species_id: "residue_slime".to_owned(),
        name: "Ola".to_owned(),
        quality_rank: 2,
        bond: 12,
        reputation: 8,
        trait_ids: vec!["corruption_tuned".to_owned(), "eager".to_owned()],
        ..CompanionState::default()
    };
    // Wrong species: a hard gate, so no amount of merit reaches this booking.
    let wrong = CompanionState {
        id: "monster_wrong".to_owned(),
        species_id: "slime_companion".to_owned(),
        name: "Mira".to_owned(),
        quality_rank: 2,
        ..CompanionState::default()
    };
    game_state.monsters = vec![qualified, marginal, wrong];
    game_state.active_contracts = vec![ContractState {
        request_id: "contract_001".to_owned(),
        template_id: "residue_consultation".to_owned(),
        guest_name: "Veiled Patron".to_owned(),
        archetype_id: "tower_scholar".to_owned(),
        requested_room_id: "common_room".to_owned(),
        required_species_ids: vec!["residue_slime".to_owned()],
        minimum_quality_rank: 2,
        required_skill_thresholds: ContractSkillRequirementState {
            scouting: 2,
            guarding: 1,
            hospitality: 2,
            charm: 2,
            ..ContractSkillRequirementState::default()
        },
        required_work_history_thresholds: ContractHistoryRequirementState {
            scouting_runs: 1,
            hospitality_jobs: 2,
            recovery_shifts: 1,
            ..ContractHistoryRequirementState::default()
        },
        deadline_day: 8,
        status: ContractStatus::Pending,
        ..ContractState::default()
    }];

    let mut seen = Vec::new();
    for monster in game_state.monsters.clone() {
        let outcome = contract_service_outcome(
            &data,
            &game_state,
            &game_state.active_contracts[0],
            &monster,
        );
        seen.push(outcome);

        let mut trial = game_state.clone();
        let assigned = assign_monster_to_contract(&data, &mut trial, "contract_001", &monster.id);
        match outcome {
            ContractServiceOutcome::Refused => assert!(
                assigned.is_err(),
                "the desk refused {} and the engine took her anyway",
                monster.name
            ),
            _ => assert!(
                assigned.is_ok(),
                "the desk offered {} and the engine refused her: {assigned:?}",
                monster.name
            ),
        }
    }

    // A test that only ever saw one outcome would prove nothing.
    for expected in [
        ContractServiceOutcome::Full,
        ContractServiceOutcome::Partial,
        ContractServiceOutcome::Refused,
    ] {
        assert!(
            seen.contains(&expected),
            "the fixture should cover every outcome, saw {seen:?}"
        );
    }
}

#[test]
fn declining_an_offer_releases_it_without_charging_a_penalty() {
    let data = test_game_data();
    let mut game_state = GameState {
        current_day: 4,
        resources: ResourcesState {
            gold: 73,
            ..ResourcesState::default()
        },
        monsters: vec![CompanionState {
            id: "monster_001".to_owned(),
            species_id: "slime_companion".to_owned(),
            name: "Mira".to_owned(),
            ..CompanionState::default()
        }],
        active_contracts: vec![ContractState {
            request_id: "contract_001".to_owned(),
            assigned_monster_id: Some("monster_001".to_owned()),
            status: ContractStatus::Accepted,
            penalty_gold: 40,
            ..ContractState::default()
        }],
        ..GameState::default()
    };

    decline_contract(&mut game_state, "contract_001").expect("live offer should be declineable");

    assert_eq!(game_state.resources.gold, 73);
    assert!(game_state.active_contracts.is_empty());
    assert!(!monsterhall::engine::is_booked_for_contract(
        &game_state,
        "monster_001"
    ));
    assert_eq!(game_state.resolved_contracts.len(), 1);
    assert!(matches!(
        game_state.resolved_contracts[0].status,
        ContractStatus::Declined
    ));
    assert!(game_state.resolved_contracts[0]
        .assigned_monster_id
        .is_none());

    let (mut job_gold, mut contract_gold, mut residue) = (0, 0, 0);
    let (mut updates, mut events, mut roster) = (Vec::new(), Vec::new(), Vec::new());
    let report = resolve_contracts(
        &data,
        &mut game_state,
        monsterhall::engine::guest::ContractResolutionOutput {
            guild_job_gold: &mut job_gold,
            contract_gold: &mut contract_gold,
            guild_job_arcane_residue: &mut residue,
            contract_updates: &mut updates,
            event_lines: &mut events,
            roster_updates: &mut roster,
        },
    );
    assert_eq!(report.declined, 1);
    assert_eq!(report.completed + report.failed + report.expired, 0);
}

#[test]
fn a_completed_contract_counts_its_follow_up_as_generated() {
    let data = test_game_data();
    let mut game_state = GameState {
        current_day: 4,
        town: PlayerTownState {
            unlocked_room_ids: vec!["common_room".to_owned()],
            unlocked_species_ids: vec!["slime_companion".to_owned()],
            patron_tiers: vec!["local_delvers".to_owned()],
            ..PlayerTownState::default()
        },
        monsters: vec![CompanionState {
            id: "monster_001".to_owned(),
            species_id: "slime_companion".to_owned(),
            name: "Mira".to_owned(),
            quality_rank: 1,
            skills: CompanionSkillState {
                scouting: 1,
                hospitality: 1,
                ..CompanionSkillState::default()
            },
            ..CompanionState::default()
        }],
        active_contracts: vec![ContractState {
            request_id: "contract_001".to_owned(),
            template_id: "starter_slime_bedding".to_owned(),
            guest_name: "Curious Delver".to_owned(),
            archetype_id: "curious_local".to_owned(),
            requested_room_id: "common_room".to_owned(),
            required_species_ids: vec!["slime_companion".to_owned()],
            minimum_quality_rank: 1,
            required_skill_thresholds: ContractSkillRequirementState {
                scouting: 1,
                hospitality: 1,
                ..ContractSkillRequirementState::default()
            },
            reward: ResourcesState {
                gold: 22,
                arcane_residue: 4,
                ..ResourcesState::default()
            },
            deadline_day: 6,
            status: ContractStatus::Accepted,
            assigned_monster_id: Some("monster_001".to_owned()),
            ..ContractState::default()
        }],
        ..GameState::default()
    };
    let (mut job_gold, mut contract_gold, mut residue) = (0, 0, 0);
    let (mut updates, mut events, mut roster) = (Vec::new(), Vec::new(), Vec::new());

    let report = resolve_contracts(
        &data,
        &mut game_state,
        monsterhall::engine::guest::ContractResolutionOutput {
            guild_job_gold: &mut job_gold,
            contract_gold: &mut contract_gold,
            guild_job_arcane_residue: &mut residue,
            contract_updates: &mut updates,
            event_lines: &mut events,
            roster_updates: &mut roster,
        },
    );

    assert_eq!(report.completed, 1);
    assert_eq!(report.generated_follow_ups, 1);
    assert_eq!(game_state.active_contracts.len(), 1);
    assert_eq!(
        game_state.active_contracts[0].template_id,
        "repeat_client_confidence"
    );
    assert_eq!(game_state.active_contracts[0].chain_depth, 1);
    assert!(game_state
        .story_progress
        .completed_contract_template_ids
        .iter()
        .any(|id| id == "starter_slime_bedding"));
}
