//! UI helpers and screen renderers.

mod actions;
mod art;
mod art_assets;
mod art_helpers;
mod art_portraits;
mod art_thumbnails;
mod chrome;
mod components;
mod core;
mod feedback;
mod layout;
mod screens;
mod theme;
mod view_models;

pub use actions::UiAction;
pub use screens::{
    draw_campaign_ending, draw_contract_desk, draw_credits, draw_day_results,
    draw_expedition_planning, draw_guild_hall_management, draw_hatch_reveal,
    draw_hatchery_management, draw_journal, draw_loading_screen, draw_main_menu,
    draw_monster_profile, draw_opening_chapter, draw_settings_modal, draw_town_management,
    draw_town_overview,
};
pub use screens::{hatchery_management_layout, journal_log_rect, journal_visible_rows};
