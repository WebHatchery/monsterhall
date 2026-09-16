//! Compact menu, opening, and settings screens used by the mobile renderer.

use crate::data::GameData;
use crate::state::{AppSettings, OpeningChapterState, OpeningChapterStep};
use crate::ui::actions::UiAction;
use crate::ui::core::{draw_body_text, draw_body_text_in_box, primary_button, secondary_button};
use crate::ui::theme;

use super::{
    button, content_width, draw_header, draw_settings_button, draw_status, paired_button,
    BUTTON_GAP, BUTTON_H, MARGIN,
};

pub(super) fn draw_mobile_settings(
    data: &GameData,
    settings: &AppSettings,
    can_quit: bool,
    can_return_to_main_menu: bool,
    status: Option<&str>,
) -> Option<UiAction> {
    let ui = &data.ui_text.settings;
    draw_header(
        &ui.panel_title,
        &data.ui_text.game_flow.mobile_settings_subtitle,
    );
    let mut y = 130.0;
    let (fullscreen, windowed) = paired_button(y, &ui.fullscreen_button, &ui.windowed_button);
    if fullscreen {
        return Some(UiAction::ToggleFullscreen(true));
    }
    if windowed {
        return Some(UiAction::ToggleFullscreen(false));
    }
    y += BUTTON_H + BUTTON_GAP;
    draw_body_text(
        &ui.resolution_heading,
        MARGIN,
        y + 20.0,
        18.0,
        theme::TEXT_STRONG,
    );
    y += 30.0;
    for (index, resolution) in data.config.display.available_resolutions.iter().enumerate() {
        let row = index / 2;
        let col = index % 2;
        let width = (content_width() - BUTTON_GAP) * 0.5;
        let x = MARGIN + col as f32 * (width + BUTTON_GAP);
        let button_y = y + row as f32 * (BUTTON_H + BUTTON_GAP);
        let clicked = if settings.resolution_id == resolution.id {
            primary_button(x, button_y, width, BUTTON_H, &resolution.label)
        } else {
            secondary_button(x, button_y, width, BUTTON_H, &resolution.label)
        };
        if clicked {
            return Some(UiAction::SetResolution(resolution.id.clone()));
        }
    }
    y += ((data.config.display.available_resolutions.len() + 1) / 2) as f32
        * (BUTTON_H + BUTTON_GAP)
        + BUTTON_GAP;
    if button(y, &data.ui_text.common.save_campaign_button, true) {
        return Some(UiAction::SaveGame);
    }
    y += BUTTON_H + BUTTON_GAP;
    if can_return_to_main_menu && button(y, &data.ui_text.common.main_menu_button, false) {
        return Some(UiAction::ReturnToMainMenu);
    }
    y += BUTTON_H + BUTTON_GAP;
    if can_quit && button(y, &data.ui_text.common.quit_game_button, false) {
        return Some(UiAction::QuitGame);
    }
    y += BUTTON_H + BUTTON_GAP;
    if button(y, &data.ui_text.common.close_button, false) {
        return Some(UiAction::CloseSettings);
    }
    draw_status(status, y + BUTTON_H + BUTTON_GAP);
    None
}

pub(super) fn draw_mobile_main_menu(
    data: &GameData,
    state: &crate::state::MainMenuState,
    last_error: Option<&str>,
) -> Option<UiAction> {
    let ui = &data.ui_text.main_menu;
    draw_header(
        &ui.panel_title,
        &data.ui_text.game_flow.mobile_menu_subtitle,
    );
    if draw_settings_button(data) {
        return Some(UiAction::OpenSettings);
    }
    let mut y = 142.0;
    if button(y, &ui.new_campaign_button, true) {
        return Some(UiAction::StartNewGame);
    }
    y += BUTTON_H + BUTTON_GAP;
    if state.has_save_file {
        let label = if state.campaign_complete {
            &ui.campaign_complete_continue_button
        } else {
            &ui.continue_campaign_button
        };
        if button(y, label, false) {
            return Some(UiAction::ContinueGame);
        }
    } else {
        draw_body_text_in_box(
            &ui.no_save_message,
            MARGIN,
            y,
            content_width(),
            40.0,
            15.0,
            theme::TEXT_MUTED,
        );
    }
    y += BUTTON_H + BUTTON_GAP;
    if button(y, &data.ui_text.common.quit_game_button, false) {
        return Some(UiAction::QuitGame);
    }
    draw_status(last_error, y + BUTTON_H + BUTTON_GAP);
    None
}

pub(super) fn draw_mobile_opening(
    data: &GameData,
    state: &OpeningChapterState,
    last_error: Option<&str>,
) -> Option<UiAction> {
    let step_id = match state.step {
        OpeningChapterStep::Camp => "camp",
        OpeningChapterStep::Discovery => "discovery",
        OpeningChapterStep::Incubation => "incubation",
        OpeningChapterStep::Hatch => "hatch",
        OpeningChapterStep::BuildRoom => "build_room",
        OpeningChapterStep::FirstClient => "first_client",
        OpeningChapterStep::Complete => "first_client",
    };
    let Some(step) = data
        .story_events
        .opening_steps
        .iter()
        .find(|step| step.id == step_id)
    else {
        return None;
    };
    draw_header(&step.title, &data.ui_text.town_overview.subtitle);
    draw_body_text_in_box(
        &step.body_lines.join("\n"),
        MARGIN,
        128.0,
        content_width(),
        250.0,
        17.0,
        theme::TEXT_BODY,
    );
    let y = 410.0;
    if button(y, &step.primary_action_label, true) {
        return Some(match state.step {
            OpeningChapterStep::BuildRoom => UiAction::BuildOpeningRoom,
            OpeningChapterStep::FirstClient => UiAction::ResolveOpeningClient,
            _ => UiAction::ContinueOpening,
        });
    }
    draw_status(last_error, y + BUTTON_H + BUTTON_GAP);
    None
}
