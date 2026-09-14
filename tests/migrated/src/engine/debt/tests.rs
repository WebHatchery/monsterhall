use super::*;
use crate::support::test_game_data;
use monsterhall::state::{
    CompanionState, GameState, OpeningChapterStep, PlayerTownState, ResourcesState,
    StoryProgressState,
};

#[test]
fn missed_debt_payment_adds_penalty_and_stress() {
    let data = test_game_data();
    let mut game_state = GameState {
        current_day: 4,
        resources: ResourcesState {
            gold: 0,
            ..ResourcesState::default()
        },
        town: PlayerTownState::default(),
        monsters: vec![CompanionState::default()],
        story_progress: StoryProgressState {
            opening_step: OpeningChapterStep::Complete,
            first_client_completed: true,
            ..StoryProgressState::default()
        },
        ..GameState::default()
    };
    initialize_first_debt(&data, &mut game_state).expect("first debt should initialize");
    if let Some(debt) = &mut game_state.debt {
        debt.days_until_due = 1;
    }

    let mut debt_updates = Vec::new();
    let mut event_lines = Vec::new();
    let mut roster_updates = Vec::new();

    resolve_debt_cycle(
        &data,
        &mut game_state,
        &mut debt_updates,
        &mut event_lines,
        &mut roster_updates,
    );

    let debt = game_state.debt.expect("missed debt should remain active");
    assert!(debt.current_balance_due > 120);
    assert_eq!(debt.days_until_due, data.debt_milestones.miss_grace_days);
    assert!(game_state.monsters[0].stress > 0);
    assert!(debt_updates.iter().any(|line| line.contains("Missed")));
}

#[test]
fn repeated_misses_escalate_until_the_creditors_foreclose() {
    let data = test_game_data();
    let mut game_state = GameState {
        current_day: 42,
        town: PlayerTownState::default(),
        monsters: vec![CompanionState::default()],
        story_progress: StoryProgressState {
            opening_step: OpeningChapterStep::Complete,
            first_client_completed: true,
            ..StoryProgressState::default()
        },
        ..GameState::default()
    };
    initialize_first_debt(&data, &mut game_state).expect("first debt should initialize");

    let mut balance = game_state
        .debt
        .as_ref()
        .expect("debt should be active")
        .current_balance_due;
    let mut penalties = Vec::new();
    for miss in 1..=data.debt_milestones.maximum_consecutive_misses {
        game_state
            .debt
            .as_mut()
            .expect("debt should remain visible")
            .days_until_due = 1;
        resolve_debt_cycle(
            &data,
            &mut game_state,
            &mut Vec::new(),
            &mut Vec::new(),
            &mut Vec::new(),
        );
        let debt = game_state
            .debt
            .as_ref()
            .expect("debt should remain visible");
        penalties.push(debt.current_balance_due - balance);
        balance = debt.current_balance_due;
        assert_eq!(debt.missed_payment_count, miss);
    }

    assert_eq!(penalties, vec![25, 50, 75, 100, 125]);
    assert_eq!(game_state.monsters[0].stress, 60);
    let failure = game_state
        .campaign_failure
        .as_ref()
        .expect("the authored maximum consecutive miss should foreclose");
    assert_eq!(failure.day, 42);
    assert!(failure.reason.contains("campaign can no longer advance"));

    let frozen_day = game_state.current_day;
    let summary = monsterhall::engine::resolve_day(&data, &mut game_state);
    assert_eq!(summary.resolved_day, frozen_day);
    assert_eq!(game_state.current_day, frozen_day);
    assert!(pay_debt_now(&data, &mut game_state).is_err());
}

