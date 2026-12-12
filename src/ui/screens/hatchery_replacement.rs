//! The at-cap hatchery comparison and target picker.

use crate::data::{GameData, SpeciesData, StatBlockData};
use crate::state::{
    CompanionJobState, CompanionState, EggState, GameState, HatcheryManagementState,
};
use crate::ui::actions::UiAction;
use crate::ui::art::{draw_egg_thumbnail, draw_species_portrait};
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
    let species_id = chamber_state
        .selected_replacement_species_id
        .as_deref()
        .or(egg.selected_species_id.as_deref())
        .or_else(|| species_ids.first().map(String::as_str));
    let compare_y = top_y;
    macroquad::prelude::draw_rectangle(
        panel_x,
        top_y,
        panel_w,
        212.,
        macroquad::prelude::Color {
            a: 0.82,
            ..theme::PANEL_0
        },
    );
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

    let target_y = compare_y + 164.;
    if let Some(m) = selected_monster {
        let warnings = replacement_warnings(data, game_state, m);
        draw_body_text_in_box(
            &format!("{} · {}. {}", m.name, text.loss_message, warnings.join(" ")),
            panel_x + 12.,
            target_y,
            panel_w - 24.,
            58.,
            16.,
            theme::WARNING,
        );
    }
    let target_list_y = target_y + 48.;
    if let Some(action) = targets(
        game_state,
        layout,
        egg,
        species_id,
        selected_monster,
        target_list_y,
    ) {
        return Some(action);
    }
    let action_y = layout.footer_y - 94.;
    if let Some(s) = species_id.and_then(|id| find_species(data, id)) {
        draw_body_text_in_box(
            &format!(
                "{}    ·    {}",
                crate::ui::view_models::egg_grade_label(egg, data),
                super::hatchery_management_detail::cost(data, s)
            ),
            panel_x + 220.,
            action_y,
            panel_w - 440.,
            58.,
            18.,
            theme::GOLD,
        );
    }
    if secondary_button(
        panel_x + 12.0,
        action_y,
        176.0,
        46.0,
        &text.replacement_back_button,
    ) {
        return Some(UiAction::SelectChamberEgg(egg.id.clone()));
    }
    if let (Some(species_id), Some(monster)) = (species_id, selected_monster) {
        if primary_button(
            panel_x + panel_w - 188.0,
            action_y,
            176.0,
            46.0,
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
            y + 96.0,
            w - 102.0,
            66.0,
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
    draw_body_text(&monster.name, x + 92.0, y + 22.0, 14.0, theme::TEXT_STRONG);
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
        y + 96.0,
        w - 102.0,
        66.0,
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
    if game_state
        .active_expedition
        .as_ref()
        .is_some_and(|e| e.assigned_monster_ids.contains(&monster.id))
    {
        warnings.push(text.lost_expedition_message.clone());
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

fn targets(
    game_state: &GameState,
    layout: &HatcheryManagementLayout,
    egg: &EggState,
    species_id: Option<&str>,
    selected_monster: Option<&CompanionState>,
    target_list_y: f32,
) -> Option<UiAction> {
    let panel_x = layout.detail_x + 12.;
    let panel_w = layout.detail_w - 24.;
    let columns = if panel_w >= 1500.0 {
        5
    } else if panel_w >= 1000. {
        4
    } else if panel_w >= 620.0 {
        3
    } else {
        2
    };
    let button_w = ((panel_w - 24.0 - 6.0 * (columns - 1) as f32) / columns as f32).max(96.0);
    let button_h = if layout.content_h < 650. { 42. } else { 58. };
    for (index, monster) in game_state.monsters.iter().enumerate() {
        let col = index % columns;
        let row = index / columns;
        let x = panel_x + 12.0 + col as f32 * (button_w + 6.0);
        let y = target_list_y + 8.0 + row as f32 * (button_h + 4.0);
        let selected = selected_monster.is_some_and(|selected| selected.id == monster.id);
        macroquad::prelude::draw_rectangle(
            x,
            y,
            button_w,
            button_h,
            if selected {
                theme::PRIMARY
            } else {
                theme::PANEL_0
            },
        );
        draw_body_text_in_box(
            &monster.name,
            x + 10.,
            y + 2.,
            button_w - 18.,
            button_h,
            16.,
            theme::TEXT_STRONG,
        );
        let pressed = macroquad_toolkit::input::was_clicked(x, y, button_w, button_h);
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

    None
}
