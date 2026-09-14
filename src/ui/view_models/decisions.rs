//! Internal decisions module.

use super::*;

pub fn daily_priority_summary(data: &GameData, game_state: &GameState) -> DailyPrioritySummary {
    if game_state.campaign_failure.is_some() {
        return DailyPrioritySummary {
            title: data.ui_text.town_overview.priority_foreclosed_title.clone(),
            detail: data
                .ui_text
                .town_overview
                .priority_foreclosed_detail
                .clone(),
            action_hint: data.ui_text.common.journal_button.clone(),
            color: theme::DANGER,
        };
    }

    if game_state.campaign_completion.is_some() {
        return DailyPrioritySummary {
            title: data
                .ui_text
                .town_overview
                .priority_campaign_complete_title
                .clone(),
            detail: data
                .ui_text
                .town_overview
                .priority_campaign_complete_detail
                .clone(),
            action_hint: data.ui_text.common.journal_button.clone(),
            color: theme::POSITIVE,
        };
    }

    if game_state.monsters.is_empty() {
        return DailyPrioritySummary {
            title: data.ui_text.town_overview.priority_no_roster_title.clone(),
            detail: data.ui_text.town_overview.priority_no_roster_detail.clone(),
            action_hint: data.ui_text.common.chamber_button.clone(),
            color: theme::INFO,
        };
    }

    // Debt outranks eggs. It used to come second, which meant that with a single
    // egg in the inventory the screen never showed the debt window at all — and
    // the debt copy's own advice is "favour reliable guild work and contract
    // fulfilment over speculative tower work", which is precisely the call it was
    // being prevented from making. Missing a payment costs gold and stresses the
    // whole roster; hatching keeps.
    if let Some(debt) = &game_state.debt {
        if debt.days_until_due <= 2 {
            return DailyPrioritySummary {
                title: data.ui_text.town_overview.priority_debt_title.clone(),
                detail: fill_template(
                    &data.ui_text.town_overview.priority_debt_detail_template,
                    &[
                        ("{gold}", debt.current_balance_due.to_string()),
                        ("{days}", debt.days_until_due.to_string()),
                    ],
                ),
                action_hint: data.ui_text.common.guild_jobs_button.clone(),
                color: theme::DANGER,
            };
        }
    }

    // Only while the guild can actually take the companion. This branch reads
    // "grow the roster before the day ends", and at the population cap that is
    // the one thing hatching cannot do — the egg needs a companion released
    // first. Eggs keep, and the guild fills its cap by the middle of a campaign,
    // so without this the priority panel sticks on impossible advice for the
    // entire late game and never mentions contracts or growth again.
    if !game_state.egg_inventory.is_empty()
        && game_state.monsters.len() < crate::engine::effective_population_cap(data, game_state)
    {
        return DailyPrioritySummary {
            title: data.ui_text.town_overview.priority_eggs_title.clone(),
            detail: data.ui_text.town_overview.priority_eggs_detail.clone(),
            action_hint: data.ui_text.common.chamber_button.clone(),
            color: theme::WARNING,
        };
    }

    let early_tower_is_open =
        data.floors.floors.iter().any(|floor| {
            floor.depth >= 3 && game_state.town.unlocked_floor_ids.contains(&floor.id)
        });
    if !early_tower_is_open {
        return DailyPrioritySummary {
            title: data
                .ui_text
                .town_overview
                .priority_early_tower_title
                .clone(),
            detail: data
                .ui_text
                .town_overview
                .priority_early_tower_detail
                .clone(),
            action_hint: data.ui_text.common.expedition_desk_button.clone(),
            color: theme::INFO,
        };
    }

    let requirements = crate::engine::campaign_requirements(game_state);
    let crown_is_open = game_state
        .town
        .unlocked_floor_ids
        .iter()
        .any(|floor_id| floor_id == crate::engine::CROWN_FLOOR_ID);
    if !requirements.crown_expedition_succeeded && crown_is_open {
        return DailyPrioritySummary {
            title: data.ui_text.town_overview.priority_crown_title.clone(),
            detail: data.ui_text.town_overview.priority_crown_detail.clone(),
            action_hint: data.ui_text.common.expedition_desk_button.clone(),
            color: theme::INFO,
        };
    }
    if requirements.crown_expedition_succeeded && !requirements.cartographer_request_completed {
        return DailyPrioritySummary {
            title: data
                .ui_text
                .town_overview
                .priority_cartographer_title
                .clone(),
            detail: data
                .ui_text
                .town_overview
                .priority_cartographer_detail
                .clone(),
            action_hint: data.ui_text.common.guest_desk_button.clone(),
            color: theme::POSITIVE,
        };
    }
    if requirements.crown_expedition_succeeded && !requirements.bellwarden_request_completed {
        return DailyPrioritySummary {
            title: data.ui_text.town_overview.priority_bellwarden_title.clone(),
            detail: data
                .ui_text
                .town_overview
                .priority_bellwarden_detail
                .clone(),
            action_hint: data.ui_text.common.guest_desk_button.clone(),
            color: theme::POSITIVE,
        };
    }
    if requirements.crown_expedition_succeeded && !requirements.final_debt_paid {
        return DailyPrioritySummary {
            title: data.ui_text.town_overview.priority_final_debt_title.clone(),
            detail: data
                .ui_text
                .town_overview
                .priority_final_debt_detail
                .clone(),
            action_hint: data.ui_text.common.guild_jobs_button.clone(),
            color: theme::WARNING,
        };
    }

    if game_state.active_contracts.iter().any(|request| {
        matches!(
            request.status,
            crate::state::ContractStatus::Pending | crate::state::ContractStatus::Accepted
        )
    }) {
        return DailyPrioritySummary {
            title: data.ui_text.town_overview.priority_guests_title.clone(),
            detail: data.ui_text.town_overview.priority_guests_detail.clone(),
            action_hint: data.ui_text.common.guest_desk_button.clone(),
            color: theme::POSITIVE,
        };
    }

    DailyPrioritySummary {
        title: data.ui_text.town_overview.priority_growth_title.clone(),
        detail: data.ui_text.town_overview.priority_growth_detail.clone(),
        action_hint: data.ui_text.common.town_planner_button.clone(),
        color: theme::PRIMARY,
    }
}

