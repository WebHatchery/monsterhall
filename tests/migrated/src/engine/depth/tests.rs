use super::*;
use crate::support::test_game_data;
use monsterhall::state::FloorSurveyState;

fn floor_named<'a>(data: &'a GameData, id: &str) -> &'a TowerFloorData {
    data.floors
        .floors
        .iter()
        .find(|floor| floor.id == id)
        .expect("test floor should exist")
}

fn mission_named<'a>(data: &'a GameData, id: &str) -> &'a MissionData {
    data.missions
        .missions
        .iter()
        .find(|mission| mission.id == id)
        .expect("test mission should exist")
}

#[test]
fn familiarity_relief_lowers_hazard_and_then_stops() {
    let data = test_game_data();
    let mut game_state = monsterhall::engine::create_new_game_state(&data);
    let floor = floor_named(&data, "floor_1_slick_cellars").clone();
    let mission = mission_named(&data, "resource_run").clone();

    let unknown = floor_hazard_risk(&data, &game_state, &floor, &mission);

    game_state.town.floor_surveys.push(FloorSurveyState {
        floor_id: floor.id.clone(),
        surveys: 2,
    });
    let walked_twice = floor_hazard_risk(&data, &game_state, &floor, &mission);
    assert!(
        walked_twice < unknown,
        "a surveyed floor should be less hazardous: {walked_twice} vs {unknown}"
    );

    game_state.town.floor_surveys[0].surveys = 500;
    let walked_forever = floor_hazard_risk(&data, &game_state, &floor, &mission);
    let cap = data.config.day_cycle.max_survey_familiarity_relief;
    assert_eq!(
        walked_forever,
        unknown - cap,
        "relief must stop at the configured cap, never make a floor free"
    );
}

#[test]
fn hazard_never_falls_below_zero() {
    let data = test_game_data();
    let mut game_state = monsterhall::engine::create_new_game_state(&data);
    let mut floor = floor_named(&data, "floor_1_slick_cellars").clone();
    floor.hazard_tags.clear();
    floor.depth = 1;
    let mission = mission_named(&data, "resource_run").clone();
    game_state.town.floor_surveys.push(FloorSurveyState {
        floor_id: floor.id.clone(),
        surveys: 9_999,
    });

    assert!(floor_hazard_risk(&data, &game_state, &floor, &mission) >= 0);
}

#[test]
fn catalogued_floor_relic_grants_non_stacking_insight() {
    let data = test_game_data();
    let mut game_state = monsterhall::engine::create_new_game_state(&data);
    let floor = floor_named(&data, "handlers_vault");
    assert!(floor.relic_drop_ids.len() > 1);

    assert_eq!(floor_relic_insight_relief(&data, &game_state, floor), 0);
    game_state
        .town
        .discovered_relic_ids
        .extend(floor.relic_drop_ids.clone());

    assert_eq!(
        floor_relic_insight_relief(&data, &game_state, floor),
        data.config.day_cycle.relic_insight_risk_relief,
        "a floor's archive insight should apply once even if it holds multiple named relics"
    );
}

#[test]
fn authored_party_counter_reduces_deep_floor_danger() {
    let data = test_game_data();
    let game_state = monsterhall::engine::create_new_game_state(&data);
    let floor = floor_named(&data, "mirror_foundry");
    let mission = mission_named(&data, "scout_route");
    let cartographer = CompanionState {
        species_id: "mirror_drake_cartographer".to_owned(),
        trait_ids: vec!["prismatic_memory".to_owned()],
        quality_rank: 3,
        ..CompanionState::default()
    };

    let unprepared = expedition_depth_profile(
        &data,
        &game_state,
        floor,
        mission,
        &ExpeditionPriority::Balanced,
        &[],
    );
    let prepared = expedition_depth_profile(
        &data,
        &game_state,
        floor,
        mission,
        &ExpeditionPriority::Balanced,
        &[&cartographer],
    );

    assert!(prepared.success_bonus > unprepared.success_bonus);
    assert!(prepared.injury_risk_delta < unprepared.injury_risk_delta);
    assert_eq!(prepared.hazard_countermeasures.len(), 1);
    assert!(prepared.hazard_countermeasures[0].matched);
    assert_eq!(prepared.hazard_countermeasures[0].label, "Prism route");
}

