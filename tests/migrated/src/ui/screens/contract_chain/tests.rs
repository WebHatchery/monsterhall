use super::*;
use crate::support::test_game_data;

fn request(template_id: &str, chain_depth: u32) -> ContractState {
    ContractState {
        template_id: template_id.to_owned(),
        chain_depth,
        ..ContractState::default()
    }
}

#[test]
fn three_step_chain_reports_each_position_and_next_request() {
    let data = test_game_data();

    let first = contract_chain_progress(&data, &request("fractured_route_commission", 0))
        .expect("opening request is chained");
    assert_eq!(first.step, 1);
    assert_eq!(first.total, 3);
    assert_eq!(first.next_name.as_deref(), Some("Impossible Angle Charter"));

    let final_step = contract_chain_progress(&data, &request("post_core_atlas", 2))
        .expect("final request keeps its chain depth");
    assert_eq!(final_step.step, 3);
    assert_eq!(final_step.total, 3);
    assert_eq!(final_step.next_name, None);
}

#[test]
fn standalone_request_has_no_chain_badge() {
    let data = test_game_data();
    assert!(contract_chain_progress(&data, &request("quiet_room_return", 0)).is_none());
}