pub fn campaign_progress_lines(data: &GameData, game_state: &GameState) -> Vec<String> {
    let ui = &data.ui_text.journal;
    let requirements = crate::engine::campaign_requirements(game_state);
    let status = |complete: bool| {
        if complete {
            ui.campaign_complete_label.as_str()
        } else {
            ui.campaign_incomplete_label.as_str()
        }
    };
    let mut lines = Vec::with_capacity(5);
    if let Some(completion) = &game_state.campaign_completion {
        lines.push(fill_template(
            &ui.campaign_completion_template,
            &[("{day}", completion.day.to_string())],
        ));
    }
    lines.extend([
        format!(
            "{} — {}",
            status(requirements.crown_expedition_succeeded),
            ui.crown_requirement_label
        ),
        format!(
            "{} — {}",
            status(requirements.cartographer_request_completed),
            ui.cartographer_requirement_label
        ),
        format!(
            "{} — {}",
            status(requirements.bellwarden_request_completed),
            ui.bellwarden_requirement_label
        ),
        format!(
            "{} — {}",
            status(requirements.final_debt_paid),
            ui.debt_requirement_label
        ),
    ]);
    lines
}

pub fn action_from_action_hint(data: &GameData, action_hint: &str) -> UiAction {
    if action_hint == data.ui_text.common.chamber_button {
        UiAction::OpenHatcheryManagement
    } else if action_hint == data.ui_text.common.guest_desk_button {
        UiAction::OpenContractDesk
    } else if action_hint == data.ui_text.common.guild_jobs_button {
        UiAction::OpenGuildHallManagement
    } else if action_hint == data.ui_text.common.journal_button {
        UiAction::OpenJournal
    } else if action_hint == data.ui_text.common.expedition_desk_button {
        UiAction::OpenExpeditionPlanning
    } else {
        UiAction::OpenTownManagement
    }
}

