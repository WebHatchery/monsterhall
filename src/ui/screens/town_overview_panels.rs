//! Town help and detailed operating ledger.
use crate::{
    data::GameData,
    engine::preview_upkeep,
    state::GameState,
    ui::{core::draw_body_text_in_box, theme, view_models::fill_template},
};
use macroquad::prelude::*;
pub(super) fn ledger(data: &GameData, game_state: &GameState) {
    let t = &data.ui_text.town_overview;
    let r = &game_state.resources;
    let w = (screen_width() - 100.).min(900.);
    draw_rectangle(24., 112., w + 32., 240., theme::PANEL_0);
    draw_body_text_in_box(&t.subtitle, 40., 126., w, 60., 17., theme::TEXT_BODY);
    draw_body_text_in_box(
        &format!(
            "{} {}    {} {}    {} {}    {} {}",
            t.resources_materials_label,
            r.tower_materials,
            t.resources_arcane_residue_label,
            r.arcane_residue,
            t.resources_relics_label,
            r.relics,
            t.resources_eggs_label,
            r.eggs
        ),
        40.,
        192.,
        w,
        48.,
        16.,
        theme::GOLD,
    );
    let upkeep = preview_upkeep(data, game_state);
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
        40.,
        244.,
        w,
        100.,
        16.,
        theme::TEXT_BODY,
    );
}
