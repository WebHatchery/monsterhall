//! Expedition planning screen composition and visible assignment controls.

use super::expedition_planning_team::draw_expedition_team;
use crate::data::GameData;
use crate::engine::preview_expedition_plan;
use crate::state::{CompanionJobState, ExpeditionPlanningState, ExpeditionPriority, GameState};
use crate::ui::actions::UiAction;
use crate::ui::art::{draw_backdrop, draw_floor_preview, BackdropKind};
use crate::ui::chrome::{
    draw_inline_status, draw_screen_header, draw_standard_gameplay_footer, draw_tier_panel,
    draw_top_utility_bar, PanelTier,
};
use crate::ui::components::{draw_empty_state, draw_metric_tile};
use crate::ui::core::{draw_body_text, draw_body_text_in_box, primary_button, secondary_button};
use crate::ui::screens::expedition_hazards::expedition_context_summary;
use crate::ui::screens::expedition_planning_layout::{
    compact_text, expedition_prep_cost_label, floor_difficulty_color, party_condition_color,
    risk_color, risk_label, ExpeditionLayout, FLOORS_FIRST_ROW_Y,
};
use crate::ui::screens::expedition_planning_sections::{
    draw_floor_list, floor_row_capacity, FloorListWindow, MissionGrid, MISSION_BUTTON_H,
};
use crate::ui::theme;
use crate::ui::view_models::fill_template;

