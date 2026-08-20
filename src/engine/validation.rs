//! Validation helpers for runtime state loaded from save data.

use std::collections::HashSet;

use crate::data::GameData;
use crate::state::{CompanionJobState, EggState, GameState};

/// Repairs a loaded save whose `#[serde(default)]` fields came back as zero.
///
/// Every state struct is `#[serde(default)]` so an older save keeps loading —
/// which is right, and is also how a save can arrive holding a value that is
/// structurally valid and functionally fatal. `party_size` and `town_job_limit`
/// are the two that matter: both gate an assignment with `count >= limit`, so a
/// defaulted **zero** does not mean "no limit", it means *nobody may ever be
/// sent on an expedition or given a guild-room shift again*. The save loads,
/// `validate_game_state_references` passes it, and the campaign is left able to
/// end days and nothing else.
///
/// Zero is never a legitimate value for either — `config.new_game` authors both
/// — so a zero is read as "this save predates the field" and the configured
/// baseline is restored. Anything non-zero is left exactly as it is, because
/// `town_job_limit` grows past its baseline through
/// `passive_modifiers.town_job_limit_flat` and must not be clamped back down.
///
/// This is the same shape as `reconcile_resolution_against` in
/// `game/settings.rs`, which repairs a saved display mode for exactly the same
/// reason. The constraint was enforced on the settings file and not on the save.
pub fn reconcile_game_state_after_load(data: &GameData, game_state: &mut GameState) {
    let new_game = &data.config.new_game;
    if game_state.town.party_size == 0 {
        game_state.town.party_size = new_game.party_size;
    }
    if game_state.town.town_job_limit == 0 {
        game_state.town.town_job_limit = new_game.town_job_limit;
    }

    // The same trap one level down. `egg_quality_rank` never returns below 1 and
    // a new companion is created at 1, so rank zero is not a rank the game can
    // produce — it is a save that predates the field. Left alone it is quietly
    // ruinous for that companion: `evaluate_contract_eligibility` compares
    // `rank < minimum.max(1)`, so she fails **every** contract; the same
    // comparison in `floor_roster_gate_report` means she satisfies no floor's
    // roster gate; and `active_patron_tier_for_room` finds no tier she qualifies
    // for, so every shift she works is paid at the understrength rate.
    for monster in &mut game_state.monsters {
        if monster.quality_rank == 0 {
            monster.quality_rank = 1;
        }
    }
}

