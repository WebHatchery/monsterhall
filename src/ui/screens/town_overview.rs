//! Internal town overview module.

use crate::data::GameData;
use crate::state::{GameState, TownOverviewState};
use crate::ui::actions::UiAction;
use crate::ui::art::draw_town_overview_backdrop;
use crate::ui::screens::town_overview_roster::draw_monster_roster;

use super::town_overview_sections as sections;
use crate::ui::{
    chrome::draw_top_utility_bar, core::draw_heading, feedback::draw_inline_error, layout,
};
use macroquad::prelude::*;
pub fn draw_town_overview(
    data: &GameData,
    town: &TownOverviewState,
    game: &GameState,
    last_error: Option<&str>,
) -> Option<UiAction> {
    draw_town_overview_backdrop();
    let bottom = screen_height() - layout::FOOTER_BOTTOM_MARGIN - layout::FOOTER_H;
    draw_heading(
        &format!(
            "{}  {}",
            data.ui_text.opening.status_day_label, game.current_day
        ),
        24.,
        52.,
        32.,
    );
    let flow = &data.ui_text.game_flow;
    if let Some(msg) = last_error {
        draw_inline_error(24., bottom - 42., screen_width() - 48., msg);
    } else if town.status_message != flow.back_in_town_message {
        crate::ui::core::draw_body_text_in_box(
            &town.status_message,
            24.,
            bottom - 44.,
            screen_width() - 48.,
            40.,
            15.,
            crate::ui::theme::GOLD,
        );
    }
    draw_top_utility_bar(&data.ui_text.common.menu_button, UiAction::OpenMenu)
        .or_else(|| sections::draw_summary_strip(data, game))
        .or_else(|| sections::priority(data, game, town))
        .or_else(|| draw_monster_roster(data, game, bottom - 270., town.roster_page))
        .or_else(|| {
            crate::ui::chrome::navigation(
                data,
                Rect::new(24., bottom, screen_width() - 48., layout::FOOTER_H),
                Some(UiAction::ReturnToTownOverview),
                Some(game.campaign_failure.is_some()),
            )
        })
}
