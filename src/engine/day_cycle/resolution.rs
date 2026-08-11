use super::*;

/// Runs one day and returns what happened.
///
/// Note the difference between the two narrative lists. `roster_updates` is the
/// day's work summary and lives only on the Day Results screen, in a box that
/// holds about seven lines; `event_lines` is extended into `game_state.event_log`
/// at the end of this function, so it is the guild's permanent record and the
/// journal can scroll it. A mutation belongs in the second: a companion changing
/// species is one-time and irreversible, and reporting it only in the work
/// summary meant that with a full roster the announcement was clipped away and
/// then never written down. The player would simply find a different species on
/// the roster with nothing anywhere to say when or why.
pub fn resolve_day(data: &GameData, game_state: &mut GameState) -> DayResolutionSummary {
    let resolved_day = game_state.current_day;
    if let Some(failure) = &game_state.campaign_failure {
        return DayResolutionSummary {
            resolved_day,
            debt_updates: vec![failure.reason.clone()],
            event_lines: vec![failure.reason.clone()],
            ..DayResolutionSummary::default()
        };
    }
    let mut pending_egg_rewards: Vec<(String, Vec<EggSpeciesEntryData>, u32, u32)> = Vec::new();
    let mut summary = DayResolutionSummary {
        resolved_day,
        guild_job_gold: 0,
        contract_gold: 0,
        guild_job_arcane_residue: 0,
        expedition_prep_gold: 0,
        expedition_prep_materials: 0,
        expedition_prep_arcane_residue: 0,
        expedition_prep_shortfall: 0,
        expedition_materials: 0,
        expedition_arcane_residue: 0,
        expedition_eggs: 0,
        expedition_relics: 0,
        expedition_successes: 0,
        expedition_failures: 0,
        upkeep_wage_gold: 0,
        upkeep_cleaning_gold: 0,
        upkeep_maintenance_gold: 0,
        upkeep_gold: 0,
        upkeep_shortfall: 0,
        special_event_gold_delta: 0,
        special_event_count: 0,
        contracts_generated: 0,
        contracts_rejected: 0,
        contracts_completed: 0,
        contracts_failed: 0,
        contracts_expired: 0,
        contracts_declined: 0,
        special_event_lines: Vec::new(),
        debt_updates: Vec::new(),
        contract_updates: Vec::new(),
        event_lines: Vec::new(),
        roster_updates: Vec::new(),
    };

    // Quoted to the player on Town Overview before they ended the day, so it is
    // what they must be charged.
    let upkeep_forecast = preview_upkeep(data, game_state);
    summary
        .debt_updates
        .extend(tick_town_situations(game_state));
    let building_bonus = collect_building_modifiers(data, game_state);
    let active_expedition = game_state.active_expedition.clone();
    let contract_resolution = resolve_contracts(
        data,
        game_state,
        &mut summary.guild_job_gold,
        &mut summary.contract_gold,
        &mut summary.guild_job_arcane_residue,
        &mut summary.contract_updates,
        &mut summary.event_lines,
        &mut summary.roster_updates,
    );
    let guest_serviced_monster_ids = contract_resolution.serviced_monster_ids;
    summary.contracts_generated += contract_resolution.generated_follow_ups;
    summary.contracts_completed = contract_resolution.completed;
    summary.contracts_failed = contract_resolution.failed;
    summary.contracts_expired = contract_resolution.expired;
    summary.contracts_declined = contract_resolution.declined;

    let active_expedition_context = active_expedition.as_ref().and_then(|expedition| {
        let floor = data
            .floors
            .floors
            .iter()
            .find(|entry| entry.id == expedition.floor_id)?;
        let mission = data
            .missions
            .missions
            .iter()
            .find(|entry| entry.id == expedition.mission_id)?;
        let party = game_state
            .monsters
            .iter()
            .filter(|monster| {
                expedition
                    .assigned_monster_ids
                    .iter()
                    .any(|id| id == &monster.id)
                    && matches!(monster.current_job, CompanionJobState::OnExpedition { .. })
            })
            .collect::<Vec<_>>();
        if party.is_empty() {
            return None;
        }
        let depth_profile = expedition_depth_profile(
            data,
            game_state,
            floor,
            mission,
            &expedition.priority,
            &party,
        );
        let plan_preview = super::previews::calculate_expedition_plan(
            data,
            game_state,
            floor,
            mission,
            &expedition.priority,
            &party,
        );
        Some((
            floor.id.clone(),
            floor.egg_species_entries.clone(),
            depth_profile,
            plan_preview,
        ))
    });

    if active_expedition_context.is_some() {
        if let Some(expedition) = &active_expedition {
            if let Some(mission) = data
                .missions
                .missions
                .iter()
                .find(|entry| entry.id == expedition.mission_id)
            {
                apply_expedition_prep_cost(game_state, &mut summary, mission);
            }
        }
    }

    let mut expedition_succeeded = None;
    if let Some((floor_id, egg_species_entries, depth_profile, plan_preview)) =
        &active_expedition_context
    {
        let shortfall_penalty = summary.expedition_prep_shortfall.saturating_mul(
            data.config
                .day_cycle
                .expedition_prep_shortfall_success_penalty,
        );
        let success_chance = plan_preview
            .success_chance_pct
            .saturating_sub(shortfall_penalty)
            .max(data.config.day_cycle.expedition_min_success_chance_pct);
        let success_roll = gen_range(0, 100) as u32;
        let succeeded = success_roll < success_chance;
        expedition_succeeded = Some(succeeded);
        if succeeded {
            summary.expedition_successes = 1;
        } else {
            summary.expedition_failures = 1;
        }
        let rewards = realized_expedition_rewards(data, plan_preview, succeeded);

        game_state.resources.tower_materials = game_state
            .resources
            .tower_materials
            .saturating_add(rewards.materials);
        game_state.resources.arcane_residue = game_state
            .resources
            .arcane_residue
            .saturating_add(rewards.arcane_residue);
        game_state.resources.relics = game_state.resources.relics.saturating_add(rewards.relics);
        pending_egg_rewards.push((
            floor_id.clone(),
            egg_species_entries.clone(),
            rewards.eggs,
            depth_profile.egg_grade_score,
        ));

        summary.expedition_materials = summary
            .expedition_materials
            .saturating_add(rewards.materials);
        summary.expedition_arcane_residue = summary
            .expedition_arcane_residue
            .saturating_add(rewards.arcane_residue);
        summary.expedition_eggs = summary.expedition_eggs.saturating_add(rewards.eggs);
        summary.expedition_relics = summary.expedition_relics.saturating_add(rewards.relics);
        if succeeded {
            if let Some(expedition) = &active_expedition {
                record_expedition_survey(data, &mut game_state.town, expedition, floor_id);
            }
            summary.event_lines.push(format!(
                "The expedition succeeded at {}% odds (rolled {}).",
                success_chance, success_roll
            ));
        } else {
            summary.event_lines.push(format!(
                "The expedition failed at {}% odds (rolled {}); the party recovered only {}% salvage and learned no safe route.",
                success_chance,
                success_roll,
                data.config.day_cycle.expedition_failure_salvage_pct
            ));
        }
        if rewards.relics > 0 {
            if let Some(floor) = data
                .floors
                .floors
                .iter()
                .find(|entry| &entry.id == floor_id)
            {
                if let Some(line) = relic_discovery_line(data, floor, resolved_day) {
                    summary.event_lines.push(line);
                }
            }
        }
    }

    for monster in &mut game_state.monsters {
        if guest_serviced_monster_ids.contains(&monster.id) {
            continue;
        }
        match monster.current_job.clone() {
            CompanionJobState::GuildJob { room_id } => {
                let Ok(preview) = preview_guild_job_for_town(
                    data,
                    &game_state.town,
                    &building_bonus,
                    monster,
                    &room_id,
                ) else {
                    summary.event_lines.push(format!(
                        "{} could not work because room assignment '{}' is invalid.",
                        monster.name, room_id
                    ));
                    continue;
                };
                let Some(room) = data
                    .guild_rooms
                    .rooms
                    .iter()
                    .find(|entry| entry.id == room_id)
                else {
                    summary.event_lines.push(format!(
                        "{} could not work because room '{}' no longer exists.",
                        monster.name, room_id
                    ));
                    continue;
                };
                let trait_modifier = collect_trait_modifiers(data, monster);
                let depth_profile = room_depth_profile_for_town(
                    &game_state.town.constructed_building_ids,
                    game_state.town.completed_project_ids.len() as u32,
                    room,
                );
                let gold_gain = preview.projected_gold;
                let residue_gain = preview.projected_arcane_residue;
                let materials_gain = preview.projected_materials;

                game_state.resources.gold += gold_gain;
                game_state.resources.arcane_residue += residue_gain;
                game_state.resources.tower_materials = game_state
                    .resources
                    .tower_materials
                    .saturating_add(materials_gain);
                summary.guild_job_gold += gold_gain;
                summary.guild_job_arcane_residue += residue_gain;

                monster.fatigue = monster.fatigue.saturating_add(
                    ((data.config.day_cycle.guild_job_fatigue + room.stamina_cost) as i32
                        + depth_profile.fatigue_delta)
                        .max(0) as u32,
                );
                let stress_delta = (data.config.day_cycle.guild_job_stress as i32
                    + trait_modifier.stress_change_flat)
                    .saturating_add(depth_profile.stress_delta)
                    .max(0) as u32;
                monster.stress = monster.stress.saturating_add(stress_delta);
                monster.injury = monster.injury.saturating_sub(
                    data.config.day_cycle.base_injury_recovery
                        + building_bonus.injury_recovery_flat.max(0) as u32,
                );
                monster.fatigue = monster.fatigue.saturating_sub(preview.recovery_bonus);
                monster.stress = monster.stress.saturating_sub(preview.recovery_bonus);
                monster.reputation = monster
                    .reputation
                    .saturating_add(preview.projected_reputation);
                let progression_update = apply_guild_job_progression(
                    monster,
                    room,
                    false,
                    building_bonus.charm_training_flat,
                );
                let corruption_gain = guild_job_instability_gain(room, monster);
                if corruption_gain > 0 {
                    monster.corruption = monster.corruption.saturating_add(corruption_gain);
                    summary.roster_updates.push(format!(
                        "{} absorbed {} instability from the {}.",
                        monster.name, corruption_gain, room.name
                    ));
                    if let Some(event_text) = select_event_text(data, "corruption", "gain", monster)
                    {
                        summary.event_lines.push(event_text);
                    }
                }
                if depth_profile.corruption_pressure > 0 {
                    monster.corruption = monster
                        .corruption
                        .saturating_add(depth_profile.corruption_pressure);
                }
                apply_monster_relationship_gain(data, monster, None, 1, 0);
                monster.current_job = CompanionJobState::Idle;

                let room_niche_label = display_room_niche(&depth_profile.niche);
                let room_profile_label = if depth_profile.upgrade_tier > 0 {
                    format!("{} tier {}", room_niche_label, depth_profile.upgrade_tier)
                } else {
                    room_niche_label.to_owned()
                };
                summary.roster_updates.push(format!(
                    "{} worked the {} as a {} job for {} gold, {} materials, {} arcane residue, and {} prep quality.",
                    monster.name,
                    room.name,
                    room_profile_label,
                    gold_gain,
                    materials_gain,
                    residue_gain,
                    preview.preparation_quality
                ));
                if let Some(progression_update) = progression_update {
                    summary.roster_updates.push(progression_update);
                }
                if let Some(mutation_text) = try_apply_mutation(data, monster) {
                    summary.event_lines.push(mutation_text);
                }

                if let Some(event_text) =
                    select_event_text(data, "Guild Jobs", "shift_resolution", monster)
                {
                    summary.event_lines.push(event_text);
                }
            }
            CompanionJobState::Resting => {
                monster.fatigue = monster
                    .fatigue
                    .saturating_sub(data.config.day_cycle.resting_fatigue_recovery);
                monster.stress = monster.stress.saturating_sub(
                    data.config.day_cycle.resting_stress_recovery
                        + building_bonus.stress_recovery_flat.max(0) as u32,
                );
                monster.injury = monster.injury.saturating_sub(
                    data.config.day_cycle.base_injury_recovery
                        + building_bonus.injury_recovery_flat.max(0) as u32,
                );
                // The one path in the game that takes instability *off* a
                // companion, and it runs before the mutation check below so a
                // day spent resting her is a day she does not change species.
                monster.corruption = monster.corruption.saturating_sub(
                    data.config
                        .day_cycle
                        .condition_effects
                        .resting_corruption_recovery,
                );
                monster.current_job = CompanionJobState::Idle;

                summary.roster_updates.push(format!(
                    "{} rested and came back steadier for tomorrow.",
                    monster.name
                ));
                if let Some(mutation_text) = try_apply_mutation(data, monster) {
                    summary.event_lines.push(mutation_text);
                }
            }
            CompanionJobState::OnExpedition { .. } => {
                if let Some(expedition) = &active_expedition {
                    let Some(floor) = data
                        .floors
                        .floors
                        .iter()
                        .find(|entry| entry.id == expedition.floor_id)
                    else {
                        summary.event_lines.push(format!(
                            "{} could not complete the expedition because floor '{}' no longer exists.",
                            monster.name, expedition.floor_id
                        ));
                        continue;
                    };
                    let Some(mission) = data
                        .missions
                        .missions
                        .iter()
                        .find(|entry| entry.id == expedition.mission_id)
                    else {
                        summary.event_lines.push(format!(
                            "{} could not complete the expedition because mission '{}' no longer exists.",
                            monster.name, expedition.mission_id
                        ));
                        continue;
                    };
                    let priority_injury_risk = priority_injury_risk(&expedition.priority);
                    if !expedition
                        .assigned_monster_ids
                        .iter()
                        .any(|assigned_id| assigned_id == &monster.id)
                    {
                        summary.event_lines.push(format!(
                            "{} was marked for an expedition but was not on the active roster list.",
                            monster.name
                        ));
                        monster.current_job = CompanionJobState::Idle;
                        continue;
                    }
                    let Some((_, _, depth_profile, plan_preview)) = &active_expedition_context
                    else {
                        summary.event_lines.push(format!(
                            "{} could not complete the expedition because no valid party plan exists.",
                            monster.name
                        ));
                        monster.current_job = CompanionJobState::Idle;
                        continue;
                    };
                    let total_success = plan_preview.success_score;

                    // Read the party's condition before the day's toll is added,
                    // so this matches the margin the planning screen quoted.
                    let safety_score = expedition_safety_score(
                        data,
                        monster,
                        mission,
                        depth_profile.injury_risk_delta,
                        priority_injury_risk,
                        total_success,
                    );

                    let trait_modifier = collect_trait_modifiers(data, monster);
                    let condition_cost_pct =
                        expedition_condition_cost_pct(data, &expedition.priority);
                    let fatigue_gain = scale_by_effectiveness(
                        data.config.day_cycle.expedition_fatigue,
                        condition_cost_pct,
                    );
                    let stress_gain = scale_by_effectiveness(
                        data.config.day_cycle.expedition_stress
                            + trait_modifier.stress_change_flat.max(0) as u32,
                        condition_cost_pct,
                    );
                    monster.fatigue = monster.fatigue.saturating_add(fatigue_gain);
                    monster.stress = monster.stress.saturating_add(stress_gain);
                    if safety_score < data.config.day_cycle.expedition_injury_threshold {
                        monster.injury = monster
                            .injury
                            .saturating_add(data.config.day_cycle.expedition_injury_amount);
                        summary.roster_updates.push(format!(
                            "{} returned from {} banged up.",
                            monster.name, floor.name
                        ));
                    } else if expedition_succeeded == Some(true) {
                        summary.roster_updates.push(format!(
                            "{} returned from {} with fresh loot.",
                            monster.name, floor.name
                        ));
                    } else {
                        summary.roster_updates.push(format!(
                            "{} returned from {} after the route broke down.",
                            monster.name, floor.name
                        ));
                    }
                    let recovery_relief =
                        if matches!(expedition.priority, ExpeditionPriority::RecoveryFocused) {
                            data.config.day_cycle.recovery_focused_corruption_relief
                        } else {
                            0
                        };
                    let corruption_gain = expedition_corruption_gain(floor, mission, monster)
                        .saturating_add(depth_profile.corruption_pressure)
                        .saturating_sub(recovery_relief);
                    if corruption_gain > 0 {
                        monster.corruption = monster.corruption.saturating_add(corruption_gain);
                        summary.roster_updates.push(format!(
                            "{} came back carrying {} instability from {}.",
                            monster.name, corruption_gain, floor.name
                        ));
                        if let Some(event_text) =
                            select_event_text(data, "corruption", "gain", monster)
                        {
                            summary.event_lines.push(event_text);
                        }
                    }

                    monster.current_job = CompanionJobState::Idle;
                    apply_monster_relationship_gain(
                        data,
                        monster,
                        None,
                        1,
                        i32::from(expedition_succeeded == Some(true)),
                    );
                    if let Some(mutation_text) = try_apply_mutation(data, monster) {
                        summary.event_lines.push(mutation_text);
                    }

                    if let Some(event_text) =
                        select_event_text(data, "expedition", "expedition_resolution", monster)
                    {
                        summary.event_lines.push(event_text);
                    }
                } else {
                    summary.event_lines.push(format!(
                        "{} was marked for an expedition, but no active expedition exists.",
                        monster.name
                    ));
                    monster.current_job = CompanionJobState::Idle;
                }
            }
            CompanionJobState::Idle => {
                monster.injury = monster
                    .injury
                    .saturating_sub(data.config.day_cycle.base_injury_recovery);
                // A companion with nothing booked still spends the day off her
                // feet. Slower than the Resting assignment, but it stops the
                // meters being a one-way ratchet for anyone the player never
                // explicitly parks.
                let condition = &data.config.day_cycle.condition_effects;
                monster.fatigue = monster
                    .fatigue
                    .saturating_sub(condition.idle_fatigue_recovery);
                monster.stress = monster
                    .stress
                    .saturating_sub(condition.idle_stress_recovery);
                if let Some(mutation_text) = try_apply_mutation(data, monster) {
                    summary.event_lines.push(mutation_text);
                }
            }
        }
    }

    for monster in &mut game_state.monsters {
        clamp_condition_meters(&data.config.day_cycle, monster);
    }

    for (floor_id, egg_species_entries, egg_gain, grade_score) in pending_egg_rewards {
        add_floor_egg_rewards(
            game_state,
            &floor_id,
            &egg_species_entries,
            egg_gain,
            grade_score,
        );
    }
    game_state.active_expedition = None;
    summary
        .event_lines
        .extend(unlock_surveyed_floors(data, &mut game_state.town));
    apply_daily_upkeep(game_state, &mut summary, &upkeep_forecast);
    apply_special_day_event(data, game_state, &mut summary);
    resolve_debt_cycle(
        data,
        game_state,
        &mut summary.debt_updates,
        &mut summary.event_lines,
        &mut summary.roster_updates,
    );
    game_state.current_day += 1;
    if let Ok(guest_refresh) = refresh_contracts(data, game_state) {
        summary.contracts_generated += guest_refresh.generated;
        summary.contracts_rejected = guest_refresh.rejected;
    }
    if let Some(event_text) = select_town_event_text(data, &game_state.monsters) {
        summary.event_lines.push(event_text);
    }
    game_state.event_log.extend(summary.event_lines.clone());
    trim_event_log(data, game_state);
    summary
}

