use super::*;

#[test]
fn a_companion_loaded_at_rank_zero_is_repaired_on_load() {
    let data = crate::support::test_game_data();
    let mut game_state = monsterhall::engine::create_new_game_state(&data);
    let mut companion = test_monster(Vec::new());
    companion.id = "monster_001".to_owned();
    companion.quality_rank = 0;
    game_state.monsters = vec![companion];

    let bare_contract = ContractState {
        request_id: "contract_001".to_owned(),
        requested_room_id: data.guild_rooms.rooms[0].id.clone(),
        ..ContractState::default()
    };
    if !game_state
        .town
        .unlocked_room_ids
        .contains(&bare_contract.requested_room_id)
    {
        game_state
            .town
            .unlocked_room_ids
            .push(bare_contract.requested_room_id.clone());
    }
    assert!(
        !monsterhall::engine::evaluate_contract_eligibility(
            &data,
            &game_state,
            &bare_contract,
            &game_state.monsters[0]
        )
        .is_eligible,
        "test premise: rank zero should fail even a contract that asks for nothing"
    );

    monsterhall::engine::reconcile_game_state_after_load(&data, &mut game_state);

    assert_eq!(game_state.monsters[0].quality_rank, 1);
    assert!(
        monsterhall::engine::evaluate_contract_eligibility(
            &data,
            &game_state,
            &bare_contract,
            &game_state.monsters[0]
        )
        .is_eligible,
        "after repair she should be bookable again"
    );
}
#[test]
fn reconciling_never_claws_back_a_limit_the_guild_earned() {
    let data = crate::support::test_game_data();
    let mut game_state = monsterhall::engine::create_new_game_state(&data);
    game_state.town.town_job_limit = data.config.new_game.town_job_limit + 4;
    game_state.town.party_size = data.config.new_game.party_size + 2;

    monsterhall::engine::reconcile_game_state_after_load(&data, &mut game_state);

    assert_eq!(
        game_state.town.town_job_limit,
        data.config.new_game.town_job_limit + 4
    );
    assert_eq!(
        game_state.town.party_size,
        data.config.new_game.party_size + 2
    );
}
#[test]
fn a_campaign_survives_a_save_and_load_unchanged() {
    let data = crate::support::test_game_data();
    let mut game_state = monsterhall::engine::create_new_game_state(&data);
    let mut companion = test_monster(Vec::new());
    companion.id = "monster_001".to_owned();
    game_state.monsters = vec![companion];
    monsterhall::engine::initialize_first_debt(&data, &mut game_state)
        .expect("debt should initialize");
    for _ in 0..12 {
        let _ = resolve_day(&data, &mut game_state);
    }

    let save = monsterhall::state::SaveData::new(data.config.save_version, game_state.clone());
    let json = serde_json::to_string(&save).expect("a campaign should serialize");
    let restored: monsterhall::state::SaveData =
        serde_json::from_str(&json).expect("a campaign should deserialize");

    assert_eq!(
        format!("{:?}", game_state),
        format!("{:?}", restored.game_state),
        "a saved campaign came back different from the one that was saved"
    );
}
#[test]
fn a_pending_offer_does_not_reserve_a_companion() {
    let data = crate::support::test_game_data();
    let mut game_state = monsterhall::engine::create_new_game_state(&data);
    let mut worker = test_monster(Vec::new());
    worker.id = "monster_001".to_owned();
    game_state.monsters = vec![worker];
    game_state.active_contracts = vec![ContractState {
        request_id: "contract_001".to_owned(),
        status: ContractStatus::Pending,
        assigned_monster_id: Some("monster_001".to_owned()),
        ..ContractState::default()
    }];

    let room_id = data.guild_rooms.rooms[0].id.clone();
    assert!(assign_monster_to_room(&mut game_state, "monster_001", &room_id).is_ok());
}
#[test]
fn a_room_only_rolls_the_work_it_can_actually_bank() {
    let data = crate::support::test_game_data();

    for room in &data.guild_rooms.rooms {
        let max = &room.work_history_gains;
        let chance = &room.work_history_gain_chance_pct;
        for (label, max_gain, chance_pct) in [
            ("scouting_runs", max.scouting_runs, chance.scouting_runs),
            ("guard_duties", max.guard_duties, chance.guard_duties),
            (
                "hospitality_jobs",
                max.hospitality_jobs,
                chance.hospitality_jobs,
            ),
            ("craft_jobs", max.craft_jobs, chance.craft_jobs),
            (
                "contracts_completed",
                max.contracts_completed,
                chance.contracts_completed,
            ),
            (
                "recovery_shifts",
                max.recovery_shifts,
                chance.recovery_shifts,
            ),
            (
                "hatchery_assists",
                max.hatchery_assists,
                chance.hatchery_assists,
            ),
        ] {
            assert!(
                chance_pct <= 100,
                "{} authors {label} at {chance_pct}%, which is not a probability",
                room.id
            );
            // A category with odds but no ceiling is a content mistake that reads
            // as working: the preview would quote odds for work the room can
            // never bank.
            if chance_pct > 0 {
                assert!(
                    max_gain > 0,
                    "{} gives {label} a {chance_pct}% chance but banks none of it",
                    room.id
                );
            }
        }
    }
}
#[test]
fn a_resolved_contract_never_re_enters_the_workload() {
    let data = crate::support::test_game_data();
    let mut game_state = monsterhall::engine::create_new_game_state(&data);
    let mut monster = test_monster(Vec::new());
    monster.id = "monster_001".to_owned();
    let mut keeper = test_monster(Vec::new());
    keeper.id = "monster_002".to_owned();
    game_state.monsters = vec![monster, keeper];
    game_state.resolved_contracts = vec![ContractState {
        request_id: "contract_done".to_owned(),
        status: ContractStatus::Completed,
        assigned_monster_id: Some("monster_001".to_owned()),
        ..ContractState::default()
    }];

    // The whole reason resolved contracts live in their own list: the offer
    // limit, the request-id sequence and the booking policy all count
    // `active_contracts`, and a finished booking sitting in it moves every one
    // of them.
    assert!(
        game_state
            .active_contracts
            .iter()
            .all(|request| request.status.is_live()),
        "active_contracts must only ever hold live work"
    );
    assert_eq!(
        game_state.live_contract_count(),
        game_state.active_contracts.len()
    );

    // And releasing the companion afterwards must not put it back on the desk.
    release_monster(&mut game_state, "monster_001").expect("release should work");
    assert!(matches!(
        game_state.resolved_contracts[0].status,
        ContractStatus::Completed
    ));
}
#[test]
fn every_skill_the_data_names_can_actually_be_trained_and_scored() {
    let data = crate::support::test_game_data();
    let mut skills = CompanionSkillState::default();

    // A skill id that reaches `increment_skill` and is not recognised silently
    // trains nothing and renders as "Unknown". Anything a room claims to teach
    // has to survive the whole round trip.
    for room in &data.guild_rooms.rooms {
        for skill_id in &room.trained_skill_ids {
            assert!(
                increment_skill(&mut skills, skill_id, 1),
                "room '{}' trains '{skill_id}', which increment_skill does not recognise",
                room.id
            );
            assert_ne!(
                format_skill_name(skill_id),
                "Unknown",
                "room '{}' trains '{skill_id}', which has no display name",
                room.id
            );
            assert!(
                companion_skill_value(&skills, skill_id) > 0,
                "room '{}' trains '{skill_id}', which companion_skill_value reads as zero",
                room.id
            );
        }
    }
}
#[test]
fn shipped_rooms_offer_a_real_training_route_for_every_displayed_skill() {
    let data = crate::support::test_game_data();

    for skill_id in monsterhall::engine::SKILL_IDS {
        assert!(
            data.guild_rooms.rooms.iter().any(|room| room
                .trained_skill_ids
                .iter()
                .any(|trained| trained == skill_id)),
            "displayed skill '{skill_id}' has no shipped room training route"
        );
    }
}
#[test]
fn advanced_contracts_value_navigation_arcana_and_strength() {
    let data = crate::support::test_game_data();

    for skill_id in ["navigation", "arcana", "strength"] {
        assert!(
            data.contracts.requests.iter().any(|request| {
                monsterhall::engine::progression_skill_value(
                    &request.required_skill_thresholds,
                    skill_id,
                ) > 0
            }),
            "no authored contract values {skill_id}"
        );
    }
}
#[test]
fn traits_change_what_a_companion_is_worth() {
    let data = crate::support::test_game_data();
    let plain = test_monster(Vec::new());
    let stonebound = test_monster(vec!["stonebound".to_owned()]);

    let plain_stats = monsterhall::engine::effective_stats(&data, &plain);
    let bonus_stats = monsterhall::engine::effective_stats(&data, &stonebound);

    assert_eq!(plain_stats.endurance, plain.stats.endurance);
    assert!(
        bonus_stats.endurance > plain_stats.endurance,
        "stonebound authors an endurance bonus; effective_stats must apply it"
    );
    // Summed on demand rather than baked in at hatch, because mutations grant
    // traits after a companion exists.
    assert_eq!(
        stonebound.stats.endurance, plain.stats.endurance,
        "the bonus must not have been written into the base stats"
    );
}
#[test]
fn a_room_can_only_teach_a_skill_its_own_work_feeds() {
    let data = crate::support::test_game_data();

    // `skill_ids_from_work_history_gains` maps banked work to skills, and
    // `apply_guild_job_progression` filters that against the room's
    // `trained_skill_ids`. A room listing a skill no shift there can bank
    // advertises a lesson it never gives — the intersection is empty and the
    // entry does nothing but inflate `guild_job_skill_bonus`.
    for room in &data.guild_rooms.rooms {
        let bankable = skill_ids_from_work_history_gains(
            &monsterhall::data::CompanionWorkHistoryProgressionData {
                scouting_runs: room.work_history_gains.scouting_runs,
                guard_duties: room.work_history_gains.guard_duties,
                hospitality_jobs: room.work_history_gains.hospitality_jobs,
                craft_jobs: room.work_history_gains.craft_jobs,
                contracts_completed: room.work_history_gains.contracts_completed,
                recovery_shifts: room.work_history_gains.recovery_shifts,
                hatchery_assists: room.work_history_gains.hatchery_assists,
            },
        );

        for skill_id in &room.trained_skill_ids {
            // Charm has its own path through `should_gain_charm` and is not fed
            // by a work-history category.
            if skill_id == "charm" {
                continue;
            }
            assert!(
                bankable.iter().any(|id| id == skill_id),
                "room '{}' trains '{skill_id}' but banks no work that teaches it; it can bank {bankable:?}",
                room.id
            );
        }
    }
}
#[test]
fn charm_odds_and_the_advertised_lesson_agree() {
    let data = crate::support::test_game_data();

    for room in &data.guild_rooms.rooms {
        let advertised = room.trained_skill_ids.iter().any(|id| id == "charm");
        let teaches =
            charm_training_chance_pct(room, false) > 0 || charm_training_chance_pct(room, true) > 0;

        assert_eq!(
            advertised, teaches,
            "room '{}' advertises charm: {advertised}, actually teaches it: {teaches}",
            room.id
        );

        for is_booking in [false, true] {
            assert!(
                charm_training_chance_pct(room, is_booking) <= 100,
                "room '{}' authors charm odds above certainty",
                room.id
            );
        }

        // Closing a booking is where charm is really learned, so no room may
        // teach less of it on a contract than on a quiet shift.
        assert!(
            charm_training_chance_pct(room, true) >= charm_training_chance_pct(room, false),
            "room '{}' teaches less charm on a booking than on an ordinary shift",
            room.id
        );
    }
}
#[test]
fn every_skill_counts_towards_what_a_companion_is_worth() {
    use monsterhall::engine::companion_skill_total;

    let base = CompanionSkillState::default();
    assert_eq!(companion_skill_total(&base), 0);

    for skill_id in [
        "scouting",
        "guarding",
        "hospitality",
        "crafting",
        "charm",
        "recovery",
        "bargaining",
        "navigation",
        "arcana",
        "strength",
    ] {
        let mut skills = CompanionSkillState::default();
        assert!(
            increment_skill(&mut skills, skill_id, 5),
            "'{skill_id}' should be a real skill"
        );
        assert_eq!(
            companion_skill_total(&skills),
            5,
            "'{skill_id}' is trainable but does not count towards a companion's worth"
        );
    }
}
#[test]
fn every_trained_skill_raises_a_companions_wage() {
    let data = crate::support::test_game_data();
    let day_cycle = &data.config.day_cycle;
    let base = companion_daily_wage(day_cycle, None, &test_monster(Vec::new()));

    // Wages are the guild's answer to a roster that earns more as it gets
    // stronger. The formula was written against five skills and never revisited
    // when the other five became trainable, which made training them free.
    let divisor = day_cycle.skill_wage_divisor.max(1);
    for skill_id in [
        "scouting",
        "guarding",
        "hospitality",
        "crafting",
        "charm",
        "recovery",
        "bargaining",
        "navigation",
        "arcana",
        "strength",
    ] {
        let mut monster = test_monster(Vec::new());
        assert!(increment_skill(&mut monster.skills, skill_id, divisor));
        assert!(
            companion_daily_wage(day_cycle, None, &monster) > base,
            "'{skill_id}' can be trained but does not cost the guild anything"
        );
    }
}
#[test]
fn egg_star_ratings_span_the_whole_rank_ladder() {
    let data = crate::support::test_game_data();
    let day_cycle = &data.config.day_cycle;
    let top_rank = max_quality_rank(day_cycle);

    // The hatchery screen carried a hardcoded copy of this that capped at three
    // against a five-rank ladder, so every egg at grade 10 or better was shown
    // worse than it was — and rank drives `quality_income_multipliers_pct`, where
    // rank 5 earns ten times rank 1. Anything that recomputes a rating instead of
    // asking the config will drift the same way.
    let highest_threshold = day_cycle
        .egg_quality_rank_thresholds
        .iter()
        .copied()
        .max()
        .expect("the rank ladder must have thresholds");
    assert_eq!(
        egg_quality_rank(day_cycle, highest_threshold),
        top_rank,
        "an egg at the top authored threshold must hatch the top rank"
    );
    assert_eq!(egg_quality_rank(day_cycle, 0), 1);

    // Every rank on the ladder has to be reachable by some grade, or the
    // thresholds describe ranks the game can never hand out.
    let reachable = (0..=highest_threshold + 1)
        .map(|grade| egg_quality_rank(day_cycle, grade))
        .collect::<std::collections::HashSet<_>>();
    for rank in 1..=top_rank {
        assert!(
            reachable.contains(&rank),
            "rank {rank} is authored but no grade score produces it"
        );
    }
}
#[test]
fn refining_climbs_every_rung_of_the_star_ladder() {
    let data = crate::support::test_game_data();
    let day_cycle = &data.config.day_cycle;
    let top_rank = max_quality_rank(day_cycle);

    for rank in 1..top_rank {
        let mut game_state = monsterhall::engine::create_new_game_state(&data);
        // Rank 1 is everything below the first threshold; every rank above it
        // starts exactly at the threshold before it.
        let grade = if rank == 1 {
            0
        } else {
            day_cycle.egg_quality_rank_thresholds[usize::from(rank) - 2]
        };
        assert_eq!(
            egg_quality_rank(day_cycle, grade),
            rank,
            "test setup: grade {grade} should be rank {rank}"
        );

        game_state.egg_inventory.clear();
        for index in 0..2u32 {
            game_state.egg_inventory.push(EggState {
                id: format!("egg_{index:03}"),
                source_floor_id: "tower_core".to_owned(),
                possible_species_ids: vec!["slime_companion".to_owned()],
                selected_species_id: None,
                incubation_state: EggIncubationState::Raw,
                grade_score: grade,
                preparation_focus: None,
            });
        }
        sync_egg_resource_count(&mut game_state);

        convert_egg(&data, &mut game_state, "egg_000", EggConversionKind::Refine)
            .unwrap_or_else(|error| panic!("refining two rank-{rank} eggs should work: {error}"));

        let refined = game_state
            .egg_inventory
            .first()
            .expect("refining leaves one egg behind");
        assert_eq!(
            egg_quality_rank(day_cycle, refined.grade_score),
            rank + 1,
            "two rank-{rank} eggs should refine into exactly one rank-{}",
            rank + 1
        );
    }
}
#[test]
fn refining_stops_at_the_top_of_the_ladder() {
    let data = crate::support::test_game_data();
    let day_cycle = &data.config.day_cycle;
    let top_grade = day_cycle
        .egg_quality_rank_thresholds
        .iter()
        .copied()
        .max()
        .expect("the rank ladder must have thresholds");
    let mut game_state = monsterhall::engine::create_new_game_state(&data);

    game_state.egg_inventory.clear();
    for index in 0..2u32 {
        game_state.egg_inventory.push(EggState {
            id: format!("egg_{index:03}"),
            source_floor_id: "tower_core".to_owned(),
            possible_species_ids: vec!["slime_companion".to_owned()],
            selected_species_id: None,
            incubation_state: EggIncubationState::Raw,
            grade_score: top_grade,
            preparation_focus: None,
        });
    }
    sync_egg_resource_count(&mut game_state);

    assert!(
        convert_egg(&data, &mut game_state, "egg_000", EggConversionKind::Refine).is_err(),
        "two top-rank eggs must not refine into a rank the ladder does not have"
    );
}
#[test]
fn an_unassigned_expedition_reports_no_injury_risk_rather_than_a_number() {
    let data = crate::support::test_game_data();
    let mut game_state = monsterhall::engine::create_new_game_state(&data);
    game_state.monsters = vec![test_monster(Vec::new())];
    let floor = data
        .floors
        .floors
        .iter()
        .find(|floor| game_state.town.unlocked_floor_ids.contains(&floor.id))
        .expect("a starting floor is unlocked");
    let mission_id = floor
        .mission_ids
        .first()
        .expect("the starting floor has a mission");

    let preview = preview_expedition_plan(
        &data,
        &game_state,
        &floor.id,
        mission_id,
        &ExpeditionPriority::Balanced,
    )
    .expect("preview");

    // Nobody assigned means nobody to hurt. This used to fall back to
    // `i32::MIN / 2`, which the planning screen printed as
    // "Injury Risk -1073741824" every time it was opened before a party existed.
    assert!(
        preview.injury_risk_score.is_none(),
        "an empty party must not produce an injury number, got {:?}",
        preview.injury_risk_score
    );
}
#[test]
fn the_starting_companion_has_dependable_egg_hunt_odds() {
    let data = crate::support::test_game_data();
    let mut game_state = monsterhall::engine::create_new_game_state(&data);
    let mut monster = test_monster(Vec::new());
    let floor = data
        .floors
        .floors
        .iter()
        .find(|floor| game_state.town.unlocked_floor_ids.contains(&floor.id))
        .expect("a starting floor is unlocked");
    let mission = data
        .missions
        .missions
        .iter()
        .find(|mission| mission.id == "egg_hunt")
        .expect("the opening needs an egg hunt");
    monster.current_job = CompanionJobState::OnExpedition {
        expedition_id: "expedition_001".to_owned(),
    };
    game_state.monsters = vec![monster];
    game_state.active_expedition = Some(ExpeditionState {
        expedition_id: "expedition_001".to_owned(),
        floor_id: floor.id.clone(),
        mission_id: mission.id.clone(),
        priority: ExpeditionPriority::Balanced,
        assigned_monster_ids: vec!["monster_001".to_owned()],
    });

    let preview = preview_expedition_plan(
        &data,
        &game_state,
        &floor.id,
        &mission.id,
        &ExpeditionPriority::Balanced,
    )
    .expect("opening egg hunt preview");

    assert!(
        preview.success_chance_pct >= 80,
        "the only starting companion must not be luck-locked out of recruitment, got {}%",
        preview.success_chance_pct
    );
    assert!(
        preview.projected_eggs > 0,
        "the dependable opening egg hunt must actually offer recruitment"
    );
}
#[test]
fn advanced_training_changes_the_expedition_preview_it_describes() {
    let data = crate::support::test_game_data();
    let mut game_state = monsterhall::engine::create_new_game_state(&data);
    let mut monster = test_monster(Vec::new());
    let floor = data
        .floors
        .floors
        .iter()
        .find(|floor| game_state.town.unlocked_floor_ids.contains(&floor.id))
        .expect("a starting floor is unlocked");
    let mission = data
        .missions
        .missions
        .iter()
        .find(|mission| mission.id == "resource_run")
        .expect("the opening floor should support a resource run");
    monster.current_job = CompanionJobState::OnExpedition {
        expedition_id: "expedition_001".to_owned(),
    };
    game_state.monsters = vec![monster];
    game_state.active_expedition = Some(ExpeditionState {
        expedition_id: "expedition_001".to_owned(),
        floor_id: floor.id.clone(),
        mission_id: mission.id.clone(),
        priority: ExpeditionPriority::Balanced,
        assigned_monster_ids: vec!["monster_001".to_owned()],
    });

    let preview = |state: &GameState| {
        preview_expedition_plan(
            &data,
            state,
            &floor.id,
            &mission.id,
            &ExpeditionPriority::Balanced,
        )
        .expect("expedition preview")
    };
    let base = preview(&game_state);

    game_state.monsters[0].skills.navigation = 12;
    let navigated = preview(&game_state);
    assert!(navigated.success_score > base.success_score);

    game_state.monsters[0].skills.navigation = 0;
    game_state.monsters[0].skills.strength = 12;
    let strengthened = preview(&game_state);
    assert!(strengthened.projected_materials > base.projected_materials);

    game_state.monsters[0].skills.strength = 0;
    game_state.monsters[0].skills.arcana = 12;
    let arcane = preview(&game_state);
    assert!(arcane.projected_arcane_residue > base.projected_arcane_residue);
}
