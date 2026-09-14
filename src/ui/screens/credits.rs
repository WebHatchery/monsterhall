//! Internal credits module.

use macroquad::prelude::{screen_height, screen_width};

use crate::data::GameData;
use crate::ui::actions::UiAction;
use crate::ui::art::{draw_backdrop, BackdropKind};
use crate::ui::chrome::{draw_screen_header, draw_tier_panel, PanelTier};
use crate::ui::core::{draw_wrapped_lines_in_box, primary_button};
use crate::ui::layout;
use crate::ui::theme;

pub fn draw_credits(data: &GameData) -> Option<UiAction> {
    draw_backdrop(BackdropKind::Results);
    let ui = &data.ui_text.credits;
    draw_screen_header(&ui.title, &ui.subtitle);

    let panel_w = 900.0_f32.min(screen_width() - 96.0);
    let panel_h = 440.0_f32.min(screen_height() - 260.0);
    let panel_x = (screen_width() - panel_w) * 0.5;
    let panel_y = 150.0;
    draw_tier_panel(
        panel_x,
        panel_y,
        panel_w,
        panel_h,
        Some(&ui.title),
        PanelTier::Support,
        false,
    );
    draw_wrapped_lines_in_box(
        &ui.lines,
        panel_x + layout::PANEL_PADDING * 2.0,
        panel_y + 72.0,
        panel_w - layout::PANEL_PADDING * 4.0,
        panel_h - 110.0,
        20.0,
        theme::TEXT_BODY,
    );
    if primary_button(
        panel_x + panel_w * 0.5 - 180.0,
        panel_y + panel_h + 30.0,
        360.0,
        62.0,
        &ui.return_button,
    ) {
        return Some(UiAction::ReturnToEnding);
    }
    None
}
