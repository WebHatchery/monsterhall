use super::*;
use crate::support::test_game_data;

#[test]
fn roster_label_names_the_counter_a_companion_can_close() {
    let data = test_game_data();
    let floor = data
        .floors
        .floors
        .iter()
        .find(|floor| floor.id == "mirror_foundry")
        .expect("deep floor exists");
    let cartographer = CompanionState {
        species_id: "mirror_drake_cartographer".to_owned(),
        quality_rank: 3,
        ..CompanionState::default()
    };
    let unrelated = CompanionState {
        species_id: "minotaur_porter".to_owned(),
        quality_rank: 3,
        stats: monsterhall::data::StatBlockData {
            power: 10,
            charm: 0,
            endurance: 6,
            instinct: 1,
        },
        ..CompanionState::default()
    };

    assert!(expedition_species_label(&data, floor, &cartographer).contains("Prism route"));
    assert!(!expedition_species_label(&data, floor, &unrelated).contains("Counters"));
}
