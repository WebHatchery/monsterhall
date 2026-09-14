//! Immediate-mode UI screens. Actions expose visible touch/click controls.

use crate::data::GameData;
use crate::state::{
    AppSettings, ContractDeskState, ExpeditionPlanningState, GameState, GuildHallManagementState,
    HatchRevealState, HatcheryManagementState, JournalState, MonsterProfileState,
    OpeningChapterState, TownManagementState, TownOverviewState,
};
use crate::ui::actions::UiAction;

pub mod campaign_ending;
pub mod contract_candidate;
pub mod contract_chain;
mod contract_desk;
mod contract_desk_candidates;
mod contract_desk_sections;
pub mod contract_detail_layout;
mod credits;
mod day_results;
pub mod expedition_hazards;
pub mod expedition_planning;
mod expedition_planning_layout;
mod expedition_planning_team;
mod expedition_planning_view;
pub mod expedition_planning_sections;
pub mod expedition_roster;
mod guild_hall_management;
mod guild_hall_management_sections;
mod guild_hall_worker_cards;
mod hatch_reveal;
mod hatchery_management;
mod hatchery_management_detail;
mod hatchery_management_sections;
mod hatchery_replacement;
mod journal;
pub mod journal_relics;
mod loading;
mod main_menu;
pub mod monster_profile;
mod monster_profile_stats;
pub mod opening;
pub mod roster_window;
mod settings;
mod town_management;
mod town_overview;
mod town_overview_footer;
mod town_overview_panels;
mod town_overview_roster;
pub mod town_overview_sections;

pub use campaign_ending::draw_campaign_ending;
pub use credits::draw_credits;
pub use day_results::draw_day_results;
pub use loading::draw_loading_screen;
pub use main_menu::draw_main_menu;

pub fn draw_opening_chapter(
    data: &GameData,
    opening_state: &OpeningChapterState,
    game_state: &GameState,
    last_error: Option<&str>,
) -> Option<UiAction> {
    opening::draw_opening_chapter(data, opening_state, game_state, last_error)
}

pub fn draw_town_overview(
    data: &GameData,
    town_state: &TownOverviewState,
    game_state: &GameState,
    last_error: Option<&str>,
) -> Option<UiAction> {
    town_overview::draw_town_overview(data, town_state, game_state, last_error)
}

pub fn draw_monster_profile(
    data: &GameData,
    profile_state: &MonsterProfileState,
    game_state: &GameState,
    last_error: Option<&str>,
) -> Option<UiAction> {
    monster_profile::draw_monster_profile(data, profile_state, game_state, last_error)
}

pub fn draw_town_management(
    data: &GameData,
    town_state: &TownManagementState,
    game_state: &GameState,
    last_error: Option<&str>,
) -> Option<UiAction> {
    town_management::draw_town_management(data, town_state, game_state, last_error)
}

pub fn draw_expedition_planning(
    data: &GameData,
    expedition_state: &ExpeditionPlanningState,
    game_state: &GameState,
    last_error: Option<&str>,
) -> Option<UiAction> {
    expedition_planning::draw_expedition_planning(data, expedition_state, game_state, last_error)
}

pub fn draw_guild_hall_management(
    data: &GameData,
    guild_jobs_state: &GuildHallManagementState,
    game_state: &GameState,
    last_error: Option<&str>,
) -> Option<UiAction> {
    guild_hall_management::draw_guild_hall_management(
        data,
        guild_jobs_state,
        game_state,
        last_error,
    )
}

pub fn draw_contract_desk(
    data: &GameData,
    guest_state: &ContractDeskState,
    game_state: &GameState,
    last_error: Option<&str>,
) -> Option<UiAction> {
    contract_desk::draw_contract_desk(data, guest_state, game_state, last_error)
}

pub fn draw_hatchery_management(
    data: &GameData,
    chamber_state: &HatcheryManagementState,
    game_state: &GameState,
    last_error: Option<&str>,
) -> Option<UiAction> {
    hatchery_management::draw_hatchery_management(data, chamber_state, game_state, last_error)
}

pub fn draw_hatch_reveal(
    data: &GameData,
    hatch_state: &HatchRevealState,
    game_state: &GameState,
    last_error: Option<&str>,
) -> Option<UiAction> {
    hatch_reveal::draw_hatch_reveal(data, hatch_state, game_state, last_error)
}

pub fn draw_journal(
    data: &GameData,
    journal_state: &JournalState,
    game_state: &GameState,
    last_error: Option<&str>,
) -> Option<UiAction> {
    journal::draw_journal(data, journal_state, game_state, last_error)
}

// This facade preserves the settings renderer's explicit platform/status
// inputs, which keeps the modal independent from global game state.
#[allow(clippy::too_many_arguments)]
pub fn draw_settings_modal(
    data: &GameData,
    app_settings: &AppSettings,
    can_quit: bool,
    can_return_to_main_menu: bool,
    status_message: Option<&str>,
    status_is_error: bool,
) -> Option<UiAction> {
    settings::draw_settings_modal(
        data,
        app_settings,
        can_quit,
        can_return_to_main_menu,
        status_message,
        status_is_error,
    )
}

/// The Hatchery inventory column's geometry, for the mouse-wheel handler.
pub fn hatchery_management_layout() -> hatchery_management_sections::HatcheryManagementLayout {
    hatchery_management_sections::HatcheryManagementLayout::new()
}

/// The Journal event log's geometry and row count, for the mouse-wheel handler.
pub fn journal_log_rect() -> (f32, f32, f32, f32) {
    journal::log_rect()
}

pub use journal::visible_rows as journal_visible_rows;
