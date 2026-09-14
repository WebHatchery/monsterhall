//! Internal campaign ending module.

use macroquad::prelude::{screen_height, screen_width};

use crate::data::GameData;
use crate::state::GameState;
use crate::ui::actions::UiAction;
use crate::ui::art::{draw_backdrop, BackdropKind};
use crate::ui::chrome::{draw_screen_header, draw_tier_panel, PanelTier};
use crate::ui::core::{draw_body_text_in_box, primary_button, secondary_button, utility_button};
use crate::ui::theme;
use crate::ui::view_models::fill_template;

pub fn draw_campaign_ending(data: &GameData, game_state: &GameState) -> Option<UiAction> {
    draw_backdrop(BackdropKind::Results);
    let ui = &data.ui_text.campaign_ending;
    draw_screen_header(&ui.title, "Monsterhall's campaign is complete.");

    let panel_w = 920.0_f32.min(screen_width() - 96.0);
    let panel_h = 420.0_f32.min(screen_height() - 260.0);
    let panel_x = (screen_width() - panel_w) * 0.5;
    let panel_y = 150.0;
    draw_tier_panel(
        panel_x,
        panel_y,
        panel_w,
        panel_h,
        Some(&ui.title),
        PanelTier::Primary,
        true,
    );
    draw_body_text_in_box(
        &ui.scene_copy,
        panel_x + 56.0,
        panel_y + 76.0,
        panel_w - 112.0,
        150.0,
        25.0,
        theme::TEXT_STRONG,
    );
    let completion_day = game_state
        .campaign_completion
        .as_ref()
        .map(|completion| completion.day)
        .unwrap_or(game_state.current_day);
    draw_body_text_in_box(
        &fill_template(
            &ui.completion_day_template,
            &[("{day}", completion_day.to_string())],
        ),
        panel_x + 56.0,
        panel_y + 240.0,
        panel_w - 112.0,
        34.0,
        19.0,
        theme::POSITIVE,
    );
    draw_body_text_in_box(
        &ui.reward_message,
        panel_x + 56.0,
        panel_y + 286.0,
        panel_w - 112.0,
        50.0,
        17.0,
        theme::TEXT_BODY,
    );

    let button_y = panel_y + panel_h + 30.0;
    let button_gap = 18.0;
    let button_w = (panel_w - button_gap * 2.0) / 3.0;
    if primary_button(panel_x, button_y, button_w, 62.0, &ui.continue_button) {
        return Some(UiAction::ContinueTheHall);
    }
    if secondary_button(
        panel_x + button_w + button_gap,
        button_y,
        button_w,
        62.0,
        &ui.main_menu_button,
    ) {
        return Some(UiAction::ReturnToMainMenu);
    }
    if utility_button(
        panel_x + (button_w + button_gap) * 2.0,
        button_y,
        button_w,
        62.0,
        &ui.credits_button,
    ) {
        return Some(UiAction::OpenCredits);
    }
    None
}
