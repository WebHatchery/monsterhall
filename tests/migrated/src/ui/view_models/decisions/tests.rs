use super::*;
use crate::support::test_game_data;
use monsterhall::engine::{
    advance_opening_step, build_first_room, create_new_game_state, create_opening_egg,
    initialize_first_debt, refresh_contracts, resolve_first_client,
};

#[test]
fn simulated_opening_flow_points_journal_to_chamber_when_egg_is_waiting() {
    let data = test_game_data();
    let mut game_state = create_new_game_state(&data);

    advance_opening_step(&data, &mut game_state).expect("camp step should advance");
    advance_opening_step(&data, &mut game_state).expect("discovery step should advance");
    advance_opening_step(&data, &mut game_state).expect("incubation step should advance");
    advance_opening_step(&data, &mut game_state).expect("hatch step should advance");
    build_first_room(&data, &mut game_state).expect("first room should build");
    create_opening_egg(&mut game_state, "slime_companion");

    let priority = daily_priority_summary(&data, &game_state);
    let guidance = onboarding_lines(&data, &game_state);

    assert_eq!(
        priority.title,
        data.ui_text.town_overview.priority_eggs_title
    );
    assert!(matches!(
        action_from_action_hint(&data, &priority.action_hint),
        monsterhall::ui::actions::UiAction::OpenHatcheryManagement
    ));
    assert_eq!(
        guidance,
        data.ui_text.town_overview.onboarding_chamber_lines
    );
    assert!(game_state
        .event_log
        .iter()
        .any(|entry| entry.contains("sealed hatchery hidden in the ruined guild hall")));
    assert!(game_state
        .event_log
        .iter()
        .any(|entry| entry.contains("drop of your blood")));
}

#[test]
fn simulated_opening_completion_records_journal_history_after_first_client() {
    let data = test_game_data();
    let mut game_state = create_new_game_state(&data);

    advance_opening_step(&data, &mut game_state).expect("camp step should advance");
    advance_opening_step(&data, &mut game_state).expect("discovery step should advance");
    advance_opening_step(&data, &mut game_state).expect("incubation step should advance");
    advance_opening_step(&data, &mut game_state).expect("hatch step should advance");
    build_first_room(&data, &mut game_state).expect("first room should build");
    resolve_first_client(&data, &mut game_state).expect("first client should resolve");
    initialize_first_debt(&data, &mut game_state).expect("first debt should initialize");
    refresh_contracts(&data, &mut game_state).expect("contracts should refresh");

    let guidance = onboarding_lines(&data, &game_state);
    let priority = daily_priority_summary(&data, &game_state);

    assert!(game_state.story_progress.first_client_completed);
    assert!(game_state.debt.is_some());
    assert!(!game_state.active_contracts.is_empty());
    assert!(guidance.iter().any(|line| line.contains("Debt")));
    assert_eq!(
        priority.title, data.ui_text.town_overview.priority_early_tower_title,
        "fresh contract offers must not send the opening priority past floor 3"
    );
    assert!(game_state
        .event_log
        .iter()
        .any(|entry| entry.contains("proved Monsterhall can pay the debt")));
    assert!(game_state.event_log.len() >= 6);
}

/// The debt window is the campaign's fail condition, and its own copy tells
/// the player to favour reliable work over speculation — so it has to be
/// able to say that while there is speculation available. It used to rank
/// below eggs, so one egg in the inventory hid the debt warning entirely.
#[test]
fn an_imminent_debt_outranks_a_waiting_egg() {
    let data = test_game_data();
    let mut game_state = create_new_game_state(&data);
    game_state.monsters = vec![monsterhall::state::CompanionState {
        quality_rank: 1,
        ..Default::default()
    }];
    create_opening_egg(&mut game_state, "slime_companion");
    initialize_first_debt(&data, &mut game_state).expect("debt should initialize");
    if let Some(debt) = &mut game_state.debt {
        debt.days_until_due = 1;
    }

    let priority = daily_priority_summary(&data, &game_state);

    assert_eq!(
        priority.title, data.ui_text.town_overview.priority_debt_title,
        "a payment due tomorrow must not be hidden behind an egg"
    );
}