/// Keeps the campaign log to the authored maximum, discarding the oldest first.
///
/// Once a day, at the end of resolution, because that is the only place the log
/// grows by more than a line.
fn trim_event_log(data: &GameData, game_state: &mut GameState) {
    let maximum = data.config.persistence.max_event_log_entries;
    if maximum == 0 || game_state.event_log.len() <= maximum {
        return;
    }
    let surplus = game_state.event_log.len() - maximum;
    game_state.event_log.drain(..surplus);
}

/// Charges the day's operating costs.
///
/// `forecast` is taken before the day resolves, because wages scale with skills
/// and companions train during resolution — billing afterwards charged the
/// player for lessons learned the same morning, and the Town Overview had
/// already quoted the pre-training figure.
pub(super) fn apply_daily_upkeep(
    game_state: &mut GameState,
    summary: &mut DayResolutionSummary,
    forecast: &UpkeepForecast,
) {
    let total_upkeep = forecast.total_gold;
    if total_upkeep == 0 {
        return;
    }

    let paid = game_state.resources.gold.min(total_upkeep);
    game_state.resources.gold = game_state.resources.gold.saturating_sub(paid);
    let shortfall = total_upkeep.saturating_sub(paid);
    summary.upkeep_wage_gold = forecast.wage_gold;
    summary.upkeep_cleaning_gold = forecast.cleaning_gold;
    summary.upkeep_maintenance_gold = forecast.maintenance_gold;
    summary.upkeep_gold = paid;
    summary.upkeep_shortfall = shortfall;

    if shortfall == 0 {
        summary.debt_updates.push(format!(
            "Paid {} gold in upkeep: {} wages, {} supplies, {} repairs.",
            paid, forecast.wage_gold, forecast.cleaning_gold, forecast.maintenance_gold
        ));
        return;
    }

    let stress_penalty = 1 + shortfall / 75;
    for monster in &mut game_state.monsters {
        monster.stress = monster.stress.saturating_add(stress_penalty);
    }
    summary.debt_updates.push(format!(
        "Upkeep cost {} gold, but only {} was paid. Shortfall {} stressed the roster by {}.",
        total_upkeep, paid, shortfall, stress_penalty
    ));
}

