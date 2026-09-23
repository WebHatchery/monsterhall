//! Companion skill, stat, trait, and condition panels for the profile screen.

use macroquad::prelude::*;

use crate::data::{ConditionEffectData, GameData};
use crate::state::CompanionState;
use crate::ui::art::draw_trait_icons;
use crate::ui::chrome::{draw_tier_panel, PanelTier};
use crate::ui::core::{draw_body_text, draw_body_text_in_box};
use crate::ui::theme;
use crate::ui::view_models::trait_names_for_monster;
use macroquad_toolkit::ui::{measure_text_size, TextStyle};

/// The skill band is three fixed rows between the panel title and the tower
/// stats, so it holds this many chips and no more.
const SKILL_CHIP_COLUMNS: usize = 4;
const SKILL_CHIP_ROWS: usize = 3;
pub const SKILL_CHIP_SLOTS: usize = SKILL_CHIP_COLUMNS * SKILL_CHIP_ROWS;

/// What a companion has learned, plus her bond.
///
/// This was five hardcoded English chips — `Scout`, `Guard`, `Hosp.`, `Craft`,
/// `Charm` — against a ten-skill game, on the one screen a player opens to find
/// out what a companion has learned. Three of the four guild rooms train
/// `recovery` or `bargaining`, so a companion could train for a season and this
/// panel would show her exactly the same five numbers.
///
/// Only non-zero skills are listed. `every_trainable_skill_fits_the_profile_panel`
/// guards the fixed band: if the vocabulary ever outgrows it, the test fails
/// rather than the panel silently dropping the last one.
fn skill_chips(data: &GameData, monster: &CompanionState) -> Vec<(String, String, Color)> {
    let palette = [
        theme::INFO,
        theme::WARNING,
        theme::POSITIVE,
        theme::GOLD,
        theme::ROSE,
    ];
    let mut chips: Vec<(String, String, Color)> = crate::engine::SKILL_IDS
        .iter()
        .enumerate()
        .filter_map(|(index, skill_id)| {
            let value = crate::engine::companion_skill_value(&monster.skills, skill_id);
            (value > 0).then(|| {
                (
                    crate::ui::view_models::skill_label(data, skill_id).to_owned(),
                    value.to_string(),
                    palette[index % palette.len()],
                )
            })
        })
        .collect();
    chips.push((
        data.ui_text.common.bond_label.clone(),
        monster.bond.to_string(),
        theme::PRIMARY,
    ));
    chips.truncate(SKILL_CHIP_SLOTS);
    chips
}

pub(super) fn draw_stats_panel(
    data: &GameData,
    monster: &CompanionState,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
) {
    draw_tier_panel(
        x,
        y,
        w,
        h,
        Some(&data.ui_text.monster_profile.core_stats_panel_title),
        PanelTier::Support,
        false,
    );

    draw_gold_separator(x + 18.0, y + 46.0, w - 36.0);
    let chip_w = (w - 58.0) / SKILL_CHIP_COLUMNS as f32;
    let chip_h = 42.0;
    let mut chip_x = x + 18.0;
    let mut chip_y = y + 62.0;
    for (index, (label, value, color)) in skill_chips(data, monster).iter().enumerate() {
        draw_profile_chip(chip_x, chip_y, chip_w, chip_h, label, value, *color);
        chip_x += chip_w + 6.0;
        if (index + 1) % SKILL_CHIP_COLUMNS == 0 {
            chip_x = x + 18.0;
            chip_y += chip_h + 6.0;
        }
    }

    draw_gold_separator(x + 18.0, y + 204.0, w - 36.0);
    let tower_y = y + 216.0;
    let tower_w = (w - 60.0) / 4.0;
    let stats = crate::engine::effective_stats(data, monster);
    let trait_bonus = crate::engine::trait_stat_bonus(data, monster);
    draw_profile_chip(
        x + 18.0,
        tower_y,
        tower_w,
        chip_h,
        &data.ui_text.monster_profile.power_label,
        &stat_display(stats.power, trait_bonus.power),
        theme::INFO,
    );
    draw_profile_chip(
        x + 24.0 + tower_w,
        tower_y,
        tower_w,
        chip_h,
        &data.ui_text.monster_profile.charm_label,
        &stat_display(stats.charm, trait_bonus.charm),
        theme::POSITIVE,
    );
    draw_profile_chip(
        x + 30.0 + tower_w * 2.0,
        tower_y,
        tower_w,
        chip_h,
        &data.ui_text.monster_profile.endurance_label,
        &stat_display(stats.endurance, trait_bonus.endurance),
        theme::WARNING,
    );
    draw_profile_chip(
        x + 36.0 + tower_w * 3.0,
        tower_y,
        tower_w,
        chip_h,
        &data.ui_text.monster_profile.instinct_label,
        &stat_display(stats.instinct, trait_bonus.instinct),
        theme::ROSE,
    );
}

