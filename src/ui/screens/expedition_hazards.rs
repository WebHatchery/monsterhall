//! Internal expedition hazards module.

use crate::data::ExpeditionPlanningUiText;
use crate::engine::ExpeditionPlanPreview;
use crate::ui::view_models::fill_template;

pub fn hazard_counter_summary(
    text: &ExpeditionPlanningUiText,
    preview: &ExpeditionPlanPreview,
) -> Option<String> {
    if preview.hazard_countermeasures.is_empty() {
        return None;
    }

    let met = preview
        .hazard_countermeasures
        .iter()
        .filter(|counter| counter.matched)
        .count();
    let counters = preview
        .hazard_countermeasures
        .iter()
        .map(|counter| {
            format!(
                "{}: {}",
                counter.label,
                if counter.matched {
                    &text.hazard_counter_met_label
                } else {
                    &text.hazard_counter_open_label
                }
            )
        })
        .collect::<Vec<_>>()
        .join(" | ");

    Some(fill_template(
        &text.hazard_counters_template,
        &[
            ("{met}", met.to_string()),
            ("{total}", preview.hazard_countermeasures.len().to_string()),
            ("{counters}", counters),
        ],
    ))
}

pub fn expedition_context_summary(
    text: &ExpeditionPlanningUiText,
    preview: &ExpeditionPlanPreview,
) -> Option<String> {
    let [route, mastery] = route_notes(text, preview);
    let insight = relic_note(text, preview);
    let hazards = hazard_counter_summary(text, preview);
    let mut parts = Vec::new();
    if let Some(route) = route {
        parts.push(route);
    }
    if let Some(mastery) = mastery {
        parts.push(mastery);
    }
    // Permanent knowledge is short and economically actionable, so keep it
    // before the longer per-counter explanation on compact browser layouts.
    if let Some(insight) = insight {
        parts.push(insight);
    }
    if let Some(hazards) = hazards {
        parts.push(hazards);
    }
    (!parts.is_empty()).then(|| parts.join(" | "))
}

pub(super) fn route_notes(
    text: &ExpeditionPlanningUiText,
    preview: &ExpeditionPlanPreview,
) -> [Option<String>; 2] {
    let route = preview.route_progress.as_ref().map(|progress| {
        fill_template(
            &text.route_progress_template,
            &[
                ("{floor}", progress.next_floor_name.clone()),
                ("{current}", progress.current_surveys.to_string()),
                ("{required}", progress.required_surveys.to_string()),
                ("{gain}", progress.survey_gain.to_string()),
            ],
        )
    });
    let mastery = (preview.route_mastery_rank > 0).then(|| {
        fill_template(
            &text.route_mastery_template,
            &[
                ("{rank}", preview.route_mastery_rank.to_string()),
                ("{success}", preview.route_mastery_success_bonus.to_string()),
                (
                    "{reward}",
                    preview
                        .route_mastery_reward_multiplier_pct
                        .saturating_sub(100)
                        .to_string(),
                ),
            ],
        )
    });
    [route, mastery]
}
pub(super) fn relic_note(
    text: &ExpeditionPlanningUiText,
    preview: &ExpeditionPlanPreview,
) -> Option<String> {
    (preview.relic_insight_risk_relief > 0).then(|| {
        fill_template(
            &text.relic_insight_template,
            &[("{relief}", preview.relic_insight_risk_relief.to_string())],
        )
    })
}
