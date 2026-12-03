//! Internal town overview sections module.

use macroquad::prelude::*;

use crate::data::GameData;
use crate::engine::preview_upkeep;
use crate::state::{GameState, TownOverviewState};
use crate::ui::actions::UiAction;
use crate::ui::art::draw_ui_icon;
use crate::ui::chrome::{draw_screen_title, draw_top_utility_bar};
use crate::ui::core::{draw_body_text, draw_body_text_in_box};
use crate::ui::feedback::draw_inline_error;
use crate::ui::layout;
use crate::ui::theme;
use crate::ui::view_models::{action_from_action_hint, daily_priority_summary, fill_template};

use super::town_overview_footer::{draw_town_overview_footer, icon_for_footer_action};
use super::town_overview_panels::{draw_banner_label, draw_organic_button, draw_resource_cell};
pub use super::town_overview_panels::{draw_organic_stage_panel, draw_organic_status};

pub struct TownOverviewLayout {
    pub left_margin: f32,
    pub content_width: f32,
    pub priority_y: f32,
    pub priority_width: f32,
    pub summary_x: f32,
    pub summary_width: f32,
    pub roster_y: f32,
    pub roster_h: f32,
    pub footer_y: f32,
    pub compact_height: bool,
}

impl TownOverviewLayout {
    pub fn new(_game_state: &GameState) -> Self {
        let left_margin = layout::OUTER_MARGIN;
        let content_width = screen_width() - left_margin * 2.0;
        let compact_height = screen_height() < 560.0;
        let priority_y = if compact_height { 86.0 } else { 92.0 };
        let priority_width = 446.0;
        let summary_x = left_margin + priority_width + layout::SECTION_GAP;
        let summary_width = content_width - priority_width - layout::SECTION_GAP;
        let roster_y = priority_y + 212.0;
        let footer_y = screen_height() - layout::FOOTER_BOTTOM_MARGIN - layout::FOOTER_H;
        let roster_h = if compact_height {
            0.0
        } else {
            (footer_y - roster_y - layout::SECTION_GAP).max(214.0)
        };

        Self {
            left_margin,
            content_width,
            priority_y,
            priority_width,
            summary_x,
            summary_width,
            roster_y,
            roster_h,
            footer_y,
            compact_height,
        }
    }
}

pub fn draw_organic_panel(
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    title: Option<&str>,
    accent: Color,
    emphasis: bool,
) {
    let fill = Color::new(theme::PANEL_0.r, theme::PANEL_0.g, theme::PANEL_0.b, 0.82);
    let shadow = Color::new(0.02, 0.01, 0.025, 0.52);
    let border = Color::new(
        accent.r,
        accent.g,
        accent.b,
        if emphasis { 0.88 } else { 0.62 },
    );
    let inner = Color::new(theme::PANEL_2.r, theme::PANEL_2.g, theme::PANEL_2.b, 0.34);

    draw_rectangle(x + 8.0, y + 10.0, w - 8.0, h - 8.0, shadow);
    draw_rectangle(x + 10.0, y + 3.0, w - 20.0, h - 6.0, fill);
    draw_rectangle(x + 4.0, y + 14.0, w - 8.0, h - 28.0, fill);
    draw_triangle(
        vec2(x + 10.0, y + 3.0),
        vec2(x + 42.0, y),
        vec2(x + 18.0, y + 24.0),
        fill,
    );
    draw_triangle(
        vec2(x + w - 12.0, y + 5.0),
        vec2(x + w - 46.0, y + 1.0),
        vec2(x + w - 16.0, y + 26.0),
        fill,
    );
    draw_triangle(
        vec2(x + 7.0, y + h - 8.0),
        vec2(x + 40.0, y + h - 2.0),
        vec2(x + 18.0, y + h - 30.0),
        fill,
    );
    draw_triangle(
        vec2(x + w - 10.0, y + h - 6.0),
        vec2(x + w - 42.0, y + h),
        vec2(x + w - 18.0, y + h - 28.0),
        fill,
    );

    draw_rectangle(x + 14.0, y + 38.0, w - 28.0, 1.0, inner);
    draw_line(
        x + 16.0,
        y + 4.0,
        x + w - 28.0,
        y + 2.0,
        if emphasis { 2.0 } else { 1.0 },
        border,
    );
    draw_line(
        x + w - 8.0,
        y + 16.0,
        x + w - 14.0,
        y + h - 22.0,
        1.0,
        border,
    );
    draw_line(
        x + 10.0,
        y + h - 6.0,
        x + w - 34.0,
        y + h - 3.0,
        1.0,
        border,
    );
    draw_line(x + 4.0, y + 24.0, x + 10.0, y + h - 26.0, 1.0, border);
    draw_line(
        x + 26.0,
        y + 10.0,
        x + w - 42.0,
        y + 12.0,
        1.0,
        Color::new(border.r, border.g, border.b, 0.28),
    );

    if let Some(title) = title {
        draw_banner_label(x + 16.0, y + 10.0, w - 32.0, title, accent);
    }
}

