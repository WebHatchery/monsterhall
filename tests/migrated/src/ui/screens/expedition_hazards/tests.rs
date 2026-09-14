use super::*;

#[test]
fn summary_reports_each_live_party_match() {
    let data = crate::support::test_game_data();
    let preview = ExpeditionPlanPreview {
        success_score: 0,
        success_chance_pct: 0,
        projected_materials: 0,
        projected_arcane_residue: 0,
        projected_eggs: 0,
        projected_relics: 0,
        injury_risk_score: None,
        party_effectiveness_pct: 100,
        route_mastery_rank: 0,
        route_mastery_success_bonus: 0,
        route_mastery_reward_multiplier_pct: 100,
        hazard_countermeasures: vec![
            monsterhall::engine::HazardCountermeasureStatus {
                label: "Prism map".to_owned(),
                matched: true,
            },
            monsterhall::engine::HazardCountermeasureStatus {
                label: "Spore veil".to_owned(),
                matched: false,
            },
        ],
        relic_insight_risk_relief: 0,
        route_progress: Some(monsterhall::engine::ExpeditionRouteProgressStatus {
            next_floor_name: "Pale Orchard".to_owned(),
            next_floor_depth: 27,
            current_surveys: 0,
            required_surveys: 1,
            survey_gain: 2,
        }),
    };

    assert_eq!(
        expedition_context_summary(&data.ui_text.expedition_planning, &preview).as_deref(),
        Some("Route to Pale Orchard: 0/1 surveys (+2) | Hazard counters 1/2: Prism map: met | Spore veil: open")
    );
    assert_eq!(
        hazard_counter_summary(&data.ui_text.expedition_planning, &preview).as_deref(),
        Some("Hazard counters 1/2: Prism map: met | Spore veil: open")
    );
}

#[test]
fn summary_names_permanent_relic_insight() {
    let data = crate::support::test_game_data();
    let preview = ExpeditionPlanPreview {
        success_score: 0,
        success_chance_pct: 0,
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
        relic_insight_risk_relief: 2,
        route_progress: None,
    };

    assert_eq!(
        expedition_context_summary(&data.ui_text.expedition_planning, &preview).as_deref(),
        Some("Relic insight: -2 risk")
    );
}

#[test]
fn combined_summary_keeps_relic_insight_before_long_hazard_details() {
    let data = crate::support::test_game_data();
    let preview = ExpeditionPlanPreview {
        success_score: 0,
        success_chance_pct: 0,
        projected_materials: 0,
        projected_arcane_residue: 0,
        projected_eggs: 0,
        projected_relics: 0,
        injury_risk_score: None,
        party_effectiveness_pct: 100,
        route_mastery_rank: 0,
        route_mastery_success_bonus: 0,
        route_mastery_reward_multiplier_pct: 100,
        relic_insight_risk_relief: 2,
        hazard_countermeasures: vec![monsterhall::engine::HazardCountermeasureStatus {
            label: "Prism map".to_owned(),
            matched: false,
        }],
        route_progress: Some(monsterhall::engine::ExpeditionRouteProgressStatus {
            next_floor_name: "Pale Orchard".to_owned(),
            next_floor_depth: 27,
            current_surveys: 0,
            required_surveys: 1,
            survey_gain: 2,
        }),
    };

    let summary = expedition_context_summary(&data.ui_text.expedition_planning, &preview)
        .expect("the combined context should exist");
    assert!(summary.find("Relic insight").unwrap() < summary.find("Hazard counters").unwrap());
}
