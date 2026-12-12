//! One row of companions leaves the central hall visible.
use super::roster_window::{draw_roster_pager, RosterWindow};
use crate::{
    data::GameData,
    state::{CompanionJobState, CompanionState, GameState},
    ui::{
        actions::UiAction,
        art::{draw_condition_badges, draw_species_portrait},
        core::{draw_body_text_in_box, secondary_button, utility_button},
        theme,
        view_models::assignment_label,
    },
};
use macroquad::prelude::*;
use macroquad_toolkit::input::was_clicked;
pub(super) fn draw_monster_roster(
    data: &GameData,
    game: &GameState,
    y: f32,
    page: usize,
) -> Option<UiAction> {
    let columns = if screen_width() < 1580. { 2 } else { 3 };
    let window = RosterWindow::new(game.monsters.len(), page, 1, columns);
    let w = (screen_width() - 32.) / columns as f32;
    for (i, m) in game
        .monsters
        .iter()
        .skip(window.first_index)
        .take(window.visible_count)
        .enumerate()
    {
        if let Some(a) = portrait(data, m, 24. + w * i as f32, y, w - 16.) {
            return Some(a);
        }
    }
    draw_roster_pager(
        &window,
        game.monsters.len(),
        24.,
        y + 186.,
        screen_width() - 48.,
        UiAction::ShowRosterPage,
    )
}
fn portrait(data: &GameData, m: &CompanionState, x: f32, y: f32, w: f32) -> Option<UiAction> {
    draw_rectangle(
        x,
        y,
        w,
        176.,
        Color {
            a: 0.78,
            ..theme::PANEL_0
        },
    );
    draw_species_portrait(data, m, x, y, 108., 176.);
    let tx = x + 124.;
    let tw = w - 250.;
    draw_body_text_in_box(&m.name, tx, y + 12., tw, 70., 21., theme::TEXT_STRONG);
    draw_body_text_in_box(
        assignment_label(data, &m.current_job),
        tx,
        y + 85.,
        tw,
        42.,
        17.,
        job_color(&m.current_job),
    );
    if m.injury + m.fatigue + m.stress + m.corruption > 0 {
        draw_condition_badges(data, m, tx, y + 134., tw);
    }
    let ax = x + w - 116.;
    if secondary_button(
        ax,
        y + 12.,
        104.,
        42.,
        &data.ui_text.town_overview.monster_profile_button,
    ) || was_clicked(x, y, 108., 176.)
    {
        return Some(UiAction::OpenMonsterProfile(m.id.clone()));
    }
    if !matches!(m.current_job, CompanionJobState::Resting)
        && secondary_button(ax, y + 65., 104., 42., &data.ui_text.common.rest_button)
    {
        return Some(UiAction::AssignMonsterToRest(m.id.clone()));
    }
    if !matches!(m.current_job, CompanionJobState::Idle)
        && utility_button(ax, y + 118., 104., 42., &data.ui_text.common.idle_button)
    {
        return Some(UiAction::AssignMonsterToIdle(m.id.clone()));
    }
    None
}
fn job_color(job: &CompanionJobState) -> Color {
    match job {
        CompanionJobState::Idle => theme::TEXT_MUTED,
        CompanionJobState::GuildJob { .. } => theme::ROSE,
        CompanionJobState::Resting => theme::INFO,
        CompanionJobState::OnExpedition { .. } => theme::WARNING,
    }
}