/// A stat with the part her traits are responsible for called out, so a player
/// can see why two companions of the same species do not read the same.
pub(super) fn stat_display(total: i32, trait_bonus: i32) -> String {
    if trait_bonus == 0 {
        total.to_string()
    } else {
        format!("{total} ({trait_bonus:+})")
    }
}

fn draw_gold_separator(x: f32, y: f32, w: f32) {
    draw_line(
        x,
        y,
        x + w,
        y,
        1.0,
        Color::new(theme::GOLD.r, theme::GOLD.g, theme::GOLD.b, 0.58),
    );
}

pub(super) fn draw_traits_panel(
    data: &GameData,
    monster: &CompanionState,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
) {
    draw_body_text(
        &data.ui_text.monster_profile.traits_panel_title,
        x + 18.0,
        y + 30.0,
        20.0,
        theme::TEXT_STRONG,
    );
    draw_trait_icons(data, &monster.trait_ids, x + 18.0, y + 48.0, w - 36.0);
    draw_body_text_in_box(
        &trait_names_for_monster(data, monster),
        x + 18.0,
        y + 96.0,
        w - 36.0,
        (h - 112.0).max(46.0),
        18.0,
        theme::TEXT_BODY,
    );
}

pub(super) fn draw_profile_chip(
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    label: &str,
    value: &str,
    color: Color,
) {
    let fill = Color::new(theme::PANEL_1.r, theme::PANEL_1.g, theme::PANEL_1.b, 0.90);
    let border = Color::new(color.r, color.g, color.b, 0.72);
    let style = macroquad_toolkit::ui::ChamferedSurfaceStyle::new(fill, border)
        .with_corner(8.0)
        .with_lower_alpha(0.32);
    macroquad_toolkit::ui::draw_chamfered_surface(Rect::new(x, y, w, h), &style);
    let label_color = Color::new(color.r, color.g, color.b, 0.96);
    if h >= 40.0 {
        draw_body_text_in_box(label, x + 8.0, y + 3.0, w - 16.0, 18.0, 12.0, label_color);
        draw_body_text_in_box(
            value,
            x + 8.0,
            y + 23.0,
            w - 16.0,
            18.0,
            12.0,
            theme::TEXT_STRONG,
        );
    } else {
        let baseline = y + (h * 0.5) + 6.0;
        draw_body_text(label, x + 8.0, baseline, 12.0, label_color);
        let value_style = TextStyle::new(12.0, theme::TEXT_STRONG);
        let value_width = measure_text_size(value, value_style).width;
        draw_body_text(
            value,
            x + w - value_width - 8.0,
            baseline,
            12.0,
            theme::TEXT_STRONG,
        );
    }
}

/// Which meter a tile is showing, so a call site names the meter instead of
/// passing a number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConditionMeter {
    Fatigue,
    Stress,
    Injury,
}

/// The colour a condition meter wears on the profile.
///
/// Delegates to the same `condition_tone` the roster badges use, against the
/// same authored allowances, because this screen was inventing its own: fatigue
/// and stress turned amber above **2** against allowances of 30 and 20. A single
/// guild shift adds ten fatigue, so from her first day of work the profile
/// warned about a companion delivering exactly 100% — the same
/// pre-condition-system threshold that once made her read as "hurt", fixed in
/// the readiness line and left standing in the tiles beside it.
///
/// The allowance is looked up from the meter rather than passed in, so a future
/// tile cannot quietly bring its own number back.
pub fn condition_color(effects: &ConditionEffectData, meter: ConditionMeter, value: u32) -> Color {
    let allowance = match meter {
        ConditionMeter::Fatigue => effects.fatigue_allowance,
        ConditionMeter::Stress => effects.stress_allowance,
        ConditionMeter::Injury => effects.injury_allowance,
    };
    match crate::ui::art::condition_tone(value, allowance, effects.max_meter) {
        crate::ui::art::ConditionTone::Calm => theme::POSITIVE,
        crate::ui::art::ConditionTone::Strained => theme::WARNING,
        crate::ui::art::ConditionTone::Spent => theme::DANGER,
    }
}
