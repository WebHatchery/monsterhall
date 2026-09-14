use super::SKILL_CHIP_SLOTS;
use crate::support::test_game_data;

/// Every skill the engine knows must have authored text.
///
/// The catalogue had five `skill_label_*` keys against ten skills, so any
/// screen reaching for the authored vocabulary could only name half the
/// game and printed "Unknown" for the rest — which is what the guild hall
/// told the player the packroom trains. A list can go stale the same way a
/// set of flat fields did; this is what stops it.
#[test]
fn every_skill_the_engine_knows_has_authored_text() {
    let data = test_game_data();
    for skill_id in monsterhall::engine::SKILL_IDS {
        let entry = data
            .ui_text
            .common
            .skills
            .iter()
            .find(|skill| skill.id == skill_id);
        let entry = entry
            .unwrap_or_else(|| panic!("skill '{skill_id}' has no entry in ui_text.common.skills"));
        assert!(
            !entry.label.trim().is_empty() && !entry.code.trim().is_empty(),
            "skill '{skill_id}' is authored with a blank label or code."
        );
    }

    for entry in &data.ui_text.common.skills {
        assert!(
            monsterhall::engine::SKILL_IDS.contains(&entry.id.as_str()),
            "ui_text.common.skills names '{}', which the engine does not know.",
            entry.id
        );
    }
}

/// Every kind of banked work must have authored text, and the engine's own
/// label table must name the same seven.
///
/// This vocabulary lived in four copies. Two are gone; the engine's
/// `work_history_label` stays because the refusal reasons that read it have
/// no `GameData` in hand. Two copies that must agree is exactly how the
/// summary template ended up five long, so they are checked against each
/// other here rather than by hand.
#[test]
fn every_kind_of_banked_work_has_authored_text() {
    let data = test_game_data();
    for category_id in monsterhall::engine::WORK_HISTORY_IDS {
        let entry = data
            .ui_text
            .common
            .work_history
            .iter()
            .find(|entry| entry.id == category_id)
            .unwrap_or_else(|| {
                panic!("'{category_id}' has no entry in ui_text.common.work_history")
            });
        assert!(
            !entry.label.trim().is_empty() && !entry.code.trim().is_empty(),
            "'{category_id}' is authored with a blank label or code."
        );
        assert_eq!(
            entry.label,
            monsterhall::engine::work_history_label(category_id),
            "the authored label for '{category_id}' and the engine's own table disagree."
        );
    }

    for entry in &data.ui_text.common.work_history {
        assert!(
            monsterhall::engine::WORK_HISTORY_IDS.contains(&entry.id.as_str()),
            "ui_text.common.work_history names '{}', which the engine does not know.",
            entry.id
        );
    }
}

/// The skill band is three fixed rows, and the panel below it starts at a
/// fixed offset, so the chips have to fit rather than run into the tower
/// stats.
///
/// A companion shows one chip per non-zero skill plus her bond. Only skills
/// some room teaches can ever be non-zero, so that count is what has to fit.
/// If a room is ever authored to teach enough skills to overflow the band,
/// this fails instead of the panel quietly dropping the last one.
#[test]
fn every_trainable_skill_fits_the_profile_panel() {
    let data = test_game_data();
    let mut trainable: Vec<&str> = Vec::new();
    for room in &data.guild_rooms.rooms {
        for skill_id in &room.trained_skill_ids {
            if !trainable.contains(&skill_id.as_str()) {
                trainable.push(skill_id);
            }
        }
    }

    let chips = trainable.len() + 1;
    assert!(
        chips <= SKILL_CHIP_SLOTS,
        "{} trainable skills plus bond need {chips} chips, but the profile band holds {SKILL_CHIP_SLOTS}. Widen the band or give it a pager — do not let it truncate.",
        trainable.len()
    );
}
/// The profile's condition tiles turned amber above 2 while the engine's
/// authored allowances are 30 and 20, so a companion one third of a single
/// shift into her first day of work was flagged as worn while delivering
/// exactly 100%.
#[test]
fn every_tile_turns_where_the_engine_starts_charging_for_that_meter() {
    let data = test_game_data();
    let effects = &data.config.day_cycle.condition_effects;

    for (meter, allowance) in [
        (super::ConditionMeter::Fatigue, effects.fatigue_allowance),
        (super::ConditionMeter::Stress, effects.stress_allowance),
        (super::ConditionMeter::Injury, effects.injury_allowance),
    ] {
        assert_eq!(
            super::condition_color(effects, meter, allowance),
            monsterhall::ui::theme::POSITIVE,
            "{meter:?} inside its allowance costs the guild nothing and must not be flagged"
        );
        assert_eq!(
            super::condition_color(effects, meter, allowance + 1),
            monsterhall::ui::theme::WARNING,
            "{meter:?} past its allowance is taking output off everything she does"
        );
        assert_eq!(
            super::condition_color(effects, meter, effects.max_meter),
            monsterhall::ui::theme::DANGER,
            "{meter:?} at the cap is as bad as it gets"
        );
    }
}
