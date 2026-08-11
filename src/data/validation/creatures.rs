//! Species and mutation validation.
use super::IdIndex;
use super::{validate_non_negative_stats, validate_reference_list};
use crate::data::types::*;

impl GameData {
    pub(super) fn validate_species(&self, ids: &IdIndex<'_>) -> Result<(), String> {
        let IdIndex {
            trait_ids,
            room_ids,
            ..
        } = ids;
        for species in &self.species.species {
            validate_non_negative_stats(&species.base_stats, &format!("species '{}'", species.id))?;
            validate_reference_list(
                &species.starting_traits,
                trait_ids,
                &format!("species '{}'.starting_traits", species.id),
            )?;
            validate_reference_list(
                &species.preferred_room_ids,
                room_ids,
                &format!("species '{}'.preferred_room_ids", species.id),
            )?;
            // `preferred_room_ids` is the decorative half of this relation —
            // only the room's `preferred_species_ids` earns
            // `preferred_species_bonus_pct`. Six species used to claim an
            // affinity the room did not grant, which reads as a working bonus
            // and is not one. Either side may be edited; they just have to
            // agree, so the mismatch is caught at load instead of never.
            for room_id in &species.preferred_room_ids {
                let Some(room) = self
                    .guild_rooms
                    .rooms
                    .iter()
                    .find(|room| &room.id == room_id)
                else {
                    continue;
                };
                if !room.preferred_species_ids.contains(&species.id) {
                    return Err(format!(
                        "species '{}' prefers room '{}', but that room does not list it in preferred_species_ids - only the room side grants the bonus.",
                        species.id, room_id
                    ));
                }
            }
            if !self
                .monster_names
                .name_pools
                .iter()
                .any(|pool| pool.species_ids.iter().any(|id| id == &species.id))
            {
                return Err(format!(
                    "species '{}' must have at least one monster name pool.",
                    species.id
                ));
            }
            // Both halves of "the player can actually end up with one of
            // these". A species needs an egg somewhere in the tower to hatch
            // from, and something that unlocks the right to hatch it; miss
            // either and the entry is prose nobody will ever read in play.
            if !self.floors.floors.iter().any(|floor| {
                floor
                    .egg_species_entries
                    .iter()
                    .any(|entry| entry.species_id == species.id)
            }) {
                return Err(format!(
                    "species '{}' is on no floor's egg_species_entries, so no egg can ever produce it.",
                    species.id
                ));
            }
            let starts_unlocked = self
                .config
                .new_game
                .starting_species_ids
                .iter()
                .any(|id| id == &species.id)
                || self
                    .config
                    .new_game
                    .starter_monsters
                    .iter()
                    .any(|starter| starter.species_id == species.id);
            let building_unlocks = self
                .buildings
                .buildings
                .iter()
                .any(|building| building.unlocks.species_ids.contains(&species.id));
            if !starts_unlocked && !building_unlocks {
                return Err(format!(
                    "species '{}' is unlocked by no building and is not a starting species, so it can never be hatched.",
                    species.id
                ));
            }
        }
        Ok(())
    }

    pub(super) fn validate_mutations(&self, ids: &IdIndex<'_>) -> Result<(), String> {
        let IdIndex {
            trait_ids,
            species_ids,
            ..
        } = ids;
        for mutation in &self.mutations.mutations {
            if !species_ids.contains(mutation.source_species_id.as_str()) {
                return Err(format!(
                    "mutation '{}' references unknown source species '{}'.",
                    mutation.id, mutation.source_species_id
                ));
            }
            if !species_ids.contains(mutation.target_species_id.as_str()) {
                return Err(format!(
                    "mutation '{}' references unknown target species '{}'.",
                    mutation.id, mutation.target_species_id
                ));
            }
            validate_reference_list(
                &mutation.required_trait_ids,
                trait_ids,
                &format!("mutation '{}'.required_trait_ids", mutation.id),
            )?;
            validate_reference_list(
                &mutation.granted_trait_ids,
                trait_ids,
                &format!("mutation '{}'.granted_trait_ids", mutation.id),
            )?;
            if mutation.event_text.trim().is_empty() {
                return Err(format!(
                    "mutation '{}' must contain event_text.",
                    mutation.id
                ));
            }
            if mutation.source_species_id == mutation.target_species_id {
                return Err(format!(
                    "mutation '{}' turns '{}' into itself.",
                    mutation.id, mutation.source_species_id
                ));
            }
        }
        self.validate_mutation_chains()?;
        let reachable = self.reachable_trait_states();
        self.validate_mutation_traits_are_reachable(&reachable)?;
        self.validate_mutation_exits_are_satisfiable(&reachable)?;
        self.validate_mutation_exits_are_ordered(&reachable)?;
        self.validate_every_trait_is_reachable(&reachable)
    }

