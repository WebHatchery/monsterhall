use super::*;
use crate::support::test_game_data;

#[test]
fn new_game_bootstrap_preserves_configured_starting_rooms() {
    let mut data = test_game_data();
    data.config.new_game.starting_room_ids =
        vec!["common_room".to_owned(), "packroom_annex".to_owned()];

    let game_state = create_new_game_state(&data);

    assert_eq!(
        game_state.town.unlocked_room_ids,
        vec!["common_room".to_owned(), "packroom_annex".to_owned()]
    );
}