pub fn worker_decision_summary(
    _data: &GameData,
    monster: &crate::state::CompanionState,
    prediction_line: String,
) -> WorkerDecisionSummary {
    let highlight = match monster.current_job {
        CompanionJobState::GuildJob { .. } => theme::POSITIVE,
        CompanionJobState::Resting => theme::WARNING,
        CompanionJobState::OnExpedition { .. } => theme::INFO,
        CompanionJobState::Idle => theme::PRIMARY,
    };
    WorkerDecisionSummary {
        prediction_line,
        highlight,
    }
}

/// One line explaining the repeatable-project sink and what it has absorbed.
///
/// A project with a build limit of forty and no unlocks reads as pointless
/// until the screen says it exists to convert surplus. This is the only place
/// that says so.
pub fn projects_status_line(data: &GameData, game_state: &GameState) -> String {
    let ui = &data.ui_text.town_management;
    let is_project = |building: &crate::data::BuildingData| {
        matches!(building.category.as_str(), "project" | "prestige")
    };

    let mut built = 0usize;
    let mut spent = crate::data::ResourceAmountData::default();
    for building_id in &game_state.town.constructed_building_ids {
        let Some(building) = data
            .buildings
            .buildings
            .iter()
            .find(|entry| &entry.id == building_id)
        else {
            continue;
        };
        if !is_project(building) {
            continue;
        }
        built += 1;
        spent.gold = spent.gold.saturating_add(building.cost.gold);
        spent.tower_materials = spent
            .tower_materials
            .saturating_add(building.cost.tower_materials);
        spent.relics = spent.relics.saturating_add(building.cost.relics);
        spent.arcane_residue = spent
            .arcane_residue
            .saturating_add(building.cost.arcane_residue);
    }

    if built == 0 {
        return ui.projects_none_message.clone();
    }

    let limit: u32 = data
        .buildings
        .buildings
        .iter()
        .filter(|building| is_project(building))
        .map(|building| u32::from(building.build_limit))
        .sum();

    fill_template(
        &ui.projects_status_template,
        &[
            ("{built}", built.to_string()),
            ("{limit}", limit.to_string()),
            ("{spent}", format_resource_cost(&data.ui_text, &spent)),
        ],
    )
}

