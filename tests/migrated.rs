//! Integration suites migrated from the production modules.
//!
//! Each wrapper recreates the original module's import surface around a
//! test-only path. This keeps related suites split by responsibility while
//! ensuring their assertions cross the public library boundary.

#![allow(unused_imports)]

mod support;

use monsterhall::data::*;
use monsterhall::engine::*;
use monsterhall::state::*;
use monsterhall::ui::*;
use monsterhall::Game;

mod data_depth_validation {
    use super::*;
    use monsterhall::data::depth_validation::*;
    use monsterhall::data::*;
    #[path = "../migrated/src/data/depth_validation/tests.rs"]
    mod tests;
}
mod data_loader {
    use super::*;
    use crate::support::test_game_data;
    use monsterhall::data::*;
    #[path = "../migrated/src/data/loader/tests.rs"]
    mod tests;
}
mod data_validation_creatures {
    use super::*;
    use monsterhall::data::validation::creatures::*;
    use monsterhall::data::*;
    #[path = "../migrated/src/data/validation/creatures/tests.rs"]
    mod tests;
}
mod data_validation_events {
    use super::*;
    use monsterhall::data::validation::events::*;
    use monsterhall::data::*;
    #[path = "../migrated/src/data/validation/events/tests.rs"]
    mod tests;
}
mod data_validation_facilities {
    use super::*;
    use monsterhall::data::validation::facilities::*;
    use monsterhall::data::*;
    #[path = "../migrated/src/data/validation/facilities/tests.rs"]
    mod tests;
}
mod data_validation_story {
    use super::*;
    use monsterhall::data::validation::story::*;
    use monsterhall::data::*;
    #[path = "../migrated/src/data/validation/story/tests.rs"]
    mod tests;
}

