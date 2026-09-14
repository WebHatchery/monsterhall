use super::debt_tile_color;
use monsterhall::state::{CampaignFailureState, DebtState, GameState};
use monsterhall::ui::theme;

fn state_with(gold: u32, due: u32, days_until_due: u32) -> GameState {
    let mut game_state = GameState::default();
    game_state.resources.gold = gold;
    game_state.debt = Some(DebtState {
        active_milestone_id: "scrap_note_1".to_owned(),
        current_balance_due: due,
        days_until_due,
        ..DebtState::default()
    });
    game_state
}

/// The tile turned red on the calendar alone, so a guild holding ten times
/// the payment was painted as though it were about to default, and a guild
/// that could not cover the amount at all read as merely amber until the
/// last two days.
#[test]
fn the_debt_tile_warns_about_the_purse_and_not_the_calendar() {
    assert_eq!(
        debt_tile_color(&state_with(2_500, 250, 1)),
        theme::POSITIVE,
        "a guild that can clear the payment today is not at risk"
    );
    assert_eq!(
        debt_tile_color(&state_with(10, 250, 9)),
        theme::WARNING,
        "short of the amount with days left is a warning"
    );
    assert_eq!(
        debt_tile_color(&state_with(10, 250, 0)),
        theme::DANGER,
        "short of the amount on the day it falls due is the miss itself"
    );
    assert_eq!(
        debt_tile_color(&GameState::default()),
        theme::POSITIVE,
        "no debt at all is the best case, not a warning"
    );

    let foreclosed = GameState {
        campaign_failure: Some(CampaignFailureState {
            day: 42,
            reason: "Foreclosed".to_owned(),
        }),
        ..GameState::default()
    };
    assert_eq!(debt_tile_color(&foreclosed), theme::DANGER);
}
