//! Reusable higher-level UI pieces.
use crate::ui::{core::draw_body_text_in_box, theme};
use macroquad::prelude::{Color, Rect};

pub fn draw_badge(x: f32, y: f32, w: f32, h: f32, text: &str, color: Color) {
    let fill = Color::new(color.r, color.g, color.b, 0.16);
    let style = macroquad_toolkit::ui::ChamferedSurfaceStyle::new(fill, color)
        .with_corner(8.0)
        .with_lower_alpha(0.48);
    macroquad_toolkit::ui::draw_chamfered_surface(Rect::new(x, y + 1.0, w, h - 2.0), &style);
    draw_body_text_in_box(
        text,
        x + 8.0,
        y + 3.0,
        w - 16.0,
        h - 6.0,
        12.0,
        theme::TEXT_BODY,
    );
}
