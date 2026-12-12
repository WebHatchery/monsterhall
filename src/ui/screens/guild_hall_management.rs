//! Assignment view with daily costs and a single accessible roster.
use super::{
    guild_hall_management_sections::{room, selected_room},
    guild_hall_worker_cards::draw_worker_cards,
    town_overview_sections::draw_summary_strip,
};
use crate::{
    data::GameData,
    state::{GameState, GuildHallManagementState},
    ui::{
        actions::UiAction,
        art::{draw_backdrop, BackdropKind},
        chrome::{draw_standard_gameplay_footer, draw_top_utility_bar},
        core::{draw_body_text_in_box, draw_heading},
        layout, theme,
    },
};
use macroquad::prelude::*;
pub fn draw_guild_hall_management(
    data: &GameData,
    state: &GuildHallManagementState,
    game: &GameState,
    last_error: Option<&str>,
) -> Option<UiAction> {
    draw_backdrop(BackdropKind::GuildJobs);
    let footer = screen_height() - layout::FOOTER_H - layout::FOOTER_BOTTOM_MARGIN;
    let t = &data.ui_text.guild_hall_management;
    draw_heading(&t.title, 24., 48., 32.);
    if let Some(a) = draw_top_utility_bar(&data.ui_text.common.menu_button, UiAction::OpenMenu)
        .or_else(|| draw_summary_strip(data, game))
    {
        return Some(a);
    }
    let (rooms, current) = selected_room(data, state, game);
    if let Some(r) = current {
        if let Some(a) = room(data, game, &rooms, r)
            .or_else(|| draw_worker_cards(data, game, r, state.roster_page, footer))
        {
            return Some(a);
        }
    } else {
        draw_body_text_in_box(
            &t.no_rooms_message,
            24.,
            140.,
            screen_width() - 48.,
            64.,
            18.,
            theme::TEXT_BODY,
        );
    }
    if let Some(msg) = last_error.or_else(|| {
        (state.status_message != data.ui_text.game_flow.room_plan_ready_message)
            .then_some(state.status_message.as_str())
    }) {
        draw_body_text_in_box(
            msg,
            24.,
            footer - 42.,
            screen_width() - 48.,
            40.,
            16.,
            if last_error.is_some() {
                theme::DANGER
            } else {
                theme::GOLD
            },
        );
    }
    draw_standard_gameplay_footer(
        data,
        24.,
        footer,
        screen_width() - 48.,
        Some(UiAction::OpenGuildHallManagement),
    )
}
