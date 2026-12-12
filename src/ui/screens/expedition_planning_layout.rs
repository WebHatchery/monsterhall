//! Layout, risk labels, and display helpers for expedition planning.

use crate::{
    data::GameData,
    ui::{core::draw_body_text_in_box, theme},
};
use macroquad::prelude::*;
use macroquad_toolkit::input::{is_hovered_rect, was_clicked_rect};

pub(super) const PAPER: Color = color_u8!(29, 26, 38, 255);
pub(super) const TILE: Color = color_u8!(43, 39, 55, 255);
pub(super) const LIGHT: Color = color_u8!(255, 206, 116, 255);
pub(super) const ALERT: Color = color_u8!(255, 126, 135, 255);
pub(super) const GOOD: Color = color_u8!(126, 222, 174, 255);
pub(super) const INK: Color = theme::TEXT_STRONG;
pub(super) const SOFT: Color = theme::TEXT_BODY;

pub(super) fn panel(r: Rect, color: Color) {
    draw_rectangle(r.x, r.y, r.w, r.h, color);
}
pub(super) fn line(r: Rect, label: &str, size: f32, color: Color) {
    draw_body_text_in_box(label, r.x, r.y, r.w, r.h, size, color);
}
pub(super) fn choice(r: Rect, label: &str, selected: bool) -> bool {
    panel(
        r,
        if selected {
            theme::PRIMARY
        } else if is_hovered_rect(r) {
            theme::BORDER_0
        } else {
            TILE
        },
    );
    line(
        Rect::new(r.x + 12., r.y + (r.h - 24.) * 0.5, r.w - 24., 32.),
        label,
        16.,
        INK,
    );
    was_clicked_rect(r)
}
pub(super) fn button(r: Rect, label: &str, primary: bool) -> bool {
    panel(
        r,
        if is_hovered_rect(r) {
            theme::BORDER_1
        } else if primary {
            theme::PRIMARY
        } else {
            TILE
        },
    );
    crate::ui::core::draw_heading_in_box(label, r.x + 5., r.y, r.w - 10., r.h, 17.);
    was_clicked_rect(r)
}

pub(super) fn meter(r: Rect, pct: u32, color: Color) {
    panel(r, theme::BORDER_0);
    panel(
        Rect {
            w: r.w * pct.min(100) as f32 / 100.,
            ..r
        },
        color,
    );
}

pub(super) struct Layout {
    pub area: Rect,
    pub left: Rect,
    pub center: Rect,
    pub right: Rect,
    pub narrow: bool,
}
impl Layout {
    pub fn new() -> Self {
        let narrow = screen_width() < 1160.;
        let pad = if narrow { 8. } else { 24. };
        let top = if narrow { 118. } else { 74. };
        let area = Rect::new(
            pad,
            top,
            screen_width() - pad * 2.,
            screen_height() - top - 96.,
        );
        let w = area.w - 32.;
        let left = Rect {
            w: w * 0.25,
            ..area
        };
        let center = Rect {
            x: left.right() + 16.,
            w: w * 0.415,
            ..area
        };
        let right = Rect {
            x: center.right() + 16.,
            w: area.right() - center.right() - 16.,
            ..area
        };
        if narrow {
            Self {
                area,
                left: area,
                center: area,
                right: area,
                narrow,
            }
        } else {
            Self {
                area,
                left,
                center,
                right,
                narrow,
            }
        }
    }
    pub fn floors(&self) -> Rect {
        inset_list(self.left, 56., 0.)
    }
    pub fn slots(&self) -> Rect {
        inset_list(
            self.right,
            52.,
            if self.area.h > 700. { 350. } else { 270. },
        )
    }
    pub fn cards(&self) -> Rect {
        inset_list(self.area, 68., 0.)
    }
    pub fn cols(&self) -> usize {
        (self.cards().w / 290.).floor().max(1.) as usize
    }
    pub fn row(&self) -> f32 {
        ((self.cards().w - 16.) / self.cols() as f32 * 1.12 + 302.)
            .min(self.cards().h)
            .max(416.)
    }
}
fn inset_list(r: Rect, top: f32, bottom: f32) -> Rect {
    Rect::new(
        r.x + 12.,
        r.y + top,
        r.w - 24.,
        (r.h - top - bottom - 12.).max(64.),
    )
}
/// The score is how far past the injury threshold the most exposed companion
/// sits, so zero is not "safe enough" — it is the exact point where somebody
/// comes home hurt. Everything below it is margin.
pub(super) fn risk_label(text: &crate::data::UiTextData, score: Option<i32>) -> &str {
    let text = &text.expedition_planning;
    let Some(score) = score else {
        return &text.risk_no_party_label;
    };
    if score >= 0 {
        &text.risk_injuries_certain_label
    } else if score >= -15 {
        &text.risk_narrow_margin_label
    } else {
        &text.risk_low_label
    }
}

pub(super) fn risk_color(score: Option<i32>) -> Color {
    let Some(score) = score else {
        return theme::TEXT_MUTED;
    };
    if score >= 0 {
        ALERT
    } else if score >= -15 {
        LIGHT
    } else {
        GOOD
    }
}

/// How dangerous this floor reads before anybody is assigned to it.
///
/// The fallback used to be `difficulty >= 5`, from when the tower was three
/// floors deep. Authored difficulty now runs 20 to 104 against a validated
/// ceiling of 120, so that test was true for every floor in the game and the
/// header of the Expedition Desk — which opens with no party every single time —
/// was permanently red. Banded against the authored ceiling instead, so a
/// shallow floor reads shallow.
pub fn floor_difficulty_color(data: &GameData, difficulty: u32) -> Color {
    let ceiling = data.config.day_cycle.max_floor_difficulty.max(1);
    if difficulty * 3 >= ceiling * 2 {
        theme::DANGER
    } else if difficulty * 3 >= ceiling {
        theme::WARNING
    } else {
        theme::POSITIVE
    }
}

/// What the party's condition costs this run.
///
/// The bands were 95 and 75, which are numbers this screen invented. The engine
/// authors the two that matter: anything under 100 is already taking output off
/// the run, and `min_effectiveness_pct` is the floor it cannot fall past — the
/// same calm / strained / spent rule the roster badges and the profile tiles
/// use for the meters underneath it.
pub fn party_condition_color(data: &GameData, effectiveness_pct: u32) -> Color {
    let floor = data
        .config
        .day_cycle
        .condition_effects
        .min_effectiveness_pct;
    if effectiveness_pct >= 100 {
        theme::POSITIVE
    } else if effectiveness_pct > floor {
        theme::WARNING
    } else {
        theme::DANGER
    }
}
