//! Naming what a party actually brings up.
//!
//! `relic_drop_ids` decides whether a floor can pay a relic, and the resource
//! ledger counts how many. Neither says *what* was found, so every relic in a
//! twenty-five floor tower read the same way: the number went up. A floor's
//! declared relics are real objects with names and histories; this reports the
//! one that came home so it lands in the day's log and the journal.

use super::*;

/// Picks one of the floor's declared relics and returns its discovery note.
///
/// Rotates on the day rather than rolling, deliberately. This line is flavour,
/// and drawing from the seeded RNG for it would shift every downstream roll in
/// the day cycle — the first version did exactly that and moved a 365-day
/// campaign from seventeen buildings to eight. Cosmetic output must not perturb
/// the simulation.
///
/// Returns `None` when the floor declares none, or the id has no catalogue entry
/// — the latter cannot happen in shipped data, which load-time validation
/// enforces in both directions, but a save or a mod could still ask.
pub(super) fn relic_discovery_line(
    data: &GameData,
    floor: &crate::data::TowerFloorData,
    resolved_day: u32,
) -> Option<String> {
    if floor.relic_drop_ids.is_empty() {
        return None;
    }
    let index = resolved_day as usize % floor.relic_drop_ids.len();
    let relic_id = floor.relic_drop_ids.get(index)?;
    let relic = data
        .relics
        .relics
        .iter()
        .find(|entry| &entry.id == relic_id)?;
    Some(relic.discovery_note.clone())
}

/// Records the selected named relic in the permanent archive and returns the
/// same discovery prose used by the day log. Repeated finds still make a log
/// entry but never duplicate the archive id.
pub(super) fn record_relic_discovery(
    data: &GameData,
    town: &mut crate::state::PlayerTownState,
    floor: &crate::data::TowerFloorData,
    resolved_day: u32,
) -> Option<String> {
    let line = relic_discovery_line(data, floor, resolved_day)?;
    if floor.relic_drop_ids.is_empty() {
        return None;
    }
    let index = resolved_day as usize % floor.relic_drop_ids.len();
    let relic_id = floor.relic_drop_ids.get(index)?;
    if !town.discovered_relic_ids.contains(relic_id) {
        town.discovered_relic_ids.push(relic_id.clone());
    }
    Some(line)
}

#[cfg(test)]
mod tests;
