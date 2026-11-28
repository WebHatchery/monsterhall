//! The at-cap hatchery comparison and target picker.

use crate::data::{GameData, SpeciesData, StatBlockData};
use crate::state::{
    CompanionJobState, CompanionState, EggState, GameState, HatcheryManagementState,
};
use crate::ui::actions::UiAction;
use crate::ui::art::{draw_egg_thumbnail, draw_species_portrait};
use crate::ui::chrome::{draw_tier_panel, PanelTier};
use crate::ui::components::draw_entity_card_frame;
use crate::ui::core::{draw_body_text, draw_body_text_in_box, primary_button, secondary_button};
use crate::ui::theme;
use crate::ui::view_models::{
    egg_quality_label, fill_template, monster_quality_label, species_name_by_id,
    trait_names_for_monster,
};

use super::hatchery_management_sections::HatcheryManagementLayout;

pub(super) fn draw_replacement_workflow(
    data: &GameData,
    chamber_state: &HatcheryManagementState,
    game_state: &GameState,
    egg: &EggState,
    species_ids: &[String],
    layout: &HatcheryManagementLayout,
    top_y: f32,
) -> Option<UiAction> {
    let text = &data.ui_text.hatchery_management;
    let panel_x = layout.detail_x + 12.0;
    let panel_w = layout.detail_w - 24.0;
    draw_tier_panel(
        panel_x,
        top_y,
        panel_w,
        layout.content_y + layout.content_h - top_y,
        Some(&text.replacement_panel_title),
        PanelTier::Utility,
        true,
    );

    let species_id = chamber_state
        .selected_replacement_species_id
        .as_deref()
        .or(egg.selected_species_id.as_deref())
        .or_else(|| species_ids.first().map(String::as_str));
    let species_y = top_y + 38.0;
    let species_button_w = ((panel_w - 24.0) / species_ids.len().max(1) as f32 - 6.0).max(84.0);
    for (index, candidate_id) in species_ids.iter().enumerate() {
        let Some(species) = find_species(data, candidate_id) else {
            continue;
        };
        let x = panel_x + 12.0 + index as f32 * (species_button_w + 6.0);
        let selected = species_id == Some(candidate_id.as_str());
        let label = species_name_by_id(data, &species.id);
        let pressed = if selected {
            primary_button(x, species_y, species_button_w, 24.0, &label)
        } else {
            secondary_button(x, species_y, species_button_w, 24.0, &label)
        };
        if pressed {
            return Some(UiAction::SelectHatchReplacementSpecies(
                candidate_id.clone(),
            ));
        }
    }

    let compare_y = species_y + 34.0;
    let compare_gap = 8.0;
    let compare_w = (panel_w - 24.0 - compare_gap) * 0.5;
    draw_pending_egg(
        data,
        egg,
        species_id.and_then(|id| find_species(data, id)),
        panel_x + 12.0,
        compare_y,
        compare_w,
    );

    let selected_monster = chamber_state
        .selected_replacement_monster_id
        .as_deref()
        .and_then(|id| game_state.monsters.iter().find(|monster| monster.id == id));
    draw_selected_companion(
        data,
        selected_monster,
        panel_x + 12.0 + compare_w + compare_gap,
        compare_y,
        compare_w,
    );

    let target_y = compare_y + 154.0;
    draw_body_text(
        &text.replacement_warnings_label,
        panel_x + 12.0,
        target_y,
        14.0,
        theme::WARNING,
    );
    let warnings = selected_monster
        .map(|monster| replacement_warnings(data, game_state, monster))
        .unwrap_or_else(|| vec![text.replacement_none_selected_message.clone()]);
    draw_body_text_in_box(
        &warnings.join(" | "),
        panel_x + 12.0,
        target_y + 8.0,
        panel_w - 24.0,
        30.0,
        13.0,
        if selected_monster.is_some() {
            theme::WARNING
        } else {
            theme::TEXT_MUTED
        },
    );

    let target_list_y = target_y + 56.0;
    draw_body_text(
        &text.selected_companion_label,
        panel_x + 12.0,
        target_list_y,
        14.0,
        theme::TEXT_STRONG,
    );
    let columns = if panel_w >= 1000.0 {
        5
    } else if panel_w >= 620.0 {
        3
    } else {
        2
    };
    let button_w = ((panel_w - 24.0 - 6.0 * (columns - 1) as f32) / columns as f32).max(96.0);
    let button_h = 24.0;
    for (index, monster) in game_state.monsters.iter().enumerate() {
        let col = index % columns;
        let row = index / columns;
        let x = panel_x + 12.0 + col as f32 * (button_w + 6.0);
        let y = target_list_y + 8.0 + row as f32 * (button_h + 4.0);
        let label = fill_template(
            &text.replacement_target_label_template,
            &[
                ("{name}", monster.name.clone()),
                ("{quality}", monster_quality_label(data, monster)),
            ],
        );
        let selected = selected_monster.is_some_and(|selected| selected.id == monster.id);
        let pressed = if selected {
            primary_button(x, y, button_w, button_h, &label)
        } else {
            secondary_button(x, y, button_w, button_h, &label)
        };
        if pressed {
            let Some(species_id) = species_id else {
                continue;
            };
            return Some(UiAction::SelectHatchReplacement(
                egg.id.clone(),
                species_id.to_owned(),
                monster.id.clone(),
            ));
        }
    }

    let action_y = layout.content_y + layout.content_h - 42.0;
    if secondary_button(
        panel_x + 12.0,
        action_y,
        176.0,
        28.0,
        &text.replacement_back_button,
    ) {
        return Some(UiAction::SelectChamberEgg(String::new()));
    }
    if let (Some(species_id), Some(monster)) = (species_id, selected_monster) {
        if primary_button(
            panel_x + panel_w - 188.0,
            action_y,
            176.0,
            28.0,
            &text.replace_button,
        ) {
            return Some(UiAction::ReplaceMonsterWithEgg(
                egg.id.clone(),
                Some(species_id.to_owned()),
                monster.id.clone(),
            ));
        }
    }

    None
}