mod engine_bootstrap {
    use super::*;
    use monsterhall::engine::bootstrap::*;
    use monsterhall::engine::*;
    #[path = "../migrated/src/engine/bootstrap/tests.rs"]
    mod tests;
}
mod engine_campaign {
    use super::*;
    use monsterhall::engine::campaign::*;
    use monsterhall::engine::*;
    #[path = "../migrated/src/engine/campaign/tests.rs"]
    mod tests;
}
mod engine_companion {
    use super::*;
    use monsterhall::engine::companion::*;
    use monsterhall::engine::*;
    #[path = "../migrated/src/engine/companion/tests.rs"]
    mod tests;
}
mod engine_day_cycle {
    use super::*;
    use monsterhall::engine::day_cycle::actions::*;
    use monsterhall::engine::day_cycle::condition::*;
    use monsterhall::engine::day_cycle::eggs::*;
    use monsterhall::engine::day_cycle::events::*;
    use monsterhall::engine::day_cycle::expedition_outcomes::*;
    use monsterhall::engine::day_cycle::expedition_supplies::*;
    use monsterhall::engine::day_cycle::helpers::*;
    use monsterhall::engine::day_cycle::modifiers::*;
    use monsterhall::engine::day_cycle::previews::*;
    use monsterhall::engine::day_cycle::progression::companion_skill_value;
    use monsterhall::engine::day_cycle::progression::*;
    use monsterhall::engine::day_cycle::random::*;
    use monsterhall::engine::day_cycle::relics::*;
    use monsterhall::engine::day_cycle::resolution::*;
    use monsterhall::engine::day_cycle::surveys::*;
    use monsterhall::engine::day_cycle::types::*;
    use monsterhall::engine::day_cycle::upkeep::*;
    use monsterhall::engine::day_cycle::*;
    use monsterhall::engine::*;
    #[path = "../migrated/src/engine/day_cycle/tests.rs"]
    mod tests;
}
mod engine_day_cycle_actions {
    use super::*;
    use monsterhall::engine::day_cycle::actions::*;
    use monsterhall::engine::day_cycle::*;
    use monsterhall::engine::*;
    #[path = "../migrated/src/engine/day_cycle/actions/tests.rs"]
    mod tests;
}
mod engine_day_cycle_events {
    use super::*;
    use monsterhall::engine::day_cycle::events::*;
    use monsterhall::engine::day_cycle::*;
    use monsterhall::engine::*;
    #[path = "../migrated/src/engine/day_cycle/events/tests.rs"]
    mod tests;
}
mod engine_day_cycle_expedition_outcomes {
    use super::*;
    use monsterhall::engine::day_cycle::expedition_outcomes::*;
    use monsterhall::engine::day_cycle::previews::*;
    use monsterhall::engine::day_cycle::*;
    use monsterhall::engine::*;
    #[path = "../migrated/src/engine/day_cycle/expedition_outcomes/tests.rs"]
    mod tests;
}
mod engine_day_cycle_expedition_supplies {
    use super::*;
    use monsterhall::engine::day_cycle::expedition_supplies::*;
    use monsterhall::engine::day_cycle::*;
    use monsterhall::engine::*;
    #[path = "../migrated/src/engine/day_cycle/expedition_supplies/tests.rs"]
    mod tests;
}
mod engine_day_cycle_previews {
    use super::*;
    use monsterhall::engine::day_cycle::previews::*;
    use monsterhall::engine::day_cycle::*;
    use monsterhall::engine::*;
    #[path = "../migrated/src/engine/day_cycle/previews/tests.rs"]
    mod tests;
}
mod engine_day_cycle_relics {
    use super::*;
    use monsterhall::engine::day_cycle::relics::*;
    use monsterhall::engine::day_cycle::*;
    use monsterhall::engine::*;
    #[path = "../migrated/src/engine/day_cycle/relics/tests.rs"]
    mod tests;
}
mod engine_day_cycle_resolution {
    use super::*;
    use monsterhall::engine::day_cycle::resolution::*;
    use monsterhall::engine::day_cycle::*;
    use monsterhall::engine::*;
    #[path = "../migrated/src/engine/day_cycle/resolution/tests.rs"]
    mod tests;
}
mod engine_day_cycle_surveys {
    use super::*;
    use monsterhall::engine::day_cycle::surveys::*;
    use monsterhall::engine::day_cycle::*;
    use monsterhall::engine::*;
    #[path = "../migrated/src/engine/day_cycle/surveys/tests.rs"]
    mod tests;
}
mod engine_day_cycle_upkeep {
    use super::*;
    use monsterhall::engine::day_cycle::helpers::*;
    use monsterhall::engine::day_cycle::upkeep::*;
    use monsterhall::engine::day_cycle::*;
    use monsterhall::engine::*;
    #[path = "../migrated/src/engine/day_cycle/upkeep/tests.rs"]
    mod tests;
}
mod engine_debt {
    use super::*;
    use monsterhall::engine::debt::*;
    use monsterhall::engine::*;
    #[path = "../migrated/src/engine/debt/tests.rs"]
    mod tests;
}
mod engine_depth {
    use super::*;
    use monsterhall::engine::depth::*;
    use monsterhall::engine::*;
    #[path = "../migrated/src/engine/depth/tests.rs"]
    mod tests;
}
mod engine_depth_roles {
    use super::*;
    use monsterhall::engine::depth::roles::*;
    use monsterhall::engine::depth::*;
    use monsterhall::engine::*;
    #[path = "../migrated/src/engine/depth/roles/tests.rs"]
    mod tests;
}
mod engine_guest {
    use super::*;
    use monsterhall::engine::guest::eligibility;
    use monsterhall::engine::guest::*;
    use monsterhall::engine::*;
    #[path = "../migrated/src/engine/guest/tests.rs"]
    mod tests;
}
mod engine_validation {
    use super::*;
    use monsterhall::engine::day_cycle;
    use monsterhall::engine::validation::*;
    use monsterhall::engine::*;
    #[path = "../migrated/src/engine/validation/validation_tests.rs"]
    mod tests;
}

mod game_flow {
    use super::*;
    use monsterhall::data::*;
    use monsterhall::engine::*;
    use monsterhall::state::*;
    use monsterhall::ui::*;
    use monsterhall::Game;
    #[path = "../migrated/src/game/tests.rs"]
    mod tests;
}
mod game_settings {
    use super::*;
    use monsterhall::data::*;
    use monsterhall::game::settings::*;
    use monsterhall::state::*;
    #[path = "../migrated/src/game/settings/tests.rs"]
    mod tests;
}
mod state_persistence {
    use super::*;
    use monsterhall::state::persistence::*;
    use monsterhall::state::*;
    #[path = "../migrated/src/state/persistence/tests.rs"]
    mod tests;
}

