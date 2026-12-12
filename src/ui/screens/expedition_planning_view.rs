//! Floor, mission and party choices above a single risk forecast.
use super::{
    expedition_hazards::expedition_context_summary,
    expedition_planning_layout::*,
    expedition_planning_sections::{draw_floor_list, floor_row_capacity, FloorListWindow},
    expedition_planning_team::draw_expedition_team,
};
use crate::{
    data::{GameData, MissionData, TowerFloorData},
    engine::preview_expedition_plan,
    state::{CompanionJobState, ExpeditionPlanningState, ExpeditionPriority, GameState},
    ui::{
        actions::UiAction,
        art::{draw_backdrop, draw_floor_preview, BackdropKind},
        chrome::{draw_screen_title, draw_standard_gameplay_footer, draw_top_utility_bar},
        core::{draw_body_text_in_box, secondary_button},
        theme,
        view_models::fill_template,
    },
};
use macroquad::prelude::*;

pub fn draw_expedition_planning(
    data: &GameData,
    state: &ExpeditionPlanningState,
    game: &GameState,
    last_error: Option<&str>,
) -> Option<UiAction> {
    draw_backdrop(BackdropKind::Expedition);
    let l = ExpeditionLayout::new();
    let t = &data.ui_text.expedition_planning;
    draw_screen_title(&t.title, None);
    if let Some(a) = draw_top_utility_bar(&data.ui_text.common.menu_button, UiAction::OpenMenu) {
        return Some(a);
    }
    let floors = data
        .floors
        .floors
        .iter()
        .filter(|f| game.town.unlocked_floor_ids.contains(&f.id))
        .collect::<Vec<_>>();
    let index = floors
        .iter()
        .position(|f| f.id == state.selected_floor_id)
        .unwrap_or_default();
    if let Some(f) = floors.get(index) {
        let window = FloorListWindow::new(
            floors.len(),
            index,
            floor_row_capacity(86., l.detail_h, FLOORS_FIRST_ROW_Y),
        );
        if let Some(a) = draw_floor_list(
            &floors,
            &f.id,
            window,
            &t.floor_range_template,
            l.left_margin,
            FLOORS_FIRST_ROW_Y,
            l.floors_w,
        ) {
            return Some(a);
        }
        if let Some(a) = plan(data, state, game, f, &l) {
            return Some(a);
        }
        if let Some(a) = draw_expedition_team(data, state, game, &l, f) {
            return Some(a);
        }
    } else {
        draw_body_text_in_box(
            &t.no_floor_message,
            24.,
            100.,
            l.content_width,
            60.,
            18.,
            theme::WARNING,
        );
    }
    if let Some(msg) = last_error {
        draw_body_text_in_box(
            msg,
            24.,
            l.footer_y - 38.,
            l.content_width,
            38.,
            16.,
            theme::DANGER,
        );
    }
    draw_standard_gameplay_footer(
        data,
        l.left_margin,
        l.footer_y,
        l.content_width,
        Some(UiAction::OpenExpeditionPlanning),
    )
}

fn plan(
    data: &GameData,
    state: &ExpeditionPlanningState,
    game: &GameState,
    f: &TowerFloorData,
    l: &ExpeditionLayout,
) -> Option<UiAction> {
    let t = &data.ui_text.expedition_planning;
    let x = l.detail_x;
    let w = l.detail_w;
    draw_rectangle(
        x - 8.,
        76.,
        w + 16.,
        340.,
        Color {
            a: 0.91,
            ..theme::PANEL_0
        },
    );
    let mission = data
        .missions
        .missions
        .iter()
        .find(|m| m.id == state.selected_mission_id)?;
    draw_floor_preview(f, x, 86., 216., 104.);
    if secondary_button(
        x,
        194.,
        216.,
        42.,
        if state.inspecting {
            &data.ui_text.common.close_inspection
        } else {
            &data.ui_text.common.inspect_button
        },
    ) || macroquad_toolkit::input::was_clicked(x, 86., 216., 104.)
    {
        return Some(UiAction::ToggleInspection);
    }
    let depth = fill_template(
        &t.floor_depth_template,
        &[("{name}", f.name.clone()), ("{depth}", f.depth.to_string())],
    );
    draw_body_text_in_box(
        &format!("{}   ·   {} {}", depth, t.difficulty_label, f.difficulty),
        x + 230.,
        82.,
        w - 230.,
        46.,
        19.,
        theme::TEXT_STRONG,
    );
    if state.inspecting {
        draw_body_text_in_box(
            &f.description,
            x + 230.,
            132.,
            w - 230.,
            108.,
            16.,
            theme::TEXT_BODY,
        );
    } else {
        let width = ((w - 248.) * 0.5).min(364.);
        if let Some(i) = cycle(
            x + 232.,
            132.,
            width,
            &mission.name,
            f.mission_ids.iter().position(|id| *id == mission.id)?,
            f.mission_ids.len(),
        ) {
            return Some(UiAction::SelectExpeditionMission(f.mission_ids[i].clone()));
        }
        let choices = [
            (&t.balanced_button, ExpeditionPriority::Balanced),
            (&t.aggressive_button, ExpeditionPriority::Aggressive),
            (&t.safe_button, ExpeditionPriority::Safe),
            (&t.recovery_button, ExpeditionPriority::RecoveryFocused),
            (&t.curiosity_button, ExpeditionPriority::Curiosity),
        ];
        let i = choices.iter().position(|(_, p)| {
            std::mem::discriminant(p) == std::mem::discriminant(&state.priority)
        })?;
        if let Some(next) = cycle(
            x + 244. + width,
            132.,
            width,
            choices[i].0,
            i,
            choices.len(),
        ) {
            return Some(UiAction::SetExpeditionPriority(choices[next].1.clone()));
        }
    }
    forecast(data, state, game, f, mission, l);
    None
}

