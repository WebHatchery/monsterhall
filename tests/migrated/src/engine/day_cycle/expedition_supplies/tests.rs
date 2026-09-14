use super::*;

#[test]
fn floor_and_mission_logistics_stack_without_overflow() {
    let data = crate::support::test_game_data();
    let floor = data
        .floors
        .floors
        .iter()
        .find(|floor| floor.id == "worldroot_gate")
        .expect("deepest floor should exist");
    let mission = data
        .missions
        .missions
        .iter()
        .find(|mission| mission.id == "sealed_extraction")
        .expect("deep mission should exist");

    let cost = expedition_prep_cost(floor, mission);

    assert_eq!(cost.gold, floor.prep_cost.gold + mission.prep_cost.gold);
    assert_eq!(
        cost.tower_materials,
        floor.prep_cost.tower_materials + mission.prep_cost.tower_materials
    );
    assert_eq!(
        cost.arcane_residue,
        floor.prep_cost.arcane_residue + mission.prep_cost.arcane_residue
    );
}