pub fn building_decision_summary(
    data: &GameData,
    game_state: &GameState,
    building: &crate::data::BuildingData,
) -> BuildingDecisionSummary {
    let ui = &data.ui_text.town_management;
    let build_count = game_state
        .town
        .constructed_building_ids
        .iter()
        .filter(|id| *id == &building.id)
        .count();
    let can_afford = game_state.resources.gold >= building.cost.gold
        && game_state.resources.tower_materials >= building.cost.tower_materials
        && game_state.resources.eggs >= building.cost.eggs
        && game_state.resources.relics >= building.cost.relics
        && game_state.resources.arcane_residue >= building.cost.arcane_residue;
    let missing_prerequisite_names =
        crate::engine::missing_building_prerequisite_names(data, game_state, building);
    let (status_label, status_color) = if build_count >= usize::from(building.build_limit) {
        (ui.built_out_label.clone(), theme::DANGER)
    } else if !missing_prerequisite_names.is_empty() {
        (ui.locked_by_prerequisite_label.clone(), theme::WARNING)
    } else if can_afford {
        (ui.available_label.clone(), theme::POSITIVE)
    } else {
        (ui.locked_by_cost_label.clone(), theme::WARNING)
    };

    let mut unlock_labels = Vec::new();
    if !building.unlocks.room_ids.is_empty() {
        unlock_labels.push(format!(
            "{}: {}",
            ui.unlocks_rooms_label,
            building
                .unlocks
                .room_ids
                .iter()
                .map(|room_id| room_name_by_id(data, room_id))
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    if !building.unlocks.floor_ids.is_empty() {
        unlock_labels.push(format!(
            "{}: {}",
            ui.unlocks_floors_label,
            building
                .unlocks
                .floor_ids
                .iter()
                .map(|floor_id| floor_name_by_id(data, floor_id))
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    if !building.unlocks.species_ids.is_empty() {
        unlock_labels.push(format!(
            "{}: {}",
            ui.unlocks_species_label,
            building
                .unlocks
                .species_ids
                .iter()
                .map(|species_id| species_name_by_id(data, species_id))
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    if unlock_labels.is_empty() {
        unlock_labels.push(data.ui_text.common.none_label.clone());
    }

    let next_destination = if !building.unlocks.room_ids.is_empty() {
        data.ui_text.common.guild_jobs_button.clone()
    } else if !building.unlocks.floor_ids.is_empty() {
        data.ui_text.common.expedition_desk_button.clone()
    } else if !building.unlocks.species_ids.is_empty() {
        data.ui_text.common.chamber_button.clone()
    } else {
        data.ui_text.common.return_to_town_button.clone()
    };

    BuildingDecisionSummary {
        status_label,
        status_color,
        can_afford,
        missing_prerequisite_names,
        build_count,
        effect_lines: describe_building_effects(&data.ui_text, building),
        unlock_labels,
        next_destination,
    }
}

/// Whether this companion is worth working today, and at what.
///
/// Readiness used to be `injury > 0 || stress >= 3 || fatigue >= 3`, which was
/// written before the condition system existed and never revisited against it.
/// One guild shift adds ten fatigue and four stress; the allowances are thirty
/// and twenty. So from her first day of work every companion read as "hurt" and
/// the screen advised resting her — while `companion_effectiveness_pct`, the
/// function that actually decides her output, still returned exactly 100. The
/// player was being told to spend a day recovering nothing.
///
/// It asks the engine now: she needs rest when her condition is genuinely
/// costing the guild output, and not a day before.
///
/// The recommendation also delegates to `monster_role` rather than re-testing
/// `power >= charm + 2` and a couple of skill thresholds, which were a partial
/// fourth copy of the classifier — and could disagree with the role printed in
/// the same sentence.
pub fn monster_role_summary(
    data: &GameData,
    monster: &crate::state::CompanionState,
) -> MonsterRoleSummary {
    let profile = &data.ui_text.monster_profile;
    let role_suffix = format!(" ({})", monster_depth_role_label(data, monster));
    let rest_summary = |readiness_label: String| MonsterRoleSummary {
        readiness_label,
        readiness_color: theme::WARNING,
        best_next_use: format!("{}{}", profile.best_next_rest_label.as_str(), role_suffix),
    };

    if crate::engine::companion_effectiveness(data, monster) < 100 {
        return rest_summary(profile.readiness_hurt_label.clone());
    }

    if matches!(monster.current_job, CompanionJobState::Resting) {
        return rest_summary(profile.readiness_rest_label.clone());
    }

    let (best_next_label, readiness_color) = match crate::engine::monster_role(data, monster) {
        "delver" => (&profile.best_next_expedition_label, theme::INFO),
        "versatile" => (&profile.best_next_training_label, theme::PRIMARY),
        // Everything the tower reads as a specialist earns in the hall:
        // performers, comforts, hatchery hands and corruption adepts.
        _ => (&profile.best_next_guild_job_label, theme::POSITIVE),
    };

    MonsterRoleSummary {
        readiness_label: profile.readiness_ready_label.clone(),
        readiness_color,
        best_next_use: format!("{}{}", best_next_label.as_str(), role_suffix),
    }
}
