use crate::data::ExpeditionPlanningUiText;
use crate::engine::ExpeditionPlanPreview;
use crate::ui::view_models::fill_template;

fn hazard_counter_summary(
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

pub(super) fn expedition_context_summary(
    text: &ExpeditionPlanningUiText,
    preview: &ExpeditionPlanPreview,
) -> Option<String> {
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
    let hazards = hazard_counter_summary(text, preview);

    match (route, hazards) {
        (Some(route), Some(hazards)) => Some(fill_template(
            &text.expedition_context_template,
            &[("{route}", route), ("{hazards}", hazards)],
        )),
        (Some(route), None) => Some(route),
        (None, Some(hazards)) => Some(hazards),
        (None, None) => None,
    }
}

#[cfg(test)]
mod tests;
