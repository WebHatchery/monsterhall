//! Internal progression module.

use super::*;

/// What a day in this room leaves on the companion.
///
/// The room's share is authored data now. It used to name `packroom_annex`
/// outright and give every other tier-3 room 1 by side effect, which meant a
/// room's exposure to the tower followed its price rather than its purpose, and
/// a new corruption room would have had to be tier 3 to be dangerous at all.
pub fn guild_job_instability_gain(
    room: &crate::data::GuildRoomData,
    monster: &CompanionState,
) -> u32 {
    let mut gain = room.shift_instability_gain;

    if monster
        .trait_ids
        .iter()
        .any(|trait_id| trait_id == "corruption_tuned")
    {
        gain += 1;
    }

    gain
}

pub fn apply_guild_job_progression(
    monster: &mut CompanionState,
    room: &crate::data::GuildRoomData,
    is_guest_booking: bool,
    charm_training_flat: i32,
) -> Option<String> {
    let actual_work_history_gains = roll_work_history_gains(room);
    let mut eligible_skill_ids = skill_ids_from_work_history_gains(&actual_work_history_gains)
        .into_iter()
        .filter(|skill_id| {
            room.trained_skill_ids
                .iter()
                .any(|trained| trained == skill_id)
        })
        .collect::<Vec<_>>();
    if should_gain_charm(
        room,
        &actual_work_history_gains,
        is_guest_booking,
        charm_training_flat,
    ) {
        eligible_skill_ids.push("charm".to_owned());
    }
    let mut gained_skills = Vec::new();
    if !eligible_skill_ids.is_empty() {
        let primary_index = gen_range(0, eligible_skill_ids.len());
        let primary_skill_id = eligible_skill_ids.remove(primary_index);
        if increment_skill(&mut monster.skills, &primary_skill_id, 1) {
            gained_skills.push(format!("{} +1", format_skill_name(&primary_skill_id)));
        }
    }

    if !eligible_skill_ids.is_empty() && gen_range(0, 100) < 40 {
        let secondary_index = gen_range(0, eligible_skill_ids.len());
        let secondary_skill_id = eligible_skill_ids.remove(secondary_index);
        if increment_skill(&mut monster.skills, &secondary_skill_id, 1) {
            gained_skills.push(format!("{} +1", format_skill_name(&secondary_skill_id)));
        }
    }

    apply_work_history_gains(&mut monster.work_history, &actual_work_history_gains);
    let history_summary = summarize_work_history_gains(&actual_work_history_gains);

    if gained_skills.is_empty() && history_summary == "no tracked work" {
        None
    } else if gained_skills.is_empty() {
        Some(format!(
            "{} handled {} work. History: {}.",
            monster.name, room.name, history_summary
        ))
    } else {
        Some(format!(
            "{} handled {} work. Skills: {}. History: {}.",
            monster.name,
            room.name,
            gained_skills.join(", "),
            history_summary
        ))
    }
}

/// Whether this shift taught the companion anything about charm.
///
/// The odds live in `guild_rooms.json` now. They used to be a `match` on room id
/// here — the last of the room-behaviour tables still hardcoded — which meant a
/// newly authored room got its charm training from whether it happened to name a
/// required building, and the guild-hall card could not quote a number that was
/// not data.
///
/// `charm_training_flat` is the town's contribution: six buildings advertise it
/// in their tooltip and the aggregate has always summed it, but nothing read the
/// sum, so a Nursery Habitat trained exactly as much charm as an empty lot. It
/// is percentage points on the room's own odds.
pub fn should_gain_charm(
    room: &crate::data::GuildRoomData,
    gains: &crate::data::CompanionWorkHistoryProgressionData,
    is_guest_booking: bool,
    charm_training_flat: i32,
) -> bool {
    let has_tracked_history = gains.scouting_runs > 0
        || gains.guard_duties > 0
        || gains.hospitality_jobs > 0
        || gains.craft_jobs > 0
        || gains.recovery_shifts > 0;
    if !has_tracked_history {
        return false;
    }

    let chance_pct = charm_training_chance_pct(room, is_guest_booking);

    // A room that never teaches charm is not taught it by architecture either —
    // the town bonus improves lessons that already happen. This also keeps the
    // RNG stream exactly the length it was when these odds were a `match`.
    if chance_pct == 0 {
        return false;
    }
    let chance_pct = (chance_pct as i32 + charm_training_flat).clamp(0, 100);
    gen_range(0, 100) < chance_pct
}

/// A room's authored charm odds for the kind of shift being worked.
pub fn charm_training_chance_pct(room: &crate::data::GuildRoomData, is_guest_booking: bool) -> u32 {
    if is_guest_booking {
        room.charm_training_booking_chance_pct
    } else {
        room.charm_training_chance_pct
    }
}

