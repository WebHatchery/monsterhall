use crate::support::test_game_data;

#[test]
fn a_contract_cannot_point_to_a_missing_follow_up() {
    let mut data = test_game_data();
    data.contracts.requests[0].follow_up_request_id = Some("absent_request".to_owned());

    let error = data.validate().expect_err("missing follow-up should fail");
    assert!(error.contains("unknown follow_up_request_id 'absent_request'"));
}

#[test]
fn a_contract_cannot_wait_for_a_floor_deeper_than_the_tower() {
    let mut data = test_game_data();
    let deepest = data
        .floors
        .floors
        .iter()
        .map(|floor| floor.depth)
        .max()
        .expect("shipped tower has floors");
    data.contracts.requests[0].minimum_surveyed_depth = deepest + 1;

    let error = data
        .validate()
        .expect_err("impossible depth gate should fail");
    assert!(error.contains("deeper than the authored tower"));
}

#[test]
fn contract_follow_ups_cannot_form_a_cycle() {
    let mut data = test_game_data();
    let first_id = data.contracts.requests[0].id.clone();
    let second_id = data.contracts.requests[1].id.clone();
    data.contracts.requests[0].follow_up_request_id = Some(second_id);
    data.contracts.requests[1].follow_up_request_id = Some(first_id);

    let error = data.validate().expect_err("cyclic follow-up should fail");
    assert!(error.contains("follow-up cycle"));
}