fn display_room_niche(niche: &str) -> &str {
    match niche {
        "comfort" => "hospitality",
        "performance" => "reception",
        "hatchery" => "hatchery care",
        "corruption" => "hazard support",
        other => other,
    }
}

pub(super) fn apply_expedition_prep_cost(
    game_state: &mut GameState,
    summary: &mut DayResolutionSummary,
    mission: &crate::data::MissionData,
) {
    let cost = &mission.prep_cost;
    let gold_paid = game_state.resources.gold.min(cost.gold);
    let materials_paid = game_state
        .resources
        .tower_materials
        .min(cost.tower_materials);
    let residue_paid = game_state.resources.arcane_residue.min(cost.arcane_residue);

    game_state.resources.gold = game_state.resources.gold.saturating_sub(gold_paid);
    game_state.resources.tower_materials = game_state
        .resources
        .tower_materials
        .saturating_sub(materials_paid);
    game_state.resources.arcane_residue = game_state
        .resources
        .arcane_residue
        .saturating_sub(residue_paid);

    summary.expedition_prep_gold = gold_paid;
    summary.expedition_prep_materials = materials_paid;
    summary.expedition_prep_arcane_residue = residue_paid;
    summary.expedition_prep_shortfall = cost
        .gold
        .saturating_sub(gold_paid)
        .saturating_add(cost.tower_materials.saturating_sub(materials_paid))
        .saturating_add(cost.arcane_residue.saturating_sub(residue_paid));

    if gold_paid > 0 || materials_paid > 0 || residue_paid > 0 {
        summary.event_lines.push(format!(
            "Prepared {} for {} gold, {} materials, and {} arcane residue.",
            mission.name, gold_paid, materials_paid, residue_paid
        ));
    }

    if summary.expedition_prep_shortfall > 0 {
        let stress_penalty = 1 + summary.expedition_prep_shortfall / 10;
        for monster in &mut game_state.monsters {
            if matches!(monster.current_job, CompanionJobState::OnExpedition { .. }) {
                monster.stress = monster.stress.saturating_add(stress_penalty);
            }
        }
        summary.roster_updates.push(format!(
            "Thin expedition supplies added {} stress to the tower team.",
            stress_penalty
        ));
    }
}
pub(super) fn ensure_active_expedition(game_state: &mut GameState, floor_id: &str) {
    if game_state.active_expedition.is_none() {
        game_state.active_expedition = Some(ExpeditionState {
            expedition_id: "expedition_001".to_owned(),
            floor_id: floor_id.to_owned(),
            mission_id: "resource_run".to_owned(),
            priority: ExpeditionPriority::Balanced,
            assigned_monster_ids: Vec::new(),
        });
    }
}