pub fn skill_ids_from_work_history_gains(
    gains: &crate::data::CompanionWorkHistoryProgressionData,
) -> Vec<String> {
    let mut skill_ids = Vec::new();

    if gains.scouting_runs > 0 {
        skill_ids.push("scouting".to_owned());
        skill_ids.push("navigation".to_owned());
    }
    if gains.guard_duties > 0 {
        skill_ids.push("guarding".to_owned());
        skill_ids.push("strength".to_owned());
    }
    if gains.hospitality_jobs > 0 {
        skill_ids.push("hospitality".to_owned());
    }
    if gains.craft_jobs > 0 {
        skill_ids.push("crafting".to_owned());
        skill_ids.push("strength".to_owned());
    }
    // A shift spent nursing someone back teaches recovery; a shift spent
    // closing a booking teaches bargaining. Both are inert until a room lists
    // the skill in `trained_skill_ids` — this list is filtered by that — so
    // adding them here turns nothing on by itself.
    if gains.recovery_shifts > 0 {
        skill_ids.push("recovery".to_owned());
    }
    if gains.contracts_completed > 0 {
        skill_ids.push("bargaining".to_owned());
    }
    if gains.hatchery_assists > 0 {
        skill_ids.push("arcana".to_owned());
    }

    skill_ids
}

pub fn apply_work_history_gains(
    history: &mut CompanionWorkHistoryState,
    gains: &crate::data::CompanionWorkHistoryProgressionData,
) {
    history.scouting_runs = history.scouting_runs.saturating_add(gains.scouting_runs);
    history.guard_duties = history.guard_duties.saturating_add(gains.guard_duties);
    history.hospitality_jobs = history
        .hospitality_jobs
        .saturating_add(gains.hospitality_jobs);
    history.craft_jobs = history.craft_jobs.saturating_add(gains.craft_jobs);
    history.contracts_completed = history
        .contracts_completed
        .saturating_add(gains.contracts_completed);
    history.recovery_shifts = history
        .recovery_shifts
        .saturating_add(gains.recovery_shifts);
    history.hatchery_assists = history
        .hatchery_assists
        .saturating_add(gains.hatchery_assists);
}

/// Rolls what a shift in `room` actually banked.
///
/// The odds live in `guild_rooms.json` now — they used to be a `match` on room
/// id here, which is why the guild-hall preview could only quote the ceiling.
/// Categories are rolled in the field order of `CompanionWorkHistoryProgressionData`.
pub fn roll_work_history_gains(
    room: &crate::data::GuildRoomData,
) -> crate::data::CompanionWorkHistoryProgressionData {
    let max = &room.work_history_gains;
    let chance = &room.work_history_gain_chance_pct;

    crate::data::CompanionWorkHistoryProgressionData {
        scouting_runs: roll_binary_gain(max.scouting_runs, chance.scouting_runs),
        guard_duties: roll_binary_gain(max.guard_duties, chance.guard_duties),
        hospitality_jobs: roll_binary_gain(max.hospitality_jobs, chance.hospitality_jobs),
        craft_jobs: roll_binary_gain(max.craft_jobs, chance.craft_jobs),
        contracts_completed: roll_binary_gain(max.contracts_completed, chance.contracts_completed),
        recovery_shifts: roll_binary_gain(max.recovery_shifts, chance.recovery_shifts),
        hatchery_assists: roll_binary_gain(max.hatchery_assists, chance.hatchery_assists),
    }
}

/// A category the room cannot bank, or never banks, costs no randomness — the
/// RNG stream has to stay exactly as long as it was when these odds were a
/// hardcoded `match`, or every seeded simulation shifts underneath us.
pub fn roll_binary_gain(max_gain: u32, chance_pct: u32) -> u32 {
    if max_gain == 0 || chance_pct == 0 {
        return 0;
    }

    if gen_range(0, 100) < chance_pct {
        1
    } else {
        0
    }
}

pub fn summarize_work_history_gains(
    gains: &crate::data::CompanionWorkHistoryProgressionData,
) -> String {
    let mut parts = Vec::new();

    if gains.scouting_runs > 0 {
        parts.push(format!("scouting runs +{}", gains.scouting_runs));
    }
    if gains.guard_duties > 0 {
        parts.push(format!("guarding +{}", gains.guard_duties));
    }
    if gains.hospitality_jobs > 0 {
        parts.push(format!("hospitality +{}", gains.hospitality_jobs));
    }
    if gains.craft_jobs > 0 {
        parts.push(format!("crafting +{}", gains.craft_jobs));
    }
    if gains.contracts_completed > 0 {
        parts.push(format!(
            "completed contracts +{}",
            gains.contracts_completed
        ));
    }
    if gains.recovery_shifts > 0 {
        parts.push(format!("recovery +{}", gains.recovery_shifts));
    }
    if gains.hatchery_assists > 0 {
        parts.push(format!("hatchery assists +{}", gains.hatchery_assists));
    }

    if parts.is_empty() {
        "no tracked work".to_owned()
    } else {
        parts.join(", ")
    }
}

