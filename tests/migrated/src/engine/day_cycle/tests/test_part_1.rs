use super::*;

#[test]
fn golemkin_room_and_trait_add_corruption() {
    let room = GuildRoomData {
        id: "packroom_annex".to_owned(),
        name: "Packroom Annex".to_owned(),
        description: String::new(),
        service_summary: "Test service".to_owned(),
        required_building_ids: Vec::new(),
        service_tier: 2,
        base_gold_yield: 1,
        base_residue_yield: 1,
        base_materials_yield: 0,
        reputation_yield: 0,
        stamina_cost: 1,
        patron_tiers: vec!["local_delvers".to_owned()],
        trained_skill_ids: vec!["crafting".to_owned(), "charm".to_owned()],
        work_history_gains: monsterhall::data::CompanionWorkHistoryProgressionData {
            scouting_runs: 0,
            craft_jobs: 1,
            contracts_completed: 0,
            recovery_shifts: 1,
            hatchery_assists: 0,
            ..monsterhall::data::CompanionWorkHistoryProgressionData::default()
        },
        work_history_gain_chance_pct:
            monsterhall::data::CompanionWorkHistoryProgressionData::default(),
        charm_training_chance_pct: 0,
        charm_training_booking_chance_pct: 0,
        shift_instability_gain: 2,
        preferred_trait_ids: Vec::new(),
        preferred_species_ids: Vec::new(),
        strategic_niche: None,
        upgrade_building_ids: Vec::new(),
        fatigue_modifier: 0,
        stress_modifier: 0,
        corruption_pressure: 0,
        guest_appeal: 0,
        job_kind: String::new(),
        preparation_quality_bonus: 0,
        recovery_bonus: 0,
    };
    let monster = test_monster(vec!["corruption_tuned".to_owned()]);

    // The room's own exposure plus what the companion's own tuning attracts.
    assert_eq!(guild_job_instability_gain(&room, &monster), 3);
}
#[test]
fn scout_route_rewards_more_corruption() {
    let floor = TowerFloorData {
        id: "floor_4".to_owned(),
        name: "Heart Vault".to_owned(),
        depth: 4,
        description: String::new(),
        difficulty: 10,
        requires_building_ids: Vec::new(),
        requires_surveyed_floor_ids: Vec::new(),
        required_surveys: 1,
        required_roster: Vec::new(),
        mission_ids: vec!["scout_route".to_owned()],
        prep_cost: ResourceAmountData::default(),
        baseline_rewards: ResourceAmountData::default(),
        egg_species_entries: Vec::new(),
        relic_drop_ids: Vec::new(),
        hazard_tags: Vec::new(),
        hazard_countermeasures: Vec::new(),
        egg_grade_bonus: 0,
        corruption_pressure: 0,
    };
    let mission = MissionData {
        id: "scout_route".to_owned(),
        name: "Corruption Dive".to_owned(),
        description: String::new(),
        reward_focus: "residue".to_owned(),
        prep_cost: ResourceAmountData::default(),
        success_bonus_pct: 0,
        materials_multiplier_pct: 100,
        residue_multiplier_pct: 100,
        egg_bonus_flat: 0,
        relic_bonus_flat: 0,
        injury_risk_pct: 0,
        preferred_role: None,
        egg_grade_bonus: 0,
        hazard_risk_modifier_pct: 0,
        survey_value: 1,
    };
    let monster = test_monster(vec!["corruption_tuned".to_owned()]);

    assert_eq!(expedition_corruption_gain(&floor, &mission, &monster), 7);
}
#[test]
fn removing_last_monster_clears_expedition() {
    let mut game_state = GameState {
        current_day: 1,
        resources: ResourcesState {
            gold: 0,
            tower_materials: 0,
            eggs: 0,
            relics: 0,
            arcane_residue: 0,
        },
        town: PlayerTownState {
            constructed_building_ids: Vec::new(),
            unlocked_room_ids: vec!["common_room".to_owned()],
            unlocked_floor_ids: vec!["floor_1".to_owned()],
            unlocked_species_ids: vec!["slime_companion".to_owned()],
            patron_tiers: vec!["local_delvers".to_owned()],
            completed_project_ids: Vec::new(),
            discovered_relic_ids: Vec::new(),
            floor_surveys: Vec::new(),
            active_situations: Vec::new(),
            party_size: 3,
            town_job_limit: 2,
        },
        egg_inventory: Vec::new(),
        debt: None,
        campaign_failure: None,
        campaign_completion: None,
        active_contracts: Vec::new(),
        monsters: vec![test_monster(Vec::new())],
        active_expedition: Some(ExpeditionState {
            expedition_id: "expedition_001".to_owned(),
            floor_id: "floor_1".to_owned(),
            mission_id: "resource_run".to_owned(),
            priority: ExpeditionPriority::Balanced,
            assigned_monster_ids: vec!["monster_001".to_owned()],
        }),
        resolved_contracts: Vec::new(),
        story_progress: StoryProgressState {
            opening_step: OpeningChapterStep::Complete,
            first_companion_hatched: true,
            hatched_species_ids: Vec::new(),
            first_room_built: true,
            first_client_completed: true,
            first_creditor_visit_seen: false,
            first_special_guest_seen: false,
            completed_contract_template_ids: Vec::new(),
            paid_debt_milestone_ids: Vec::new(),
        },
        event_log: Vec::new(),
    };

    remove_monster_from_expedition(&mut game_state, "monster_001");

    assert!(game_state.active_expedition.is_none());
}
#[test]
fn release_monster_clears_assignments_without_emptying_roster() {
    let mut retained_monster = test_monster(Vec::new());
    retained_monster.id = "monster_001".to_owned();
    retained_monster.name = "Mira".to_owned();
    let mut released_monster = test_monster(Vec::new());
    released_monster.id = "monster_002".to_owned();
    released_monster.name = "Liora".to_owned();
    released_monster.current_job = CompanionJobState::OnExpedition {
        expedition_id: "expedition_001".to_owned(),
    };
    let mut game_state = GameState {
        current_day: 1,
        resources: ResourcesState::default(),
        town: PlayerTownState {
            constructed_building_ids: Vec::new(),
            unlocked_room_ids: vec!["common_room".to_owned()],
            unlocked_floor_ids: vec!["floor_1".to_owned()],
            unlocked_species_ids: vec!["slime_companion".to_owned()],
            patron_tiers: vec!["local_delvers".to_owned()],
            completed_project_ids: Vec::new(),
            discovered_relic_ids: Vec::new(),
            floor_surveys: Vec::new(),
            active_situations: Vec::new(),
            party_size: 3,
            town_job_limit: 2,
        },
        egg_inventory: Vec::new(),
        debt: None,
        campaign_failure: None,
        campaign_completion: None,
        active_contracts: vec![ContractState {
            request_id: "contract_001".to_owned(),
            status: ContractStatus::Accepted,
            assigned_monster_id: Some("monster_002".to_owned()),
            ..ContractState::default()
        }],
        monsters: vec![retained_monster, released_monster],
        active_expedition: Some(ExpeditionState {
            expedition_id: "expedition_001".to_owned(),
            floor_id: "floor_1".to_owned(),
            mission_id: "resource_run".to_owned(),
            priority: ExpeditionPriority::Balanced,
            assigned_monster_ids: vec!["monster_002".to_owned()],
        }),
        resolved_contracts: Vec::new(),
        story_progress: StoryProgressState::default(),
        event_log: Vec::new(),
    };

    let message = release_monster(&mut game_state, "monster_002").expect("release should work");

    assert_eq!(message, "Liora left Monsterhall.");
    assert_eq!(game_state.monsters.len(), 1);
    assert!(game_state.active_expedition.is_none());
    assert!(matches!(
        game_state.active_contracts[0].status,
        ContractStatus::Pending
    ));
    assert!(game_state.active_contracts[0].assigned_monster_id.is_none());
    assert!(release_monster(&mut game_state, "monster_001").is_err());
}
#[test]
fn trained_room_skills_add_guild_job_bonus() {
    let room = GuildRoomData {
        id: "common_room".to_owned(),
        name: "Vanilla Suite".to_owned(),
        description: String::new(),
        service_summary: "Soft service".to_owned(),
        required_building_ids: Vec::new(),
        service_tier: 1,
        base_gold_yield: 30,
        base_residue_yield: 6,
        base_materials_yield: 0,
        reputation_yield: 0,
        stamina_cost: 10,
        patron_tiers: vec!["local_delvers".to_owned()],
        trained_skill_ids: vec![
            "scouting".to_owned(),
            "hospitality".to_owned(),
            "charm".to_owned(),
        ],
        work_history_gains: monsterhall::data::CompanionWorkHistoryProgressionData {
            scouting_runs: 1,
            hospitality_jobs: 1,
            contracts_completed: 1,
            recovery_shifts: 0,
            hatchery_assists: 0,
            ..monsterhall::data::CompanionWorkHistoryProgressionData::default()
        },
        work_history_gain_chance_pct:
            monsterhall::data::CompanionWorkHistoryProgressionData::default(),
        charm_training_chance_pct: 0,
        charm_training_booking_chance_pct: 0,
        shift_instability_gain: 0,
        preferred_trait_ids: Vec::new(),
        preferred_species_ids: vec!["slime_companion".to_owned()],
        strategic_niche: None,
        upgrade_building_ids: Vec::new(),
        fatigue_modifier: 0,
        stress_modifier: 0,
        corruption_pressure: 0,
        guest_appeal: 0,
        job_kind: String::new(),
        preparation_quality_bonus: 0,
        recovery_bonus: 0,
    };

    let novice = test_monster(Vec::new());
    let mut trained = test_monster(Vec::new());
    trained.skills.scouting = 3;
    trained.skills.hospitality = 4;
    trained.skills.charm = 2;

    assert_eq!(guild_job_skill_bonus(&novice, &room), 0);
    assert_eq!(guild_job_skill_bonus(&trained, &room), 12);
}
#[test]
fn incubating_and_hatching_use_egg_inventory() {
    let mut game_state = GameState {
        current_day: 1,
        resources: ResourcesState {
            gold: 0,
            tower_materials: 0,
            eggs: 0,
            relics: 0,
            arcane_residue: 0,
        },
        town: PlayerTownState {
            constructed_building_ids: Vec::new(),
            unlocked_room_ids: Vec::new(),
            unlocked_floor_ids: vec!["floor_1".to_owned()],
            unlocked_species_ids: vec!["slime_companion".to_owned()],
            patron_tiers: vec!["local_delvers".to_owned()],
            completed_project_ids: Vec::new(),
            discovered_relic_ids: Vec::new(),
            floor_surveys: Vec::new(),
            active_situations: Vec::new(),
            party_size: 3,
            town_job_limit: 2,
        },
        egg_inventory: Vec::new(),
        debt: None,
        campaign_failure: None,
        campaign_completion: None,
        active_contracts: Vec::new(),
        monsters: Vec::new(),
        active_expedition: None,
        resolved_contracts: Vec::new(),
        story_progress: StoryProgressState {
            opening_step: OpeningChapterStep::Complete,
            first_companion_hatched: false,
            hatched_species_ids: Vec::new(),
            first_room_built: false,
            first_client_completed: false,
            first_creditor_visit_seen: false,
            first_special_guest_seen: false,
            completed_contract_template_ids: Vec::new(),
            paid_debt_milestone_ids: Vec::new(),
        },
        event_log: Vec::new(),
    };

    create_opening_egg(&mut game_state, "slime_companion");
    assert_eq!(game_state.resources.eggs, 1);
    assert_eq!(raw_egg_count_for_species(&game_state, "slime_companion"), 1);

    let mut egg = game_state.egg_inventory[0].clone();
    egg.selected_species_id = Some("slime_companion".to_owned());
    egg.incubation_state = EggIncubationState::ReadyToHatch;
    game_state.egg_inventory[0] = egg;

    assert_eq!(
        ready_egg_count_for_species(&game_state, "slime_companion"),
        1
    );
}
#[test]
fn a_rested_companion_works_at_full_rate() {
    let data = crate::support::test_game_data();
    let monster = test_monster(Vec::new());

    assert_eq!(
        companion_effectiveness_pct(&data.config.day_cycle, &monster),
        100
    );
}
#[test]
fn condition_allowances_absorb_a_single_shift() {
    let data = crate::support::test_game_data();
    let effects = &data.config.day_cycle.condition_effects;
    let mut monster = test_monster(Vec::new());
    monster.fatigue = effects.fatigue_allowance;
    monster.stress = effects.stress_allowance;

    assert_eq!(
        companion_effectiveness_pct(&data.config.day_cycle, &monster),
        100,
        "one honest day's work must not dent the payout"
    );
}
#[test]
fn sustained_condition_damage_costs_output() {
    let data = crate::support::test_game_data();
    let mut monster = test_monster(Vec::new());
    monster.fatigue = data.config.day_cycle.condition_effects.fatigue_allowance + 50;

    let worn = companion_effectiveness_pct(&data.config.day_cycle, &monster);
    assert!(worn < 100, "fatigue past the allowance must cost output");

    monster.injury = 6;
    assert!(
        companion_effectiveness_pct(&data.config.day_cycle, &monster) < worn,
        "injury must stack on top of fatigue"
    );
}
#[test]
fn effectiveness_never_falls_through_its_floor() {
    let data = crate::support::test_game_data();
    let mut monster = test_monster(Vec::new());
    monster.fatigue = 5_000;
    monster.stress = 5_000;
    monster.injury = 5_000;

    assert_eq!(
        companion_effectiveness_pct(&data.config.day_cycle, &monster),
        data.config
            .day_cycle
            .condition_effects
            .min_effectiveness_pct,
        "even a wreck still shows up for the shift"
    );
}
#[test]
fn a_worn_down_worker_earns_the_guild_less() {
    let data = crate::support::test_game_data();
    let room = data
        .guild_rooms
        .rooms
        .first()
        .expect("at least one guild room is authored");
    let town = PlayerTownState {
        constructed_building_ids: Vec::new(),
        unlocked_room_ids: vec![room.id.clone()],
        unlocked_floor_ids: Vec::new(),
        unlocked_species_ids: vec!["slime_companion".to_owned()],
        patron_tiers: room.patron_tiers.clone(),
        completed_project_ids: Vec::new(),
        discovered_relic_ids: Vec::new(),
        floor_surveys: Vec::new(),
        active_situations: Vec::new(),
        party_size: 3,
        town_job_limit: 2,
    };
    let building_bonus = BuildingAggregate::default();

    let fresh = test_monster(Vec::new());
    let mut worn = test_monster(Vec::new());
    worn.fatigue = 200;
    worn.stress = 120;
    worn.injury = 30;

    let fresh_preview = preview_guild_job_for_town(&data, &town, &building_bonus, &fresh, &room.id)
        .expect("preview");
    let worn_preview = preview_guild_job_for_town(&data, &town, &building_bonus, &worn, &room.id)
        .expect("preview");

    assert_eq!(fresh_preview.effectiveness_pct, 100);
    assert!(worn_preview.effectiveness_pct < 100);
    assert!(
        worn_preview.projected_gold < fresh_preview.projected_gold,
        "a burned-out escort must not earn what a rested one does"
    );
    assert!(worn_preview.preparation_quality <= fresh_preview.preparation_quality);
}
#[test]
fn the_prep_quality_quoted_is_the_prep_quality_scored() {
    let data = crate::support::test_game_data();
    let room = data
        .guild_rooms
        .rooms
        .iter()
        .find(|room| room.preparation_quality_bonus > 0)
        .expect("some room must contribute preparation quality");

    let mut worker = test_monster(Vec::new());
    worker.skills.scouting = 6;
    worker.skills.guarding = 4;
    worker.current_job = CompanionJobState::GuildJob {
        room_id: room.id.clone(),
    };

    let mut game_state = monsterhall::engine::create_new_game_state(&data);
    game_state.monsters = vec![worker];
    game_state.active_contracts.clear();
    for tier_id in &room.patron_tiers {
        if !game_state.town.patron_tiers.contains(tier_id) {
            game_state.town.patron_tiers.push(tier_id.clone());
        }
    }

    let building_bonus = collect_building_modifiers(&data, &game_state);
    let quoted = |game_state: &GameState| {
        preview_guild_job_for_town(
            &data,
            &game_state.town,
            &building_bonus,
            &game_state.monsters[0],
            &room.id,
        )
        .expect("preview")
        .preparation_quality
    };
    // The hall total carries project bonuses the per-companion figure does not,
    // so the two are compared by how they *move*, not by value.
    let rested_quoted = quoted(&game_state);
    let rested_scored = monsterhall::engine::hall_preparation_quality(&data, &game_state);
    assert!(rested_quoted > 0, "test needs a shift worth quoting");

    game_state.monsters[0].fatigue = 220;
    game_state.monsters[0].stress = 140;
    let worn_quoted = quoted(&game_state);
    let worn_scored = monsterhall::engine::hall_preparation_quality(&data, &game_state);

    assert!(
        worn_quoted < rested_quoted,
        "wearing a companion down must lower what the hall card quotes"
    );
    assert_eq!(
        rested_quoted - worn_quoted,
        rested_scored - worn_scored,
        "the desk must lose exactly what the card said it would"
    );
}
#[test]
fn a_booked_companion_cannot_be_rostered_for_other_work() {
    let data = crate::support::test_game_data();
    let mut game_state = monsterhall::engine::create_new_game_state(&data);
    let mut worker = test_monster(Vec::new());
    worker.id = "monster_001".to_owned();
    game_state.monsters = vec![worker];
    let room_id = data.guild_rooms.rooms[0].id.clone();
    let floor_id = game_state.town.unlocked_floor_ids[0].clone();

    // Free: both assignments are available.
    assert!(assign_monster_to_room(&mut game_state, "monster_001", &room_id).is_ok());
    assign_monster_to_idle(&mut game_state, "monster_001").expect("idle should clear the room");

    game_state.active_contracts = vec![ContractState {
        request_id: "contract_001".to_owned(),
        status: ContractStatus::Accepted,
        assigned_monster_id: Some("monster_001".to_owned()),
        ..ContractState::default()
    }];

    let room_error = assign_monster_to_room(&mut game_state, "monster_001", &room_id)
        .expect_err("a booked companion must not take a room shift");
    assert!(
        room_error.contains("booked"),
        "the refusal should say why: {room_error}"
    );
    assert!(
        assign_monster_to_expedition(&data, &mut game_state, "monster_001", &floor_id).is_err(),
        "a booked companion must not join an expedition either"
    );

    // Clearing the booking releases her again.
    monsterhall::engine::clear_contract_assignment(&mut game_state, "contract_001")
        .expect("clearing should work");
    assert!(assign_monster_to_room(&mut game_state, "monster_001", &room_id).is_ok());
}
#[test]
fn booking_a_rostered_companion_frees_the_guild_job_slot() {
    let data = crate::support::test_game_data();
    let mut game_state = monsterhall::engine::create_new_game_state(&data);
    let mut worker = test_monster(Vec::new());
    worker.id = "monster_001".to_owned();
    worker.quality_rank = 1;
    game_state.monsters = vec![worker];
    let room_id = data.guild_rooms.rooms[0].id.clone();
    game_state.active_contracts = vec![ContractState {
        request_id: "contract_001".to_owned(),
        requested_room_id: room_id.clone(),
        status: ContractStatus::Pending,
        ..ContractState::default()
    }];
    if !game_state.town.unlocked_room_ids.contains(&room_id) {
        game_state.town.unlocked_room_ids.push(room_id.clone());
    }

    assign_monster_to_room(&mut game_state, "monster_001", &room_id).expect("room should staff");
    monsterhall::engine::assign_monster_to_contract(
        &data,
        &mut game_state,
        "contract_001",
        "monster_001",
    )
    .expect("a hall worker should still be bookable");

    assert!(
        matches!(game_state.monsters[0].current_job, CompanionJobState::Idle),
        "the booking must hand the guild-job slot back, not hold it for a shift          day resolution will discard"
    );
    assert_eq!(
        game_state.active_contracts[0]
            .assigned_monster_id
            .as_deref(),
        Some("monster_001")
    );
}
#[test]
fn a_mutation_is_recorded_in_the_permanent_event_log() {
    let data = crate::support::test_game_data();
    let first_mutation = data
        .mutations
        .mutations
        .iter()
        .find(|mutation| mutation.source_species_id == "slime_companion")
        .expect("the slime lineage should have a first step");

    let mut game_state = monsterhall::engine::create_new_game_state(&data);
    let mut companion = test_monster(Vec::new());
    companion.id = "monster_001".to_owned();
    companion.species_id = first_mutation.source_species_id.clone();
    companion.corruption = first_mutation.minimum_corruption;
    companion.current_job = CompanionJobState::Idle;
    game_state.monsters = vec![companion];
    let log_before = game_state.event_log.len();

    let summary = resolve_day(&data, &mut game_state);

    assert_eq!(
        game_state.monsters[0].species_id, first_mutation.target_species_id,
        "test premise: the companion should mutate this day"
    );
    let new_entries = &game_state.event_log[log_before..];
    assert!(
        new_entries
            .iter()
            .any(|line| line.contains(&game_state.monsters[0].name)),
        "the mutation should reach the permanent log: {new_entries:?}"
    );
    assert!(
        summary
            .event_lines
            .iter()
            .any(|line| line.contains(&game_state.monsters[0].name)),
        "and the day's event panel, not just the clipped work summary"
    );
}
#[test]
fn an_old_save_without_assignment_limits_is_repaired_on_load() {
    let data = crate::support::test_game_data();
    let json = r#"{
      "version": 9,
      "game_state": {
        "current_day": 40,
        "resources": { "gold": 500, "tower_materials": 50, "eggs": 0, "relics": 0, "arcane_residue": 20 },
        "town": {
          "unlocked_room_ids": ["common_room"],
          "unlocked_floor_ids": ["floor_1_slick_cellars"],
          "unlocked_species_ids": ["slime_companion"],
          "patron_tiers": ["local_delvers"]
        },
        "monsters": [
          { "id": "monster_001", "species_id": "slime_companion", "name": "Mira", "quality_rank": 1 }
        ],
        "story_progress": { "opening_step": "Complete", "first_client_completed": true }
      }
    }"#;
    let save: monsterhall::state::SaveData =
        serde_json::from_str(json).expect("old save should parse");
    let mut game_state = save.game_state;

    // The state the save really arrives in: valid by every reference check, and
    // unable to do either of the things the game is about.
    assert_eq!(game_state.town.party_size, 0);
    assert_eq!(game_state.town.town_job_limit, 0);
    assert!(monsterhall::engine::validate_game_state_references(&data, &game_state).is_ok());

    monsterhall::engine::reconcile_game_state_after_load(&data, &mut game_state);

    assert_eq!(game_state.town.party_size, data.config.new_game.party_size);
    assert_eq!(
        game_state.town.town_job_limit,
        data.config.new_game.town_job_limit
    );
    assign_monster_to_room(&mut game_state, "monster_001", "common_room")
        .expect("the hall must work again");
    assign_monster_to_expedition(
        &data,
        &mut game_state,
        "monster_001",
        "floor_1_slick_cellars",
    )
    .expect("the tower must work again");
}