    /// Every `(species, traits)` a companion can ever stand in.
    ///
    /// `try_apply_mutation` adds the target species' `starting_traits` *and* the
    /// mutation's `granted_trait_ids` on top of what she already carries, so
    /// traits accumulate along a lineage and a companion's set depends on the
    /// whole route that brought her there, not on her current species.
    fn reachable_trait_states(&self) -> Vec<(String, Vec<String>)> {
        let mut reachable: Vec<(String, Vec<String>)> = self
            .species
            .species
            .iter()
            .map(|species| (species.id.clone(), sorted(&species.starting_traits)))
            .collect();

        // Each mutation adds at most one new state per existing state, and the
        // graph is a strictly ascending tree (checked above), so this settles.
        let mut index = 0;
        while index < reachable.len() {
            let (species_id, traits) = reachable[index].clone();
            index += 1;
            for mutation in &self.mutations.mutations {
                if mutation.source_species_id != species_id
                    || !mutation
                        .required_trait_ids
                        .iter()
                        .all(|trait_id| traits.contains(trait_id))
                {
                    continue;
                }
                let Some(target) = self
                    .species
                    .species
                    .iter()
                    .find(|species| species.id == mutation.target_species_id)
                else {
                    continue;
                };
                let mut next = traits.clone();
                next.extend(target.starting_traits.iter().cloned());
                next.extend(mutation.granted_trait_ids.iter().cloned());
                next.sort();
                next.dedup();
                let state = (target.id.clone(), next);
                if !reachable.contains(&state) {
                    reachable.push(state);
                }
            }
        }

        reachable
    }

    /// A trait no companion can ever hold is content that cannot fire.
    ///
    /// A trait is only ever handed out by a species' `starting_traits` or a
    /// mutation's `granted_trait_ids`, and every mutation here grants the trait
    /// its own target species already starts with — so a trait belongs to a
    /// species or it belongs to nobody. `calming_presence` belonged to nobody
    /// for the game's whole life while five pieces of content paid for it: two
    /// guild rooms listed it as preferred, three guest contracts wanted it, and
    /// `contract_depth_score` read it as a companion who settles a room. All of
    /// that was written, priced, and unreachable, and nothing said so because
    /// every consumer of a trait id checks it against `traits.json`, which had
    /// the trait — the question none of them asked is whether anyone can hold
    /// it.
    fn validate_every_trait_is_reachable(
        &self,
        reachable: &[(String, Vec<String>)],
    ) -> Result<(), String> {
        for trait_data in &self.traits.traits {
            if !reachable
                .iter()
                .any(|(_, traits)| traits.contains(&trait_data.id))
            {
                return Err(format!(
                    "trait '{}' is authored but no species starts with it and no mutation grants it, so no companion can ever hold it.",
                    trait_data.id
                ));
            }
        }
        Ok(())
    }

    /// A mutation may only require traits a companion standing at its source
    /// species could actually be holding.
    ///
    /// Because traits accumulate along a lineage, the requirement is easy to
    /// author against the
    /// wrong set: `golemkin_warden -> gargoyle_stairwarden` needs `commanding`
    /// and `resilient`, and of the two ways to become a golemkin only the
    /// `minotaur_porter` route supplies `resilient` — the common
    /// slime/residue route never does. The mutation is one edit away from being
    /// unreachable with nothing to say so, which is how
    /// `corekeeper_sending_vigil` shipped permanently unfulfillable.
    ///
    /// Checks every mutation's requirement against the lineage states in
    /// [`Self::reachable_trait_states`].
    fn validate_mutation_traits_are_reachable(
        &self,
        reachable: &[(String, Vec<String>)],
    ) -> Result<(), String> {
        for mutation in &self.mutations.mutations {
            let satisfiable = reachable.iter().any(|(species_id, traits)| {
                species_id == &mutation.source_species_id
                    && mutation
                        .required_trait_ids
                        .iter()
                        .all(|trait_id| traits.contains(trait_id))
            });
            if !satisfiable {
                return Err(format!(
                    "mutation '{}' requires {:?}, which no companion who has become '{}' can ever hold.",
                    mutation.id, mutation.required_trait_ids, mutation.source_species_id
                ));
            }
        }
        Ok(())
    }

