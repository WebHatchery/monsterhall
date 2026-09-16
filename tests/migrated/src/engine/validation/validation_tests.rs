use std::fs;
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, OnceLock};

use serde::Serialize;

use super::*;
use monsterhall::engine::day_cycle;
use monsterhall::engine::{
    advance_opening_step, assign_monster_to_contract, assign_monster_to_expedition,
    assign_monster_to_idle, assign_monster_to_rest, assign_monster_to_room, build_first_room,
    clear_contract_assignment, configure_expedition_plan, contract_service_outcome, convert_egg,
    create_new_game_state, create_opening_egg, decline_contract, hatch_selected_egg,
    initialize_first_debt, preview_expedition_plan, purchase_building, refresh_contracts,
    replace_monster_with_selected_egg, resolve_day, resolve_first_client,
};
use monsterhall::state::{
    CampaignFailureState, ContractStatus, EggConversionKind, ExpeditionPriority,
};

const SIMULATION_BASE_SEED: u64 = 0x5EED_1EAD_CAFE_BABE;
const LONG_CAMPAIGN_SEEDS: [(u32, u64); 3] = [
    (90, SIMULATION_BASE_SEED ^ 90),
    (180, SIMULATION_BASE_SEED ^ 180),
    (365, SIMULATION_BASE_SEED ^ 365),
];
const MULTI_SAMPLE_365_SEEDS: [u64; 10] = [
    0x3650_0001,
    0x3650_0002,
    0x3650_0003,
    0x3650_0004,
    0x3650_0005,
    0x3650_0006,
    0x3650_0007,
    0x3650_0008,
    0x3650_0009,
    0x3650_000A,
];

struct SimulationRngGuard {
    _report_lock: MutexGuard<'static, ()>,
}

impl Drop for SimulationRngGuard {
    fn drop(&mut self) {
        day_cycle::random::clear_simulation_rng();
    }
}

fn simulation_rng_guard() -> SimulationRngGuard {
    static SIMULATION_RNG_LOCK: OnceLock<Mutex<()>> = OnceLock::new();
    let report_lock = SIMULATION_RNG_LOCK
        .get_or_init(|| Mutex::new(()))
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    day_cycle::random::clear_simulation_rng();
    SimulationRngGuard {
        _report_lock: report_lock,
    }
}

#[path = "validation_tests/fixtures.rs"]
mod fixtures;
#[path = "validation_tests/policy.rs"]
mod policy;
#[path = "validation_tests/policy_buildings.rs"]
mod policy_buildings;
#[path = "validation_tests/policy_eggs.rs"]
mod policy_eggs;
#[path = "validation_tests/policy_growth.rs"]
mod policy_growth;
#[path = "validation_tests/policy_guests.rs"]
mod policy_guests;
#[path = "validation_tests/policy_jobs.rs"]
mod policy_jobs;
#[path = "validation_tests/probe.rs"]
mod probe;
#[path = "validation_tests/reporting.rs"]
mod reporting;
#[path = "validation_tests/reporting_roster.rs"]
mod reporting_roster;
#[path = "validation_tests/reporting_runs.rs"]
mod reporting_runs;
#[path = "validation_tests/scenarios.rs"]
mod scenarios;
#[path = "validation_tests/soak.rs"]
mod soak;

use fixtures::*;
use policy::*;
use reporting::*;
use reporting_roster::*;
use reporting_runs::*;