#[test]
fn foreclosure_outranks_every_daily_priority() {
    let data = test_game_data();
    let mut game_state = create_new_game_state(&data);
    game_state.campaign_failure = Some(monsterhall::state::CampaignFailureState {
        day: 42,
        reason: "Monsterhall was foreclosed.".to_owned(),
    });

    let priority = daily_priority_summary(&data, &game_state);

    assert_eq!(
        priority.title,
        data.ui_text.town_overview.priority_foreclosed_title
    );
    assert_eq!(priority.color, theme::DANGER);
}

/// And once the guild is full, "grow the roster before the day ends" is the
/// one thing hatching cannot do, so the panel has to move on to advice the
/// player can act on.
#[test]
fn a_full_guild_stops_being_told_to_grow_the_roster() {
    let data = test_game_data();
    let mut game_state = create_new_game_state(&data);
    let cap = monsterhall::engine::effective_population_cap(&data, &game_state);
    game_state.monsters = (0..cap)
        .map(|index| monsterhall::state::CompanionState {
            id: format!("monster_{index:03}"),
            quality_rank: 1,
            ..Default::default()
        })
        .collect();
    create_opening_egg(&mut game_state, "slime_companion");
    game_state.debt = None;

    let priority = daily_priority_summary(&data, &game_state);

    assert_ne!(
        priority.title, data.ui_text.town_overview.priority_eggs_title,
        "a guild at its cap cannot grow the roster, so it must not be told to"
    );

    // Below the cap the egg is still the right call.
    game_state.monsters.pop();
    assert_eq!(
        daily_priority_summary(&data, &game_state).title,
        data.ui_text.town_overview.priority_eggs_title
    );
}

#[test]
fn a_new_guild_is_pointed_to_floor_three_instead_of_the_crown() {
    let data = test_game_data();
    let mut game_state = create_new_game_state(&data);
    game_state.monsters = vec![monsterhall::state::CompanionState {
        quality_rank: 1,
        ..Default::default()
    }];

    let priority = daily_priority_summary(&data, &game_state);

    assert_eq!(
        priority.title,
        data.ui_text.town_overview.priority_early_tower_title
    );
    assert!(matches!(
        action_from_action_hint(&data, &priority.action_hint),
        monsterhall::ui::actions::UiAction::OpenExpeditionPlanning
    ));
}

#[test]
fn the_crown_only_becomes_todays_priority_once_its_floor_is_open() {
    let data = test_game_data();
    let mut game_state = create_new_game_state(&data);
    game_state.monsters = vec![monsterhall::state::CompanionState {
        quality_rank: 1,
        ..Default::default()
    }];
    game_state
        .town
        .unlocked_floor_ids
        .push(monsterhall::engine::CROWN_FLOOR_ID.to_owned());

    assert_eq!(
        daily_priority_summary(&data, &game_state).title,
        data.ui_text.town_overview.priority_crown_title
    );
}

/// A day's work must not make the game tell you to rest somebody who is
/// still delivering everything she has.
///
/// The old thresholds were `stress >= 3 || fatigue >= 3` against allowances
/// of twenty and thirty, so a single guild shift — ten fatigue, four stress
/// — flipped every companion to "hurt" while her effectiveness was still
/// exactly 100. Resting her cost a day and recovered nothing.
#[test]
fn readiness_follows_the_condition_system_that_decides_output() {
    let data = test_game_data();
    let day_cycle = &data.config.day_cycle;
    let mut monster = monsterhall::state::CompanionState {
        quality_rank: 1,
        ..Default::default()
    };

    // One guild shift's worth of wear.
    monster.fatigue = day_cycle.guild_job_fatigue;
    monster.stress = day_cycle.guild_job_stress;
    assert_eq!(
        monsterhall::engine::companion_effectiveness(&data, &monster),
        100,
        "test premise: one shift should still leave her at full output"
    );
    assert_ne!(
        monster_role_summary(&data, &monster).readiness_label,
        data.ui_text.monster_profile.readiness_hurt_label,
        "a companion working at full rate must not be reported as hurt"
    );

    // Worn past her allowances, where the engine really does dock her.
    monster.fatigue = day_cycle.condition_effects.fatigue_allowance + 40;
    monster.stress = day_cycle.condition_effects.stress_allowance + 40;
    assert!(monsterhall::engine::companion_effectiveness(&data, &monster) < 100);
    assert_eq!(
        monster_role_summary(&data, &monster).readiness_label,
        data.ui_text.monster_profile.readiness_hurt_label,
        "once condition costs output, the screen should say so"
    );
}