#[test]
fn unrelated_companion_leaves_authored_counter_open() {
    let data = test_game_data();
    let game_state = monsterhall::engine::create_new_game_state(&data);
    let floor = floor_named(&data, "mirror_foundry");
    let mission = mission_named(&data, "scout_route");
    let unrelated = CompanionState {
        species_id: "golemkin_warden".to_owned(),
        quality_rank: 1,
        stats: monsterhall::data::StatBlockData {
            power: 9,
            charm: 1,
            endurance: 5,
            instinct: 1,
        },
        ..CompanionState::default()
    };

    let profile = expedition_depth_profile(
        &data,
        &game_state,
        floor,
        mission,
        &ExpeditionPriority::Balanced,
        &[&unrelated],
    );

    assert!(!profile.hazard_countermeasures[0].matched);
}

/// The relic gate used to read `floor.depth >= 3`, which silently ignored
/// the relics a floor actually declares. A shallow floor holding a named
/// relic should yield it; a deep floor holding none should not.
#[test]
fn relic_yield_follows_declared_drops_not_depth() {
    let data = test_game_data();
    let game_state = monsterhall::engine::create_new_game_state(&data);
    let relic_raid = mission_named(&data, "relic_raid").clone();
    let base = floor_named(&data, "floor_2_molten_baths").clone();

    let mut shallow_with_relic = base.clone();
    shallow_with_relic.depth = 1;
    shallow_with_relic.relic_drop_ids = vec!["molten_collar".to_owned()];
    let profile = expedition_depth_profile(
        &data,
        &game_state,
        &shallow_with_relic,
        &relic_raid,
        &ExpeditionPriority::Balanced,
        &[],
    );
    assert_eq!(profile.relic_bonus, 1);

    let mut deep_without_relic = base.clone();
    deep_without_relic.depth = 20;
    deep_without_relic.relic_drop_ids.clear();
    let profile = expedition_depth_profile(
        &data,
        &game_state,
        &deep_without_relic,
        &relic_raid,
        &ExpeditionPriority::Balanced,
        &[],
    );
    assert_eq!(
        profile.relic_bonus, 0,
        "depth alone must not conjure a relic the floor does not hold"
    );
}

/// A relic-bearing floor still only pays out on a relic-focused mission.
#[test]
fn a_salvage_run_does_not_yield_relics() {
    let data = test_game_data();
    let game_state = monsterhall::engine::create_new_game_state(&data);
    let floor = floor_named(&data, "floor_3_gilded_kennels").clone();
    assert!(!floor.relic_drop_ids.is_empty());

    let profile = expedition_depth_profile(
        &data,
        &game_state,
        &floor,
        mission_named(&data, "resource_run"),
        &ExpeditionPriority::Balanced,
        &[],
    );

    assert_eq!(profile.relic_bonus, 0);
}
/// Whether a companion the booking refused can still scrape a half payment
/// must be a fact about her, not about how busy the desk is.
///
/// `contract_depth_score` took the whole town preparation figure, which
/// includes every accepted booking's own `preparation_quality_bonus` — so a
/// contract voted on its own fallback, and with the figure running to a
/// median of 51 across a campaign against partial bars of 16-52, the guild's
/// busyness cleared every bar in the game on its own.
#[test]
fn a_busy_desk_does_not_decide_whether_a_companion_scrapes_through() {
    let data = test_game_data();
    let template = data
        .contracts
        .requests
        .iter()
        .find(|template| template.id == "corekeeper_sending_vigil")
        .expect("the deepest contract should exist");
    let request = ContractState {
        request_id: "contract_001".to_owned(),
        template_id: template.id.clone(),
        requested_room_id: template.requested_room_id.clone(),
        preparation_quality_required: template.preparation_quality_required,
        preparation_quality_bonus: template.preparation_quality_bonus,
        status: ContractStatus::Accepted,
        ..ContractState::default()
    };
    let monster = CompanionState {
        id: "monster_001".to_owned(),
        species_id: "slime_companion".to_owned(),
        name: "Mira".to_owned(),
        quality_rank: 1,
        ..CompanionState::default()
    };

    let mut quiet = monsterhall::engine::create_new_game_state(&data);
    quiet.monsters = vec![monster.clone()];
    quiet.active_contracts = vec![request.clone()];
    let quiet_score = contract_depth_score(&data, &quiet, &request, &monster);

    let mut busy = quiet.clone();
    for index in 0..5 {
        busy.active_contracts.push(ContractState {
            request_id: format!("contract_{index:03}"),
            ..request.clone()
        });
    }
    let busy_score = contract_depth_score(&data, &busy, &request, &monster);

    assert_eq!(
        quiet_score, busy_score,
        "five more bookings on the desk changed the score of this one"
    );
    assert!(
        !contract_partial_success(&data, &busy, &request, &monster),
        "a companion with none of the contract's traits, no bond and no reputation should not clear a partial bar of {} on the desk's busyness alone",
        template.partial_success_score
    );
}