pub fn draw_header(data: &GameData, _layout: &TownOverviewLayout) -> Option<UiAction> {
    if let Some(action) = draw_top_utility_bar(&data.ui_text.common.menu_button, UiAction::OpenMenu)
    {
        return Some(action);
    }
    draw_screen_title(&data.config.title, None);
    None
}

pub fn draw_priority_panel(
    data: &GameData,
    town_state: &TownOverviewState,
    game_state: &GameState,
    layout: &TownOverviewLayout,
) -> Option<UiAction> {
    let priority = daily_priority_summary(data, game_state);
    let priority_action = action_from_action_hint(data, &priority.action_hint);
    let priority_icon = icon_for_footer_action(&priority_action);
    draw_organic_panel(
        layout.left_margin,
        layout.priority_y,
        layout.priority_width,
        196.0,
        Some(&data.ui_text.town_overview.priority_panel_title),
        priority.color,
        true,
    );
    draw_ui_icon(
        priority_icon,
        layout.left_margin + layout::PANEL_PADDING,
        layout.priority_y + 56.0,
        44.0,
        Color::new(1.0, 1.0, 1.0, 0.78),
    );
    draw_body_text(
        &priority.title,
        layout.left_margin + layout::PANEL_PADDING + 58.0,
        layout.priority_y + 62.0,
        28.0,
        theme::TEXT_STRONG,
    );
    draw_body_text_in_box(
        &priority.detail,
        layout.left_margin + layout::PANEL_PADDING,
        layout.priority_y + 86.0,
        layout.priority_width - layout::PANEL_PADDING * 2.0,
        48.0,
        16.0,
        theme::TEXT_BODY,
    );
    draw_organic_status(
        layout.left_margin + layout::PANEL_PADDING,
        layout.priority_y + 142.0,
        layout.priority_width - layout::PANEL_PADDING * 2.0,
        30.0,
        &fill_template(
            &data.ui_text.town_overview.priority_route_template,
            &[
                ("{status}", town_state.status_message.clone()),
                ("{route}", priority.action_hint.clone()),
            ],
        ),
        priority.color,
    );
    None
}

/// What the debt tile is warning about.
///
/// It used to turn red on the calendar alone — `days_until_due <= 2` — so a
/// guild sitting on ten times the payment was painted as though it were about
/// to default, and one that could not cover the amount at all read as merely
/// amber until the last two days. The question the tile answers is whether this
/// payment is *at risk*, and that is a fact about the purse: the guild can
/// clear it now (and the Pay Debt button beside it says so), or it cannot and
/// the day it falls due is the day it is missed.
pub fn debt_tile_color(game_state: &GameState) -> Color {
    if game_state.campaign_failure.is_some() {
        return theme::DANGER;
    }
    let Some(debt) = game_state.debt.as_ref() else {
        return theme::POSITIVE;
    };
    if game_state.resources.gold >= debt.current_balance_due {
        theme::POSITIVE
    } else if debt.days_until_due == 0 {
        theme::DANGER
    } else {
        theme::WARNING
    }
}

