use super::*;
use crate::support::test_game_data;

#[test]
fn a_failed_expedition_returns_only_salvage() {
    let data = test_game_data();
    let preview = ExpeditionPlanPreview {
        success_score: 40,
        success_chance_pct: 40,
        projected_materials: 50,
        projected_arcane_residue: 25,
        projected_eggs: 3,
        projected_relics: 2,
        injury_risk_score: Some(4),
        party_effectiveness_pct: 100,
        route_mastery_rank: 0,
        route_mastery_success_bonus: 0,
        route_mastery_reward_multiplier_pct: 100,
        hazard_countermeasures: Vec::new(),
        relic_insight_risk_relief: 0,
        route_progress: None,
    };

    assert_eq!(
        realized_expedition_rewards(&data, &preview, false),
        RealizedExpeditionRewards {
            materials: 10,
            arcane_residue: 5,
            eggs: 0,
            relics: 0,
        }
    );
    assert_eq!(
        realized_expedition_rewards(&data, &preview, true),
        RealizedExpeditionRewards {
            materials: 50,
            arcane_residue: 25,
            eggs: 3,
            relics: 2,
        }
    );
}

#[test]
fn safe_protects_from_injury_while_recovery_reduces_the_condition_toll() {
    let data = test_game_data();

    assert!(
        priority_injury_risk(&ExpeditionPriority::Safe)
            < priority_injury_risk(&ExpeditionPriority::RecoveryFocused)
    );
    assert_eq!(
        expedition_condition_cost_pct(&data, &ExpeditionPriority::Safe),
        100
    );
    assert_eq!(
        expedition_condition_cost_pct(&data, &ExpeditionPriority::RecoveryFocused),
        50
    );
}