fn draw_pending_egg(
    data: &GameData,
    egg: &EggState,
    species: Option<&SpeciesData>,
    x: f32,
    y: f32,
    w: f32,
) {
    let text = &data.ui_text.hatchery_management;
    draw_entity_card_frame(x, y, w, 144.0, theme::PRIMARY, false, false);
    draw_egg_thumbnail(egg, x + 8.0, y + 20.0, 76.0, 104.0);
    draw_body_text(
        &text.pending_egg_label,
        x + 92.0,
        y + 22.0,
        14.0,
        theme::TEXT_STRONG,
    );
    let species_name = species
        .map(|species| species_name_by_id(data, &species.id))
        .unwrap_or_else(|| data.ui_text.common.unknown_label.clone());
    draw_body_text_in_box(
        &fill_template(
            &text.replacement_identity_template,
            &[
                ("{species}", species_name),
                ("{quality}", egg_quality_label(data, egg)),
            ],
        ),
        x + 92.0,
        y + 38.0,
        w - 102.0,
        26.0,
        13.0,
        theme::TEXT_BODY,
    );
    if let Some(species) = species {
        let stats = pending_stats(species, egg.grade_score);
        draw_body_text_in_box(
            &fill_template(
                &text.replacement_stats_template,
                &[
                    ("{power}", stats.power.to_string()),
                    ("{charm}", stats.charm.to_string()),
                    ("{endurance}", stats.endurance.to_string()),
                    ("{instinct}", stats.instinct.to_string()),
                ],
            ),
            x + 92.0,
            y + 68.0,
            w - 102.0,
            24.0,
            12.0,
            theme::TEXT_MUTED,
        );
        draw_body_text_in_box(
            &fill_template(
                &text.replacement_details_template,
                &[
                    ("{skills}", data.ui_text.common.none_label.clone()),
                    (
                        "{traits}",
                        trait_names_for_ids(data, &species.starting_traits),
                    ),
                ],
            ),
            x + 92.0,
            y + 92.0,
            w - 102.0,
            40.0,
            11.0,
            theme::TEXT_MUTED,
        );
    }
}

