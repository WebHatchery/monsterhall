use super::*;
use monsterhall::state::{CampaignFailureState, DebtState, FloorSurveyState, GameState};

fn winning_state() -> GameState {
    let mut state = GameState::default();
    state.town.floor_surveys.push(FloorSurveyState {
        floor_id: CROWN_FLOOR_ID.to_owned(),
        surveys: 1,
    });
    state.story_progress.completed_contract_template_ids = vec![
        CARTOGRAPHER_REQUEST_ID.to_owned(),
        BELLWARDEN_REQUEST_ID.to_owned(),
    ];
    state.story_progress.paid_debt_milestone_ids = vec![FINAL_DEBT_ID.to_owned()];
    state
}

#[test]
fn every_three_of_four_combination_stays_incomplete() {
    for missing in 0..4 {
        let mut state = winning_state();
        match missing {
            0 => state.town.floor_surveys.clear(),
            1 => state
                .story_progress
                .completed_contract_template_ids
                .retain(|id| id != CARTOGRAPHER_REQUEST_ID),
            2 => state
                .story_progress
                .completed_contract_template_ids
                .retain(|id| id != BELLWARDEN_REQUEST_ID),
            _ => state.debt = Some(DebtState::default()),
        }
        assert!(!try_complete_campaign(&mut state, 200));
        assert!(state.campaign_completion.is_none());
    }
}

#[test]
fn each_condition_alone_stays_incomplete() {
    for present in 0..4 {
        let mut state = GameState::default();
        match present {
            0 => state.town.floor_surveys.push(FloorSurveyState {
                floor_id: CROWN_FLOOR_ID.to_owned(),
                surveys: 1,
            }),
            1 => state
                .story_progress
                .completed_contract_template_ids
                .push(CARTOGRAPHER_REQUEST_ID.to_owned()),
            2 => state
                .story_progress
                .completed_contract_template_ids
                .push(BELLWARDEN_REQUEST_ID.to_owned()),
            _ => state
                .story_progress
                .paid_debt_milestone_ids
                .push(FINAL_DEBT_ID.to_owned()),
        }
        assert!(!try_complete_campaign(&mut state, 200));
    }
}

#[test]
fn fourth_condition_awards_once_and_records_the_day() {
    let mut state = winning_state();
    assert!(try_complete_campaign(&mut state, 217));
    assert_eq!(
        state.campaign_completion.as_ref().map(|end| end.day),
        Some(217)
    );
    assert_eq!(
        state
            .town
            .discovered_relic_ids
            .iter()
            .filter(|id| id.as_str() == CROWN_SEED_RELIC_ID)
            .count(),
        1
    );
    let log_len = state.event_log.len();
    assert!(!try_complete_campaign(&mut state, 218));
    assert_eq!(state.event_log.len(), log_len);
}

#[test]
fn foreclosure_cannot_become_victory() {
    let mut state = winning_state();
    state.campaign_failure = Some(CampaignFailureState {
        day: 100,
        reason: "Foreclosed".to_owned(),
    });
    assert!(!try_complete_campaign(&mut state, 101));
    assert!(state.campaign_completion.is_none());
}

#[test]
fn completion_survives_a_save_round_trip() {
    let mut state = winning_state();
    assert!(try_complete_campaign(&mut state, 217));
    let json = serde_json::to_string(&state).expect("completion should serialize");
    let restored: GameState = serde_json::from_str(&json).expect("completion should deserialize");
    assert_eq!(restored.campaign_completion, state.campaign_completion);
    assert!(!try_complete_campaign(&mut state, 218));
}

#[test]
fn continued_play_cannot_foreclose_a_completed_campaign() {
    let data = crate::support::test_game_data();
    let mut state = winning_state();
    assert!(try_complete_campaign(&mut state, 217));
    state.debt = Some(DebtState {
        active_milestone_id: FINAL_DEBT_ID.to_owned(),
        days_until_due: 0,
        missed_payment_count: data.debt_milestones.maximum_consecutive_misses,
        ..DebtState::default()
    });
    monsterhall::engine::debt::resolve_debt_cycle(
        &data,
        &mut state,
        &mut Vec::new(),
        &mut Vec::new(),
        &mut Vec::new(),
    );
    assert!(state.campaign_failure.is_none());
}