pub fn draw_expedition_planning(
    data: &GameData,
    expedition_state: &ExpeditionPlanningState,
    game_state: &GameState,
    last_error: Option<&str>,
) -> Option<UiAction> {
    draw_backdrop(BackdropKind::Expedition);
    let layout = ExpeditionLayout::new();
    let expedition_text = &data.ui_text.expedition_planning;

    if let Some(action) = draw_top_utility_bar(&data.ui_text.common.menu_button, UiAction::OpenMenu)
    {
        return Some(action);
    }
    draw_screen_header(&expedition_text.title, &expedition_text.subtitle);

    let available_floors = data
        .floors
        .floors
        .iter()
        .filter(|floor| game_state.town.unlocked_floor_ids.contains(&floor.id))
        .collect::<Vec<_>>();

    draw_tier_panel(
        layout.left_margin,
        92.0,
        layout.floors_w,
        layout.detail_h,
        Some(&expedition_text.floors_panel_title),
        PanelTier::Support,
        false,
    );

    if available_floors.is_empty() {
        draw_empty_state(
            layout.left_margin + 8.0,
            132.0,
            layout.floors_w - 16.0,
            124.0,
            &expedition_text.no_floor_title,
            &expedition_text.no_floor_message,
        );
        return draw_standard_gameplay_footer(
            data,
            layout.left_margin,
            layout.footer_y,
            layout.content_width,
            Some(UiAction::OpenExpeditionPlanning),
        );
    }

    let selected_floor = available_floors
        .iter()
        .find(|floor| floor.id == expedition_state.selected_floor_id)
        .copied()
        .or_else(|| available_floors.first().copied())?;
    let selected_mission_id = selected_floor
        .mission_ids
        .iter()
        .find(|mission_id| **mission_id == expedition_state.selected_mission_id)
        .cloned()
        .unwrap_or_else(|| {
            selected_floor
                .mission_ids
                .first()
                .cloned()
                .unwrap_or_default()
        });
    let selected_mission = data
        .missions
        .missions
        .iter()
        .find(|mission| mission.id == selected_mission_id);

    let selected_index = available_floors
        .iter()
        .position(|floor| floor.id == selected_floor.id)
        .unwrap_or_default();
    let floor_window = FloorListWindow::new(
        available_floors.len(),
        selected_index,
        floor_row_capacity(92.0, layout.detail_h, FLOORS_FIRST_ROW_Y),
    );
    if let Some(action) = draw_floor_list(
        &available_floors,
        &selected_floor.id,
        floor_window,
        &expedition_text.floor_depth_template,
        &expedition_text.floor_range_template,
        layout.left_margin + 12.0,
        FLOORS_FIRST_ROW_Y,
        layout.floors_w - 24.0,
    ) {
        return Some(action);
    }

    let preview = preview_expedition_plan(
        data,
        game_state,
        &selected_floor.id,
        &selected_mission_id,
        &expedition_state.priority,
    )
    .ok();

    draw_tier_panel(
        layout.detail_x,
        92.0,
        layout.detail_w,
        layout.detail_h,
        Some(&expedition_text.floor_details_panel_title),
        PanelTier::Primary,
        true,
    );
    draw_floor_preview(selected_floor, layout.detail_x + 16.0, 136.0, 220.0, 112.0);
    draw_body_text(
        &selected_floor.name,
        layout.detail_x + 252.0,
        146.0,
        24.0,
        theme::TEXT_STRONG,
    );
    let assigned_count = game_state
        .monsters
        .iter()
        .filter(|monster| matches!(monster.current_job, CompanionJobState::OnExpedition { .. }))
        .count();
    // With nobody assigned the risk clause only restates the count, and it is
    // long enough that the status strip truncated it away mid-word, leaving the
    // header ending on a bare separator.
    let plan_status = preview
        .as_ref()
        .and_then(|preview| preview.injury_risk_score)
        .map_or_else(
            || {
                fill_template(
                    &expedition_text.assigned_count_template,
                    &[("{count}", assigned_count.to_string())],
                )
            },
            |score| {
                format!(
                    "{} | {}",
                    fill_template(
                        &expedition_text.assigned_count_template,
                        &[("{count}", assigned_count.to_string())],
                    ),
                    risk_label(&data.ui_text, Some(score))
                )
            },
        );
    draw_inline_status(
        layout.detail_x + 252.0,
        160.0,
        (layout.detail_w - 268.0).min(360.0),
        &format!(
            "{} | {} {} | {}",
            expedition_state.status_message,
            expedition_text.difficulty_label,
            selected_floor.difficulty,
            plan_status
        ),
        preview
            .as_ref()
            .map(|preview| risk_color(preview.injury_risk_score))
            .unwrap_or_else(|| floor_difficulty_color(data, selected_floor.difficulty)),
    );
    draw_body_text_in_box(
        &compact_text(&selected_floor.description, 120),
        layout.detail_x + 252.0,
        186.0,
        layout.detail_w - 268.0,
        30.0,
        15.0,
        theme::TEXT_BODY,
    );
    if let Some(summary) = preview
        .as_ref()
        .and_then(|preview| expedition_context_summary(expedition_text, preview))
    {
        draw_body_text_in_box(
            &compact_text(&summary, 190),
            layout.detail_x + 252.0,
            218.0,
            layout.detail_w - 268.0,
            38.0,
            13.0,
            theme::INFO,
        );
    }
    let control_x = layout.detail_x + 252.0;
    let control_y = 258.0;
    let control_w = layout.detail_w - 268.0;
    let control_gap = 12.0;
    let mission_panel_w = 420.0_f32.min(control_w * 0.42);
    let priority_panel_x = control_x + mission_panel_w + control_gap;
    let priority_panel_w = (control_w - mission_panel_w - control_gap).max(240.0);
    let mission_inner_w = mission_panel_w - 24.0;
    let mission_grid = MissionGrid::new(selected_floor.mission_ids.len(), mission_inner_w);
    let mission_panel_h = mission_grid.panel_height();
    let priority_panel_h = 94.0;
    draw_tier_panel(
        control_x,
        control_y,
        mission_panel_w,
        mission_panel_h,
        None,
        PanelTier::Utility,
        false,
    );
    draw_tier_panel(
        priority_panel_x,
        control_y,
        priority_panel_w,
        priority_panel_h,
        None,
        PanelTier::Utility,
        false,
    );

    let mission_inner_x = control_x + 12.0;
    let priority_inner_x = priority_panel_x + 12.0;
    let priority_inner_w = priority_panel_w - 24.0;
    let priority_button_w = ((priority_inner_w - 8.0) / 2.0).max(112.0);
    let top_button_y = control_y + 10.0;
    let priority_button_h = 24.0;
    for (index, mission_id) in selected_floor.mission_ids.iter().enumerate() {
        let Some(mission) = data
            .missions
            .missions
            .iter()
            .find(|entry| entry.id == *mission_id)
        else {
            continue;
        };
        let (offset_x, offset_y) = mission_grid.cell(index);
        let x = mission_inner_x + offset_x;
        let y = top_button_y + offset_y;
        let pressed = if *mission_id == selected_mission_id {
            primary_button(
                x,
                y,
                mission_grid.button_w,
                MISSION_BUTTON_H,
                &compact_text(&mission.name, 12),
            )
        } else {
            secondary_button(
                x,
                y,
                mission_grid.button_w,
                MISSION_BUTTON_H,
                &compact_text(&mission.name, 12),
            )
        };
        if pressed {
            return Some(UiAction::SelectExpeditionMission(mission.id.clone()));
        }
    }

    let priority_buttons = [
        (
            &expedition_text.balanced_button,
            ExpeditionPriority::Balanced,
        ),
        (
            &expedition_text.aggressive_button,
            ExpeditionPriority::Aggressive,
        ),
        (&expedition_text.safe_button, ExpeditionPriority::Safe),
        (
            &expedition_text.recovery_button,
            ExpeditionPriority::RecoveryFocused,
        ),
        (
            &expedition_text.curiosity_button,
            ExpeditionPriority::Curiosity,
        ),
    ];
    for (index, (label, value)) in priority_buttons.iter().enumerate() {
        let col = index % 2;
        let row = index / 2;
        let x = priority_inner_x + col as f32 * (priority_button_w + 8.0);
        let y = top_button_y + row as f32 * 24.0;
        let is_selected =
            std::mem::discriminant(&expedition_state.priority) == std::mem::discriminant(value);
        let pressed = if is_selected {
            primary_button(x, y, priority_button_w, priority_button_h, label)
        } else {
            secondary_button(x, y, priority_button_w, priority_button_h, label)
        };
        if pressed {
            return Some(UiAction::SetExpeditionPriority(value.clone()));
        }
    }

    if let Some(preview) = &preview {
        let metric_y = 360.0;
        let metric_gap = 8.0;
        let mut metrics = vec![
            (
                expedition_text.success_chance_label.clone(),
                format!("{}%", preview.success_chance_pct),
                theme::POSITIVE,
            ),
            (
                expedition_text.injury_risk_label.clone(),
                preview
                    .injury_risk_score
                    .map_or_else(|| "—".to_owned(), |score| score.to_string()),
                risk_color(preview.injury_risk_score),
            ),
            (
                expedition_text.party_condition_label.clone(),
                format!("{}%", preview.party_effectiveness_pct),
                party_condition_color(data, preview.party_effectiveness_pct),
            ),
        ];
        if preview.projected_materials > 0 {
            metrics.push((
                expedition_text.materials_label.clone(),
                preview.projected_materials.to_string(),
                theme::INFO,
            ));
        }
        if preview.projected_eggs > 0 {
            metrics.push((
                expedition_text.eggs_label.clone(),
                preview.projected_eggs.to_string(),
                theme::WARNING,
            ));
        }
        if preview.projected_arcane_residue > 0 {
            metrics.push((
                expedition_text.residue_label.clone(),
                preview.projected_arcane_residue.to_string(),
                theme::PRIMARY,
            ));
        }
        if preview.projected_relics > 0 {
            metrics.push((
                expedition_text.relics_label.clone(),
                preview.projected_relics.to_string(),
                theme::INFO,
            ));
        }
        let metric_count = metrics.len().min(5);
        let metric_w = (layout.detail_w - 32.0 - metric_gap * (metric_count as f32 - 1.0))
            / metric_count as f32;
        for (index, (label, value, color)) in metrics.iter().take(metric_count).enumerate() {
            draw_metric_tile(
                layout.detail_x + 16.0 + (metric_w + metric_gap) * index as f32,
                metric_y,
                metric_w,
                50.0,
                label,
                value,
                *color,
            );
        }
        if let Some(mission) = selected_mission {
            draw_body_text(
                // The metric tiles end at 410 and the panel closes at 434.
                &expedition_prep_cost_label(data, selected_floor, mission),
                layout.detail_x + 16.0,
                426.0,
                13.0,
                theme::TEXT_MUTED,
            );
        }
    } else {
        draw_body_text(
            &expedition_text.no_preview_message,
            layout.detail_x + 16.0,
            344.0,
            14.0,
            theme::TEXT_MUTED,
        );
    }

    if let Some(action) =
        draw_expedition_team(data, expedition_state, game_state, &layout, selected_floor)
    {
        return Some(action);
    }
    if let Some(action) = draw_standard_gameplay_footer(
        data,
        layout.left_margin,
        layout.footer_y,
        layout.content_width,
        Some(UiAction::OpenExpeditionPlanning),
    ) {
        return Some(action);
    }

    if let Some(error_message) = last_error {
        draw_body_text(
            error_message,
            layout.left_margin + 16.0,
            layout.footer_y - 8.0,
            16.0,
            theme::DANGER,
        );
    }

    None
}
