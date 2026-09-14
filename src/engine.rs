//! Stateless business logic services.

pub mod bootstrap;
pub mod campaign;
pub mod companion;
pub mod contracts;
pub mod day_cycle;
pub mod debt;
pub mod depth;
pub mod guest;
pub mod opening;
pub mod validation;

pub use bootstrap::create_new_game_state;
pub use campaign::{campaign_requirements, try_complete_campaign, CROWN_FLOOR_ID};
pub use companion::{
    companion_effectiveness, companion_skill_total, companion_skill_value, effective_stats,
    progression_skill_value, progression_work_history_value, required_skill_value,
    required_work_history_value, species_of, species_stat_total, trait_stat_bonus,
    work_history_value, SKILL_IDS, WORK_HISTORY_IDS,
};
pub use contracts::request_from_template;
pub use day_cycle::{
    assign_monster_to_expedition, assign_monster_to_idle, assign_monster_to_rest,
    assign_monster_to_room, charm_training_chance_pct, configure_expedition_plan, convert_egg,
    create_opening_egg, effective_population_cap, egg_quality_rank, expedition_prep_cost,
    format_skill_name, hatch_selected_egg, hatch_species, is_booked_for_contract, max_quality_rank,
    missing_building_prerequisite_names, preview_expedition_plan, preview_guild_job,
    preview_upkeep, purchase_building, release_monster, replace_monster_with_selected_egg,
    resolve_day, ExpeditionPlanPreview,
};
pub use day_cycle::{ExpeditionRouteProgressStatus, HazardCountermeasureStatus};
pub use debt::{debt_intro_status, initialize_first_debt, pay_debt_now};
pub use depth::{
    active_situation_guest_bonus, apply_monster_relationship_gain, complete_town_project_if_needed,
    contract_partial_success, expedition_depth_profile, floor_roster_gate_report,
    monster_hazard_counter_labels, room_depth_profile_for_town, start_town_situation_from_event,
    tick_town_situations, upkeep_pressure_pct,
};
pub use depth::{hall_preparation_quality, monster_role};
pub use guest::{
    assign_monster_to_contract, clear_contract_assignment, contract_service_outcome,
    decline_contract, evaluate_contract_eligibility, refresh_contracts, work_history_label,
    ContractEligibilityReport, ContractServiceOutcome,
};
pub use opening::{advance_opening_step, build_first_room, resolve_first_client};
pub use validation::{reconcile_game_state_after_load, validate_game_state_references};
