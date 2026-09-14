//! Selected-egg details and hatching/conversion actions for the hatchery.

use crate::data::{GameData, ResourceAmountData};
use crate::state::{
    EggConversionKind, EggIncubationState, EggState, GameState, HatcheryManagementState,
};
use crate::ui::actions::UiAction;
use crate::ui::art::draw_egg_thumbnail;
use crate::ui::chrome::{draw_inline_status, draw_tier_panel, PanelTier};
use crate::ui::components::{
    draw_badge, draw_empty_state, draw_entity_card_frame,
};
use crate::ui::core::{draw_body_text, draw_body_text_in_box, primary_button, secondary_button};
use crate::ui::feedback::draw_inline_error;
use crate::ui::theme;
use crate::ui::view_models::{
    egg_grade_label, egg_outcome_count_label, egg_outcome_preview_label, egg_quality_label,
    format_resource_cost, known_species_name_by_id,
};
use super::hatchery_management_sections::{
    compact_text, is_roster_at_cap, unlocked_species_ids_for_egg, HatcheryManagementLayout,
};
use super::hatchery_replacement::draw_replacement_workflow;

pub(super) fn draw_selected_egg_panel(
    data: &GameData,
    chamber_state: &HatcheryManagementState,
    game_state: &GameState,
    selected_egg: Option<&EggState>,
    last_error: Option<&str>,
    layout: &HatcheryManagementLayout,
) -> Option<UiAction> {
    let chamber_text = &data.ui_text.hatchery_management;
    draw_tier_panel(
        layout.detail_x,
        layout.content_y,
        layout.detail_w,
        layout.content_h,
        Some(&chamber_text.selected_egg_panel_title),
        PanelTier::Primary,
        true,
    );

    let Some(egg) = selected_egg else {
        draw_empty_state(
            layout.detail_x + 8.0,
            layout.content_y + 42.0,
            layout.detail_w - 16.0,
            140.0,
            &chamber_text.no_selected_egg_title,
            &chamber_text.no_selected_egg_message,
        );
        return None;
    };

    let unlocked_species_ids = unlocked_species_ids_for_egg(game_state, egg);
    let preview = egg_outcome_preview_label(egg, game_state, data);
    let top_section_y = layout.content_y + 56.0;
    let compact_detail = layout.detail_w < 760.0;
    let egg_w = if compact_detail { 112.0 } else { 140.0 };
    let egg_h = if compact_detail { 90.0 } else { 112.0 };
    let detail_text_x = layout.detail_x + if compact_detail { 146.0 } else { 176.0 };
    let detail_text_w = if compact_detail {
        layout.detail_w - 170.0
    } else {
        layout.detail_w - 450.0
    }
    .max(220.0);
    draw_egg_thumbnail(egg, layout.detail_x + 18.0, top_section_y, egg_w, egg_h);
    draw_body_text(
        &egg.id,
        detail_text_x,
        top_section_y + 18.0,
        24.0,
        theme::TEXT_STRONG,
    );
    draw_inline_status(
        detail_text_x,
        top_section_y + 30.0,
        detail_text_w.min(230.0),
        if egg.incubation_state == EggIncubationState::ReadyToHatch {
            &chamber_text.prepared_outcome_label
        } else {
            &chamber_text.locked_outcome_label
        },
        if egg.incubation_state == EggIncubationState::ReadyToHatch {
            theme::POSITIVE
        } else {
            theme::WARNING
        },
    );
    draw_body_text_in_box(
        &preview,
        detail_text_x,
        top_section_y + 72.0,
        detail_text_w,
        34.0,
        14.0,
        theme::TEXT_BODY,
    );

    draw_badge(
        layout.detail_x + 176.0,
        top_section_y + 112.0,
        142.0,
        24.0,
        egg_grade_label(egg, data),
        theme::PRIMARY,
    );
    draw_badge(
        layout.detail_x + 326.0,
        top_section_y + 112.0,
        196.0,
        24.0,
        &egg_outcome_count_label(data, egg),
        theme::INFO,
    );
    draw_badge(
        layout.detail_x + 530.0,
        top_section_y + 112.0,
        116.0,
        24.0,
        &egg_quality_label(data, egg),
        theme::WARNING,
    );

    draw_body_text(
        &chamber_text.possible_outcomes_heading,
        layout.detail_x + 18.0,
        top_section_y + 148.0,
        18.0,
        theme::TEXT_STRONG,
    );

    let at_cap = is_roster_at_cap(data, game_state);
    if at_cap {
        if let Some(action) = draw_replacement_workflow(
            data,
            chamber_state,
            game_state,
            egg,
            &unlocked_species_ids,
            layout,
            top_section_y + 168.0,
        ) {
            return Some(action);
        }
    }

    if !at_cap && unlocked_species_ids.len() <= 1 {
        let row_y = top_section_y + 174.0;
        let hatch_target = unlocked_species_ids.first().cloned();
        if let Some(species_id) = hatch_target.as_ref() {
            let result_w = (layout.detail_w - 24.0).min(684.0);
            let known_name = known_species_name_by_id(data, game_state, species_id);
            let species = data
                .species
                .species
                .iter()
                .find(|entry| &entry.id == species_id);
            let detail = species
                .map(|entry| compact_text(&entry.description, 120))
                .unwrap_or_else(|| chamber_text.unknown_outcome_message.clone());
            let action_cost = species
                .map(|entry| ResourceAmountData {
                    gold: entry.hatching_cost.gold,
                    tower_materials: entry.hatching_cost.tower_materials,
                    eggs: 0,
                    relics: entry.hatching_cost.relics,
                    arcane_residue: entry.hatching_cost.arcane_residue,
                })
                .unwrap_or_default();
            let cost_text = format_resource_cost(&data.ui_text, &action_cost);

            draw_entity_card_frame(
                layout.detail_x + 12.0,
                row_y,
                result_w,
                96.0,
                if egg.incubation_state == EggIncubationState::ReadyToHatch {
                    theme::POSITIVE
                } else {
                    theme::PRIMARY
                },
                true,
                false,
            );
            draw_body_text(
                &known_name,
                layout.detail_x + 24.0,
                row_y + 24.0,
                20.0,
                theme::TEXT_STRONG,
            );
            draw_body_text_in_box(
                &detail,
                layout.detail_x + 24.0,
                row_y + 32.0,
                result_w - 226.0,
                28.0,
                12.0,
                theme::TEXT_MUTED,
            );
            if egg.incubation_state == EggIncubationState::ReadyToHatch {
                draw_inline_status(
                    layout.detail_x + 24.0,
                    row_y + 66.0,
                    result_w - 226.0,
                    &chamber_text.bound_message,
                    theme::POSITIVE,
                );
            }
            let hatch_label = if egg.incubation_state == EggIncubationState::ReadyToHatch {
                chamber_text.hatch_button.clone()
            } else {
                format!("{} ({})", chamber_text.hatch_button, cost_text)
            };
            if primary_button(
                layout.detail_x + 12.0 + result_w - 182.0,
                row_y + 34.0,
                170.0,
                28.0,
                &hatch_label,
            ) {
                return Some(UiAction::HatchSelectedEgg(egg.id.clone(), hatch_target));
            }
        }
    } else if !at_cap {
        let list_top = top_section_y + 168.0;
        let list_bottom = if last_error.is_some() {
            layout.content_y + layout.content_h - 96.0
        } else {
            layout.content_y + layout.content_h - 64.0
        };
        let row_count = unlocked_species_ids.len().max(1) as f32;
        let row_gap = 8.0;
        let row_height = (((list_bottom - list_top) - row_gap * (row_count - 1.0)) / row_count)
            .floor()
            .clamp(40.0, 58.0);
        for (index, species_id) in unlocked_species_ids.iter().enumerate() {
            let Some(species) = data
                .species
                .species
                .iter()
                .find(|entry| entry.id == *species_id)
            else {
                continue;
            };
            let row_y = list_top + index as f32 * (row_height + row_gap);
            let known_name = known_species_name_by_id(data, game_state, species_id);
            let detail = if known_name == data.ui_text.common.unknown_label {
                chamber_text.unknown_outcome_message.clone()
            } else {
                compact_text(
                    &species.description,
                    if row_height <= 46.0 { 56 } else { 92 },
                )
            };
            let action_cost = if egg.incubation_state == EggIncubationState::ReadyToHatch {
                ResourceAmountData::default()
            } else {
                ResourceAmountData {
                    gold: species.hatching_cost.gold,
                    tower_materials: species.hatching_cost.tower_materials,
                    eggs: 0,
                    relics: species.hatching_cost.relics,
                    arcane_residue: species.hatching_cost.arcane_residue,
                }
            };
            let cost_text = format_resource_cost(&data.ui_text, &action_cost);
            let info_line = detail;
            let button_h = if row_height <= 46.0 { 22.0 } else { 24.0 };

            draw_entity_card_frame(
                layout.detail_x + 12.0,
                row_y,
                layout.detail_w - 24.0,
                row_height,
                theme::PRIMARY,
                egg.selected_species_id.as_ref() == Some(species_id),
                false,
            );
            draw_body_text(
                &known_name,
                layout.detail_x + 24.0,
                row_y + 18.0,
                17.0,
                theme::TEXT_STRONG,
            );
            draw_body_text_in_box(
                &info_line,
                layout.detail_x + 24.0,
                row_y + 22.0,
                layout.detail_w - 238.0,
                (row_height - 18.0).max(16.0),
                11.0,
                theme::TEXT_MUTED,
            );
            let hatch_label = if egg.incubation_state == EggIncubationState::ReadyToHatch {
                chamber_text.hatch_button.clone()
            } else {
                format!("{} ({})", chamber_text.hatch_button, cost_text)
            };
            if primary_button(
                layout.detail_x + layout.detail_w - 194.0,
                row_y + (row_height - button_h) * 0.5,
                170.0,
                button_h,
                &hatch_label,
            ) {
                return Some(UiAction::HatchSelectedEgg(
                    egg.id.clone(),
                    Some(species.id.clone()),
                ));
            }
        }
    }

    if unlocked_species_ids.is_empty() {
        draw_empty_state(
            layout.detail_x + 8.0,
            top_section_y + 174.0,
            layout.detail_w - 16.0,
            120.0,
            &chamber_text.no_selected_egg_title,
            &chamber_text.no_eggs_message,
        );
    }

    let conversion_y = if last_error.is_some() {
        layout.content_y + layout.content_h - 64.0
    } else {
        layout.content_y + layout.content_h - 34.0
    };
    if secondary_button(
        layout.detail_x + 18.0,
        conversion_y,
        96.0,
        24.0,
        &chamber_text.sell_button,
    ) {
        return Some(UiAction::ConvertEgg(
            egg.id.clone(),
            EggConversionKind::Sell,
        ));
    }
    if secondary_button(
        layout.detail_x + 122.0,
        conversion_y,
        118.0,
        24.0,
        &chamber_text.dissolve_button,
    ) {
        return Some(UiAction::ConvertEgg(
            egg.id.clone(),
            EggConversionKind::Dissolve,
        ));
    }
    if game_state.egg_inventory.len() >= 2
        && secondary_button(
            layout.detail_x + 248.0,
            conversion_y,
            116.0,
            24.0,
            &chamber_text.refine_button,
        )
    {
        return Some(UiAction::ConvertEgg(
            egg.id.clone(),
            EggConversionKind::Refine,
        ));
    }

    if let Some(error_message) = last_error {
        draw_inline_error(
            layout.detail_x + 18.0,
            layout.content_y + layout.content_h - 28.0,
            layout.detail_w - 36.0,
            error_message,
        );
    }

    None
}

