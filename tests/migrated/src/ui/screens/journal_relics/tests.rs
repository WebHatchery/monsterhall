use super::*;
use crate::support::test_game_data;

#[test]
fn archive_lists_only_known_discoveries_newest_first() {
    let data = test_game_data();
    let mut state = GameState::default();
    state.town.discovered_relic_ids = vec![
        data.relics.relics[0].id.clone(),
        "missing_mod_relic".to_owned(),
        data.relics.relics[1].id.clone(),
    ];

    let lines = relic_archive_lines(&data, &state, 0, 2);

    assert_eq!(lines.len(), 2);
    assert!(lines[0].starts_with(&data.relics.relics[1].name));
    assert!(lines[1].starts_with(&data.relics.relics[0].name));
}

#[test]
fn archive_pages_reach_older_known_discoveries() {
    let data = test_game_data();
    let mut state = GameState::default();
    state.town.discovered_relic_ids = data
        .relics
        .relics
        .iter()
        .take(5)
        .map(|relic| relic.id.clone())
        .collect();

    assert_eq!(discovered_relic_count(&data, &state), 5);
    assert_eq!(relic_archive_page_count(5, 2), 3);
    let final_page = relic_archive_lines(&data, &state, 2, 2);
    assert_eq!(final_page.len(), 1);
    assert!(final_page[0].starts_with(&data.relics.relics[0].name));
}

#[test]
fn narrow_archive_pages_one_complete_description_at_a_time() {
    assert_eq!(relic_archive_page_size(320.0), 1);
    assert_eq!(relic_archive_page_size(520.0), 2);
}