pub fn validate_game_state_references(
    data: &GameData,
    game_state: &GameState,
) -> Result<(), String> {
    let building_ids = collect_ids(
        data.buildings
            .buildings
            .iter()
            .map(|entry| entry.id.as_str()),
    );
    let room_ids = collect_ids(data.guild_rooms.rooms.iter().map(|entry| entry.id.as_str()));
    let floor_ids = collect_ids(data.floors.floors.iter().map(|entry| entry.id.as_str()));
    let species_ids = collect_ids(data.species.species.iter().map(|entry| entry.id.as_str()));
    let mission_ids = collect_ids(data.missions.missions.iter().map(|entry| entry.id.as_str()));
    let trait_ids = collect_ids(data.traits.traits.iter().map(|entry| entry.id.as_str()));
    let patron_tier_ids = collect_ids(
        data.patron_tiers
            .patron_tiers
            .iter()
            .map(|entry| entry.id.as_str()),
    );
    let event_ids = collect_ids(data.events.events.iter().map(|entry| entry.id.as_str()));
    let relic_ids = collect_ids(data.relics.relics.iter().map(|entry| entry.id.as_str()));
    let monster_ids = collect_ids(game_state.monsters.iter().map(|entry| entry.id.as_str()));

    validate_reference_list(
        &game_state.town.constructed_building_ids,
        &building_ids,
        "save town.constructed_building_ids",
    )?;
    validate_reference_list(
        &game_state.town.unlocked_room_ids,
        &room_ids,
        "save town.unlocked_room_ids",
    )?;
    validate_reference_list(
        &game_state.town.unlocked_floor_ids,
        &floor_ids,
        "save town.unlocked_floor_ids",
    )?;
    validate_reference_list(
        &game_state.town.unlocked_species_ids,
        &species_ids,
        "save town.unlocked_species_ids",
    )?;
    validate_reference_list(
        &game_state.town.patron_tiers,
        &patron_tier_ids,
        "save town.patron_tiers",
    )?;
    validate_reference_list(
        &game_state.town.discovered_relic_ids,
        &relic_ids,
        "save town.discovered_relic_ids",
    )?;

    for situation in &game_state.town.active_situations {
        if !event_ids.contains(situation.event_id.as_str()) {
            return Err(format!(
                "active situation '{}' references unknown event '{}'.",
                situation.label, situation.event_id
            ));
        }
    }

    for monster in &game_state.monsters {
        if !species_ids.contains(monster.species_id.as_str()) {
            return Err(format!(
                "monster '{}' references unknown species '{}'.",
                monster.name, monster.species_id
            ));
        }
        validate_reference_list(
            &monster.trait_ids,
            &trait_ids,
            &format!("save monster '{}'.trait_ids", monster.id),
        )?;

        match &monster.current_job {
            CompanionJobState::GuildJob { room_id } => {
                if !room_ids.contains(room_id.as_str()) {
                    return Err(format!(
                        "monster '{}' is assigned to unknown room '{}'.",
                        monster.name, room_id
                    ));
                }
            }
            CompanionJobState::OnExpedition { expedition_id } => {
                let Some(expedition) = &game_state.active_expedition else {
                    return Err(format!(
                        "monster '{}' is marked on expedition but no active expedition exists.",
                        monster.name
                    ));
                };
                if &expedition.expedition_id != expedition_id {
                    return Err(format!(
                        "monster '{}' is assigned to expedition '{}', but active expedition is '{}'.",
                        monster.name, expedition_id, expedition.expedition_id
                    ));
                }
                if !expedition
                    .assigned_monster_ids
                    .iter()
                    .any(|assigned_id| assigned_id == &monster.id)
                {
                    return Err(format!(
                        "monster '{}' is marked on expedition but is missing from the active expedition roster.",
                        monster.name
                    ));
                }
            }
            CompanionJobState::Idle | CompanionJobState::Resting => {}
        }
    }

    for egg in &game_state.egg_inventory {
        validate_egg_references(&species_ids, &floor_ids, egg)?;
    }

    for request in &game_state.active_contracts {
        if !room_ids.contains(request.requested_room_id.as_str()) {
            return Err(format!(
                "contract '{}' references unknown room '{}'.",
                request.request_id, request.requested_room_id
            ));
        }
        validate_reference_list(
            &request.required_species_ids,
            &species_ids,
            &format!(
                "save contract '{}'.required_species_ids",
                request.request_id
            ),
        )?;
        if let Some(monster_id) = &request.assigned_monster_id {
            if !monster_ids.contains(monster_id.as_str()) {
                return Err(format!(
                    "contract '{}' references missing assigned monster '{}'.",
                    request.request_id, monster_id
                ));
            }
        }
    }

    if let Some(expedition) = &game_state.active_expedition {
        if !floor_ids.contains(expedition.floor_id.as_str()) {
            return Err(format!(
                "active expedition references unknown floor '{}'.",
                expedition.floor_id
            ));
        }
        if !mission_ids.contains(expedition.mission_id.as_str()) {
            return Err(format!(
                "active expedition references unknown mission '{}'.",
                expedition.mission_id
            ));
        }
        validate_reference_list(
            &expedition.assigned_monster_ids,
            &monster_ids,
            "save active_expedition.assigned_monster_ids",
        )?;
        for monster_id in &expedition.assigned_monster_ids {
            let Some(monster) = game_state
                .monsters
                .iter()
                .find(|monster| &monster.id == monster_id)
            else {
                continue;
            };
            if !matches!(
                &monster.current_job,
                CompanionJobState::OnExpedition { expedition_id }
                    if expedition_id == &expedition.expedition_id
            ) {
                return Err(format!(
                    "active expedition lists monster '{}' but that monster is not assigned back to the active expedition.",
                    monster.name
                ));
            }
        }
    }

    Ok(())
}

fn validate_egg_references(
    species_ids: &HashSet<&str>,
    floor_ids: &HashSet<&str>,
    egg: &EggState,
) -> Result<(), String> {
    // `tower_core` used to be special-cased here because the founding egg was
    // stamped with a place that did not exist. Band 5 built it, at depth 25, so
    // the id now resolves like any other floor and the exemption is gone.
    if !floor_ids.contains(egg.source_floor_id.as_str()) {
        return Err(format!(
            "egg '{}' references unknown source floor '{}'.",
            egg.id, egg.source_floor_id
        ));
    }

    validate_reference_list(
        &egg.possible_species_ids,
        species_ids,
        &format!("save egg '{}'.possible_species_ids", egg.id),
    )?;

    if let Some(selected_species_id) = &egg.selected_species_id {
        if !species_ids.contains(selected_species_id.as_str()) {
            return Err(format!(
                "egg '{}' references unknown selected species '{}'.",
                egg.id, selected_species_id
            ));
        }
        if !egg
            .possible_species_ids
            .iter()
            .any(|entry| entry == selected_species_id)
        {
            return Err(format!(
                "egg '{}' selected species '{}' is not in possible_species_ids.",
                egg.id, selected_species_id
            ));
        }
    }

    Ok(())
}

fn validate_reference_list(
    ids: &[String],
    known_ids: &HashSet<&str>,
    label: &str,
) -> Result<(), String> {
    for id in ids {
        if !known_ids.contains(id.as_str()) {
            return Err(format!("{label} references unknown id '{id}'."));
        }
    }

    Ok(())
}

fn collect_ids<'a, I>(ids: I) -> HashSet<&'a str>
where
    I: Iterator<Item = &'a str>,
{
    ids.collect()
}

#[cfg(test)]
mod validation_tests;
