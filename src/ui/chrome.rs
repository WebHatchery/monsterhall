//! Shared screen chrome such as headers, utility bars, and footers.

use macroquad::prelude::*;
use macroquad_toolkit::input::was_clicked;

use crate::data::GameData;
use crate::ui::actions::UiAction;
use crate::ui::art::{draw_ui_icon, UiIcon};
use crate::ui::core::{draw_body_text, draw_body_text_in_box, draw_heading, utility_button};
use crate::ui::layout;
use crate::ui::theme;

#[derive(Clone, Copy)]
pub enum PanelTier {
    Primary,
    Support,
    Utility,
}

fn tier_color(tier: PanelTier) -> Color {
    match tier {
        PanelTier::Primary => theme::PANEL_PRIMARY,
        PanelTier::Support => theme::PANEL_SUPPORT,
        PanelTier::Utility => theme::PANEL_UTILITY,
    }
}

fn draw_ragged_panel_surface(
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    fill: Color,
    accent: Color,
    emphasis: bool,
) {
    let shadow = Color::new(0.02, 0.01, 0.025, 0.50);
    let style = macroquad_toolkit::ui::RaggedSurfaceStyle::new(fill, accent)
        .with_shadow(shadow)
        .with_emphasis(emphasis);
    macroquad_toolkit::ui::draw_ragged_surface(Rect::new(x, y, w, h), &style);
}

fn draw_ribbon_label(x: f32, y: f32, max_w: f32, title: &str, accent: Color) {
    let banner_w = (title.len() as f32 * 8.6 + 56.0).clamp(64.0, max_w.max(64.0));
    let fill = Color::new(theme::PANEL_2.r, theme::PANEL_2.g, theme::PANEL_2.b, 0.82);

    draw_rectangle(x + 14.0, y, banner_w - 30.0, 28.0, fill);
    draw_triangle(
        vec2(x, y + 1.0),
        vec2(x + 18.0, y),
        vec2(x + 14.0, y + 29.0),
        fill,
    );
    draw_triangle(
        vec2(x + banner_w, y + 2.0),
        vec2(x + banner_w - 22.0, y),
        vec2(x + banner_w - 15.0, y + 29.0),
        fill,
    );
    draw_line(
        x + 18.0,
        y + 27.0,
        x + banner_w - 18.0,
        y + 25.0,
        2.0,
        Color::new(accent.r, accent.g, accent.b, 0.80),
    );
    draw_body_text(title, x + 28.0, y + 19.0, 14.0, theme::TEXT_MUTED);
}

fn draw_title_mark(x: f32, y: f32, h: f32, accent: Color) {
    let tower_w = h * 0.42;
    let base_y = y + h;
    let fill = Color::new(accent.r, accent.g, accent.b, 0.26);
    let line = Color::new(accent.r, accent.g, accent.b, 0.72);

    draw_rectangle(
        x + tower_w * 0.32,
        y + h * 0.18,
        tower_w * 0.36,
        h * 0.72,
        fill,
    );
    draw_rectangle(
        x + tower_w * 0.18,
        y + h * 0.42,
        tower_w * 0.64,
        h * 0.20,
        fill,
    );
    draw_triangle(
        vec2(x + tower_w * 0.5, y),
        vec2(x + tower_w * 0.18, y + h * 0.22),
        vec2(x + tower_w * 0.82, y + h * 0.22),
        fill,
    );
    draw_line(x + tower_w * 0.5, y, x + tower_w * 0.5, y - 8.0, 1.0, line);
    draw_line(
        x + tower_w * 0.20,
        base_y - 2.0,
        x + tower_w * 0.86,
        base_y - 2.0,
        1.0,
        line,
    );
    draw_line(
        x + tower_w * 0.18,
        y + h * 0.22,
        x + tower_w * 0.82,
        y + h * 0.22,
        1.0,
        line,
    );
    draw_line(
        x + tower_w * 0.32,
        y + h * 0.18,
        x + tower_w * 0.32,
        base_y - 3.0,
        1.0,
        line,
    );
    draw_line(
        x + tower_w * 0.68,
        y + h * 0.18,
        x + tower_w * 0.68,
        base_y - 3.0,
        1.0,
        line,
    );
}

pub fn draw_screen_title(title: &str, subtitle: Option<&str>) {
    let x = layout::OUTER_MARGIN;
    let y = layout::OUTER_MARGIN - 2.0;
    draw_title_mark(x + 2.0, y + 3.0, 54.0, theme::PRIMARY);
    draw_heading(title, x + 54.0, y + 20.0, 40.0);
    draw_line(
        x + 54.0,
        y + 28.0,
        x + 54.0 + 330.0,
        y + 28.0,
        1.0,
        Color::new(theme::PRIMARY.r, theme::PRIMARY.g, theme::PRIMARY.b, 0.46),
    );
    if let Some(subtitle) = subtitle {
        draw_body_text(subtitle, x + 54.0, y + 52.0, 18.0, theme::TEXT_BODY);
    }
}

