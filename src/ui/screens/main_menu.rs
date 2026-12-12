//! Internal main menu module.

use macroquad::prelude::{screen_height, screen_width};

use crate::data::UiTextData;
use crate::state::MainMenuState;
use crate::ui::actions::UiAction;
use crate::ui::art::{draw_backdrop, BackdropKind};
use crate::ui::core::draw_heading_in_box;
use crate::ui::core::{draw_body_text_in_box, primary_button, secondary_button, utility_button};
use crate::ui::theme;

pub fn draw_main_menu(
    _game_title: &str,
    ui_text: &UiTextData,
    main_menu_state: &MainMenuState,
    last_error: Option<&str>,
) -> Option<UiAction> {
    draw_backdrop(BackdropKind::MainMenu);

    let main_menu_text = &ui_text.main_menu;
    let common_text = &ui_text.common;
    let margin = (screen_height() * 0.045).round();
    if utility_button(
        screen_width() - margin - 176.0,
        margin,
        176.0,
        50.0,
        &common_text.settings_button,
    ) {
        return Some(UiAction::OpenSharedSettings);
    }

    let button_width = (screen_width() * 0.3).clamp(400.0, 520.0);
    let button_height = (screen_height() / 15.0).clamp(48.0, 72.0);
    let button_gap = (button_height * 0.2).round();
    let button_x = (screen_width() - button_width) * 0.5;
    let quit_button_y = screen_height() - margin - button_height;
    let continue_button_y = quit_button_y - button_height - button_gap;
    let first_button_y = continue_button_y - button_height - button_gap;
    if primary_button(
        button_x,
        first_button_y,
        button_width,
        button_height,
        &main_menu_text.new_campaign_button,
    ) {
        return Some(UiAction::StartNewGame);
    }

    if main_menu_state.has_save_file {
        let continue_label = if main_menu_state.campaign_complete {
            &main_menu_text.campaign_complete_continue_button
        } else {
            &main_menu_text.continue_campaign_button
        };
        if secondary_button(
            button_x,
            continue_button_y,
            button_width,
            button_height,
            continue_label,
        ) {
            return Some(UiAction::ContinueGame);
        }
    } else {
        draw_heading_in_box(
            &main_menu_text.no_save_message,
            button_x,
            continue_button_y,
            button_width,
            button_height,
            17.0,
        );
    }
    if utility_button(
        button_x,
        quit_button_y,
        button_width,
        button_height,
        &common_text.quit_game_button,
    ) {
        return Some(UiAction::QuitGame);
    }
    if let Some(error_message) = last_error {
        draw_body_text_in_box(
            error_message,
            button_x,
            first_button_y - 36.0,
            button_width,
            24.0,
            16.0,
            theme::DANGER,
        );
    }

    None
}
