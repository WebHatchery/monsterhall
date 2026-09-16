//! Organic panel surfaces and action controls for the town overview.

use macroquad::prelude::*;
use macroquad_toolkit::input::was_clicked;

use crate::ui::art::{draw_ui_icon, icon_for_metric_label};
use crate::ui::core::{draw_body_text, draw_body_text_in_box};
use crate::ui::theme;

pub fn draw_organic_stage_panel(x: f32, y: f32, w: f32, h: f32, title: &str, accent: Color) {
    let fill = Color::new(theme::PANEL_0.r, theme::PANEL_0.g, theme::PANEL_0.b, 0.56);
    let shadow = Color::new(0.02, 0.01, 0.025, 0.46);
    let border = Color::new(accent.r, accent.g, accent.b, 0.64);

    draw_rectangle(x + 10.0, y + 12.0, w - 12.0, h - 12.0, shadow);
    draw_rectangle(x + 8.0, y + 18.0, w - 16.0, h - 36.0, fill);
    draw_triangle(
        vec2(x + 8.0, y + 18.0),
        vec2(x + 54.0, y + 8.0),
        vec2(x + 26.0, y + 46.0),
        fill,
    );
    draw_triangle(
        vec2(x + w - 8.0, y + 18.0),
        vec2(x + w - 58.0, y + 9.0),
        vec2(x + w - 24.0, y + 46.0),
        fill,
    );
    draw_triangle(
        vec2(x + 8.0, y + h - 18.0),
        vec2(x + 64.0, y + h - 4.0),
        vec2(x + 28.0, y + h - 52.0),
        fill,
    );
    draw_triangle(
        vec2(x + w - 8.0, y + h - 18.0),
        vec2(x + w - 70.0, y + h - 4.0),
        vec2(x + w - 28.0, y + h - 54.0),
        fill,
    );
    draw_line(x + 18.0, y + 5.0, x + w - 42.0, y + 2.0, 1.0, border);
    draw_line(
        x + w - 8.0,
        y + 22.0,
        x + w - 12.0,
        y + h - 28.0,
        1.0,
        border,
    );
    draw_line(
        x + 12.0,
        y + h - 4.0,
        x + w - 52.0,
        y + h - 2.0,
        1.0,
        border,
    );
    draw_line(x + 3.0, y + 34.0, x + 8.0, y + h - 32.0, 1.0, border);

    draw_banner_label(x + 16.0, y + 10.0, w - 32.0, title, accent);
}

pub(super) fn draw_banner_label(x: f32, y: f32, max_w: f32, label: &str, accent: Color) {
    let banner_w = (label.len() as f32 * 8.4 + 54.0).clamp(64.0, max_w.max(64.0));
    let fill = Color::new(theme::PANEL_2.r, theme::PANEL_2.g, theme::PANEL_2.b, 0.76);

    draw_rectangle(x + 11.0, y + 1.0, banner_w - 22.0, 24.0, fill);
    draw_triangle(
        vec2(x, y + 1.0),
        vec2(x + 16.0, y + 1.0),
        vec2(x + 12.0, y + 25.0),
        fill,
    );
    draw_triangle(
        vec2(x + banner_w, y + 2.0),
        vec2(x + banner_w - 18.0, y + 1.0),
        vec2(x + banner_w - 13.0, y + 25.0),
        fill,
    );
    draw_line(
        x + 14.0,
        y + 25.0,
        x + banner_w - 14.0,
        y + 23.0,
        2.0,
        Color::new(accent.r, accent.g, accent.b, 0.78),
    );
    draw_body_text(label, x + 26.0, y + 17.0, 13.0, theme::TEXT_MUTED);
}

