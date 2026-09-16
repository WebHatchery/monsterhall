use super::monster_role;
use crate::support::test_game_data;
use monsterhall::state::CompanionState;

/// Stats live on the companion, written from her species when she hatches —
/// `effective_stats` only adds the trait bonus on top. A fixture that leaves
/// them at zero is testing a companion who does not exist.
fn companion(
    data: &monsterhall::data::GameData,
    species_id: &str,
    traits: &[&str],
) -> CompanionState {
    let species = data
        .species
        .species
        .iter()
        .find(|species| species.id == species_id)
        .expect("fixture names a real species");
    CompanionState {
        species_id: species_id.to_owned(),
        stats: species.base_stats.clone(),
        trait_ids: traits.iter().map(|id| (*id).to_owned()).collect(),
        ..Default::default()
    }
}

/// The property the old `corruption >= 10` branch broke.
///
/// Corruption is `saturating_add`ed and never reduced, so a role that can be
/// overwritten by a corruption reading is a role every companion loses and
/// never gets back. A porter who has hauled for a year is still a delver.
#[test]
fn a_companion_keeps_her_role_however_much_corruption_she_carries() {
    let data = test_game_data();
    let mut porter = companion(&data, "minotaur_porter", &["resilient", "sharp_instinct"]);
    let role_when_fresh = monster_role(&data, &porter);
    assert_eq!(role_when_fresh, "delver");

    for corruption in [8, 10, 16, 100, 488, u32::MAX] {
        porter.corruption = corruption;
        assert_eq!(
            monster_role(&data, &porter),
            role_when_fresh,
            "corruption {corruption} rewrote the porter's role."
        );
    }
}

/// A `preferred_role` naming a role nothing produces is a bonus that never
/// lands — the same shape as a preferred trait nobody can hold.
#[test]
fn every_role_a_mission_prefers_is_one_some_companion_can_read_as() {
    let data = test_game_data();
    let species_traits: Vec<(String, Vec<String>)> = data
        .species
        .species
        .iter()
        .map(|species| (species.id.clone(), species.starting_traits.clone()))
        .collect();

    for mission in &data.missions.missions {
        let Some(preferred) = mission.preferred_role.as_deref() else {
            continue;
        };
        let thresholds = &data.config.day_cycle.role_thresholds;
        let produced = species_traits.iter().any(|(species_id, traits)| {
            let refs: Vec<&str> = traits.iter().map(String::as_str).collect();
            let mut candidate = companion(&data, species_id, &refs);
            if monster_role(&data, &candidate) == preferred {
                return true;
            }
            // Bond and hatchery work are earned, so a rung gated on them is
            // reachable even though a fresh companion does not show it.
            candidate.bond = thresholds.comfort_bond_minimum;
            candidate.work_history.hatchery_assists = thresholds.hatchery_assist_minimum;
            monster_role(&data, &candidate) == preferred
        });
        assert!(
            produced,
            "mission '{}' prefers role '{preferred}', which no companion reads as.",
            mission.id
        );
    }
}
