use super::{
    condition_tone, portrait_key_for_species, portrait_variant_for_id, trailing_limbs,
    ConditionTone,
};

#[test]
fn portrait_variant_is_stable_for_a_companion_id() {
    assert_eq!(
        portrait_variant_for_id("monster_001"),
        portrait_variant_for_id("monster_001")
    );
    let variants = (0..100)
        .map(|index| portrait_variant_for_id(&format!("monster_{index:03}")))
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(variants.len(), 2);
}

#[test]
fn portrait_lookup_uses_species_data_and_falls_back_for_missing_content() {
    let mut data = crate::support::test_game_data();
    assert_eq!(
        portrait_key_for_species(&data, "slime_companion"),
        Some("slime_companion_portrait")
    );
    let loaded_keys = ["slime_companion_portrait"];
    assert!(loaded_keys.contains(&portrait_key_for_species(&data, "slime_companion").unwrap()));

    data.species.species[0].portrait_key = "portrait_missing".to_owned();
    assert_eq!(
        portrait_key_for_species(&data, "slime_companion"),
        Some("portrait_missing")
    );
    assert!(!loaded_keys.contains(&portrait_key_for_species(&data, "slime_companion").unwrap()));
    assert_eq!(
        portrait_key_for_species(&data, "species_not_authored"),
        None
    );
}

/// The badges exist to answer "who needs resting", and they answered it the
/// same way at 0 fatigue and at 88.
#[test]
fn a_meter_turns_exactly_where_the_engine_starts_charging_for_it() {
    // Fatigue's authored allowance is 30 and the meters cap at 100.
    assert_eq!(condition_tone(0, 30, 100), ConditionTone::Calm);
    assert_eq!(condition_tone(30, 30, 100), ConditionTone::Calm);
    assert_eq!(condition_tone(31, 30, 100), ConditionTone::Strained);
    assert_eq!(condition_tone(99, 30, 100), ConditionTone::Strained);
    assert_eq!(condition_tone(100, 30, 100), ConditionTone::Spent);
    // Injury is authored with no allowance at all, so any injury bites.
    assert_eq!(condition_tone(0, 0, 100), ConditionTone::Calm);
    assert_eq!(condition_tone(1, 0, 100), ConditionTone::Strained);
}

/// A portrait must stay inside its own frame at every size a screen draws
/// it, from the 72-pixel roster card to the profile's large art.
#[test]
fn trailing_limbs_stay_inside_the_portrait() {
    for width in [48.0_f32, 60.0, 72.0, 96.0, 150.0, 220.0] {
        let height = width * 1.2;
        for seed in [0_u32, 3, 7, 11, 16, 99] {
            for limb in trailing_limbs(10.0, 20.0, width, height, seed) {
                for value in [limb.start_x, limb.end_x] {
                    assert!(
                        value >= 10.0 && value <= 10.0 + width,
                        "limb at x={value} left a portrait of width {width} spanning 10..{}",
                        10.0 + width
                    );
                }
                for value in [limb.start_y, limb.end_y] {
                    assert!(
                        value >= 20.0 && value <= 20.0 + height,
                        "limb at y={value} left a portrait of height {height}"
                    );
                }
            }
        }
    }
}