fn draw_selected_companion(
    data: &GameData,
    monster: Option<&CompanionState>,
    x: f32,
    y: f32,
    w: f32,
) {
    let text = &data.ui_text.hatchery_management;
    draw_entity_card_frame(x, y, w, 144.0, theme::WARNING, monster.is_some(), false);
    let Some(monster) = monster else {
        draw_body_text_in_box(
            &text.replacement_none_selected_message,
            x + 12.0,
            y + 48.0,
            w - 24.0,
            56.0,
            14.0,
            theme::TEXT_MUTED,
        );
        return;
    };
    draw_species_portrait(data, monster, x + 8.0, y + 20.0, 76.0, 104.0);
    draw_body_text(
        &text.selected_companion_label,
        x + 92.0,
        y + 22.0,
        14.0,
        theme::TEXT_STRONG,
    );
    draw_body_text_in_box(
        &fill_template(
            &text.replacement_identity_template,
            &[
                ("{species}", species_name_by_id(data, &monster.species_id)),
                ("{quality}", monster_quality_label(data, monster)),
            ],
        ),
        x + 92.0,
        y + 38.0,
        w - 102.0,
        26.0,
        13.0,
        theme::TEXT_BODY,
    );
    let stats = crate::engine::effective_stats(data, monster);
    draw_body_text_in_box(
        &fill_template(
            &text.replacement_stats_template,
            &[
                ("{power}", stats.power.to_string()),
                ("{charm}", stats.charm.to_string()),
                ("{endurance}", stats.endurance.to_string()),
                ("{instinct}", stats.instinct.to_string()),
            ],
        ),
        x + 92.0,
        y + 68.0,
        w - 102.0,
        24.0,
        12.0,
        theme::TEXT_MUTED,
    );
    draw_body_text_in_box(
        &fill_template(
            &text.replacement_details_template,
            &[
                (
                    "{skills}",
                    crate::ui::view_models::companion_skill_summary(data, monster),
                ),
                ("{traits}", trait_names_for_monster(data, monster)),
            ],
        ),
        x + 92.0,
        y + 92.0,
        w - 102.0,
        40.0,
        11.0,
        theme::TEXT_MUTED,
    );
}

fn replacement_warnings(
    data: &GameData,
    game_state: &GameState,
    monster: &CompanionState,
) -> Vec<String> {
    let text = &data.ui_text.hatchery_management;
    let mut warnings = Vec::new();
    if game_state.monsters.len() <= 1 {
        warnings.push(text.replacement_last_companion_warning.clone());
    }
    if crate::engine::is_booked_for_contract(game_state, &monster.id) {
        warnings.push(text.replacement_booked_warning.clone());
    }
    if !matches!(monster.current_job, CompanionJobState::Idle) {
        warnings.push(text.replacement_assigned_warning.clone());
    }
    if warnings.is_empty() {
        warnings.push(text.replacement_selected_message.clone());
    }
    warnings
}

fn pending_stats(species: &SpeciesData, grade_score: u32) -> StatBlockData {
    let mut stats = species.base_stats.clone();
    if grade_score >= 2 {
        stats.charm += 1;
        stats.instinct += 1;
    }
    if grade_score >= 3 {
        stats.power += 1;
        stats.endurance += 1;
    }
    stats
}

fn trait_names_for_ids(data: &GameData, trait_ids: &[String]) -> String {
    let names = trait_ids
        .iter()
        .filter_map(|trait_id| {
            data.traits
                .traits
                .iter()
                .find(|entry| entry.id == *trait_id)
        })
        .map(|trait_data| trait_data.name.clone())
        .collect::<Vec<_>>();
    if names.is_empty() {
        data.ui_text.common.none_label.clone()
    } else {
        names.join(", ")
    }
}

fn find_species<'a>(data: &'a GameData, species_id: &str) -> Option<&'a SpeciesData> {
    data.species
        .species
        .iter()
        .find(|species| species.id == species_id)
}