pub fn draw_organic_status(x: f32, y: f32, w: f32, h: f32, text: &str, accent: Color) {
    let fill = Color::new(theme::PANEL_1.r, theme::PANEL_1.g, theme::PANEL_1.b, 0.72);
    draw_rectangle(x + 6.0, y, w - 12.0, h, fill);
    draw_triangle(
        vec2(x, y + 3.0),
        vec2(x + 12.0, y),
        vec2(x + 8.0, y + h),
        fill,
    );
    draw_triangle(
        vec2(x + w, y + 2.0),
        vec2(x + w - 14.0, y),
        vec2(x + w - 8.0, y + h),
        fill,
    );
    draw_line(
        x + 10.0,
        y + 2.0,
        x + w - 16.0,
        y + 1.0,
        1.0,
        Color::new(accent.r, accent.g, accent.b, 0.72),
    );
    draw_line(
        x + 12.0,
        y + h - 2.0,
        x + w - 18.0,
        y + h - 1.0,
        1.0,
        Color::new(accent.r, accent.g, accent.b, 0.42),
    );
    draw_body_text_in_box(
        text,
        x + 14.0,
        y + 5.0,
        w - 28.0,
        h - 8.0,
        13.0,
        theme::TEXT_BODY,
    );
}

pub(super) fn draw_resource_cell(
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    label: &str,
    value: &str,
    accent: Color,
) {
    let fill = Color::new(theme::PANEL_1.r, theme::PANEL_1.g, theme::PANEL_1.b, 0.66);
    draw_rectangle(x + 8.0, y + 1.0, w - 16.0, h - 2.0, fill);
    draw_rectangle(x + 3.0, y + 7.0, w - 6.0, h - 14.0, fill);
    draw_line(
        x + 10.0,
        y + 2.0,
        x + w - 16.0,
        y + 1.0,
        1.0,
        Color::new(accent.r, accent.g, accent.b, 0.7),
    );
    draw_line(
        x + 8.0,
        y + h - 3.0,
        x + w - 24.0,
        y + h - 1.0,
        1.0,
        Color::new(accent.r, accent.g, accent.b, 0.28),
    );

    if let Some(icon) = icon_for_metric_label(label) {
        draw_ui_icon(
            icon,
            x + 12.0,
            y + (h - 30.0) * 0.5,
            30.0,
            Color::new(1.0, 1.0, 1.0, 0.78),
        );
    }
    draw_body_text(
        label,
        x + 50.0,
        y + 18.0,
        11.0,
        Color::new(accent.r, accent.g, accent.b, 0.86),
    );
    draw_body_text(value, x + 50.0, y + 40.0, 20.0, theme::TEXT_STRONG);
}

pub(super) fn draw_organic_button(
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    label: &str,
    accent: Color,
    primary: bool,
) -> bool {
    let (mouse_x, mouse_y) = mouse_position();
    let hovered = mouse_x >= x && mouse_x <= x + w && mouse_y >= y && mouse_y <= y + h;
    let pressed = hovered && is_mouse_button_down(MouseButton::Left);
    let clicked = was_clicked(x, y, w, h);
    let base = if primary {
        theme::PRIMARY
    } else {
        theme::PANEL_1
    };
    let alpha = if pressed {
        0.98
    } else if hovered {
        0.92
    } else {
        0.76
    };
    let fill = Color::new(base.r, base.g, base.b, alpha);
    let border_alpha = if hovered || primary { 0.9 } else { 0.58 };

    draw_rectangle(x + 6.0, y + 2.0, w - 12.0, h - 4.0, fill);
    draw_triangle(
        vec2(x, y + h * 0.5),
        vec2(x + 12.0, y + 2.0),
        vec2(x + 12.0, y + h - 2.0),
        fill,
    );
    draw_triangle(
        vec2(x + w, y + h * 0.5),
        vec2(x + w - 12.0, y + 2.0),
        vec2(x + w - 12.0, y + h - 2.0),
        fill,
    );
    draw_line(
        x + 10.0,
        y + 2.0,
        x + w - 14.0,
        y + 1.0,
        1.0,
        Color::new(accent.r, accent.g, accent.b, border_alpha),
    );
    draw_line(
        x + 10.0,
        y + h - 2.0,
        x + w - 16.0,
        y + h - 1.0,
        1.0,
        Color::new(accent.r, accent.g, accent.b, border_alpha * 0.6),
    );
    draw_body_text_in_box(
        label,
        x + 10.0,
        y + 6.0,
        w - 20.0,
        h - 10.0,
        13.0,
        theme::TEXT_STRONG,
    );

    clicked
}
