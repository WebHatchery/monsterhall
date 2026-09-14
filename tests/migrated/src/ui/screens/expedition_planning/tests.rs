use super::{floor_difficulty_color, party_condition_color};
use crate::support::test_game_data;
use monsterhall::ui::theme;

/// The Expedition Desk opens with nobody assigned, so the floor's own colour
/// is the first thing a player reads about it — and `difficulty >= 5`, from
/// when the tower was three floors deep, made every floor in a 20-to-104
/// catalogue read as lethal.
#[test]
fn a_shallow_floor_does_not_read_as_lethal() {
    let data = test_game_data();
    let shallowest = data
        .floors
        .floors
        .iter()
        .map(|floor| floor.difficulty)
        .min()
        .expect("the tower should have floors");
    let deepest = data
        .floors
        .floors
        .iter()
        .map(|floor| floor.difficulty)
        .max()
        .expect("the tower should have floors");

    assert_eq!(
        floor_difficulty_color(&data, shallowest),
        theme::POSITIVE,
        "the first floor of the tower should not be painted as its worst"
    );
    assert_eq!(
        floor_difficulty_color(&data, deepest),
        theme::DANGER,
        "the bottom of the tower should be"
    );
}

/// Condition costs output the moment it is under 100, and cannot fall past
/// the authored floor. Those are the two numbers; 95 and 75 were not.
#[test]
fn party_condition_turns_where_the_engine_says_it_costs_something() {
    let data = test_game_data();
    let floor = data
        .config
        .day_cycle
        .condition_effects
        .min_effectiveness_pct;

    assert_eq!(party_condition_color(&data, 100), theme::POSITIVE);
    assert_eq!(party_condition_color(&data, 99), theme::WARNING);
    assert_eq!(party_condition_color(&data, floor + 1), theme::WARNING);
    assert_eq!(party_condition_color(&data, floor), theme::DANGER);
}
