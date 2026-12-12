//! Internal expedition roster module.

use crate::data::{GameData, TowerFloorData};
use crate::state::CompanionState;
use crate::ui::view_models::{fill_template, monster_quality_label, species_name_by_id};

pub fn expedition_species_label(
    data: &GameData,
    floor: &TowerFloorData,
    monster: &CompanionState,
) -> String {
    let mut label = format!(
        "{} | {}",
        species_name_by_id(data, &monster.species_id),
        monster_quality_label(data, monster)
    );
    let counters = crate::engine::monster_hazard_counter_labels(data, floor, monster);
    if !counters.is_empty() {
        label.push_str(&fill_template(
            &data.ui_text.expedition_planning.counter_fit_template,
            &[("{counters}", counters.join(", "))],
        ));
    }
    label
}