#[test]
fn late_debt_collects_once_player_can_cover_balance() {
    let data = test_game_data();
    let mut game_state = GameState {
        current_day: 6,
        resources: ResourcesState {
            gold: 130,
            ..ResourcesState::default()
        },
        town: PlayerTownState::default(),
        monsters: vec![CompanionState::default()],
        story_progress: StoryProgressState {
            opening_step: OpeningChapterStep::Complete,
            first_client_completed: true,
            ..StoryProgressState::default()
        },
        ..GameState::default()
    };
    initialize_first_debt(&data, &mut game_state).expect("first debt should initialize");
    if let Some(debt) = &mut game_state.debt {
        debt.current_balance_due = 130;
        debt.days_until_due = data.debt_milestones.miss_grace_days;
        debt.missed_payment_count = 1;
    }

    let mut debt_updates = Vec::new();
    let mut event_lines = Vec::new();
    let mut roster_updates = Vec::new();

    resolve_debt_cycle(
        &data,
        &mut game_state,
        &mut debt_updates,
        &mut event_lines,
        &mut roster_updates,
    );

    let debt = game_state
        .debt
        .expect("next debt milestone should become active after late payment");
    assert_eq!(game_state.resources.gold, 0);
    assert_eq!(debt.missed_payment_count, 0);
    assert!(matches!(
        debt.last_resolution,
        Some(DebtResolution::PaidLate)
    ));
    assert_ne!(
        debt.active_milestone_id,
        data.debt_milestones.first_milestone_id
    );
    assert!(debt_updates.iter().any(|line| line.contains("Paid")));
}

#[test]
fn final_debt_settles_early_only_after_reserve_target() {
    let data = test_game_data();
    let final_milestone = data
        .debt_milestones
        .milestones
        .iter()
        .find(|milestone| milestone.next_milestone_id.is_none())
        .expect("test data should have final debt milestone");
    let reserve_target = total_scheduled_debt(&data) / 10;
    let mut game_state = GameState {
        current_day: 300,
        resources: ResourcesState {
            gold: final_milestone.amount_due + reserve_target,
            ..ResourcesState::default()
        },
        town: PlayerTownState::default(),
        monsters: vec![CompanionState::default()],
        story_progress: StoryProgressState {
            opening_step: OpeningChapterStep::Complete,
            first_client_completed: true,
            ..StoryProgressState::default()
        },
        ..GameState::default()
    };
    game_state.debt = Some(DebtState {
        active_milestone_id: final_milestone.id.clone(),
        current_balance_due: final_milestone.amount_due,
        days_until_due: 30,
        missed_payment_count: 0,
        resolved_milestone_ids: Vec::new(),
        last_resolution: None,
        status_message: String::new(),
    });

    let mut debt_updates = Vec::new();
    let mut event_lines = Vec::new();
    let mut roster_updates = Vec::new();

    resolve_debt_cycle(
        &data,
        &mut game_state,
        &mut debt_updates,
        &mut event_lines,
        &mut roster_updates,
    );

    assert!(game_state.debt.is_none());
    assert_eq!(game_state.resources.gold, reserve_target);
}

#[test]
fn manual_debt_payment_advances_active_milestone() {
    let data = test_game_data();
    let mut game_state = GameState {
        current_day: 12,
        resources: ResourcesState {
            gold: 250,
            ..ResourcesState::default()
        },
        town: PlayerTownState::default(),
        monsters: vec![CompanionState::default()],
        story_progress: StoryProgressState {
            opening_step: OpeningChapterStep::Complete,
            first_client_completed: true,
            ..StoryProgressState::default()
        },
        ..GameState::default()
    };
    initialize_first_debt(&data, &mut game_state).expect("first debt should initialize");

    pay_debt_now(&data, &mut game_state).expect("manual payment should succeed");

    let debt = game_state
        .debt
        .expect("manual payment should advance to next milestone");
    assert_eq!(game_state.resources.gold, 0);
    assert_ne!(
        debt.active_milestone_id,
        data.debt_milestones.first_milestone_id
    );
    assert!(game_state
        .event_log
        .iter()
        .any(|entry| entry.contains("paid")));
}