pub(super) fn apply_special_day_event(
    data: &GameData,
    game_state: &mut GameState,
    summary: &mut DayResolutionSummary,
) {
    let Some(event) = select_special_event(data, game_state) else {
        return;
    };

    let mut gold_delta = 0i32;
    if let Some(cost) = &event.cost {
        let scaled_gold = scaled_special_event_gold(data, game_state, cost.gold);
        let gold_paid = game_state.resources.gold.min(scaled_gold);
        game_state.resources.gold = game_state.resources.gold.saturating_sub(gold_paid);
        game_state.resources.tower_materials = game_state
            .resources
            .tower_materials
            .saturating_sub(cost.tower_materials);
        game_state.resources.eggs = game_state.resources.eggs.saturating_sub(cost.eggs);
        game_state.resources.relics = game_state.resources.relics.saturating_sub(cost.relics);
        game_state.resources.arcane_residue = game_state
            .resources
            .arcane_residue
            .saturating_sub(cost.arcane_residue);
        gold_delta -= gold_paid as i32;
    }

    if let Some(reward) = &event.reward {
        let scaled_gold = scaled_special_event_gold(data, game_state, reward.gold);
        game_state.resources.gold = game_state.resources.gold.saturating_add(scaled_gold);
        game_state.resources.tower_materials = game_state
            .resources
            .tower_materials
            .saturating_add(reward.tower_materials);
        game_state.resources.eggs = game_state.resources.eggs.saturating_add(reward.eggs);
        game_state.resources.relics = game_state.resources.relics.saturating_add(reward.relics);
        game_state.resources.arcane_residue = game_state
            .resources
            .arcane_residue
            .saturating_add(reward.arcane_residue);
        gold_delta += scaled_gold as i32;
    }

    summary.special_event_count += 1;
    summary.special_event_gold_delta += gold_delta;
    summary.special_event_lines.push(event.text.clone());
    if let Some(situation_line) = start_town_situation_from_event(game_state, event) {
        summary.special_event_lines.push(situation_line);
    }

    if gold_delta > 0 {
        let line = format!("Special event windfall: +{} gold.", gold_delta);
        summary.debt_updates.push(line.clone());
        summary.special_event_lines.push(line);
    } else if gold_delta < 0 {
        let line = format!("Special event expense: {} gold.", gold_delta);
        summary.debt_updates.push(line.clone());
        summary.special_event_lines.push(line);
    }
}

pub(super) fn scaled_special_event_gold(data: &GameData, game_state: &GameState, gold: u32) -> u32 {
    if gold == 0 {
        return 0;
    }
    let tier_index = game_state.town.patron_tiers.len().saturating_sub(1);
    let multiplier = data
        .config
        .day_cycle
        .special_event_gold_multipliers_pct
        .get(tier_index)
        .copied()
        .or_else(|| {
            data.config
                .day_cycle
                .special_event_gold_multipliers_pct
                .last()
                .copied()
        })
        .unwrap_or(100);
    u32::try_from(
        u64::from(gold)
            .saturating_mul(u64::from(multiplier))
            .div_ceil(100),
    )
    .unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests;
