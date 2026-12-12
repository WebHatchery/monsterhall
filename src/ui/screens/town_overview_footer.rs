//! Destinations around the hall. Only End Day advances time.
use crate::{
    data::GameData,
    state::GameState,
    ui::{actions::UiAction, core::draw_body_text_in_box, layout, theme},
};
use macroquad::prelude::*;
use macroquad_toolkit::input::was_clicked;
pub(super) fn draw_town_overview_footer(
    data: &GameData,
    game_state: &GameState,
    x: f32,
    y: f32,
    w: f32,
) -> Option<UiAction> {
    let common = &data.ui_text.common;
    let campaign_failed = game_state.campaign_failure.is_some();
    let end_day_label = if campaign_failed {
        data.ui_text.town_overview.foreclosed_end_day_label.as_str()
    } else {
        common.end_day_button.as_str()
    };
    let actions: [(&str, UiAction); 7] = [
        (
            common.town_planner_button.as_str(),
            UiAction::OpenTownManagement,
        ),
        (
            common.guild_jobs_button.as_str(),
            UiAction::OpenGuildHallManagement,
        ),
        (
            common.guest_desk_button.as_str(),
            UiAction::OpenContractDesk,
        ),
        (
            common.chamber_button.as_str(),
            UiAction::OpenHatcheryManagement,
        ),
        (
            common.expedition_desk_button.as_str(),
            UiAction::OpenExpeditionPlanning,
        ),
        (common.journal_button.as_str(), UiAction::OpenJournal),
        (end_day_label, UiAction::ResolveDay),
    ];

    let step = w / actions.len() as f32;
    draw_rectangle(x, y, w, layout::FOOTER_H, theme::PANEL_0);
    for (index, (label, action)) in actions.into_iter().enumerate() {
        let left = x + step * index as f32;
        let end = matches!(action, UiAction::ResolveDay);
        let disabled = end && campaign_failed;
        if end && !disabled {
            draw_rectangle(left, y, step, layout::FOOTER_H, theme::PRIMARY);
        }
        draw_body_text_in_box(
            label,
            left + 12.,
            y + 10.,
            step - 20.,
            56.,
            16.,
            if disabled {
                theme::DANGER
            } else if end {
                theme::TEXT_STRONG
            } else {
                theme::GOLD
            },
        );
        if !disabled && was_clicked(left, y, step, layout::FOOTER_H) {
            return Some(action);
        }
    }
    None
}
