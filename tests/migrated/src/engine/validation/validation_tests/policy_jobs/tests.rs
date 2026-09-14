use super::*;

#[test]
fn expedition_policy_considers_every_player_stance() {
    let stance_ids = expedition_priority_options()
        .iter()
        .map(expedition_priority_id)
        .collect::<Vec<_>>();

    assert_eq!(
        stance_ids,
        [
            "balanced",
            "aggressive",
            "safe",
            "recovery_focused",
            "curiosity"
        ]
    );
}

#[test]
fn frontier_value_counts_only_useful_survey_progress() {
    let mut preview = monsterhall::engine::ExpeditionPlanPreview {
        success_score: 60,
        success_chance_pct: 60,
        projected_materials: 0,
        projected_arcane_residue: 0,
        projected_eggs: 0,
        projected_relics: 0,
        injury_risk_score: None,
        party_effectiveness_pct: 100,
        route_mastery_rank: 0,
        route_mastery_success_bonus: 0,
        route_mastery_reward_multiplier_pct: 100,
        hazard_countermeasures: Vec::new(),
        relic_insight_risk_relief: 0,
        route_progress: Some(monsterhall::engine::ExpeditionRouteProgressStatus {
            next_floor_name: "The Next Floor".to_owned(),
            next_floor_depth: 26,
            current_surveys: 0,
            required_surveys: 2,
            survey_gain: 1,
        }),
    };

    assert_eq!(expedition_frontier_value(&preview), 1_200);
    preview.route_progress.as_mut().unwrap().survey_gain = 5;
    assert_eq!(
        expedition_frontier_value(&preview),
        2_400,
        "progress beyond the requirement has no extra frontier value"
    );
    preview.route_progress.as_mut().unwrap().current_surveys = 2;
    assert_eq!(expedition_frontier_value(&preview), 0);
    let progress = preview.route_progress.as_mut().unwrap();
    progress.current_surveys = 0;
    progress.next_floor_depth = 25;
    assert_eq!(
        expedition_frontier_value(&preview),
        0,
        "the legacy tower already progresses under reward scoring"
    );
}
