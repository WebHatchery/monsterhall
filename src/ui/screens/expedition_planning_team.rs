//! Keep countermeasures and injuries beside the affected adventurer.
use super::{
    expedition_planning_layout::ExpeditionLayout,
    expedition_roster::expedition_species_label,
    roster_window::{draw_roster_pager, RosterWindow},
};
use crate::{
    data::{GameData, TowerFloorData},
    state::{CompanionJobState, ExpeditionPlanningState, GameState},
    ui::{
        actions::UiAction,
        art::draw_species_portrait,
        core::{draw_body_text_in_box, primary_button, secondary_button},
        theme,
        view_models::{assignment_label, monster_depth_role_label},
    },
};
use macroquad::prelude::*;
pub(super) fn draw_expedition_team(
    data: &GameData,
    state: &ExpeditionPlanningState,
    game: &GameState,
    l: &ExpeditionLayout,
    f: &TowerFloorData,
) -> Option<UiAction> {
    let window =
        RosterWindow::from_panel(game.monsters.len(), state.roster_page, l.team_h, 138., 1);
    let w = l.content_width.min(1640.);
    if game.monsters.is_empty() {
        draw_body_text_in_box(
            &data.ui_text.expedition_planning.team_empty_message,
            24.,
            l.team_y,
            w,
            60.,
            18.,
            theme::TEXT_BODY,
        );
    }
    let c = &data.ui_text.common;
    for (i, m) in game
        .monsters
        .iter()
        .skip(window.first_index)
        .take(window.visible_count)
        .enumerate()
    {
        let y = l.team_y + i as f32 * 138.;
        let assigned = matches!(m.current_job, CompanionJobState::OnExpedition { .. });
        let booked = crate::engine::is_booked_for_contract(game, &m.id);
        draw_rectangle(
            24.,
            y,
            w,
            128.,
            Color {
                a: 0.84,
                ..theme::PANEL_0
            },
        );
        draw_species_portrait(data, m, 24., y, 84., 128.);
        let label = if booked {
            &c.assignment_booked_label
        } else {
            assignment_label(data, &m.current_job)
        };
        draw_body_text_in_box(
            &m.name,
            122.,
            y + 6.,
            w * 0.25,
            64.,
            19.,
            theme::TEXT_STRONG,
        );
        draw_body_text_in_box(
            label,
            122.,
            y + 76.,
            w * 0.25,
            46.,
            17.,
            if assigned {
                theme::POSITIVE
            } else {
                theme::WARNING
            },
        );
        let tx = 132. + w * 0.25;
        let ax = w - 224.;
        let tw = ax - tx - 12.;
        let stats = crate::engine::effective_stats(data, m);
        let t = &data.ui_text.monster_profile;
        draw_body_text_in_box(
            &expedition_species_label(data, f, m),
            tx,
            y + 8.,
            tw,
            54.,
            16.,
            theme::GOLD,
        );
        let line = format!(
            "{}   ·   {} {}   {} {}   {} {}   ·   {}%   ·   {} {}   {} {}",
            monster_depth_role_label(data, m),
            t.power_label,
            stats.power,
            t.endurance_label,
            stats.endurance,
            t.instinct_label,
            stats.instinct,
            crate::engine::companion_effectiveness(data, m),
            t.injury_label,
            m.injury,
            t.instability_label,
            m.corruption
        );
        draw_body_text_in_box(
            &line,
            tx,
            y + 64.,
            tw,
            62.,
            15.,
            if m.injury > 0 {
                theme::WARNING
            } else {
                theme::TEXT_BODY
            },
        );
        if !assigned && !booked && primary_button(ax, y + 12., 230., 44., &c.assign_button) {
            return Some(UiAction::AssignMonsterToExpedition(
                m.id.clone(),
                f.id.clone(),
            ));
        }
        if !booked
            && !matches!(m.current_job, CompanionJobState::Resting)
            && secondary_button(ax, y + 70., 110., 44., &c.rest_button)
        {
            return Some(UiAction::AssignMonsterToRest(m.id.clone()));
        }
        if !matches!(m.current_job, CompanionJobState::Idle)
            && secondary_button(ax + 120., y + 70., 110., 44., &c.idle_button)
        {
            return Some(UiAction::AssignMonsterToIdle(m.id.clone()));
        }
    }
    draw_roster_pager(
        &window,
        game.monsters.len(),
        24.,
        l.team_y + window.visible_count as f32 * 138.,
        w,
        UiAction::ShowRosterPage,
    )
}
