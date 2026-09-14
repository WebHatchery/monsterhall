//! Layout, risk labels, and display helpers for expedition planning.

use macroquad::prelude::{screen_height, screen_width, Color};

use crate::data::GameData;
use crate::ui::layout;
use crate::ui::theme;
use crate::ui::view_models::fill_template;

pub(super) const FLOORS_FIRST_ROW_Y: f32 = 134.0;

pub(super) fn compact_text(text: &str, max_len: usize) -> String {
    let compact = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if compact.chars().count() <= max_len {
        compact
    } else {
        let trimmed = compact
            .chars()
            .take(max_len.saturating_sub(1))
            .collect::<String>();
        format!("{trimmed}...")
    }
}

pub(super) fn expedition_prep_cost_label(
    data: &GameData,
    floor: &crate::data::TowerFloorData,
    mission: &crate::data::MissionData,
) -> String {
    let cost = crate::engine::expedition_prep_cost(floor, mission);
    let mut parts = Vec::new();
    if cost.gold > 0 {
        parts.push(format!("{} {}", cost.gold, data.ui_text.common.gold_unit));
    }
    if cost.tower_materials > 0 {
        parts.push(format!(
            "{} {}",
            cost.tower_materials, data.ui_text.common.materials_unit
        ));
    }
    if cost.arcane_residue > 0 {
        parts.push(format!(
            "{} {}",
            cost.arcane_residue, data.ui_text.common.residue_unit
        ));
    }
    if cost.relics > 0 {
        parts.push(format!(
            "{} {}",
            cost.relics, data.ui_text.common.relics_unit
        ));
    }
    if parts.is_empty() {
        data.ui_text
            .expedition_planning
            .prep_cost_none_message
            .clone()
    } else {
        fill_template(
            &data.ui_text.expedition_planning.prep_cost_template,
            &[("{value}", parts.join(" / "))],
        )
    }
}

pub(super) struct ExpeditionLayout {
    pub(super) left_margin: f32,
    pub(super) content_width: f32,
    pub(super) floors_w: f32,
    pub(super) detail_x: f32,
    pub(super) detail_w: f32,
    pub(super) detail_h: f32,
    pub(super) team_y: f32,
    pub(super) team_h: f32,
    pub(super) footer_y: f32,
}

impl ExpeditionLayout {
    pub(super) fn new() -> Self {
        let left_margin = layout::OUTER_MARGIN;
        let content_width = screen_width() - left_margin * 2.0;
        let floors_w = 278.0;
        let detail_x = left_margin + floors_w + layout::SECTION_GAP;
        let detail_w = content_width - floors_w - layout::SECTION_GAP;
        // Deep floors can carry a route line and four countermeasures. The
        // details panel gives that context two lines without pushing it through
        // the mission controls; the four-row roster still fits below.
        let detail_h = 342.0;
        let team_y = 454.0;
        let footer_y = screen_height() - layout::FOOTER_BOTTOM_MARGIN - layout::FOOTER_H;
        let team_h = (footer_y - team_y - layout::SECTION_GAP).max(240.0);

        Self {
            left_margin,
            content_width,
            floors_w,
            detail_x,
            detail_w,
            detail_h,
            team_y,
            team_h,
            footer_y,
        }
    }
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
        theme::DANGER
    } else if score >= -15 {
        theme::WARNING
    } else {
        theme::POSITIVE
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