pub fn draw_summary_strip(
    data: &GameData,
    game_state: &GameState,
    layout: &TownOverviewLayout,
) -> Option<UiAction> {
    draw_organic_panel(
        layout.summary_x,
        layout.priority_y,
        layout.summary_width,
        196.0,
        Some(&data.ui_text.town_overview.snapshot_panel_title),
        theme::GOLD,
        false,
    );

    if layout.compact_height {
        let debt_value = if game_state.campaign_failure.is_some() {
            data.ui_text.town_overview.foreclosed_end_day_label.clone()
        } else {
            game_state
                .debt
                .as_ref()
                .map(|debt| format!("{} in {}d", debt.current_balance_due, debt.days_until_due))
                .unwrap_or_else(|| data.ui_text.town_overview.debt_clear_label.clone())
        };
        let upkeep = preview_upkeep(data, game_state);
        let compact_summary = format!(
            "{} {}   {} {}\n{} {}   {} {}\n{} {}   {} {}\nNext upkeep {}g",
            data.ui_text.town_overview.resources_gold_label,
            game_state.resources.gold,
            data.ui_text.town_overview.resources_materials_label,
            game_state.resources.tower_materials,
            data.ui_text.town_overview.resources_eggs_label,
            game_state.resources.eggs,
            data.ui_text.town_overview.resources_relics_label,
            game_state.resources.relics,
            data.ui_text.town_overview.resources_arcane_residue_label,
            game_state.resources.arcane_residue,
            data.ui_text.town_overview.resources_debt_label,
            debt_value,
            upkeep.total_gold
        );
        draw_body_text_in_box(
            &compact_summary,
            layout.summary_x + layout::PANEL_PADDING,
            layout.priority_y + 54.0,
            layout.summary_width - layout::PANEL_PADDING * 2.0,
            118.0,
            18.0,
            theme::TEXT_BODY,
        );
        return None;
    }

    let due_value = if game_state.campaign_failure.is_some() {
        data.ui_text.town_overview.foreclosed_end_day_label.clone()
    } else {
        game_state
            .debt
            .as_ref()
            .map(|debt| format!("{} in {}d", debt.current_balance_due, debt.days_until_due))
            .unwrap_or_else(|| data.ui_text.town_overview.debt_clear_label.clone())
    };
    let debt_color = debt_tile_color(game_state);
    let metrics = [
        (
            &data.ui_text.town_overview.resources_gold_label,
            game_state.resources.gold.to_string(),
            theme::POSITIVE,
        ),
        (
            &data.ui_text.town_overview.resources_materials_label,
            game_state.resources.tower_materials.to_string(),
            theme::INFO,
        ),
        (
            &data.ui_text.town_overview.resources_eggs_label,
            game_state.resources.eggs.to_string(),
            theme::PRIMARY,
        ),
        (
            &data.ui_text.town_overview.resources_relics_label,
            game_state.resources.relics.to_string(),
            theme::ROSE,
        ),
        (
            &data.ui_text.town_overview.resources_arcane_residue_label,
            game_state.resources.arcane_residue.to_string(),
            theme::DANGER,
        ),
        (
            &data.ui_text.town_overview.resources_debt_label,
            due_value,
            debt_color,
        ),
    ];
    let tile_gap = 12.0;
    let tile_w = (layout.summary_width - layout::PANEL_PADDING * 2.0 - tile_gap * 2.0) / 3.0;
    for (index, (label, value, color)) in metrics.iter().enumerate() {
        let col = (index % 3) as f32;
        let row = (index / 3) as f32;
        let tile_x = layout.summary_x + layout::PANEL_PADDING + col * (tile_w + tile_gap);
        let tile_y = layout.priority_y + 50.0 + row * 62.0;
        draw_resource_cell(tile_x, tile_y, tile_w, 54.0, label, value, *color);
    }

    let upkeep = preview_upkeep(data, game_state);
    let debt_button_w = 132.0;
    let debt_button_gap = 12.0;
    let can_pay_debt = game_state.campaign_failure.is_none()
        && game_state
            .debt
            .as_ref()
            .is_some_and(|debt| game_state.resources.gold >= debt.current_balance_due);
    let upkeep_width = if can_pay_debt {
        layout.summary_width - layout::PANEL_PADDING * 2.0 - debt_button_w - debt_button_gap
    } else {
        layout.summary_width - layout::PANEL_PADDING * 2.0
    };
    // The band's tier axis is optional, and the top band does not use it. It
    // used to print "4 patron tiers" there against a catalogue holding three, so
    // the player was reading a threshold they could never reach.
    let band_clause = match upkeep.active_band_min_patron_tiers {
        Some(tiers) => fill_template(
            &data.ui_text.town_overview.upkeep_band_with_tiers_template,
            &[
                (
                    "{companions}",
                    upkeep.active_band_min_companions.to_string(),
                ),
                ("{tiers}", tiers.to_string()),
            ],
        ),
        None => fill_template(
            &data.ui_text.town_overview.upkeep_band_template,
            &[(
                "{companions}",
                upkeep.active_band_min_companions.to_string(),
            )],
        ),
    };
    draw_body_text_in_box(
        &fill_template(
            &data.ui_text.town_overview.upkeep_breakdown_template,
            &[
                ("{total}", upkeep.total_gold.to_string()),
                ("{wages}", upkeep.wage_gold.to_string()),
                ("{supplies}", upkeep.cleaning_gold.to_string()),
                ("{repairs}", upkeep.maintenance_gold.to_string()),
                ("{band}", band_clause),
                (
                    "{companion_total}",
                    upkeep.next_companion_total_gold.to_string(),
                ),
                (
                    "{companion_delta}",
                    upkeep.next_companion_delta_gold.to_string(),
                ),
                (
                    "{building_total}",
                    upkeep.next_building_total_gold.to_string(),
                ),
                (
                    "{building_delta}",
                    upkeep.next_building_delta_gold.to_string(),
                ),
            ],
        ),
        layout.summary_x + layout::PANEL_PADDING,
        layout.priority_y + 172.0,
        upkeep_width,
        20.0,
        13.0,
        theme::TEXT_MUTED,
    );
    // The debt engine writes a narrative status line on every resolution and
    // records whether the last payment landed on time, late or not at all.
    // Neither had ever been shown, so the one number the campaign is built
    // around arrived with no account of how it got there.
    if let Some(debt) = game_state.debt.as_ref() {
        let history = match debt.last_resolution {
            Some(crate::state::DebtResolution::PaidOnTime) => data
                .ui_text
                .town_overview
                .debt_payment_on_time_suffix
                .as_str(),
            Some(crate::state::DebtResolution::PaidLate) => {
                data.ui_text.town_overview.debt_payment_late_suffix.as_str()
            }
            Some(crate::state::DebtResolution::Missed) => data
                .ui_text
                .town_overview
                .debt_payment_missed_suffix
                .as_str(),
            None => "",
        };
        draw_body_text_in_box(
            &format!("{}{}", debt.status_message, history),
            layout.summary_x + layout::PANEL_PADDING,
            layout.priority_y + 192.0,
            layout.summary_width - layout::PANEL_PADDING * 2.0,
            18.0,
            13.0,
            if matches!(
                debt.last_resolution,
                Some(crate::state::DebtResolution::Missed)
            ) {
                theme::DANGER
            } else {
                theme::TEXT_MUTED
            },
        );
    }

    if can_pay_debt
        && draw_organic_button(
            layout.summary_x + layout.summary_width - layout::PANEL_PADDING - debt_button_w,
            layout.priority_y + 166.0,
            debt_button_w,
            28.0,
            &data.ui_text.town_overview.pay_debt_button,
            theme::WARNING,
            false,
        )
    {
        return Some(UiAction::PayDebtNow);
    }

    None
}

pub fn draw_footer_actions(
    data: &GameData,
    game_state: &GameState,
    layout: &TownOverviewLayout,
) -> Option<UiAction> {
    draw_town_overview_footer(
        data,
        game_state,
        layout.left_margin,
        layout.footer_y,
        layout.content_width,
    )
}

pub fn draw_error_panel(layout: &TownOverviewLayout, last_error: Option<&str>) {
    if let Some(error_message) = last_error {
        draw_inline_error(
            layout.left_margin,
            layout.footer_y - 30.0,
            layout.content_width,
            error_message,
        );
    }
}
