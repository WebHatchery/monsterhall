use super::scenarios::seed_simulation;
use super::*;

/// Advances a full campaign while repeatedly exercising the real serialized
/// save shape. The event log is the largest growing collection, so a save-size
/// ceiling catches both an accidentally unbounded log and other duplicated
/// state even when gameplay invariants still pass.
#[test]
fn long_campaign_repeated_save_soak_stays_valid_and_bounded() {
    let _rng_guard = simulation_rng_guard();
    seed_simulation(SIMULATION_BASE_SEED ^ 0x50A5);
    let data = test_game_data();
    let mut game_state = create_new_game_state(&data);
    play_opening_sequence(&data, &mut game_state);
    let mut largest_save_bytes = 0usize;
    let mut post_log_cap_sizes = Vec::new();
    let mut completed_request_templates = std::collections::BTreeSet::new();

    for _ in 0..365 {
        run_daily_policy(&data, &mut game_state);
        resolve_day(&data, &mut game_state);
        completed_request_templates.extend(
            game_state
                .resolved_contracts
                .iter()
                .filter(|request| matches!(request.status, ContractStatus::Completed))
                .map(|request| request.template_id.clone()),
        );

        let save = monsterhall::state::SaveData::new(data.config.save_version, game_state.clone());
        let serialized = serde_json::to_vec(&save).expect("soak save should serialize");
        largest_save_bytes = largest_save_bytes.max(serialized.len());
        let restored: monsterhall::state::SaveData =
            serde_json::from_slice(&serialized).expect("soak save should deserialize");
        validate_game_state_references(&data, &restored.game_state)
            .expect("every soaked save should retain valid references");
        game_state = restored.game_state;

        if game_state.event_log.len() == data.config.persistence.max_event_log_entries {
            post_log_cap_sizes.push(serialized.len());
        }
    }

    assert!(
        largest_save_bytes < 5_000_000,
        "serialized campaign grew to {largest_save_bytes} bytes"
    );
    assert!(
        post_log_cap_sizes.len() >= 30,
        "the soak should spend enough days at the event-log cap to detect renewed growth"
    );
    let capped_min = *post_log_cap_sizes.iter().min().expect("capped samples");
    let capped_max = *post_log_cap_sizes.iter().max().expect("capped samples");
    assert!(
        capped_max.saturating_sub(capped_min) < 1_000_000,
        "save size kept growing after the event log capped: {capped_min}..{capped_max} bytes"
    );
    assert_eq!(
        game_state.town.unlocked_floor_ids.len(),
        data.floors.floors.len(),
        "the automated player-facing policy should unlock every authored floor"
    );

    // The automated steward values frontier progress and therefore stops
    // choosing floor 39 once there is no floor 40 to unlock. Drive the visible
    // floor/mission/team actions deliberately, as a player pursuing the ending
    // would, and prove the Crown plus its last gated request really resolve.
    let crown_floor = "crown_of_the_worldroot";
    let crown_mission = "crown_attunement";
    let mut crown_succeeded = false;
    for _ in 0..20 {
        let monster_ids = game_state
            .monsters
            .iter()
            .take(usize::from(game_state.town.party_size))
            .map(|monster| monster.id.clone())
            .collect::<Vec<_>>();
        for monster_id in &monster_ids {
            let _ = assign_monster_to_idle(&mut game_state, monster_id);
        }
        configure_expedition_plan(
            &mut game_state,
            crown_floor,
            crown_mission,
            ExpeditionPriority::Safe,
        );
        for monster_id in monster_ids {
            assign_monster_to_expedition(&data, &mut game_state, &monster_id, crown_floor)
                .expect("a visible Crown team assignment should succeed");
        }
        let summary = resolve_day(&data, &mut game_state);
        if summary.expedition_successes > 0 {
            crown_succeeded = true;
            break;
        }
    }
    assert!(
        crown_succeeded,
        "twenty player-driven Crown attempts all failed"
    );

    // The steward grows one Crown species in the Nursery and the other in the
    // Packroom, so neither is automatically a courtly all-rounder. A player can
    // deliberately cross-train either five-star specialist in the three visible
    // rooms below. Exercise that route until the authored audience requirements
    // are met instead of granting test-only skills or history.
    let courtier_id = game_state
        .monsters
        .iter()
        .find(|monster| {
            monster.quality_rank >= 5
                && matches!(
                    monster.species_id.as_str(),
                    "rootbound_colossus" | "void_lantern"
                )
        })
        .map(|monster| monster.id.clone())
        .expect("the player-facing hatchery policy should produce a five-star Crown species");
    let courtier_already_works = game_state.monsters.iter().any(|monster| {
        monster.id == courtier_id
            && matches!(
                monster.current_job,
                monsterhall::state::CompanionJobState::GuildJob { .. }
            )
    });
    if !courtier_already_works {
        let worker_id = game_state.monsters.iter().find_map(|monster| {
            matches!(
                monster.current_job,
                monsterhall::state::CompanionJobState::GuildJob { .. }
            )
            .then(|| monster.id.clone())
        });
        if let Some(worker_id) = worker_id {
            assign_monster_to_idle(&mut game_state, &worker_id)
                .expect("a visible roster reassignment should free one guild slot");
        }
    }
    for _ in 0..720 {
        // Keep using the same visible debt, building, contract, and roster
        // actions that sustained the campaign during the year-long soak. The
        // only override is the courtier's deliberate curriculum for this day.
        run_daily_policy(&data, &mut game_state);
        let courtier_booking_id = game_state.active_contracts.iter().find_map(|request| {
            (request.assigned_monster_id.as_deref() == Some(courtier_id.as_str()))
                .then(|| request.request_id.clone())
        });
        if let Some(request_id) = courtier_booking_id {
            clear_contract_assignment(&mut game_state, &request_id)
                .expect("the visible clear-booking action should free the courtier");
        }
        let courtier = game_state
            .monsters
            .iter()
            .find(|monster| monster.id == courtier_id)
            .expect("courtier should remain in the roster");
        let common_ready = courtier.skills.scouting >= 7
            && courtier.skills.navigation >= 8
            && courtier.work_history.scouting_runs >= 8;
        let nursery_ready = courtier.skills.arcana >= 8
            && courtier.skills.bargaining >= 7
            && courtier.skills.charm >= 8
            && courtier.work_history.hospitality_jobs >= 5
            && courtier.work_history.contracts_completed >= 8;
        let reception_ready = courtier.work_history.recovery_shifts >= 5;
        if common_ready && nursery_ready && reception_ready {
            break;
        }

        if courtier.injury > 0 || courtier.fatigue >= 30 || courtier.stress >= 18 {
            assign_monster_to_rest(&mut game_state, &courtier_id)
                .expect("the visible rest assignment should succeed");
        } else {
            let room_id = if !common_ready {
                "common_room"
            } else if !nursery_ready {
                "nursery_wing"
            } else {
                "reception_hall"
            };
            let courtier_already_works = matches!(
                courtier.current_job,
                monsterhall::state::CompanionJobState::GuildJob { .. }
            );
            if !courtier_already_works {
                let worker_id = game_state.monsters.iter().find_map(|monster| {
                    (monster.id != courtier_id
                        && matches!(
                            monster.current_job,
                            monsterhall::state::CompanionJobState::GuildJob { .. }
                        ))
                    .then(|| monster.id.clone())
                });
                if let Some(worker_id) = worker_id {
                    assign_monster_to_idle(&mut game_state, &worker_id)
                        .expect("a visible reassignment should free one training slot");
                }
            }
            assign_monster_to_room(&mut game_state, &courtier_id, room_id)
                .expect("the visible cross-training assignment should succeed");
        }
        resolve_day(&data, &mut game_state);
    }
    let courtier = game_state
        .monsters
        .iter()
        .find(|monster| monster.id == courtier_id)
        .expect("courtier should remain in the roster");
    assert!(
        courtier.skills.scouting >= 7
            && courtier.skills.navigation >= 8
            && courtier.skills.arcana >= 8
            && courtier.skills.bargaining >= 7
            && courtier.skills.charm >= 8
            && courtier.work_history.scouting_runs >= 8
            && courtier.work_history.hospitality_jobs >= 5
            && courtier.work_history.contracts_completed >= 8
            && courtier.work_history.recovery_shifts >= 5,
        "visible room training should prepare a Crown audience specialist; skills={:?}, history={:?}, fatigue={}, stress={}, injury={}",
        courtier.skills,
        courtier.work_history,
        courtier.fatigue,
        courtier.stress,
        courtier.injury
    );
    let courtier_debug = format!("{courtier:?}");

    let live_request_ids = game_state
        .active_contracts
        .iter()
        .map(|request| request.request_id.clone())
        .collect::<Vec<_>>();
    for request_id in live_request_ids {
        let _ = decline_contract(&mut game_state, &request_id);
    }
    let refresh = refresh_contracts(&data, &mut game_state).expect("the final desk should refresh");
    let crown_request = game_state
        .active_contracts
        .iter()
        .find(|request| request.template_id == "crown_opening_audience")
        .cloned()
        .unwrap_or_else(|| {
            let crown_species = game_state
                .monsters
                .iter()
                .filter(|monster| {
                    matches!(
                        monster.species_id.as_str(),
                        "rootbound_colossus" | "void_lantern"
                    )
                })
                .map(|monster| format!("{}:{}", monster.id, monster.species_id))
                .collect::<Vec<_>>();
            panic!(
                "surveying floor 39 should make the final request player-visible; refresh={refresh:?}, Crown species={crown_species:?}, courtier={courtier_debug}, failure={:?}",
                game_state.campaign_failure
            )
        });
    let candidate_id = game_state
        .monsters
        .iter()
        .find(|monster| {
            contract_service_outcome(&data, &game_state, &crown_request, monster)
                != monsterhall::engine::ContractServiceOutcome::Refused
        })
        .map(|monster| monster.id.clone())
        .expect("the generated final request should have an assignable candidate");
    assign_monster_to_contract(
        &data,
        &mut game_state,
        &crown_request.request_id,
        &candidate_id,
    )
    .expect("the visible final-request assignment should succeed");
    resolve_day(&data, &mut game_state);
    assert!(game_state.resolved_contracts.iter().any(|request| {
        request.template_id == "crown_opening_audience"
            && matches!(request.status, ContractStatus::Completed)
    }));
    assert!(completed_request_templates.contains("fourfold_anchor_protocol"));
}
