use super::*;

#[test]
fn invalid_expedition_mission_is_rejected_before_runtime_resolution() {
    let data = test_game_data();
    let mut game_state = monsterhall::engine::create_new_game_state(&data);
    game_state.active_expedition = Some(monsterhall::state::ExpeditionState {
        expedition_id: "expedition_001".to_owned(),
        floor_id: "floor_1_slick_cellars".to_owned(),
        mission_id: "missing_mission".to_owned(),
        priority: monsterhall::state::ExpeditionPriority::Balanced,
        assigned_monster_ids: vec![],
    });

    let error = validate_game_state_references(&data, &game_state)
        .expect_err("invalid mission should be rejected");

    assert!(error.contains("unknown mission 'missing_mission'"));
}

#[test]
fn unknown_archived_relic_is_rejected_before_runtime() {
    let data = test_game_data();
    let mut game_state = monsterhall::engine::create_new_game_state(&data);
    game_state
        .town
        .discovered_relic_ids
        .push("missing_relic".to_owned());

    let error = validate_game_state_references(&data, &game_state)
        .expect_err("unknown archive entry should be rejected");

    assert!(error.contains("discovered_relic_ids"));
    assert!(error.contains("missing_relic"));
}