mod ui_art {
    use super::*;
    use monsterhall::data::*;
    use monsterhall::state::*;
    use monsterhall::ui::art::*;
    use monsterhall::ui::art_assets;
    use monsterhall::ui::art_helpers;
    use monsterhall::ui::theme;
    #[path = "../migrated/src/ui/art/tests.rs"]
    mod tests;
}
mod ui_art_assets {
    use super::*;
    use monsterhall::data::*;
    use monsterhall::ui::art_assets::*;
    #[path = "../migrated/src/ui/art_assets/tests.rs"]
    mod tests;
}
mod ui_art_helpers {
    use super::*;
    use monsterhall::ui::art::UiIcon;
    use monsterhall::ui::art_helpers::*;
    #[path = "../migrated/src/ui/art_helpers/tests.rs"]
    mod tests;
}
mod ui_art_portraits {
    use super::*;
    use monsterhall::data::*;
    use monsterhall::ui::art_portraits::*;
    #[path = "../migrated/src/ui/art_portraits/tests.rs"]
    mod tests;
}
mod ui_contract_candidate {
    use super::*;
    use monsterhall::data::*;
    use monsterhall::state::*;
    use monsterhall::ui::screens::contract_candidate::*;
    #[path = "../migrated/src/ui/screens/contract_candidate/tests.rs"]
    mod tests;
}
mod ui_contract_chain {
    use super::*;
    use monsterhall::data::*;
    use monsterhall::state::*;
    use monsterhall::ui::screens::contract_chain::*;
    #[path = "../migrated/src/ui/screens/contract_chain/tests.rs"]
    mod tests;
}
mod ui_contract_detail_layout {
    use super::*;
    use monsterhall::ui::screens::contract_detail_layout::*;
    #[path = "../migrated/src/ui/screens/contract_detail_layout/tests.rs"]
    mod tests;
}
mod ui_expedition_hazards {
    use super::*;
    use monsterhall::data::*;
    use monsterhall::state::*;
    use monsterhall::ui::screens::expedition_hazards::*;
    #[path = "../migrated/src/ui/screens/expedition_hazards/tests.rs"]
    mod tests;
}
mod ui_expedition_planning {
    use super::*;
    use monsterhall::data::*;
    use monsterhall::state::*;
    use monsterhall::ui::screens::expedition_planning::*;
    #[path = "../migrated/src/ui/screens/expedition_planning/tests.rs"]
    mod tests;
}
mod ui_expedition_planning_sections {
    use super::*;
    use monsterhall::data::*;
    use monsterhall::state::*;
    use monsterhall::ui::screens::expedition_planning_sections::*;
    #[path = "../migrated/src/ui/screens/expedition_planning_sections/tests.rs"]
    mod tests;
}
mod ui_expedition_roster {
    use super::*;
    use monsterhall::data::*;
    use monsterhall::state::*;
    use monsterhall::ui::screens::expedition_roster::*;
    #[path = "../migrated/src/ui/screens/expedition_roster/tests.rs"]
    mod tests;
}
mod ui_journal_relics {
    use super::*;
    use monsterhall::data::*;
    use monsterhall::state::*;
    use monsterhall::ui::screens::journal_relics::*;
    #[path = "../migrated/src/ui/screens/journal_relics/tests.rs"]
    mod tests;
}
mod ui_monster_profile {
    use super::*;
    use monsterhall::data::*;
    use monsterhall::state::*;
    use monsterhall::ui::screens::monster_profile::*;
    #[path = "../migrated/src/ui/screens/monster_profile/tests.rs"]
    mod tests;
}
mod ui_roster_window {
    use super::*;
    use monsterhall::ui::screens::roster_window::*;
    #[path = "../migrated/src/ui/screens/roster_window/tests.rs"]
    mod tests;
}
mod ui_town_overview_sections {
    use super::*;
    use monsterhall::state::*;
    use monsterhall::ui::screens::town_overview_sections::*;
    #[path = "../migrated/src/ui/screens/town_overview_sections/tests.rs"]
    mod tests;
}
mod ui_view_models {
    use super::*;
    use monsterhall::data::*;
    use monsterhall::ui::view_models::*;
    #[path = "../migrated/src/ui/view_models/tests.rs"]
    mod tests;
}
mod ui_view_model_decisions {
    use super::*;
    use monsterhall::data::*;
    use monsterhall::state::*;
    use monsterhall::ui::theme;
    use monsterhall::ui::view_models::decisions::*;
    use monsterhall::ui::view_models::*;
    #[path = "../migrated/src/ui/view_models/decisions/tests.rs"]
    mod tests;
}
mod ui_view_model_progression_labels {
    use super::*;
    use monsterhall::data::*;
    use monsterhall::state::*;
    use monsterhall::ui::view_models::progression_labels::*;
    #[path = "../migrated/src/ui/view_models/progression_labels/tests.rs"]
    mod tests;
}
