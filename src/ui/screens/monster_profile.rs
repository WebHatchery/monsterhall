//! Internal monster profile module.

use macroquad::prelude::*;

pub use super::monster_profile_stats::{condition_color, ConditionMeter, SKILL_CHIP_SLOTS};

use crate::{
    data::GameData,
    state::{GameState, MonsterProfileState},
    ui::{
        actions::UiAction,
        art::{draw_backdrop, draw_species_portrait, BackdropKind},
        chrome::{draw_standard_gameplay_footer, draw_top_utility_bar},
        core::{draw_body_text_in_box, utility_button},
        layout, theme,
        view_models::{
            assignment_label, monster_quality_label, monster_role_summary, species_name_by_id,
            trait_names_for_monster,
        },
    },
};
pub fn draw_monster_profile(
    data: &GameData,
    state: &MonsterProfileState,
    game: &GameState,
    last_error: Option<&str>,
) -> Option<UiAction> {
    draw_backdrop(BackdropKind::Profile);
    let Some(m) = game
        .monsters
        .iter()
        .find(|m| m.id == state.selected_monster_id)
    else {
        return Some(UiAction::ReturnToTownOverview);
    };
    let t = &data.ui_text.monster_profile;
    let footer = screen_height() - layout::FOOTER_BOTTOM_MARGIN - layout::FOOTER_H;
    let portrait = (footer - 154.).min(748.) * 0.59;
    let x = portrait + 80.;
    let w = (screen_width() - x - 48.).min(1040.);
    draw_species_portrait(data, m, 32., 64., portrait, portrait / 0.59);
    draw_rectangle(
        x - 18.,
        58.,
        w + 36.,
        footer.min(672.) - 136.,
        Color {
            a: 0.78,
            ..theme::PANEL_0
        },
    );
    draw_body_text_in_box(&m.name, x, 70., w, 56., 32., theme::TEXT_STRONG);
    let job = if crate::engine::is_booked_for_contract(game, &m.id) {
        &data.ui_text.common.assignment_booked_label
    } else {
        assignment_label(data, &m.current_job)
    };
    let identity = format!(
        "{}   ·   {}   ·   {} {}",
        species_name_by_id(data, &m.species_id),
        monster_quality_label(data, m),
        t.assignment_label,
        job
    );
    draw_body_text_in_box(&identity, x, 130., w, 48., 18., theme::GOLD);
    let role = monster_role_summary(data, m);
    draw_body_text_in_box(
        &format!("{}   ·   {}", role.readiness_label, role.best_next_use),
        x,
        176.,
        w,
        48.,
        18.,
        role.readiness_color,
    );
    conditions(data, m, x, w);
    draw_body_text_in_box(
        &format!(
            "{}   ·   {}",
            t.traits_panel_title,
            trait_names_for_monster(data, m)
        ),
        x,
        264.,
        w,
        44.,
        17.,
        theme::TEXT_BODY,
    );
    super::monster_profile_stats::draw_stats_panel(data, m, x, 310., w);
    let release_y = footer - 56.;
    draw_body_text_in_box(
        &t.danger_zone_heading,
        32.,
        release_y - 32.,
        portrait,
        30.,
        16.,
        theme::DANGER,
    );
    if utility_button(32., release_y, portrait, 42., &t.release_button) {
        return Some(UiAction::ReleaseMonster(m.id.clone()));
    }
    if let Some(message) = last_error {
        draw_rectangle(x - 12., footer - 76., w + 24., 76., theme::PANEL_0);
        draw_body_text_in_box(message, x, footer - 72., w, 72., 17., theme::DANGER);
    }
    draw_top_utility_bar(&data.ui_text.common.menu_button, UiAction::OpenMenu)
        .or_else(|| draw_standard_gameplay_footer(data, 24., footer, screen_width() - 48., None))
}

fn conditions(data: &GameData, m: &crate::state::CompanionState, x: f32, w: f32) {
    let t = &data.ui_text.monster_profile;
    let effects = &data.config.day_cycle.condition_effects;
    for (i, (label, value, color)) in [
        (
            &t.fatigue_label,
            m.fatigue,
            condition_color(effects, ConditionMeter::Fatigue, m.fatigue),
        ),
        (
            &t.stress_label,
            m.stress,
            condition_color(effects, ConditionMeter::Stress, m.stress),
        ),
        (
            &t.injury_label,
            m.injury,
            condition_color(effects, ConditionMeter::Injury, m.injury),
        ),
        (&t.instability_label, m.corruption, theme::INFO),
    ]
    .into_iter()
    .enumerate()
    {
        if value > 0 {
            draw_body_text_in_box(
                &format!("{} {}", label, value),
                x + i as f32 * w / 4.,
                226.,
                w / 4. - 4.,
                48.,
                16.,
                color,
            );
        }
    }
}