/// Injury has a zero allowance, so a real one costs output immediately and
/// must read as hurt — the case the old thresholds got right.
///
/// A *scratch* does not, and should not: `penalty_pct` is integer
/// arithmetic, so an injury of 1 against 6% per ten points costs nothing at
/// all, and it heals on its own the next day whatever the companion is
/// doing. Advising a rest day for it would be the same wrong advice in
/// miniature.
#[test]
fn a_real_injury_reads_as_hurt_and_a_scratch_does_not() {
    let data = test_game_data();
    let hurt = monsterhall::state::CompanionState {
        quality_rank: 1,
        // What a failed expedition actually inflicts.
        injury: 6,
        ..Default::default()
    };
    let scratched = monsterhall::state::CompanionState {
        quality_rank: 1,
        injury: 1,
        ..Default::default()
    };

    assert!(monsterhall::engine::companion_effectiveness(&data, &hurt) < 100);
    assert_eq!(
        monster_role_summary(&data, &hurt).readiness_label,
        data.ui_text.monster_profile.readiness_hurt_label
    );

    assert_eq!(
        monsterhall::engine::companion_effectiveness(&data, &scratched),
        100
    );
    assert_ne!(
        monster_role_summary(&data, &scratched).readiness_label,
        data.ui_text.monster_profile.readiness_hurt_label
    );
}

#[test]
fn every_role_the_engine_assigns_has_its_own_label() {
    let data = crate::support::test_game_data();

    // `monster_depth_role_label` maps over `monster_role` and falls through to
    // "versatile". A role added to the engine without a label would take that
    // fallback silently, so the profile screen would call a specialist a
    // generalist while `role_affinity` paid her the specialist bonus — the same
    // shape as the two copies this replaced.
    let mut seen = std::collections::HashMap::new();
    for (traits, corruption, bond, charm_skill) in [
        (vec![], 0u32, 0u32, 0u32),
        (vec!["corruption_tuned".to_owned()], 0, 0, 0),
        (vec!["hatchery_attuned".to_owned()], 0, 0, 0),
        (vec!["calming_presence".to_owned()], 0, 0, 0),
        (vec![], 10, 0, 0),
        (vec![], 0, 8, 0),
        (vec![], 0, 0, 2),
    ] {
        let mut monster = monsterhall::state::CompanionState {
            id: "monster_001".to_owned(),
            species_id: "slime_companion".to_owned(),
            name: "Mira".to_owned(),
            quality_rank: 1,
            stats: monsterhall::data::StatBlockData {
                power: 3,
                charm: 3,
                endurance: 5,
                instinct: 4,
            },
            trait_ids: traits,
            ..Default::default()
        };
        monster.corruption = corruption;
        monster.bond = bond;
        monster.skills.charm = charm_skill;
        let role = monsterhall::engine::monster_role(&data, &monster);
        let label = monster_depth_role_label(&data, &monster);
        if let Some(previous) = seen.insert(role, label.clone()) {
            assert_eq!(
                previous, label,
                "role '{role}' produced two different labels"
            );
        }
        if role != "versatile" {
            assert_ne!(
                label, "versatile",
                "role '{role}' fell through to the generalist label"
            );
        }
    }
    assert!(
        seen.len() >= 5,
        "the fixtures should exercise most roles, only reached {:?}",
        seen.keys().collect::<Vec<_>>()
    );
}

#[test]
fn a_locked_building_names_the_foundation_the_player_needs() {
    let data = crate::support::test_game_data();
    let mut game_state = monsterhall::engine::create_new_game_state(&data);
    game_state.resources.gold = u32::MAX;
    game_state.resources.tower_materials = u32::MAX;
    game_state.resources.relics = u32::MAX;
    game_state.resources.arcane_residue = u32::MAX;
    let forge = data
        .buildings
        .buildings
        .iter()
        .find(|building| building.id == "forge_corner")
        .expect("the shipped catalogue should include the forge");

    let summary = building_decision_summary(&data, &game_state, forge);

    assert!(summary.can_afford, "this fixture isolates prerequisites");
    assert_eq!(
        summary.status_label,
        data.ui_text.town_management.locked_by_prerequisite_label
    );
    assert_eq!(summary.missing_prerequisite_names, ["Alchemy Bench"]);
}
