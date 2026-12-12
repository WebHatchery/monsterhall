//! Internal town overview sections module.

use macroquad::prelude::*;

use crate::data::GameData;
use crate::engine::preview_upkeep;
use crate::state::{GameState, TownOverviewState};
use crate::ui::actions::UiAction;
use crate::ui::{
    core::{draw_body_text_in_box, secondary_button},
    theme,
    view_models::daily_priority_summary,
};
use macroquad_toolkit::input::was_clicked;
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

pub fn draw_summary_strip(data: &GameData, game_state: &GameState) -> Option<UiAction> {
    let t = &data.ui_text.town_overview;
    let gold = game_state.resources.gold;
    let upkeep = preview_upkeep(data, game_state).total_gold;
    let x = screen_width() * 0.24;
    draw_body_text_in_box(
        &format!(
            "{} {}     {} {}g",
            t.resources_gold_label, gold, t.next_upkeep_label, upkeep
        ),
        x,
        14.,
        screen_width() * 0.25,
        62.,
        18.,
        if gold < upkeep {
            theme::DANGER
        } else {
            theme::GOLD
        },
    );
    let left = screen_width() * 0.5;
    let width = screen_width() - left - 326.;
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

        let can_pay = game_state.campaign_failure.is_none() && gold >= debt.current_balance_due;
        let line = format!(
            "{}  {}g  ·  {}d{}",
            t.resources_debt_label, debt.current_balance_due, debt.days_until_due, history
        );
        draw_body_text_in_box(
            &line,
            left,
            12.,
            width - if can_pay { 142. } else { 0. },
            64.,
            17.,
            debt_tile_color(game_state),
        );
        if can_pay && secondary_button(left + width - 138., 16., 138., 42., &t.pay_debt_button) {
            return Some(UiAction::PayDebtNow);
        }
        if debt.days_until_due <= 2 || debt.last_resolution.is_some() {
            draw_body_text_in_box(
                &debt.status_message,
                24.,
                74.,
                screen_width() - 48.,
                38.,
                15.,
                debt_tile_color(game_state),
            );
        }
    }
    None
}
pub fn priority(data: &GameData, game: &GameState, town: &TownOverviewState) -> Option<UiAction> {
    let t = &data.ui_text.town_overview;
    if secondary_button(
        screen_width() - 302.,
        14.,
        148.,
        42.,
        if town.help_open {
            &t.close_help_button
        } else {
            &t.help_button
        },
    ) {
        return Some(UiAction::ToggleTownHelp);
    }
    if town.help_open {
        super::town_overview_panels::ledger(data, game);
        return None;
    }
    let p = daily_priority_summary(data, game);
    let w = (screen_width() * 0.45).clamp(590., 710.);
    draw_rectangle(
        24.,
        114.,
        w,
        186.,
        Color {
            a: 0.8,
            ..theme::PANEL_0
        },
    );
    draw_body_text_in_box(&p.title, 44., 126., w - 40., 68., 28., theme::TEXT_STRONG);
    draw_body_text_in_box(&p.detail, 44., 198., w - 40., 98., 17., theme::TEXT_BODY);
    if let Some(day) = game
        .active_contracts
        .iter()
        .filter(|c| c.status.is_live())
        .map(|c| c.deadline_day)
        .min()
    {
        draw_body_text_in_box(
            &format!(
                "{} · {} {}",
                t.deadline_label, data.ui_text.opening.status_day_label, day
            ),
            40.,
            306.,
            w,
            40.,
            17.,
            if day <= game.current_day + 1 {
                theme::DANGER
            } else {
                theme::GOLD
            },
        );
    }
    if was_clicked(24., 114., w, 186.) {
        return Some(crate::ui::view_models::action_from_action_hint(
            data,
            &p.action_hint,
        ));
    }
    None
}
