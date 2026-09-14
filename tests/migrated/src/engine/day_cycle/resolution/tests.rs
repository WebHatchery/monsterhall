use super::*;
use crate::support::test_game_data;
use monsterhall::state::PlayerTownState;

#[test]
fn special_event_gold_keeps_pace_with_the_patron_market() {
    let data = test_game_data();
    let game_state = GameState {
        town: PlayerTownState {
            patron_tiers: vec![
                "local_delvers".to_owned(),
                "guild_sponsors".to_owned(),
                "frontier_factions".to_owned(),
            ],
            ..PlayerTownState::default()
        },
        ..GameState::default()
    };

    assert_eq!(scaled_special_event_gold(&data, &game_state, 100), 275);
}