pub fn increment_skill(skills: &mut CompanionSkillState, skill_id: &str, gain: u32) -> bool {
    match skill_id {
        "scouting" => {
            skills.scouting = skills.scouting.saturating_add(gain);
            true
        }
        "guarding" => {
            skills.guarding = skills.guarding.saturating_add(gain);
            true
        }
        "hospitality" => {
            skills.hospitality = skills.hospitality.saturating_add(gain);
            true
        }
        "crafting" => {
            skills.crafting = skills.crafting.saturating_add(gain);
            true
        }
        "charm" => {
            skills.charm = skills.charm.saturating_add(gain);
            true
        }
        "recovery" => {
            skills.recovery = skills.recovery.saturating_add(gain);
            true
        }
        "bargaining" => {
            skills.bargaining = skills.bargaining.saturating_add(gain);
            true
        }
        "navigation" => {
            skills.navigation = skills.navigation.saturating_add(gain);
            true
        }
        "arcana" => {
            skills.arcana = skills.arcana.saturating_add(gain);
            true
        }
        "strength" => {
            skills.strength = skills.strength.saturating_add(gain);
            true
        }
        _ => false,
    }
}

pub fn companion_skill_value(skills: &CompanionSkillState, skill_id: &str) -> u32 {
    match skill_id {
        "scouting" => skills.scouting,
        "guarding" => skills.guarding,
        "hospitality" => skills.hospitality,
        "crafting" => skills.crafting,
        "charm" => skills.charm,
        "recovery" => skills.recovery,
        "bargaining" => skills.bargaining,
        "navigation" => skills.navigation,
        "arcana" => skills.arcana,
        "strength" => skills.strength,
        _ => 0,
    }
}

pub fn format_skill_name(skill_id: &str) -> &'static str {
    match skill_id {
        "scouting" => "Scouting",
        "guarding" => "Guarding",
        "hospitality" => "Hospitality",
        "crafting" => "Crafting",
        "charm" => "Charm",
        "recovery" => "Recovery",
        "bargaining" => "Bargaining",
        "navigation" => "Navigation",
        "arcana" => "Arcana",
        "strength" => "Strength",
        _ => "Unknown",
    }
}

pub fn expedition_corruption_gain(
    floor: &crate::data::TowerFloorData,
    mission: &crate::data::MissionData,
    monster: &CompanionState,
) -> u32 {
    let mut gain = 0;

    if mission.reward_focus == "residue" {
        gain += 6;
    } else if floor.depth >= 3 {
        gain += 1;
    }

    if monster
        .trait_ids
        .iter()
        .any(|trait_id| trait_id == "corruption_tuned")
    {
        gain += 1;
    }

    gain
}

pub fn try_apply_mutation(data: &GameData, monster: &mut CompanionState) -> Option<String> {
    let mutation = data.mutations.mutations.iter().find(|mutation| {
        mutation.source_species_id == monster.species_id
            && monster.corruption >= mutation.minimum_corruption
            && mutation
                .required_trait_ids
                .iter()
                .all(|trait_id| monster.trait_ids.contains(trait_id))
    })?;

    let source_species = data
        .species
        .species
        .iter()
        .find(|species| species.id == mutation.source_species_id)?;
    let target_species = data
        .species
        .species
        .iter()
        .find(|species| species.id == mutation.target_species_id)?;

    monster.stats.power += target_species.base_stats.power - source_species.base_stats.power;
    monster.stats.charm += target_species.base_stats.charm - source_species.base_stats.charm;
    monster.stats.endurance +=
        target_species.base_stats.endurance - source_species.base_stats.endurance;
    monster.stats.instinct +=
        target_species.base_stats.instinct - source_species.base_stats.instinct;
    monster.species_id = target_species.id.clone();
    add_missing_traits(&mut monster.trait_ids, &target_species.starting_traits);
    add_missing_traits(&mut monster.trait_ids, &mutation.granted_trait_ids);

    Some(
        mutation
            .event_text
            .replace("{name}", &monster.name)
            .replace("{target_species}", &target_species.name),
    )
}

pub fn add_missing_traits(target: &mut Vec<String>, source: &[String]) {
    for trait_id in source {
        if !target.contains(trait_id) {
            target.push(trait_id.clone());
        }
    }
}
