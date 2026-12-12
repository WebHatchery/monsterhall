//! Companion skill, stat, trait, and condition panels for the profile screen.

use macroquad::prelude::*;

use crate::data::{ConditionEffectData, GameData};
use crate::state::CompanionState;
use crate::ui::core::{draw_body_text, draw_body_text_in_box};
use crate::ui::theme;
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
    chips.push((
        data.ui_text.monster_profile.reputation_label.clone(),
        monster.reputation.to_string(),
        theme::GOLD,
    ));
    chips
}
pub(super) fn draw_stats_panel(data: &GameData, m: &CompanionState, x: f32, y: f32, w: f32) {
    let t = &data.ui_text.monster_profile;
    let a = crate::engine::effective_stats(data, m);
    let b = crate::engine::trait_stat_bonus(data, m);
    draw_body_text(&t.core_stats_panel_title, x, y + 22., 19., theme::GOLD);
    for (i, (label, v, bonus)) in [
        (&t.power_label, a.power, b.power),
        (&t.charm_label, a.charm, b.charm),
        (&t.endurance_label, a.endurance, b.endurance),
        (&t.instinct_label, a.instinct, b.instinct),
    ]
    .into_iter()
    .enumerate()
    {
        draw_body_text_in_box(
            &format!("{} {}", label, stat_display(v, bonus)),
            x + w / 4. * i as f32,
            y + 38.,
            w / 4. - 8.,
            56.,
            17.,
            theme::TEXT_STRONG,
        );
    }
    for (i, (name, value, color)) in skill_chips(data, m).into_iter().enumerate() {
        draw_body_text_in_box(
            &format!("{} {}", name, value),
            x + (i % 4) as f32 * w / 4.,
            y + 104. + (i / 4) as f32 * 48.,
            w / 4. - 6.,
            48.,
            16.,
            color,
        );
    }
}
pub(super) fn stat_display(total: i32, trait_bonus: i32) -> String {
    if trait_bonus == 0 {
        total.to_string()
    } else {
        format!("{total} ({trait_bonus:+})")
    }
}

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
