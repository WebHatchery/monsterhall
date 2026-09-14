use super::*;
use crate::support::test_game_data;

fn companion(quality_rank: u8, skill_total: u32) -> CompanionState {
    CompanionState {
        id: "monster_001".to_owned(),
        species_id: "slime_companion".to_owned(),
        name: "Test".to_owned(),
        quality_rank,
        stats: Default::default(),
        trait_ids: Vec::new(),
        current_job: CompanionJobState::Idle,
        skills: CompanionSkillState {
            scouting: skill_total,
            ..Default::default()
        },
        work_history: CompanionWorkHistoryState::default(),
        fatigue: 0,
        stress: 0,
        injury: 0,
        corruption: 0,
        bond: 0,
        reputation: 0,
    }
}

/// The whole point of the rework: a strong companion is not free.
/// A band's tier axis is optional, and `0` is not how you switch it off.
///
/// `active_upkeep_band` filters on `count >= threshold`, so a zero is
/// *always* satisfied — authoring one would pin the guild to that band's
/// multipliers from its first day. `None` is the way to say the axis does
/// not apply, and the top shipped band uses it.
#[test]
fn a_band_without_a_tier_axis_never_fires_on_tiers_alone() {
    let data = test_game_data();
    let top = data
        .config
        .day_cycle
        .upkeep_bands
        .iter()
        .max_by_key(|band| band.min_companions)
        .expect("there should be upkeep bands");
    assert!(
        top.min_patron_tiers.is_none(),
        "the top band escalates on roster size only"
    );

    // Every patron tier in the game, but a small guild: the top band must
    // not be selected on the tier axis it does not have.
    let tier_count = data.patron_tiers.patron_tiers.len();
    let band = active_upkeep_band(&data, 1, tier_count);
    assert!(
        band.min_companions < top.min_companions,
        "a one-companion guild should not be paying the top band's wages"
    );

    // And the roster axis still reaches it.
    let band = active_upkeep_band(&data, top.min_companions as usize, tier_count);
    assert_eq!(band.min_companions, top.min_companions);
}

/// Every band that *does* use the tier axis must ask for a number the
/// catalogue can supply. The top band asked for four against three.
#[test]
fn every_tier_threshold_is_one_the_catalogue_can_reach() {
    let data = test_game_data();
    let tier_count = data.patron_tiers.patron_tiers.len() as u32;

    for (index, band) in data.config.day_cycle.upkeep_bands.iter().enumerate() {
        let Some(required) = band.min_patron_tiers else {
            continue;
        };
        assert!(
            required >= 1 && required <= tier_count,
            "upkeep band {index} needs {required} patron tiers against {tier_count} authored"
        );
    }
}

#[test]
fn wages_climb_with_rank() {
    let data = test_game_data();
    let day_cycle = &data.config.day_cycle;

    let entry = companion_daily_wage(day_cycle, None, &companion(1, 0));
    let veteran = companion_daily_wage(day_cycle, None, &companion(5, 0));

    // The shipped curve settles around fourfold. What matters is that the
    // climb is material rather than decorative — a top-rank escort must
    // cost several times what a hatchling does.
    assert!(
        veteran >= entry * 3,
        "a rank-5 escort should cost several times a rank-1: {entry} vs {veteran}"
    );
}

#[test]
fn skills_add_to_a_wage() {
    let data = test_game_data();
    let day_cycle = &data.config.day_cycle;

    let green = companion_daily_wage(day_cycle, None, &companion(2, 0));
    let skilled = companion_daily_wage(day_cycle, None, &companion(2, 20));

    assert!(skilled > green, "accumulated skill should be paid for");
}

/// Wages must trail income, or climbing the ladder is pointless.
#[test]
fn wages_trail_the_income_they_unlock() {
    let data = test_game_data();
    let day_cycle = &data.config.day_cycle;

    for rank in 1..=max_quality_rank(day_cycle) {
        let income = quality_income_multiplier_pct(day_cycle, rank);
        let wage = quality_wage_multiplier_pct(day_cycle, rank);
        assert!(
            wage <= income,
            "rank {rank} is paid {wage}% while earning {income}%"
        );
    }
}

#[test]
fn the_wage_bill_is_the_sum_of_the_roster() {
    let data = test_game_data();
    let roster = vec![companion(1, 0), companion(3, 0), companion(5, 12)];
    let expected: u32 = roster
        .iter()
        .map(|monster| {
            companion_daily_wage(
                &data.config.day_cycle,
                monsterhall::engine::species_of(&data, monster),
                monster,
            )
        })
        .sum();

    assert_eq!(roster_wage_bill(&data, &roster), expected);
}