pub fn draw_tier_panel(
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    title: Option<&str>,
    tier: PanelTier,
    emphasis: bool,
) {
    let fill = match tier {
        PanelTier::Primary => {
            Color::new(theme::PANEL_0.r, theme::PANEL_0.g, theme::PANEL_0.b, 0.84)
        }
        PanelTier::Support => {
            Color::new(theme::PANEL_1.r, theme::PANEL_1.g, theme::PANEL_1.b, 0.76)
        }
        PanelTier::Utility => Color::new(theme::BG_1.r, theme::BG_1.g, theme::BG_1.b, 0.78),
    };
    draw_rectangle(x, y, w, h, fill);
    if let Some(title) = title {
        draw_body_text_in_box(
            title,
            x + 16.,
            y + 9.,
            w - 32.,
            34.,
            17.,
            if emphasis {
                theme::GOLD
            } else {
                theme::TEXT_BODY
            },
        );
    }
}

pub fn draw_top_utility_bar(label: &str, action: UiAction) -> Option<UiAction> {
    let bar_y = 14.0;
    if utility_button(
        screen_width() - layout::OUTER_MARGIN - 116.0,
        bar_y + 2.0,
        116.0,
        layout::UTILITY_BUTTON_H,
        label,
    ) {
        return Some(action);
    }
    draw_ui_icon(
        UiIcon::NavSettings,
        screen_width() - layout::OUTER_MARGIN - 108.0,
        bar_y + 3.0,
        20.0,
        Color::new(1.0, 1.0, 1.0, 0.76),
    );
    None
}

pub fn draw_screen_header(title: &str, _subtitle: &str) {
    draw_screen_title(title, None);
}

pub fn draw_modal_panel(x: f32, y: f32, w: f32, h: f32, title: &str, subtitle: Option<&str>) {
    let color = tier_color(PanelTier::Primary);
    draw_ragged_panel_surface(
        x,
        y,
        w,
        h,
        Color {
            a: 0.84,
            ..theme::PANEL_0
        },
        color,
        true,
    );
    draw_ribbon_label(x + 16., y + 9., w - 32., title, color);
    draw_line(
        x + 30.,
        y + 46.,
        x + w - 34.,
        y + 44.,
        1.,
        Color { a: 0.34, ..color },
    );
    if let Some(subtitle) = subtitle {
        draw_body_text_in_box(
            subtitle,
            x + layout::PANEL_PADDING,
            y + 44.0,
            w - layout::PANEL_PADDING * 2.0,
            28.0,
            16.0,
            theme::TEXT_MUTED,
        );
    }
}

/// Route through the hall. Only offer adjacent desks that help this decision.
pub fn draw_standard_gameplay_footer(
    data: &GameData,
    x: f32,
    y: f32,
    w: f32,
    current: Option<UiAction>,
) -> Option<UiAction> {
    let c = &data.ui_text.common;
    let mut routes = vec![(&c.return_to_town_button, UiAction::ReturnToTownOverview)];
    match current {
        Some(UiAction::OpenTownManagement) => {
            routes.push((&c.guild_jobs_button, UiAction::OpenGuildHallManagement))
        }
        Some(UiAction::OpenGuildHallManagement) => {
            routes.push((&c.guest_desk_button, UiAction::OpenContractDesk))
        }
        Some(UiAction::OpenJournal) => {}
        Some(UiAction::OpenExpeditionPlanning) => {
            routes.push((&c.town_planner_button, UiAction::OpenTownManagement))
        }
        _ => routes.push((&c.guild_jobs_button, UiAction::OpenGuildHallManagement)),
    }
    let step = (w / routes.len() as f32).min(278.);
    for (i, (label, action)) in routes.into_iter().enumerate() {
        let left = x + step * i as f32;
        draw_rectangle(
            left,
            y,
            step - layout::SPACE_8,
            layout::FOOTER_H,
            Color {
                a: 0.88,
                ..theme::PANEL_0
            },
        );
        draw_body_text_in_box(
            label,
            left + 18.,
            y + 16.,
            step - 36.,
            52.,
            18.,
            theme::GOLD,
        );
        if was_clicked(left, y, step - layout::SPACE_8, layout::FOOTER_H) {
            return Some(action);
        }
    }
    None
}

pub fn draw_inline_status(x: f32, y: f32, w: f32, text: &str, color: Color) {
    let h = 28.0;
    let fill = Color::new(theme::PANEL_2.r, theme::PANEL_2.g, theme::PANEL_2.b, 0.74);
    let surface = macroquad_toolkit::ui::ChamferedSurfaceStyle::new(
        fill,
        Color::new(color.r, color.g, color.b, 0.72),
    )
    .with_corner(10.0)
    .with_lower_alpha(0.58);
    macroquad_toolkit::ui::draw_chamfered_surface(Rect::new(x, y + 1.0, w, h - 2.0), &surface);
    draw_body_text_in_box(
        text,
        x + 14.0,
        y + 4.0,
        w - 28.0,
        h - 8.0,
        13.0,
        theme::TEXT_BODY,
    );
}