fn cycle(x: f32, y: f32, w: f32, label: &str, i: usize, count: usize) -> Option<usize> {
    draw_body_text_in_box(label, x + 56., y + 4., w - 110., 56., 16., theme::GOLD);
    if count > 1 {
        if secondary_button(x, y, 48., 46., "<") {
            return Some((i + count - 1) % count);
        }
        if secondary_button(x + w - 48., y, 48., 46., ">") {
            return Some((i + 1) % count);
        }
    }
    None
}

fn forecast(
    data: &GameData,
    state: &ExpeditionPlanningState,
    game: &GameState,
    f: &TowerFloorData,
    m: &MissionData,
    l: &ExpeditionLayout,
) {
    let t = &data.ui_text.expedition_planning;
    let x = l.detail_x;
    let w = l.detail_w;
    let n = game
        .monsters
        .iter()
        .filter(|m| matches!(m.current_job, CompanionJobState::OnExpedition { .. }))
        .count();
    let cost = crate::engine::expedition_prep_cost(f, m);
    let enough = crate::engine::day_cycle::helpers::can_afford(&game.resources, &cost);
    let prep = expedition_prep_cost_label(data, f, m);
    let bill = if enough {
        prep
    } else {
        format!("{} · {}", prep, t.shortage_warning)
    };
    draw_body_text_in_box(
        &bill,
        x,
        242.,
        w,
        52.,
        16.,
        if enough { theme::GOLD } else { theme::DANGER },
    );
    let Ok(p) = preview_expedition_plan(data, game, &f.id, &m.id, &state.priority) else {
        draw_body_text_in_box(&t.no_preview_message, x, 298., w, 52., 16., theme::WARNING);
        return;
    };
    if !state.inspecting {
        let mut rewards = Vec::new();
        for (label, value) in [
            (&t.materials_label, p.projected_materials),
            (&t.eggs_label, p.projected_eggs),
            (&t.relics_label, p.projected_relics),
            (&t.residue_label, p.projected_arcane_residue),
        ] {
            if value > 0 {
                rewards.push(format!("{} {}", label, value));
            }
        }
        draw_body_text_in_box(
            &rewards.join("   ·   "),
            x + 230.,
            190.,
            w - 230.,
            50.,
            16.,
            theme::TEXT_BODY,
        );
    }
    let risk = risk_label(&data.ui_text, p.injury_risk_score);
    let line = if n == 0 {
        risk.to_string()
    } else {
        format!(
            "{}   ·   {} {}%   ·   {} {}%   ·   {}",
            fill_template(&t.assigned_count_template, &[("{count}", n.to_string())]),
            t.success_chance_label,
            p.success_chance_pct,
            t.party_condition_label,
            p.party_effectiveness_pct,
            risk
        )
    };
    draw_body_text_in_box(&line, x, 294., w, 52., 17., risk_color(p.injury_risk_score));
    if let Some(context) = expedition_context_summary(t, &p) {
        draw_body_text_in_box(&context, x, 346., w, 78., 15., theme::INFO);
    }
}
