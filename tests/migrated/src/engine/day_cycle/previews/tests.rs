use crate::support::test_game_data;
use monsterhall::state::{CompanionState, GameState, PlayerTownState};

/// `guild_income_pct` has to behave like the percentage its name, its
/// authored values and the building card all claim.
///
/// It spent most of this game's life as a term inside `success_score`, which
/// becomes gold at a quarter per point — so a building advertised at "+4%"
/// paid about 1.3% of a shift. This drives a real preview twice, changing
/// nothing but one building's percentage, and checks the fee moves by that
/// percentage rather than by a quarter-gold a point.
#[test]
fn a_guild_income_percent_moves_the_fee_by_that_percent() {
    let mut data = test_game_data();
    let building_id = data.buildings.buildings[0].id.clone();
    let room_id = data.guild_rooms.rooms[0].id.clone();
    let species_id = data.species.species[0].id.clone();

    let game_state = GameState {
        current_day: 1,
        town: PlayerTownState {
            constructed_building_ids: vec![building_id.clone()],
            unlocked_room_ids: vec![room_id.clone()],
            unlocked_species_ids: vec![species_id.clone()],
            patron_tiers: vec![data.patron_tiers.patron_tiers[0].id.clone()],
            party_size: 3,
            town_job_limit: 2,
            ..PlayerTownState::default()
        },
        monsters: vec![CompanionState {
            id: "m1".to_owned(),
            name: "Fixture".to_owned(),
            species_id: species_id.clone(),
            quality_rank: 1,
            stats: data.species.species[0].base_stats.clone(),
            ..CompanionState::default()
        }],
        ..GameState::default()
    };
    let monster = game_state.monsters[0].clone();

    for building in &mut data.buildings.buildings {
        if building.id == building_id {
            building.passive_modifiers.guild_income_pct = 0;
        }
    }
    let baseline = super::preview_guild_job(&data, &game_state, &monster, &room_id)
        .expect("the fixture room accepts the fixture companion");

    for building in &mut data.buildings.buildings {
        if building.id == building_id {
            building.passive_modifiers.guild_income_pct = 50;
        }
    }
    let boosted = super::preview_guild_job(&data, &game_state, &monster, &room_id)
        .expect("the fixture room still accepts her");

    assert_eq!(
        boosted.success_score, baseline.success_score,
        "guild income is a percentage of the fee, not a term in the job score"
    );
    let expected = baseline.projected_gold * 3 / 2;
    assert!(
        boosted.projected_gold.abs_diff(expected) <= 2,
        "+50% guild income should pay about {expected} against a baseline of {}, but paid {}",
        baseline.projected_gold,
        boosted.projected_gold
    );
}

#[test]
fn expedition_preview_names_the_route_a_success_will_advance() {
    let data = test_game_data();
    let floor = data
        .floors
        .floors
        .iter()
        .find(|floor| floor.id == "mirror_foundry")
        .expect("post-core route should exist");
    let mission = data
        .missions
        .missions
        .iter()
        .find(|mission| mission.id == "scout_route")
        .expect("survey mission should exist");
    let mut game_state = monsterhall::engine::create_new_game_state(&data);
    game_state.town.unlocked_floor_ids = data
        .floors
        .floors
        .iter()
        .filter(|candidate| candidate.depth <= floor.depth)
        .map(|candidate| candidate.id.clone())
        .collect();

    let preview = super::calculate_expedition_plan(
        &data,
        &game_state,
        floor,
        mission,
        &monsterhall::state::ExpeditionPriority::Balanced,
        &[],
    );
    let route = preview
        .route_progress
        .expect("locked child floor should be reported");

    assert_eq!(route.next_floor_name, "The Pale Orchard");
    assert_eq!(route.next_floor_depth, 27);
    assert_eq!(route.current_surveys, 0);
    assert_eq!(route.required_surveys, 1);
    assert_eq!(route.survey_gain, 2);
}

#[test]
fn repeated_route_surveys_bank_mastery_without_replacing_party_strength() {
    let data = test_game_data();
    let floor = data
        .floors
        .floors
        .iter()
        .find(|floor| floor.id == "mirror_foundry")
        .expect("post-core route should exist");
    let mission = data
        .missions
        .missions
        .iter()
        .find(|mission| mission.id == "resource_run")
        .expect("resource mission should exist");
    let game_state = monsterhall::engine::create_new_game_state(&data);
    let baseline = super::calculate_expedition_plan(
        &data,
        &game_state,
        floor,
        mission,
        &monsterhall::state::ExpeditionPriority::Balanced,
        &[],
    );
    let mut mastered_state = game_state;
    mastered_state
        .town
        .floor_surveys
        .push(monsterhall::state::FloorSurveyState {
            floor_id: floor.id.clone(),
            surveys: 3,
        });
    let mastered = super::calculate_expedition_plan(
        &data,
        &mastered_state,
        floor,
        mission,
        &monsterhall::state::ExpeditionPriority::Balanced,
        &[],
    );

    assert_eq!(mastered.route_mastery_rank, 3);
    assert_eq!(mastered.route_mastery_success_bonus, 6);
    assert_eq!(mastered.route_mastery_reward_multiplier_pct, 109);
    assert!(mastered.success_score > baseline.success_score);
    assert!(mastered.projected_materials > baseline.projected_materials);
}
