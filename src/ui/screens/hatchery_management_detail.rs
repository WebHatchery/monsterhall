//! One egg and one outcome, including the actual cost of a prepared hatch.
use super::hatchery_management_sections::{
    is_roster_at_cap, selected_egg, unlocked_species_ids_for_egg, HatcheryManagementLayout,
};
use crate::{
    data::{GameData, SpeciesData},
    state::{EggConversionKind, EggIncubationState, EggState, GameState, HatcheryManagementState},
    ui::{
        actions::UiAction,
        art::draw_egg_thumbnail,
        core::{draw_body_text_in_box, primary_button, secondary_button},
        theme,
        view_models::{
            egg_grade_label, egg_provenance_label, egg_quality_label, format_resource_cost,
            known_species_name_by_id,
        },
    },
};

pub(super) fn cost(data: &GameData, species: &SpeciesData) -> String {
    let mut price = species.hatching_cost.clone();
    price.eggs = 0;
    format_resource_cost(&data.ui_text, &price)
}
pub(super) fn draw_selected_egg_panel(
    data: &GameData,
    game: &GameState,
    state: &HatcheryManagementState,
    last_error: Option<&str>,
    layout: &HatcheryManagementLayout,
) -> Option<UiAction> {
    let t = &data.ui_text.hatchery_management;
    let x = layout.detail_x + 24.;
    let y = layout.content_y;
    let w = (layout.detail_w - 48.).min(940.);
    if let Some(msg) = last_error.or_else(|| {
        (state.status_message != data.ui_text.game_flow.hatchery_inventory_review_message)
            .then_some(state.status_message.as_str())
    }) {
        draw_body_text_in_box(
            msg,
            x,
            layout.footer_y - 60.,
            w,
            56.,
            16.,
            if last_error.is_some() {
                theme::DANGER
            } else {
                theme::GOLD
            },
        );
    }
    let egg = selected_egg(state, game)?;
    macroquad::prelude::draw_rectangle(
        x - 16.,
        y - 8.,
        w + 32.,
        460.,
        macroquad::prelude::Color {
            a: 0.76,
            ..theme::PANEL_0
        },
    );
    identity(data, egg, x, y, w);
    let ids = unlocked_species_ids_for_egg(game, egg);
    let i = state.outcome.min(ids.len().saturating_sub(1));
    if ids.len() > 1 {
        for (dx, label, next) in [
            (0., "<", (i + ids.len() - 1) % ids.len()),
            (90., ">", (i + 1) % ids.len()),
        ] {
            if secondary_button(x + dx, y + 182., 80., 44., label) {
                return Some(UiAction::EggOutcome(next));
            }
        }
    }
    if let Some(species) = ids
        .get(i)
        .and_then(|id| data.species.species.iter().find(|s| &s.id == id))
    {
        let name = known_species_name_by_id(data, game, &species.id);
        let offset = if ids.len() > 1 { 190. } else { 0. };
        draw_body_text_in_box(
            &name,
            x + offset,
            y + 180.,
            w - offset,
            54.,
            23.,
            theme::TEXT_STRONG,
        );
        draw_body_text_in_box(
            if name == data.ui_text.common.unknown_label {
                &t.unknown_outcome_message
            } else {
                &species.description
            },
            x,
            y + 240.,
            w,
            74.,
            16.,
            theme::TEXT_BODY,
        );
        let full = is_roster_at_cap(data, game);
        draw_body_text_in_box(
            &cost(data, species),
            x,
            y + 320.,
            w - 210.,
            58.,
            18.,
            theme::GOLD,
        );
        if primary_button(
            x + w - 200.,
            y + 320.,
            200.,
            48.,
            if full {
                &t.select_button
            } else {
                &t.hatch_button
            },
        ) {
            return Some(if full {
                UiAction::SelectHatchReplacementSpecies(species.id.clone())
            } else {
                UiAction::HatchSelectedEgg(egg.id.clone(), Some(species.id.clone()))
            });
        }
    } else {
        draw_body_text_in_box(
            &t.no_lineage_message,
            x,
            y + 196.,
            w,
            80.,
            18.,
            theme::WARNING,
        );
    }
    conversions(data, game, egg, x, y + 398., w)
}
fn conversions(
    data: &GameData,
    game: &GameState,
    egg: &EggState,
    x: f32,
    y: f32,
    w: f32,
) -> Option<UiAction> {
    let t = &data.ui_text.hatchery_management;
    let rank = crate::ui::view_models::egg_quality_rank(data, egg);
    let cycle = &data.config.day_cycle;
    let pay = crate::engine::day_cycle::helpers::rank_payout;
    let gold = pay(&cycle.egg_sale_gold_by_rank, rank);
    let residue = pay(&cycle.egg_dissolve_residue_by_rank, rank);
    let relic = if rank >= cycle.egg_dissolve_relic_minimum_rank {
        format!(" +1 {}", data.ui_text.common.relics_unit)
    } else {
        String::new()
    };
    let step = w / 3.;
    if secondary_button(
        x,
        y,
        step - 8.,
        44.,
        &format!("{} +{}g", t.sell_button, gold),
    ) {
        return Some(UiAction::ConvertEgg(
            egg.id.clone(),
            EggConversionKind::Sell,
        ));
    }
    if secondary_button(
        x + step,
        y,
        step - 8.,
        44.,
        &format!("{} +{}r{}", t.dissolve_button, residue, relic),
    ) {
        return Some(UiAction::ConvertEgg(
            egg.id.clone(),
            EggConversionKind::Dissolve,
        ));
    }
    if let Some(other) = game
        .egg_inventory
        .iter()
        .find(|o| o.id != egg.id && crate::ui::view_models::egg_quality_rank(data, o) == rank)
    {
        if secondary_button(
            x + 2. * step,
            y,
            step,
            44.,
            &format!("{} + {}", t.refine_button, other.id),
        ) {
            return Some(UiAction::ConvertEgg(
                egg.id.clone(),
                EggConversionKind::Refine,
            ));
        }
    }
    None
}

fn identity(data: &GameData, egg: &EggState, x: f32, y: f32, w: f32) {
    let t = &data.ui_text.hatchery_management;
    draw_egg_thumbnail(egg, x, y, 158., 164.);
    let ready = egg.incubation_state == EggIncubationState::ReadyToHatch;
    draw_body_text_in_box(
        &format!(
            "{}   ·   {}   ·   {}",
            egg_grade_label(egg, data),
            egg_quality_label(data, egg),
            egg_provenance_label(data, egg)
        ),
        x + 180.,
        y + 12.,
        w - 180.,
        72.,
        22.,
        theme::TEXT_STRONG,
    );
    draw_body_text_in_box(
        if ready {
            &t.prepared_outcome_label
        } else {
            &t.locked_outcome_label
        },
        x + 180.,
        y + 90.,
        w - 180.,
        60.,
        17.,
        theme::GOLD,
    );
}