    /// A species that can mutate must let *every* route into it mutate.
    ///
    /// [`Self::validate_mutation_traits_are_reachable`] asks whether some
    /// lineage can take a given exit; this asks the other half, and it is the
    /// half that goes wrong. `golemkin_warden` had exactly one exit, needing
    /// `commanding` **and** `resilient`, which only the `minotaur_porter` route
    /// supplies — so the two other ways of becoming a golemkin (hatched from an
    /// egg, or grown up the slime/residue chain, which is most of the roster)
    /// stood at a species the game visibly mutates and could never mutate
    /// again. Corruption kept climbing for the rest of the campaign and nothing
    /// above 100 meant anything to them, which is how a day-365 roster came to
    /// read 18 golemkin out of 20.
    ///
    /// A species with no exits at all is fine — that is a terminal form, and
    /// four of them are deliberate.
    fn validate_mutation_exits_are_satisfiable(
        &self,
        reachable: &[(String, Vec<String>)],
    ) -> Result<(), String> {
        for (species_id, traits) in reachable {
            let exits: Vec<_> = self
                .mutations
                .mutations
                .iter()
                .filter(|mutation| &mutation.source_species_id == species_id)
                .collect();
            if exits.is_empty() {
                continue;
            }
            if exits.iter().any(|mutation| {
                mutation
                    .required_trait_ids
                    .iter()
                    .all(|trait_id| traits.contains(trait_id))
            }) {
                continue;
            }
            let exit_ids: Vec<&str> = exits.iter().map(|mutation| mutation.id.as_str()).collect();
            return Err(format!(
                "a companion who reaches '{species_id}' holding {traits:?} can take none of its mutations {exit_ids:?}, so the tower is finished with her while it is still changing everyone else."
            ));
        }
        Ok(())
    }

    /// When a companion qualifies for more than one exit, `try_apply_mutation`
    /// takes the **first in list order** — so a dearer exit listed above a
    /// cheaper one makes the cheaper one dead for everybody who can take both,
    /// and nothing else in the data says so.
    ///
    /// `golemkin_warden` has two: the stair at 100 corruption and the warm room
    /// at 190. A porter-descended golemkin carries the traits for both, so the
    /// order they are authored in is the whole difference between her turning to
    /// stone and her going down to the clutches.
    fn validate_mutation_exits_are_ordered(
        &self,
        reachable: &[(String, Vec<String>)],
    ) -> Result<(), String> {
        for (species_id, traits) in reachable {
            let qualifying: Vec<_> = self
                .mutations
                .mutations
                .iter()
                .filter(|mutation| {
                    &mutation.source_species_id == species_id
                        && mutation
                            .required_trait_ids
                            .iter()
                            .all(|trait_id| traits.contains(trait_id))
                })
                .collect();
            let Some(first) = qualifying.first() else {
                continue;
            };
            if let Some(cheaper) = qualifying
                .iter()
                .find(|mutation| mutation.minimum_corruption < first.minimum_corruption)
            {
                return Err(format!(
                    "mutation '{}' costs {} and is authored above '{}' at {}, so a companion at '{}' who qualifies for both can never take the cheaper one.",
                    first.id,
                    first.minimum_corruption,
                    cheaper.id,
                    cheaper.minimum_corruption,
                    species_id
                ));
            }
        }
        Ok(())
    }

    /// Corruption only ever climbs, and `try_apply_mutation` runs every day, so
    /// the mutation graph has to be a strictly ascending tree.
    ///
    /// A cycle would flip a companion between two species forever. A step that
    /// costs no more corruption than the step feeding it fires on the same day
    /// as its own source, so the species in between never exists in play — the
    /// chain reads as three forms in the data and shows the player one.
    fn validate_mutation_chains(&self) -> Result<(), String> {
        for mutation in &self.mutations.mutations {
            for feeder in &self.mutations.mutations {
                if feeder.target_species_id != mutation.source_species_id {
                    continue;
                }
                if feeder.source_species_id == mutation.target_species_id {
                    return Err(format!(
                        "mutations '{}' and '{}' form a cycle between '{}' and '{}'.",
                        feeder.id, mutation.id, feeder.source_species_id, feeder.target_species_id
                    ));
                }
                if mutation.minimum_corruption <= feeder.minimum_corruption {
                    return Err(format!(
                        "mutation '{}' needs more corruption than '{}' that feeds it, or '{}' never exists in play.",
                        mutation.id, feeder.id, mutation.source_species_id
                    ));
                }
            }
        }
        Ok(())
    }
}

fn sorted(traits: &[String]) -> Vec<String> {
    let mut sorted = traits.to_vec();
    sorted.sort();
    sorted.dedup();
    sorted
}

#[cfg(test)]
mod tests;
